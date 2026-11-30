use std::fs::File;
use std::io::{Cursor, Read};
use std::path::Path;

use encoding_rs::WINDOWS_1252;

use crate::cfb::CFB_SIGNATURE;
use crate::detect::{DocuCoreError, Result};

#[derive(Clone, Debug, Default)]
pub struct WordDocumentText {
    pub text: Option<String>,
    pub field_instructions: Vec<WordFieldInstruction>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WordFieldInstruction {
    pub text: String,
    pub start_char: usize,
}

pub fn extract_word_document_text(path: &Path) -> Result<WordDocumentText> {
    let mut file = File::open(path)?;
    let mut raw = Vec::new();
    file.read_to_end(&mut raw)?;
    extract_word_document_text_bytes(&raw)
}

pub fn extract_word_document_text_bytes(raw: &[u8]) -> Result<WordDocumentText> {
    // Probe only the prefix so a damaged header still reaches the CFB reader for diagnosis.
    const WORD_CFB_PROBE_BYTES: usize = 4;
    if !raw.starts_with(&CFB_SIGNATURE[..WORD_CFB_PROBE_BYTES]) {
        return Ok(WordDocumentText::default());
    }

    let mut compound = cfb::CompoundFile::open(Cursor::new(raw))
        .map_err(|error| DocuCoreError::InvalidInput(format!("CFB open error: {error}")))?;
    // [MS-DOC] binary Word documents store the FIB and main text in WordDocument.
    if !compound.is_stream("/WordDocument") {
        return Ok(WordDocumentText::default());
    }

    let mut word_document = Vec::new();
    compound
        .open_stream("/WordDocument")
        .map_err(|error| {
            DocuCoreError::InvalidInput(format!(
                "CFB stream {:?} open error: {error}",
                "/WordDocument"
            ))
        })?
        .read_to_end(&mut word_document)?;

    // [MS-DOC] Table streams (`0Table`/`1Table`) hold CLX/Pcdt piece tables.
    let mut table_0 = None;
    if compound.is_stream("/0Table") {
        let mut data = Vec::new();
        compound.open_stream("/0Table")?.read_to_end(&mut data)?;
        table_0 = Some(data);
    }

    let mut table_1 = None;
    if compound.is_stream("/1Table") {
        let mut data = Vec::new();
        compound.open_stream("/1Table")?.read_to_end(&mut data)?;
        table_1 = Some(data);
    }

    Ok(extract_word_document_text_from_streams(
        &word_document,
        table_0.as_deref(),
        table_1.as_deref(),
    ))
}

fn extract_word_document_text_from_streams(
    word_document: &[u8],
    table_0: Option<&[u8]>,
    table_1: Option<&[u8]>,
) -> WordDocumentText {
    let mut result = WordDocumentText::default();
    if word_document.len() < 32 {
        result
            .warnings
            .push("WordDocument stream is too small for FIB base".to_string());
        return result;
    }

    if let Some(text) = extract_piece_table_text(word_document, table_0, table_1, &mut result) {
        set_decoded_word_text(&mut result, &text);
        append_unique_word_fields(
            &mut result.field_instructions,
            raw_utf16_word_field_instructions(word_document),
        );
        return result;
    }

    // [MS-DOC] FibBase starts the WordDocument stream. `fcMin` and `fcMac`
    // bound the main document text range. This is only the
    // simple contiguous-text path; complex files may need CLX/Pcdt piece-table
    // parsing from the 0Table/1Table stream.
    let fc_min = read_u32_le(word_document, 0x18).unwrap_or_default() as usize;
    let fc_mac = read_u32_le(word_document, 0x1c).unwrap_or_default() as usize;
    if fc_min >= fc_mac || fc_mac > word_document.len() {
        result.warnings.push(format!(
            "WordDocument FIB text range is invalid: fcMin={fc_min}, fcMac={fc_mac}, stream={}",
            word_document.len()
        ));
        return result;
    }

    let text = decode_word_text_range(&word_document[fc_min..fc_mac]);
    set_decoded_word_text(&mut result, &text);
    append_unique_word_fields(
        &mut result.field_instructions,
        raw_utf16_word_field_instructions(word_document),
    );
    result
}

fn set_decoded_word_text(result: &mut WordDocumentText, text: &str) {
    result.field_instructions = extract_word_field_instructions(text);
    let text = cleanup_word_text(text);
    if !text.is_empty() {
        result.text = Some(text);
    }
}

fn extract_piece_table_text(
    word_document: &[u8],
    table_0: Option<&[u8]>,
    table_1: Option<&[u8]>,
    result: &mut WordDocumentText,
) -> Option<String> {
    // [MS-DOC] FibRgFcLcb97 pair index 33 is `fcClx`/`lcbClx`.
    let (fc_clx, lcb_clx) = fib_fc_lcb_pair(word_document, 33)?;
    if lcb_clx == 0 {
        return None;
    }

    // [MS-DOC] FibBase.fWhichTblStm selects `1Table`; otherwise prefer `0Table`.
    let flags = read_u16_le(word_document, 0x0a).unwrap_or_default();
    let preferred_1_table = flags & 0x0200 != 0;
    let tables = if preferred_1_table {
        [table_1, table_0]
    } else {
        [table_0, table_1]
    };

    // [MS-DOC] FibRgLw97 index 1 is `ccpText`, the main story CP length.
    let ccp_text = fib_lw_value(word_document, 1).map(|value| value.max(0) as u32);
    for table in tables.into_iter().flatten() {
        let fc_clx = fc_clx as usize;
        let lcb_clx = lcb_clx as usize;
        let Some(clx) = table.get(fc_clx..fc_clx.saturating_add(lcb_clx)) else {
            continue;
        };
        match extract_clx_piece_table_text(word_document, clx, ccp_text) {
            Ok(Some(text)) => return Some(text),
            Ok(_) => {}
            Err(warning) => result.warnings.push(warning),
        }
    }

    result.warnings.push(format!(
        "WordDocument CLX was referenced but not decoded: fcClx={fc_clx}, lcbClx={lcb_clx}"
    ));
    None
}

fn extract_clx_piece_table_text(
    word_document: &[u8],
    clx: &[u8],
    ccp_text: Option<u32>,
) -> std::result::Result<Option<String>, String> {
    let mut offset = 0;
    while offset < clx.len() {
        let tag = clx[offset];
        offset += 1;
        match tag {
            0x01 => {
                // [MS-DOC] CLX `Prc` block: byte tag 0x01, 2-byte size.
                let Some(size) = read_u16_le(clx, offset) else {
                    return Err("WordDocument CLX Prc is truncated".to_string());
                };
                offset = offset.saturating_add(2 + size as usize);
            }
            0x02 => {
                // [MS-DOC] CLX `Pcdt` block: byte tag 0x02, 4-byte PlcPcd size.
                let Some(size) = read_u32_le(clx, offset) else {
                    return Err("WordDocument CLX Pcdt size is truncated".to_string());
                };
                offset += 4;
                let Some(plc_pcd) = clx.get(offset..offset.saturating_add(size as usize)) else {
                    return Err("WordDocument CLX Pcdt data is truncated".to_string());
                };
                return Ok(extract_plc_pcd_text(word_document, plc_pcd, ccp_text));
            }
            _ => {
                return Err(format!(
                    "WordDocument CLX has unknown block tag 0x{tag:02x}"
                ));
            }
        }
    }
    Ok(None)
}

fn extract_plc_pcd_text(
    word_document: &[u8],
    plc_pcd: &[u8],
    ccp_text: Option<u32>,
) -> Option<String> {
    if plc_pcd.len() < 4 || !(plc_pcd.len() - 4).is_multiple_of(12) {
        return None;
    }
    let piece_count = (plc_pcd.len() - 4) / 12;
    let cp_count = piece_count + 1;
    // [MS-DOC] PlcPcd stores CP boundaries first, followed by 8-byte PCDs.
    let pcd_offset = cp_count * 4;
    let mut text = String::new();

    for index in 0..piece_count {
        let cp_start = read_u32_le(plc_pcd, index * 4)?;
        let mut cp_end = read_u32_le(plc_pcd, (index + 1) * 4)?;
        if let Some(limit) = ccp_text {
            if cp_start >= limit {
                break;
            }
            cp_end = cp_end.min(limit);
        }
        if cp_end <= cp_start {
            continue;
        }

        let pcd = plc_pcd.get(pcd_offset + index * 8..pcd_offset + (index + 1) * 8)?;
        let fc_raw = read_u32_le(pcd, 2)?;
        // [MS-DOC] PCD.fc high bit 0x40000000 marks compressed single-byte text.
        let compressed = fc_raw & 0x4000_0000 != 0;
        let fc = if compressed {
            ((fc_raw & 0x3fff_ffff) / 2) as usize
        } else {
            (fc_raw & 0x3fff_ffff) as usize
        };
        let char_len = (cp_end - cp_start) as usize;
        if compressed {
            let bytes = word_document.get(fc..fc.saturating_add(char_len))?;
            let (decoded, _, _) = WINDOWS_1252.decode(bytes);
            text.push_str(&decoded);
        } else {
            let byte_len = char_len.saturating_mul(2);
            let bytes = word_document.get(fc..fc.saturating_add(byte_len))?;
            let units = bytes
                .chunks_exact(2)
                .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
                .collect::<Vec<_>>();
            text.push_str(&String::from_utf16_lossy(&units));
        }
    }

    Some(text)
}

fn fib_lw_value(bytes: &[u8], index: usize) -> Option<i32> {
    // [MS-DOC] FibRgLw follows FibRgW: cSW 16-bit values then cSLW 32-bit values.
    let mut offset = 0x20;
    let csw = read_u16_le(bytes, offset)? as usize;
    offset += 2 + csw * 2;
    let cslw = read_u16_le(bytes, offset)? as usize;
    offset += 2;
    if index >= cslw {
        return None;
    }
    let slice = bytes.get(offset + index * 4..offset + (index + 1) * 4)?;
    Some(i32::from_le_bytes(slice.try_into().ok()?))
}

fn fib_fc_lcb_pair(bytes: &[u8], index: usize) -> Option<(u32, u32)> {
    // [MS-DOC] FibRgFcLcb follows FibRgW and FibRgLw as count-prefixed fc/lcb pairs.
    let mut offset = 0x20;
    let csw = read_u16_le(bytes, offset)? as usize;
    offset += 2 + csw * 2;
    let cslw = read_u16_le(bytes, offset)? as usize;
    offset += 2 + cslw * 4;
    let count = read_u16_le(bytes, offset)? as usize;
    offset += 2;
    if index >= count {
        return None;
    }
    let pair_offset = offset + index * 8;
    Some((
        read_u32_le(bytes, pair_offset)?,
        read_u32_le(bytes, pair_offset + 4)?,
    ))
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(u16::from_le_bytes(slice.try_into().ok()?))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes(slice.try_into().ok()?))
}

fn decode_word_text_range(bytes: &[u8]) -> String {
    if looks_utf16le(bytes) {
        let units = bytes
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .collect::<Vec<_>>();
        String::from_utf16_lossy(&units)
    } else {
        let (decoded, _, _) = WINDOWS_1252.decode(bytes);
        decoded.into_owned()
    }
}

fn looks_utf16le(bytes: &[u8]) -> bool {
    if bytes.len() < 8 || bytes.len() % 2 != 0 {
        return false;
    }
    let pairs = bytes.chunks_exact(2).take(256).collect::<Vec<_>>();
    let zero_high = pairs.iter().filter(|pair| pair[1] == 0).count();
    zero_high * 2 >= pairs.len()
}

fn cleanup_word_text(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            '\r' | '\u{000b}' | '\u{000c}' => '\n',
            '\u{0007}' => '\t',
            ch if ch.is_control() && ch != '\n' && ch != '\t' => ' ',
            ch => ch,
        })
        .collect::<String>()
}

fn extract_word_field_instructions(text: &str) -> Vec<WordFieldInstruction> {
    #[derive(Debug)]
    struct OpenField {
        start_char: usize,
        text: String,
        in_result: bool,
    }

    let mut fields = Vec::new();
    let mut stack: Vec<OpenField> = Vec::new();
    for (char_index, ch) in text.chars().enumerate() {
        match ch {
            // [MS-DOC] 2.9.84 Fld: fldch 0x13 begins a field, 0x14 separates
            // instruction from result, and 0x15 ends the field.
            '\u{0013}' => stack.push(OpenField {
                start_char: char_index,
                text: String::new(),
                in_result: false,
            }),
            '\u{0014}' => {
                if let Some(field) = stack.last_mut() {
                    field.in_result = true;
                }
            }
            '\u{0015}' => {
                if let Some(field) = stack.pop() {
                    let instruction = cleanup_word_field_instruction(&field.text);
                    if !instruction.is_empty() {
                        fields.push(WordFieldInstruction {
                            text: instruction,
                            start_char: field.start_char,
                        });
                    }
                }
            }
            _ => {
                if let Some(field) = stack.last_mut()
                    && !field.in_result
                {
                    field.text.push(ch);
                }
            }
        }
    }
    fields
}

fn raw_utf16_word_field_instructions(bytes: &[u8]) -> Vec<WordFieldInstruction> {
    if bytes.len() < 6 {
        return Vec::new();
    }
    let units = bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect::<Vec<_>>();
    let text = String::from_utf16_lossy(&units);
    extract_word_field_instructions(&text)
}

fn append_unique_word_fields(
    target: &mut Vec<WordFieldInstruction>,
    fields: Vec<WordFieldInstruction>,
) {
    for field in fields {
        if !target.iter().any(|existing| existing == &field) {
            target.push(field);
        }
    }
}

fn cleanup_word_field_instruction(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            '\r' | '\n' | '\u{000b}' | '\u{000c}' => ' ',
            '\u{0007}' => '\t',
            ch if ch.is_control() && ch != '\t' => ' ',
            ch => ch,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::{extract_word_document_text_from_streams, extract_word_field_instructions};

    #[test]
    fn extracts_simple_fib_bounded_text() {
        let mut stream = vec![0; 0x40];
        stream[0x18..0x1c].copy_from_slice(&(0x40u32).to_le_bytes());
        stream[0x1c..0x20].copy_from_slice(&(0x4bu32).to_le_bytes());
        stream.extend_from_slice(b"hello\rworld");

        let extracted = extract_word_document_text_from_streams(&stream, None, None);
        assert_eq!(extracted.text.as_deref(), Some("hello\nworld"));
        assert!(extracted.warnings.is_empty());
    }

    #[test]
    fn extracts_field_instructions_from_decoded_word_text() {
        let fields = extract_word_field_instructions(
            "\u{0013}DDEAUTO cmd \"/c calc.exe\" A1\u{0014}ignored result\u{0015}",
        );

        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].text, r#"DDEAUTO cmd "/c calc.exe" A1"#);
        assert_eq!(fields[0].start_char, 0);
    }

    #[test]
    fn extracts_compressed_piece_table_text() {
        let text = b"alpha\rbeta";
        let text_offset = 0x180usize;
        let mut stream = vec![0; text_offset + text.len()];

        stream[0x20..0x22].copy_from_slice(&0u16.to_le_bytes());
        stream[0x22..0x24].copy_from_slice(&2u16.to_le_bytes());
        stream[0x28..0x2c].copy_from_slice(&(text.len() as i32).to_le_bytes());
        stream[0x2c..0x2e].copy_from_slice(&34u16.to_le_bytes());
        let fc_clx_pair = 0x2e + 33 * 8;
        stream[fc_clx_pair..fc_clx_pair + 4].copy_from_slice(&0u32.to_le_bytes());
        stream[fc_clx_pair + 4..fc_clx_pair + 8].copy_from_slice(&21u32.to_le_bytes());
        stream[text_offset..text_offset + text.len()].copy_from_slice(text);

        let fc_compressed = ((text_offset as u32) * 2) | 0x4000_0000;
        let mut plc_pcd = Vec::new();
        plc_pcd.extend_from_slice(&0u32.to_le_bytes());
        plc_pcd.extend_from_slice(&(text.len() as u32).to_le_bytes());
        plc_pcd.extend_from_slice(&0u16.to_le_bytes());
        plc_pcd.extend_from_slice(&fc_compressed.to_le_bytes());
        plc_pcd.extend_from_slice(&0u16.to_le_bytes());

        let mut table = Vec::new();
        table.push(0x02);
        table.extend_from_slice(&(plc_pcd.len() as u32).to_le_bytes());
        table.extend_from_slice(&plc_pcd);

        let extracted = extract_word_document_text_from_streams(&stream, Some(&table), None);
        assert_eq!(extracted.text.as_deref(), Some("alpha\nbeta"));
        assert!(extracted.warnings.is_empty());
    }

    #[test]
    fn extracts_compressed_piece_table_field_instructions() {
        let text = b"\x13DDEAUTO cmd \"/c calc.exe\" A1\x14result\x15";
        let text_offset = 0x180usize;
        let mut stream = vec![0; text_offset + text.len()];

        stream[0x20..0x22].copy_from_slice(&0u16.to_le_bytes());
        stream[0x22..0x24].copy_from_slice(&2u16.to_le_bytes());
        stream[0x28..0x2c].copy_from_slice(&(text.len() as i32).to_le_bytes());
        stream[0x2c..0x2e].copy_from_slice(&34u16.to_le_bytes());
        let fc_clx_pair = 0x2e + 33 * 8;
        stream[fc_clx_pair..fc_clx_pair + 4].copy_from_slice(&0u32.to_le_bytes());
        stream[fc_clx_pair + 4..fc_clx_pair + 8].copy_from_slice(&21u32.to_le_bytes());
        stream[text_offset..text_offset + text.len()].copy_from_slice(text);

        let fc_compressed = ((text_offset as u32) * 2) | 0x4000_0000;
        let mut plc_pcd = Vec::new();
        plc_pcd.extend_from_slice(&0u32.to_le_bytes());
        plc_pcd.extend_from_slice(&(text.len() as u32).to_le_bytes());
        plc_pcd.extend_from_slice(&0u16.to_le_bytes());
        plc_pcd.extend_from_slice(&fc_compressed.to_le_bytes());
        plc_pcd.extend_from_slice(&0u16.to_le_bytes());

        let mut table = Vec::new();
        table.push(0x02);
        table.extend_from_slice(&(plc_pcd.len() as u32).to_le_bytes());
        table.extend_from_slice(&plc_pcd);

        let extracted = extract_word_document_text_from_streams(&stream, Some(&table), None);
        assert_eq!(extracted.field_instructions.len(), 1);
        assert_eq!(
            extracted.field_instructions[0].text,
            r#"DDEAUTO cmd "/c calc.exe" A1"#
        );
    }

    #[test]
    fn extracts_raw_utf16_field_when_piece_table_main_story_is_empty() {
        let text = [
            "\u{0013}DDEAUTO c:\\\\windows\\\\system32\\\\",
            "c",
            "md",
            ".",
            "exe \"/k calc.exe\"\u{0014}\u{0015}",
        ]
        .concat();
        let encoded = text
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>();
        let text_offset = 0x180usize;
        let mut stream = vec![0; text_offset + encoded.len()];

        stream[0x20..0x22].copy_from_slice(&0u16.to_le_bytes());
        stream[0x22..0x24].copy_from_slice(&2u16.to_le_bytes());
        stream[0x28..0x2c].copy_from_slice(&0i32.to_le_bytes());
        stream[0x2c..0x2e].copy_from_slice(&34u16.to_le_bytes());
        let fc_clx_pair = 0x2e + 33 * 8;
        stream[fc_clx_pair..fc_clx_pair + 4].copy_from_slice(&0u32.to_le_bytes());
        stream[fc_clx_pair + 4..fc_clx_pair + 8].copy_from_slice(&21u32.to_le_bytes());
        stream[text_offset..text_offset + encoded.len()].copy_from_slice(&encoded);

        let fc_compressed = ((text_offset as u32) * 2) | 0x4000_0000;
        let mut plc_pcd = Vec::new();
        plc_pcd.extend_from_slice(&0u32.to_le_bytes());
        plc_pcd.extend_from_slice(&0u32.to_le_bytes());
        plc_pcd.extend_from_slice(&0u16.to_le_bytes());
        plc_pcd.extend_from_slice(&fc_compressed.to_le_bytes());
        plc_pcd.extend_from_slice(&0u16.to_le_bytes());

        let mut table = Vec::new();
        table.push(0x02);
        table.extend_from_slice(&(plc_pcd.len() as u32).to_le_bytes());
        table.extend_from_slice(&plc_pcd);

        let extracted = extract_word_document_text_from_streams(&stream, Some(&table), None);
        assert_eq!(extracted.field_instructions.len(), 1);
        assert_eq!(
            extracted.field_instructions[0].text,
            [
                r#"DDEAUTO c:\\windows\\system32\\"#,
                "c",
                "md",
                ".",
                r#"exe "/k calc.exe""#,
            ]
            .concat()
        );
        assert!(extracted.warnings.is_empty());
    }

    #[test]
    fn decoded_whitespace_piece_table_is_not_a_clx_failure() {
        let text = b"\r   \r";
        let text_offset = 0x180usize;
        let mut stream = vec![0; text_offset + text.len()];

        stream[0x20..0x22].copy_from_slice(&0u16.to_le_bytes());
        stream[0x22..0x24].copy_from_slice(&2u16.to_le_bytes());
        stream[0x28..0x2c].copy_from_slice(&(text.len() as i32).to_le_bytes());
        stream[0x2c..0x2e].copy_from_slice(&34u16.to_le_bytes());
        let fc_clx_pair = 0x2e + 33 * 8;
        stream[fc_clx_pair..fc_clx_pair + 4].copy_from_slice(&0u32.to_le_bytes());
        stream[fc_clx_pair + 4..fc_clx_pair + 8].copy_from_slice(&21u32.to_le_bytes());
        stream[text_offset..text_offset + text.len()].copy_from_slice(text);

        let fc_compressed = ((text_offset as u32) * 2) | 0x4000_0000;
        let mut plc_pcd = Vec::new();
        plc_pcd.extend_from_slice(&0u32.to_le_bytes());
        plc_pcd.extend_from_slice(&(text.len() as u32).to_le_bytes());
        plc_pcd.extend_from_slice(&0u16.to_le_bytes());
        plc_pcd.extend_from_slice(&fc_compressed.to_le_bytes());
        plc_pcd.extend_from_slice(&0u16.to_le_bytes());

        let mut table = Vec::new();
        table.push(0x02);
        table.extend_from_slice(&(plc_pcd.len() as u32).to_le_bytes());
        table.extend_from_slice(&plc_pcd);

        let extracted = extract_word_document_text_from_streams(&stream, Some(&table), None);
        assert_eq!(extracted.text.as_deref(), Some("\n   \n"));
        assert!(extracted.warnings.is_empty());
    }
}
