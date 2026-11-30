//! Rich Text Format helpers.
//!
//! RTF is a container-like document syntax: embedded OLE objects are usually
//! stored in `\object` groups with `\objdata` destinations. The RTF 1.9.1
//! grammar permits control words and nested destinations inside these regions,
//! and Word tolerates additional malformed data, so this module starts with a
//! conservative structural inventory rather than a lossy extractor.
//!
//! References:
//! - RTF 1.9.1 specification: object destinations (`\object`, `\objdata`)
//! - [MS-OXRTFCP]: Rich Text Format (RTF) Compression Algorithm
//!   <https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxrtfcp/>

use std::str::from_utf8;

use serde::Serialize;

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct RtfSummary {
    pub object_groups: usize,
    pub objdata_groups: usize,
    pub has_obfuscated_objdata: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RtfObjectData {
    pub index: usize,
    pub source_offset: usize,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RtfFieldInstruction {
    pub index: usize,
    pub source_offset: usize,
    pub text: String,
}

pub fn analyze_rtf_bytes(bytes: &[u8]) -> Option<RtfSummary> {
    if !looks_like_rtf(bytes) {
        return None;
    }

    let objects = extract_objdata_internal(bytes);
    let objdata_groups = objects.len();
    Some(RtfSummary {
        object_groups: count_subslice(bytes, br"\object"),
        objdata_groups,
        has_obfuscated_objdata: objects.iter().any(|object| object.has_rtf_syntax),
    })
}

pub fn looks_like_rtf(bytes: &[u8]) -> bool {
    // RTF 1.9.1 header starts with the `{\rtf` control word.
    bytes.starts_with(br"{\rtf") || has_tolerated_short_rtf_header(bytes)
}

pub fn has_tolerated_short_rtf_header(bytes: &[u8]) -> bool {
    // Tolerant recovery: some malicious RTF samples use the truncated `{\rt`
    // prefix while retaining real RTF object destinations. Treat this as RTF
    // only when the payload-bearing object structure is also present.
    !bytes.starts_with(br"{\rtf")
        && bytes.starts_with(br"{\rt")
        && bytes
            .get(..bytes.len().min(64 * 1024))
            .is_some_and(|prefix| {
                contains_subslice_ascii_case_insensitive(prefix, br"\object")
                    && contains_subslice_ascii_case_insensitive(prefix, br"\objdata")
            })
}

pub fn extract_objdata(bytes: &[u8]) -> Vec<RtfObjectData> {
    extract_objdata_internal(bytes)
        .into_iter()
        .map(|object| RtfObjectData {
            index: object.index,
            source_offset: object.source_offset,
            bytes: object.bytes,
        })
        .collect()
}

pub fn extract_field_instructions(bytes: &[u8]) -> Vec<RtfFieldInstruction> {
    if !looks_like_rtf(bytes) {
        return Vec::new();
    }

    let mut fields = Vec::new();
    let mut depth = 0usize;
    let mut destinations = vec![RtfTextDestination::default()];
    let mut offset = 0usize;

    while offset < bytes.len() {
        match bytes[offset] {
            b'{' => {
                depth += 1;
                offset += 1;
            }
            b'}' => {
                if destinations
                    .last()
                    .is_some_and(|destination| destination.depth == depth)
                {
                    close_text_destination(&mut destinations, &mut fields);
                }
                depth = depth.saturating_sub(1);
                offset += 1;
            }
            b'\\' => {
                if let Some((escaped, next_offset)) = parse_rtf_escaped_char(bytes, offset) {
                    if let Some(destination) = current_fldinst_destination(&mut destinations) {
                        destination.text.push(escaped);
                    }
                    offset = next_offset;
                    continue;
                }

                let (control, param, word_end, next_offset) = parse_control_word(bytes, offset);
                if is_destination_control_word(&control) {
                    if destinations
                        .last()
                        .is_some_and(|destination| destination.depth == depth)
                    {
                        close_text_destination(&mut destinations, &mut fields);
                    }
                    destinations.push(RtfTextDestination {
                        control: Some(control.clone()),
                        depth,
                        source_offset: if control.eq_ignore_ascii_case("fldinst") {
                            word_end
                        } else {
                            offset
                        },
                        text: String::new(),
                    });
                } else if control.eq_ignore_ascii_case("bin") {
                    let length = param.unwrap_or(0).max(0) as usize;
                    offset = next_offset.saturating_add(length).min(bytes.len());
                    continue;
                } else if let Some(destination) = current_fldinst_destination(&mut destinations)
                    && let Some(ch) = rtf_control_text(&control)
                {
                    destination.text.push(ch);
                }
                offset = next_offset;
            }
            byte => {
                if let Some(destination) = current_fldinst_destination(&mut destinations) {
                    destination.text.push(byte as char);
                }
                offset += 1;
            }
        }
    }

    while destinations.len() > 1 {
        close_text_destination(&mut destinations, &mut fields);
    }
    fields
}

fn extract_objdata_internal(bytes: &[u8]) -> Vec<CollectedRtfObject> {
    if !looks_like_rtf(bytes) {
        return Vec::new();
    }

    let mut objects = Vec::new();
    let mut depth = 0usize;
    let mut index = 0usize;
    let mut destinations = vec![RtfDestination::default()];
    let mut offset = 0usize;

    while offset < bytes.len() {
        let byte = bytes[offset];
        match byte {
            b'{' => {
                depth += 1;
                if let Some(destination) = current_objdata_destination(&mut destinations) {
                    destination.has_rtf_syntax = true;
                }
                offset += 1;
            }
            b'}' => {
                if destinations
                    .last()
                    .is_some_and(|destination| destination.depth == depth)
                {
                    close_destination(&mut destinations, &mut objects, &mut index);
                }
                depth = depth.saturating_sub(1);
                offset += 1;
            }
            b'\\' => {
                if bytes.get(offset + 1) == Some(&b'\'') {
                    // RTF 1.9.1 escaped hexadecimal character `\'hh`. In
                    // malformed `\objdata`, this interrupts a plain hex run.
                    if let Some(destination) = current_objdata_destination(&mut destinations) {
                        destination.has_rtf_syntax = true;
                        if destination.hex.len() % 2 == 1 {
                            destination.hex.pop();
                        }
                    }
                    offset = (offset + 4).min(bytes.len());
                    continue;
                }

                let (control, param, word_end, next_offset) = parse_control_word(bytes, offset);
                if is_destination_control_word(&control) {
                    // RTF 1.9.1 destinations form nested groups; `\objdata`
                    // is one such destination carrying hex-encoded OLE bytes.
                    if destinations
                        .last()
                        .is_some_and(|destination| destination.depth == depth)
                    {
                        close_destination(&mut destinations, &mut objects, &mut index);
                    }
                    destinations.push(RtfDestination {
                        control: Some(control.clone()),
                        depth,
                        source_offset: if control.eq_ignore_ascii_case("objdata") {
                            word_end
                        } else {
                            offset
                        },
                        hex: Vec::new(),
                        has_rtf_syntax: false,
                    });
                } else if control.eq_ignore_ascii_case("bin") {
                    if let Some(destination) = current_objdata_destination(&mut destinations) {
                        // RTF 1.9.1 `\binN` injects N raw bytes into the destination.
                        destination.has_rtf_syntax = true;
                        let length = param.unwrap_or(0).max(0) as usize;
                        let end = next_offset.saturating_add(length).min(bytes.len());
                        for byte in &bytes[next_offset..end] {
                            push_hex_byte(&mut destination.hex, *byte);
                        }
                        offset = end;
                        continue;
                    }
                } else if let Some(destination) = current_objdata_destination(&mut destinations) {
                    destination.has_rtf_syntax = true;
                }
                offset = next_offset;
            }
            byte if byte.is_ascii_hexdigit() => {
                if let Some(destination) = current_objdata_destination(&mut destinations) {
                    destination.hex.push(byte);
                }
                offset += 1;
            }
            byte if byte.is_ascii_whitespace() => {
                offset += 1;
            }
            _ => {
                if let Some(destination) = current_objdata_destination(&mut destinations) {
                    destination.has_rtf_syntax = true;
                }
                offset += 1;
            }
        }
    }

    while destinations.len() > 1 {
        close_destination(&mut destinations, &mut objects, &mut index);
    }
    objects
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CollectedRtfObject {
    index: usize,
    source_offset: usize,
    bytes: Vec<u8>,
    has_rtf_syntax: bool,
}

#[derive(Clone, Debug)]
struct RtfTextDestination {
    control: Option<String>,
    depth: usize,
    source_offset: usize,
    text: String,
}

impl Default for RtfTextDestination {
    fn default() -> Self {
        Self {
            control: None,
            depth: 0,
            source_offset: 0,
            text: String::new(),
        }
    }
}

#[derive(Clone, Debug)]
struct RtfDestination {
    control: Option<String>,
    depth: usize,
    source_offset: usize,
    hex: Vec<u8>,
    has_rtf_syntax: bool,
}

impl Default for RtfDestination {
    fn default() -> Self {
        Self {
            control: None,
            depth: 0,
            source_offset: 0,
            hex: Vec::new(),
            has_rtf_syntax: false,
        }
    }
}

fn current_objdata_destination(destinations: &mut [RtfDestination]) -> Option<&mut RtfDestination> {
    destinations
        .last_mut()
        .filter(|destination| destination.control.as_deref() == Some("objdata"))
}

fn current_fldinst_destination(
    destinations: &mut [RtfTextDestination],
) -> Option<&mut RtfTextDestination> {
    destinations
        .last_mut()
        .filter(|destination| destination.control.as_deref() == Some("fldinst"))
}

fn close_destination(
    destinations: &mut Vec<RtfDestination>,
    objects: &mut Vec<CollectedRtfObject>,
    index: &mut usize,
) {
    let Some(destination) = destinations.pop() else {
        return;
    };
    if destination.control.as_deref() == Some("objdata") {
        if let Some(parent) = current_objdata_destination(destinations)
            && has_incomplete_embedded_object(&destination.hex)
            && decode_hex_pairs(&parent.hex[..parent.hex.len().min(16)]) != [1, 5, 0, 0, 2, 0, 0, 0]
        {
            // special case: a nested objdata can restart an OLE object,
            // with its payload continuing after the nested group's close.
            // Do not replace a parent that already has an embedded OLE header.
            // Keep the last hex nibble: a following escaped character may
            // discard it, exactly as in a non-nested hex run.
            // sha256: 70195e390a5cb92c2e32ded9ef80a935ad7bdda6d6d8e21cc4cf74e98998de32
            parent.hex = destination.hex;
            parent.has_rtf_syntax = true;
            return;
        }
        push_collected_object(objects, index, destination);
    }
    if destinations.is_empty() {
        destinations.push(RtfDestination::default());
    }
}

fn has_incomplete_embedded_object(hex: &[u8]) -> bool {
    // MS-OLEDS EmbeddedObject: ObjectHeader (three LengthPrefixedAnsiStrings),
    // NativeDataSize, NativeData. Only join a structurally complete header
    // whose declared payload is incomplete, never arbitrary nested hex data.
    // https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-oleds/
    let bytes = decode_hex_pairs(&hex[..hex.len().min(6200)]);
    if bytes.get(..8) != Some(&[1, 5, 0, 0, 2, 0, 0, 0]) {
        return false;
    }
    let read_size = |offset: usize| {
        bytes
            .get(offset..offset.checked_add(4)?)
            .map(|raw| u32::from_le_bytes(raw.try_into().unwrap()) as usize)
    };
    let mut offset = 8usize;
    for _ in 0..3 {
        let Some(length) = read_size(offset) else {
            return false;
        };
        if length > 1024 {
            return false;
        }
        offset += 4;
        let Some(value) = bytes.get(offset..offset + length) else {
            return false;
        };
        if length > 0 && value.last() != Some(&0) {
            return false;
        }
        offset += length;
    }
    read_size(offset).is_some_and(|size| size > (hex.len() / 2).saturating_sub(offset + 4))
}

fn close_text_destination(
    destinations: &mut Vec<RtfTextDestination>,
    fields: &mut Vec<RtfFieldInstruction>,
) {
    let Some(destination) = destinations.pop() else {
        return;
    };
    if destination.control.as_deref() == Some("fldinst") {
        let text = destination.text.trim().to_string();
        if !text.is_empty() {
            fields.push(RtfFieldInstruction {
                index: fields.len(),
                source_offset: destination.source_offset,
                text,
            });
        }
    }
    if destinations.is_empty() {
        destinations.push(RtfTextDestination::default());
    }
}

fn parse_control_word(bytes: &[u8], start: usize) -> (String, Option<i32>, usize, usize) {
    // RTF 1.9.1 control word: backslash, alphabetic name, optional signed
    // numeric parameter, and optional delimiting space.
    let mut offset = start + 1;
    if offset >= bytes.len() {
        return (String::new(), None, offset, offset);
    }
    if !bytes[offset].is_ascii_alphabetic() {
        return (String::new(), None, offset, offset + 1);
    }

    let word_start = offset;
    while offset < bytes.len() && bytes[offset].is_ascii_alphabetic() {
        offset += 1;
    }
    let word_end = offset;
    let mut parameter_start = offset;
    if offset < bytes.len() && bytes[offset] == b'-' {
        offset += 1;
        parameter_start = offset - 1;
    }
    let digit_start = offset;
    while offset < bytes.len() && bytes[offset].is_ascii_digit() {
        offset += 1;
    }
    let param = (offset > digit_start)
        .then(|| {
            String::from_utf8_lossy(&bytes[parameter_start..offset])
                .parse()
                .ok()
        })
        .flatten();
    if offset < bytes.len() && bytes[offset] == b' ' {
        offset += 1;
    }

    (
        String::from_utf8_lossy(&bytes[word_start..word_end]).to_ascii_lowercase(),
        param,
        word_end,
        offset,
    )
}

fn parse_rtf_escaped_char(bytes: &[u8], start: usize) -> Option<(char, usize)> {
    match bytes.get(start + 1).copied()? {
        b'\\' => Some(('\\', start + 2)),
        b'{' => Some(('{', start + 2)),
        b'}' => Some(('}', start + 2)),
        b'\'' => {
            let hex = bytes.get(start + 2..start + 4)?;
            let text = from_utf8(hex).ok()?;
            let value = u8::from_str_radix(text, 16).ok()?;
            Some((value as char, start + 4))
        }
        _ => None,
    }
}

fn rtf_control_text(control: &str) -> Option<char> {
    match control {
        "tab" => Some('\t'),
        "line" | "par" => Some(' '),
        _ => None,
    }
}

fn is_destination_control_word(control: &str) -> bool {
    DESTINATION_CONTROL_WORDS
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(control))
}

const DESTINATION_CONTROL_WORDS: &[&str] = &[
    // RTF 1.9.1 destinations. Unknown destination groups are skipped by
    // readers unless preceded by `\*`; malware often nests them inside object data.
    "aftncn",
    "aftnsep",
    "aftnsepc",
    "annotation",
    "atnauthor",
    "atndate",
    "atnid",
    "atnparent",
    "atnref",
    "atrfend",
    "atrfstart",
    "author",
    "background",
    "bkmkend",
    "bkmkstart",
    "blipuid",
    "buptim",
    "category",
    "colorschememapping",
    "colortbl",
    "comment",
    "company",
    "creatim",
    "datafield",
    "datastore",
    "defchp",
    "defpap",
    "do",
    "doccomm",
    "docvar",
    "dptxbxtext",
    "ebcend",
    "ebcstart",
    "factoidname",
    "falt",
    "fchars",
    "ffdeftext",
    "ffentrymcr",
    "ffexitmcr",
    "ffformat",
    "ffhelptext",
    "ffl",
    "ffname",
    "ffstattext",
    "field",
    "file",
    "filetbl",
    "fldinst",
    "fldrslt",
    "fldtype",
    "fontemb",
    "fonttbl",
    "footer",
    "footerf",
    "footerl",
    "footerr",
    "footnote",
    "formfield",
    "ftncn",
    "ftnsep",
    "ftnsepc",
    "g",
    "generator",
    "gridtbl",
    "header",
    "headerf",
    "headerl",
    "headerr",
    "hl",
    "hlfr",
    "hlinkbase",
    "hlloc",
    "hlsrc",
    "hsv",
    "info",
    "keywords",
    "latentstyles",
    "lchars",
    "levelnumbers",
    "leveltext",
    "lfolevel",
    "linkval",
    "list",
    "listlevel",
    "listname",
    "listoverride",
    "listoverridetable",
    "listpicture",
    "liststylename",
    "listtable",
    "listtext",
    "lsdlockedexcept",
    "macc",
    "maccPr",
    "mailmerge",
    "malnScr",
    "manager",
    "margPr",
    "margSz",
    "mbar",
    "mbarPr",
    "mbaseJc",
    "mbegChr",
    "mborderBox",
    "mborderBoxPr",
    "mbox",
    "mboxPr",
    "mchr",
    "mcount",
    "mctrlPr",
    "md",
    "mdPr",
    "mdeg",
    "mdegHide",
    "mden",
    "mdiff",
    "me",
    "mendChr",
    "meqArr",
    "meqArrPr",
    "mf",
    "mfName",
    "mfPr",
    "mfunc",
    "mfuncPr",
    "mgroupChr",
    "mgroupChrPr",
    "mgrow",
    "mhideBot",
    "mhideLeft",
    "mhideRight",
    "mhideTop",
    "mlim",
    "mlimLoc",
    "mlimLow",
    "mlimLowPr",
    "mlimUpp",
    "mlimUppPr",
    "mm",
    "mmPr",
    "mmaddfieldname",
    "mmathPict",
    "mmaxDist",
    "mmc",
    "mmcJc",
    "mmcPr",
    "mmconnectstr",
    "mmconnectstrdata",
    "mmcs",
    "mmdatasource",
    "mmheadersource",
    "mmmailsubject",
    "mmodso",
    "mmodsofilter",
    "mmodsofldmpdata",
    "mmodsomappedname",
    "mmodsoname",
    "mmodsorecipdata",
    "mmodsosort",
    "mmodsosrc",
    "mmodsotable",
    "mmodsoudl",
    "mmodsoudldata",
    "mmodsouniquetag",
    "mmquery",
    "mmr",
    "mnary",
    "mnaryPr",
    "mnoBreak",
    "mnum",
    "moMath",
    "moMathPara",
    "moMathParaPr",
    "mobjDist",
    "mopEmu",
    "mphant",
    "mphantPr",
    "mplcHide",
    "mpos",
    "mr",
    "mrPr",
    "mrad",
    "mradPr",
    "msPre",
    "msPrePr",
    "msSub",
    "msSubPr",
    "msSubSup",
    "msSubSupPr",
    "msSup",
    "msSupPr",
    "msepChr",
    "mshow",
    "mshp",
    "mstrikeBLTR",
    "mstrikeH",
    "mstrikeTLBR",
    "mstrikeV",
    "msub",
    "msubHide",
    "msup",
    "msupHide",
    "mtransp",
    "mtype",
    "mvertJc",
    "mvfmf",
    "mvfml",
    "mvtof",
    "mvtol",
    "mzeroAsc",
    "mzeroDesc",
    "mzeroWid",
    "nesttableprops",
    "nonesttables",
    "objalias",
    "objclass",
    "objdata",
    "object",
    "objname",
    "objsect",
    "oldcprops",
    "oldpprops",
    "oldsprops",
    "oldtprops",
    "oleclsid",
    "operator",
    "panose",
    "password",
    "passwordhash",
    "pgp",
    "pgptbl",
    "picprop",
    "pict",
    "pn",
    "pnaiu",
    "pnaiud",
    "pnseclvl",
    "pntext",
    "pntxta",
    "pntxtb",
    "printim",
    "propname",
    "protend",
    "protstart",
    "protusertbl",
    "result",
    "revtbl",
    "revtim",
    "rxe",
    "shp",
    "shpgrp",
    "shpinst",
    "shppict",
    "shprslt",
    "shptxt",
    "sn",
    "sp",
    "staticval",
    "stylesheet",
    "subject",
    "sv",
    "svb",
    "tc",
    "template",
    "themedata",
    "title",
    "txe",
    "ud",
    "upr",
    "userprops",
    "wgrffmtfilter",
    "windowcaption",
    "writereservation",
    "writereservhash",
    "xe",
    "xform",
    "xmlattrname",
    "xmlattrvalue",
    "xmlclose",
    "xmlname",
    "xmlnstbl",
    "xmlopen",
];

fn push_collected_object(
    objects: &mut Vec<CollectedRtfObject>,
    index: &mut usize,
    destination: RtfDestination,
) {
    let bytes = decode_hex_pairs(&destination.hex);
    if bytes.is_empty() {
        return;
    }
    *index += 1;
    objects.push(CollectedRtfObject {
        index: *index,
        source_offset: destination.source_offset,
        bytes,
        has_rtf_syntax: destination.has_rtf_syntax,
    });
}

fn decode_hex_pairs(hex: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    let mut chunks = hex.chunks_exact(2);
    for pair in &mut chunks {
        let Some(high) = hex_value(pair[0]) else {
            continue;
        };
        let Some(low) = hex_value(pair[1]) else {
            continue;
        };
        bytes.push((high << 4) | low);
    }
    bytes
}

fn push_hex_byte(hex: &mut Vec<u8>, byte: u8) {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    hex.push(DIGITS[(byte >> 4) as usize]);
    hex.push(DIGITS[(byte & 0x0f) as usize]);
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn count_subslice(bytes: &[u8], needle: &[u8]) -> usize {
    let mut count = 0usize;
    let mut offset = 0usize;
    while let Some(relative) = find_subslice(&bytes[offset..], needle) {
        count += 1;
        offset += relative + needle.len();
    }
    count
}

fn contains_subslice_ascii_case_insensitive(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    haystack
        .windows(needle.len())
        .any(|window| window.eq_ignore_ascii_case(needle))
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_rtf_object_destinations() {
        let bytes = br"{\rtf1{\object\objemb{\objdata 01050000{\ignored}02000000}}}";

        assert_eq!(
            analyze_rtf_bytes(bytes),
            Some(RtfSummary {
                object_groups: 1,
                objdata_groups: 1,
                has_obfuscated_objdata: true,
            })
        );
    }

    #[test]
    fn extracts_hex_objdata_through_rtf_syntax_noise() {
        let bytes = br"{\rtf1{\object{\objdata 4142{\*\ignored junk}43\par 44}}}";

        assert_eq!(
            extract_objdata(bytes),
            vec![RtfObjectData {
                index: 1,
                source_offset: 23,
                bytes: b"ABCD".to_vec(),
            }]
        );
    }

    #[test]
    fn recovers_nested_ole_header_with_continuing_payload() {
        let bytes = br"{\rtf1{\object{\objdata 554567{\*\objdata 01050000020000000200000041000000000000000000020000004}1\'eb42}}}";
        let objects = extract_objdata(bytes);
        assert_eq!(objects.len(), 1);
        let object = crate::ole::parse_ole_object(&objects[0].bytes).unwrap();
        assert_eq!(object.class_name, "A");
        assert_eq!(object.data, b"AB");
        assert!(analyze_rtf_bytes(bytes).unwrap().has_obfuscated_objdata);
    }

    #[test]
    fn keeps_complete_nested_objects_separate() {
        let bytes = br"{\rtf1{\object{\objdata 4142{\objdata 010500000200000002000000410000000000000000000100000043}44}}}";
        let objects = extract_objdata(bytes);
        assert_eq!(objects.len(), 2);
        assert_eq!(
            crate::ole::parse_ole_object(&objects[0].bytes)
                .unwrap()
                .data,
            b"C"
        );
        assert_eq!(objects[1].bytes, b"ABD");
    }

    #[test]
    fn does_not_join_unstructured_nested_hex() {
        let bytes = br"{\rtf1{\object{\objdata 41{\objdata 4243}44}}}";
        let objects = extract_objdata(bytes);
        assert_eq!(
            objects
                .iter()
                .map(|o| o.bytes.as_slice())
                .collect::<Vec<_>>(),
            vec![b"BC".as_slice(), b"AD".as_slice()]
        );
    }

    #[test]
    fn incomplete_child_does_not_replace_parent_ole_object() {
        let bytes = br"{\rtf1{\object{\objdata 010500000200000002000000410000000000000000000100000043{\objdata 010500000200000002000000420000000000000000000200000044}}}}";
        let objects = extract_objdata(bytes);
        assert_eq!(objects.len(), 2);
        let parent = crate::ole::parse_ole_object(&objects[1].bytes).unwrap();
        assert_eq!(parent.class_name, "A");
        assert_eq!(parent.data, b"C");
    }

    #[test]
    fn accepts_malformed_rtf_header_with_objdata() {
        let bytes = br"{\rt{\object{\objdata 4142}}}";

        assert!(has_tolerated_short_rtf_header(bytes));
        assert_eq!(
            analyze_rtf_bytes(bytes),
            Some(RtfSummary {
                object_groups: 1,
                objdata_groups: 1,
                has_obfuscated_objdata: false,
            })
        );
    }

    #[test]
    fn rejects_non_rtf_bytes() {
        assert_eq!(analyze_rtf_bytes(b"not rtf"), None);
        assert!(extract_objdata(b"not rtf").is_empty());
        assert!(extract_field_instructions(b"not rtf").is_empty());
    }

    #[test]
    fn extracts_dde_field_instruction_text() {
        let bytes = br#"{\rtf1{\field{\*\fldinst DDEAUTO "cmd" "/c calc.exe" "A1"}{\fldrslt x}}}"#;

        let fields = extract_field_instructions(bytes);

        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].text, r#"DDEAUTO "cmd" "/c calc.exe" "A1""#);
        assert!(fields[0].source_offset > 0);
    }
}
