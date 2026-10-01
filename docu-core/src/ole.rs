//! OLE object helpers.
//!
//! This module covers the small OLE 1.0 object wrapper commonly stored in RTF
//! `\objdata` destinations and the `Ole10Native` package stream used by OLE
//! Package objects.
//!
//! References:
//! - [MS-OLEDS]: Object Linking and Embedding (OLE) Data Structures
//!   <https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-oleds/>
//! - [MS-OLEDS] OleNativeStream structure
//!   <https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-oleds/>

use encoding_rs::WINDOWS_1252;
use serde::Serialize;
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OleObject {
    pub ole_version: u32,
    pub format_id: u32,
    pub format: OleObjectFormat,
    pub class_name: String,
    pub topic_name: Option<String>,
    pub item_name: Option<String>,
    pub data: Vec<u8>,
    pub data_sha256: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OleObjectFormat {
    Linked,
    Embedded,
    Unknown,
}

impl OleObjectFormat {
    pub fn from_format_id(format_id: u32) -> Self {
        match format_id {
            1 => Self::Linked,
            2 => Self::Embedded,
            _ => Self::Unknown,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OleObjectCandidate {
    pub ole_version: u32,
    pub format_id: u32,
    pub class_name_hint: Option<String>,
    pub topic_name_hint: Option<String>,
    pub item_name_hint: Option<String>,
    pub data_size: Option<u32>,
    pub data_sha256: Option<String>,
    pub warnings: Vec<String>,
}

impl OleObject {
    pub fn format_label(&self) -> &'static str {
        match self.format {
            OleObjectFormat::Linked => "linked",
            OleObjectFormat::Embedded => "embedded",
            OleObjectFormat::Unknown => "unknown",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OleNativePackage {
    pub stream: Option<String>,
    pub native_data_size: Option<u32>,
    pub filename: Option<String>,
    pub source_path: Option<String>,
    pub temp_path: Option<String>,
    pub data: Vec<u8>,
    pub sha256: String,
}

pub fn parse_ole_object(bytes: &[u8]) -> Option<OleObject> {
    let mut offset = 0usize;
    // [MS-OLEDS] OLE 1.0 ObjectHeader starts with OLEVersion and FormatID.
    let ole_version = read_u32_le(bytes, offset)?;
    offset += 4;
    let format_id = read_u32_le(bytes, offset)?;
    offset += 4;
    if !matches!(format_id, 1 | 2) {
        return None;
    }
    let (class_name, next_offset) = read_length_prefixed_string(bytes, offset)?;
    if class_name.is_empty() {
        return None;
    }
    offset = next_offset;
    let (topic_name, next_offset) = read_length_prefixed_string(bytes, offset)?;
    offset = next_offset;
    let (item_name, next_offset) = read_length_prefixed_string(bytes, offset)?;
    offset = next_offset;

    let data = if format_id == 2 {
        // [MS-OLEDS] EmbeddedObject stores a DataSize followed by native data.
        let data_size = read_u32_le(bytes, offset)? as usize;
        offset += 4;
        bytes.get(offset..offset.checked_add(data_size)?)?.to_vec()
    } else {
        Vec::new()
    };
    let data_sha256 = sha256_hex(&data);
    Some(OleObject {
        ole_version,
        format_id,
        format: OleObjectFormat::from_format_id(format_id),
        class_name,
        topic_name: non_empty_string(topic_name),
        item_name: non_empty_string(item_name),
        data,
        data_sha256,
    })
}

pub fn parse_ole_object_candidate(bytes: &[u8]) -> Option<OleObjectCandidate> {
    if parse_ole_object(bytes).is_some() {
        return None;
    }
    // special case: malformed RTF OLE wrappers can keep useful class or payload
    // hints even when header strings are not valid OLE strings.
    // sha256: 180f5a0f9210698b54dcafb9a230b12e3eaf199889e5377a2acb7124c2d48d69
    // sha256: 6e5876cae1b0e5fbe329978ade3fb0cf85c9ae19a8962308ff4e8a57c2487688
    // sha256: ff35cfed656c0cac5571beae7170a2fec007e75417c1d0c4fd7af4185759ec38
    let ole_version = read_u32_le(bytes, 0)?;
    let format_id = read_u32_le(bytes, 4)?;
    if !matches!(format_id, 1 | 2) {
        return parse_misaligned_ole_object_candidate(bytes, ole_version, format_id)
            .or_else(|| parse_nibble_shifted_ole_object_candidate(bytes, ole_version, format_id));
    }

    let mut warnings = Vec::new();
    if ole_version != 0x0000_0501 {
        warnings.push(format!("unexpected OLEVersion 0x{ole_version:08x}"));
    }

    let mut offset = 8usize;
    let mut class_name_hint = None;
    let mut topic_name_hint = None;
    let mut item_name_hint = None;
    for index in 0..3 {
        let Some(length) = read_u32_le(bytes, offset).map(|value| value as usize) else {
            warnings.push(format!(
                "{} length field is truncated",
                ole_string_field_name(index)
            ));
            break;
        };
        offset = offset.checked_add(4)?;
        let Some(end) = offset.checked_add(length) else {
            warnings.push(format!(
                "{} length {length} overflows object bounds",
                ole_string_field_name(index)
            ));
            break;
        };
        let Some(raw) = bytes.get(offset..end) else {
            warnings.push(format!(
                "{} length {length} extends past object end",
                ole_string_field_name(index)
            ));
            break;
        };
        let hint = reportable_prefix(raw);
        match index {
            0 => {
                class_name_hint = hint;
                if trim_trailing_nuls(raw).is_empty() {
                    warnings.push("class name is empty".to_string());
                } else if class_name_hint.is_some() && !is_clean_ansi_string(raw) {
                    warnings.push("class name contains embedded binary data".to_string());
                }
            }
            1 => {
                topic_name_hint = hint;
                if topic_name_hint.is_some() && !is_clean_ansi_string(raw) {
                    warnings.push("topic name contains embedded binary data".to_string());
                }
            }
            2 => {
                item_name_hint = hint;
                if item_name_hint.is_some() && !is_clean_ansi_string(raw) {
                    warnings.push("item name contains embedded binary data".to_string());
                }
            }
            _ => unreachable!(),
        }
        offset = end;
    }

    let (data_size, data_sha256) = if format_id == 2 {
        let Some(size) = read_u32_le(bytes, offset) else {
            return malformed_ole_candidate_from_parts(
                ole_version,
                format_id,
                class_name_hint,
                topic_name_hint,
                item_name_hint,
                None,
                None,
                warnings,
            );
        };
        let data_start = offset.checked_add(4)?;
        let Some(data_end) = data_start.checked_add(size as usize) else {
            warnings.push(format!("data size {size} overflows object bounds"));
            return malformed_ole_candidate_from_parts(
                ole_version,
                format_id,
                class_name_hint,
                topic_name_hint,
                item_name_hint,
                Some(size),
                None,
                warnings,
            );
        };
        let Some(data) = bytes.get(data_start..data_end) else {
            warnings.push(format!("data size {size} extends past object end"));
            return malformed_ole_candidate_from_parts(
                ole_version,
                format_id,
                class_name_hint,
                topic_name_hint,
                item_name_hint,
                Some(size),
                None,
                warnings,
            );
        };
        (Some(size), Some(sha256_hex(data)))
    } else {
        (None, None)
    };

    malformed_ole_candidate_from_parts(
        ole_version,
        format_id,
        class_name_hint,
        topic_name_hint,
        item_name_hint,
        data_size,
        data_sha256,
        warnings,
    )
}

fn malformed_ole_candidate_from_parts(
    ole_version: u32,
    format_id: u32,
    class_name_hint: Option<String>,
    topic_name_hint: Option<String>,
    item_name_hint: Option<String>,
    data_size: Option<u32>,
    data_sha256: Option<String>,
    warnings: Vec<String>,
) -> Option<OleObjectCandidate> {
    if class_name_hint.is_none()
        && topic_name_hint.is_none()
        && item_name_hint.is_none()
        && data_sha256.is_none()
    {
        return None;
    }

    Some(OleObjectCandidate {
        ole_version,
        format_id,
        class_name_hint,
        topic_name_hint,
        item_name_hint,
        data_size,
        data_sha256,
        warnings,
    })
}

fn ole_string_field_name(index: usize) -> &'static str {
    match index {
        0 => "class name",
        1 => "topic name",
        2 => "item name",
        _ => "OLE string",
    }
}

fn parse_nibble_shifted_ole_object_candidate(
    bytes: &[u8],
    ole_version: u32,
    format_id: u32,
) -> Option<OleObjectCandidate> {
    let shifted = decode_nibble_shifted_bytes(bytes, 1)?;
    let (offset, class_name) = recover_length_prefixed_class_name(&shifted)?;
    let mut warnings = Vec::new();
    if ole_version != 0x0000_0501 {
        warnings.push(format!("unexpected OLEVersion 0x{ole_version:08x}"));
    }
    warnings.push(format!("unexpected FormatID 0x{format_id:08x}"));
    warnings.push("recovered nibble-shifted malformed RTF objdata byte stream".to_string());
    warnings.push(format!(
        "recovered length-prefixed class name at nibble-shifted offset 0x{offset:08x}"
    ));
    Some(OleObjectCandidate {
        ole_version,
        format_id,
        class_name_hint: Some(class_name),
        topic_name_hint: None,
        item_name_hint: None,
        data_size: None,
        data_sha256: None,
        warnings,
    })
}

pub(crate) fn decode_nibble_shifted_bytes(bytes: &[u8], shift: usize) -> Option<Vec<u8>> {
    if shift > 1 || bytes.is_empty() {
        return None;
    }
    let nibble_count = bytes.len().checked_mul(2)?;
    let output_len = nibble_count.saturating_sub(shift) / 2;
    let mut decoded = Vec::with_capacity(output_len);
    let mut index = shift;
    while index + 1 < nibble_count {
        let high = nibble_at(bytes, index)?;
        let low = nibble_at(bytes, index + 1)?;
        decoded.push((high << 4) | low);
        index += 2;
    }
    Some(decoded)
}

fn nibble_at(bytes: &[u8], index: usize) -> Option<u8> {
    let byte = *bytes.get(index / 2)?;
    Some(if index % 2 == 0 {
        byte >> 4
    } else {
        byte & 0x0f
    })
}

fn parse_misaligned_ole_object_candidate(
    bytes: &[u8],
    ole_version: u32,
    format_id: u32,
) -> Option<OleObjectCandidate> {
    let (offset, class_name) = recover_length_prefixed_class_name(bytes)?;
    let mut warnings = Vec::new();
    if ole_version != 0x0000_0501 {
        warnings.push(format!("unexpected OLEVersion 0x{ole_version:08x}"));
    }
    warnings.push(format!("unexpected FormatID 0x{format_id:08x}"));
    warnings.push(format!(
        "recovered length-prefixed class name at offset 0x{offset:08x}"
    ));
    Some(OleObjectCandidate {
        ole_version,
        format_id,
        class_name_hint: Some(class_name),
        topic_name_hint: None,
        item_name_hint: None,
        data_size: None,
        data_sha256: None,
        warnings,
    })
}

fn recover_length_prefixed_class_name(bytes: &[u8]) -> Option<(usize, String)> {
    // [MS-OLEDS] ObjectHeader strings are 4-byte length-prefixed ANSI strings.
    // Some exploit RTF objdata corrupts the fixed OLEVersion/FormatID area, but
    // leaves this string field recoverable a few bytes later. Keep the search
    // to the header window and require a known OLE class, not a free substring.
    let search_end = bytes.len().min(32);
    for offset in 8..search_end {
        let length = read_u32_le(bytes, offset)? as usize;
        if !(2..=64).contains(&length) {
            continue;
        }
        let start = offset.checked_add(4)?;
        let end = start.checked_add(length)?;
        let raw = match bytes.get(start..end) {
            Some(raw) => raw,
            None => continue,
        };
        if !raw.ends_with(&[0]) || !is_clean_ansi_string(raw) {
            continue;
        }
        let class_name = decode_ansi_string(trim_trailing_nuls(raw));
        if crate::clsid::lookup_ole_class_clsid(&class_name).is_some() {
            return Some((offset, class_name));
        }
    }
    None
}

pub fn parse_ole_native_package(
    bytes: &[u8],
    stream: Option<String>,
    package_object_payload: bool,
) -> Option<OleNativePackage> {
    parse_ole_native_package_inner(bytes, stream, package_object_payload, false)
}

pub fn parse_ole_native_package_tolerant(
    bytes: &[u8],
    stream: Option<String>,
    package_object_payload: bool,
) -> Option<OleNativePackage> {
    parse_ole_native_package_inner(bytes, stream, package_object_payload, true)
}

fn parse_ole_native_package_inner(
    bytes: &[u8],
    stream: Option<String>,
    package_object_payload: bool,
    allow_truncated_data: bool,
) -> Option<OleNativePackage> {
    if looks_like_cfb(bytes) {
        // special case: some Package objects store a nested CFB where
        // Ole10Native should be parsed from CFB streams, not from CFB magic.
        // sha256: 180f5a0f9210698b54dcafb9a230b12e3eaf199889e5377a2acb7124c2d48d69
        // sha256: ff35cfed656c0cac5571beae7170a2fec007e75417c1d0c4fd7af4185759ec38
        return None;
    }
    parse_ole_native_package_standard(
        bytes,
        stream.clone(),
        package_object_payload,
        allow_truncated_data,
    )
    .or_else(|| (!package_object_payload).then(|| parse_ole_native_link_package(bytes, stream))?)
}

fn parse_ole_native_package_standard(
    bytes: &[u8],
    stream: Option<String>,
    package_object_payload: bool,
    allow_truncated_data: bool,
) -> Option<OleNativePackage> {
    let mut offset = 0usize;
    let native_data_size = if package_object_payload {
        None
    } else {
        // [MS-OLEDS] OleNativeStream starts with NativeDataSize.
        let value = read_u32_le(bytes, offset)?;
        offset += 4;
        Some(value)
    };

    // [MS-OLEDS] OleNativeStream contains legacy compatibility fields before
    // file/source/temp path strings. Keep parsing them to reach documented path
    // and data fields, but do not expose unnamed values in higher-level reports.
    let _reserved = read_u16_le(bytes, offset)?;
    offset += 2;
    let (filename, next_offset) = read_nul_terminated_string(bytes, offset)?;
    offset = next_offset;
    let (source_path, next_offset) = read_nul_terminated_string(bytes, offset)?;
    offset = next_offset;
    let _reserved_1 = read_u32_le(bytes, offset);
    offset = offset.checked_add(4)?;
    let _reserved_2 = read_u32_le(bytes, offset);
    offset = offset.checked_add(4)?;
    let (temp_path, next_offset) = read_nul_terminated_string(bytes, offset)?;
    offset = next_offset;
    // [MS-OLEDS] OleNativeStream stores ActualSize before native payload bytes.
    let actual_size = read_u32_le(bytes, offset)? as usize;
    offset += 4;
    let data = if allow_truncated_data {
        // special case: malformed CFB FAT chains may truncate the readable
        // Ole10Native stream after valid package metadata and most/all payload
        // bytes; keep the available payload for analyst extraction.
        // sha256: 886db147a75288845b0f29706d8ada5ab270253a590bcc6bb8de7b5a71768c51
        let available = bytes.len().saturating_sub(offset);
        let size = actual_size.min(available);
        bytes.get(offset..offset.checked_add(size)?)?.to_vec()
    } else {
        bytes
            .get(offset..offset.checked_add(actual_size)?)?
            .to_vec()
    };
    let sha256 = sha256_hex(&data);

    Some(OleNativePackage {
        stream,
        native_data_size,
        filename: non_empty_string(filename),
        source_path: non_empty_string(source_path),
        temp_path: non_empty_string(temp_path),
        data,
        sha256,
    })
}

fn parse_ole_native_link_package(bytes: &[u8], stream: Option<String>) -> Option<OleNativePackage> {
    let native_data_size = read_u32_le(bytes, 0)?;
    let declared_end = 4usize.checked_add(native_data_size as usize)?;
    if declared_end != bytes.len() {
        return None;
    }

    // [MS-OLEDS] linked Package objects may carry only display file name and
    // link source path in the Ole10Native stream, with no embedded payload.
    let (filename, offset) = read_nul_terminated_string(bytes, 4)?;
    let (source_path, offset) = read_nul_terminated_string(bytes, offset)?;
    if offset != bytes.len() || !looks_like_package_link_path(&source_path) {
        return None;
    }

    Some(OleNativePackage {
        stream,
        native_data_size: Some(native_data_size),
        filename: non_empty_string(filename),
        source_path: non_empty_string(source_path),
        temp_path: None,
        data: Vec::new(),
        sha256: sha256_hex(&[]),
    })
}

fn read_length_prefixed_string(bytes: &[u8], offset: usize) -> Option<(String, usize)> {
    // [MS-OLEDS] OLE 1.0 header strings are length-prefixed ANSI strings.
    let length = read_u32_le(bytes, offset)? as usize;
    let start = offset.checked_add(4)?;
    if length == 0 {
        return Some((String::new(), start));
    }
    let end = start.checked_add(length)?;
    let raw = bytes.get(start..end)?;
    let raw = trim_trailing_nuls(raw);
    if raw.contains(&0) || !is_reportable_ansi(raw) {
        return None;
    }
    Some((decode_ansi_string(raw), end))
}

fn read_nul_terminated_string(bytes: &[u8], offset: usize) -> Option<(String, usize)> {
    if offset >= bytes.len() {
        return None;
    }
    let max_end = bytes.len().min(offset + 4096);
    let relative_end = bytes[offset..max_end].iter().position(|byte| *byte == 0)?;
    let end = offset + relative_end;
    let raw = &bytes[offset..end];
    if !is_reportable_ansi(raw) {
        return None;
    }
    let value = decode_ansi_string(raw);
    Some((value, end + 1))
}

fn is_reportable_ansi(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .all(|byte| matches!(*byte, 0x20..=0x7e | 0x80..=0xff))
}

fn is_clean_ansi_string(bytes: &[u8]) -> bool {
    let raw = trim_trailing_nuls(bytes);
    !raw.contains(&0) && is_reportable_ansi(raw)
}

fn reportable_prefix(bytes: &[u8]) -> Option<String> {
    let prefix = bytes
        .split(|byte| *byte == 0 || !is_reportable_ansi(&[*byte]))
        .next()
        .unwrap_or_default();
    let value = decode_ansi_string(prefix).trim().to_string();
    (!value.is_empty()).then_some(value)
}

fn trim_trailing_nuls(mut bytes: &[u8]) -> &[u8] {
    while let Some(stripped) = bytes.strip_suffix(&[0]) {
        bytes = stripped;
    }
    bytes
}

fn looks_like_cfb(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1])
}

fn decode_ansi_string(bytes: &[u8]) -> String {
    // [MS-OLEDS] OLE 1.0 strings and OleNativeStream paths are ANSI strings.
    // Binary Office samples in the corpus use the Windows Western codepage
    // for these fields.
    let (decoded, _, _) = WINDOWS_1252.decode(bytes);
    decoded.into_owned()
}

fn non_empty_string(value: String) -> Option<String> {
    let trimmed = value.trim().to_string();
    (!trimmed.is_empty()).then_some(trimmed)
}

fn looks_like_package_link_path(value: &str) -> bool {
    let value = value.trim();
    value.starts_with("\\\\") || value.contains(":\\") || value.contains(":/")
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let data = bytes.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([data[0], data[1]]))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let data = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([data[0], data[1], data[2], data[3]]))
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_parser_rejects_nested_cfb_payload() {
        let cfb = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

        assert!(parse_ole_native_package(&cfb, None, true).is_none());
    }

    #[test]
    fn package_parser_accepts_link_only_native_stream() {
        let body = format!(
            "EmbeddedStg1.txt\0\\\\{}\\public\\slide1.gif\0",
            ["94", "185", "85", "122"].join(".")
        );
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
        bytes.extend_from_slice(body.as_bytes());

        let package =
            parse_ole_native_package(&bytes, Some("/\u{1}OLE10Native".to_string()), false).unwrap();
        let source_path = format!(
            r"\\{}\public\slide1.gif",
            ["94", "185", "85", "122"].join(".")
        );

        assert_eq!(package.native_data_size, Some(body.len() as u32));
        assert_eq!(package.filename.as_deref(), Some("EmbeddedStg1.txt"));
        assert_eq!(package.source_path.as_deref(), Some(source_path.as_str()));
        assert_eq!(package.temp_path, None);
        assert!(package.data.is_empty());
    }

    #[test]
    fn ole_object_parser_rejects_embedded_nul_in_class_name() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x0000_0501u32.to_le_bytes());
        bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(&12u32.to_le_bytes());
        bytes.extend_from_slice(b"Equation.2\0x");

        assert!(parse_ole_object(&bytes).is_none());
    }

    #[test]
    fn ole_object_candidate_preserves_malformed_payload_hints() {
        let payload = b"payload";
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x1e08_aeb1u32.to_le_bytes());
        bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(&24u32.to_le_bytes());
        bytes.extend_from_slice(b"Equation.2\0\x124Vx\x90\x124VxvT2\0");
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(payload);

        let candidate = parse_ole_object_candidate(&bytes).unwrap();

        assert_eq!(candidate.class_name_hint.as_deref(), Some("Equation.2"));
        assert_eq!(candidate.data_size, Some(payload.len() as u32));
        assert_eq!(
            candidate.data_sha256.as_deref(),
            Some(sha256_hex(payload).as_str())
        );
        assert!(
            candidate
                .warnings
                .iter()
                .any(|warning| warning.contains("unexpected OLEVersion"))
        );
        assert!(
            candidate
                .warnings
                .iter()
                .any(|warning| warning.contains("embedded binary"))
        );
    }

    #[test]
    fn ole_object_candidate_recovers_class_hint_when_later_string_lengths_are_broken() {
        let bytes = [
            0x01, 0x05, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x1d, 0x00, 0x00, 0x00, b'I', b'n',
            b'f', b'o', b'P', b'a', b't', b'h', b'.', b'D', b'e', b's', b'i', b'g', b'n', b'e',
            b'r', b'W', b'o', b'r', b'd', b'I', b'm', b'p', b'o', b'r', b't', 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, b'A', 0x01, 0x05, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00,
        ];

        let candidate = parse_ole_object_candidate(&bytes).unwrap();

        assert_eq!(
            candidate.class_name_hint.as_deref(),
            Some("InfoPath.DesignerWordImport")
        );
        assert!(candidate.data_sha256.is_none());
        assert!(candidate.warnings.iter().any(|warning| {
            warning.contains("item name length") && warning.contains("extends past object end")
        }));
    }

    #[test]
    fn ole_object_candidate_recovers_misaligned_length_prefixed_class_name() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&[0x16, 0x02, 0x56, 0x7b]);
        bytes.extend_from_slice(&[0xbc, 0x50, 0x44, 0x02]);
        bytes.extend_from_slice(&[0, 0, 0]);
        bytes.extend_from_slice(&11u32.to_le_bytes());
        bytes.extend_from_slice(b"equAtIon.3\0");
        bytes.extend_from_slice(b"\x90\x90payload");

        let candidate = parse_ole_object_candidate(&bytes).unwrap();

        assert_eq!(candidate.class_name_hint.as_deref(), Some("equAtIon.3"));
        assert_eq!(candidate.data_size, None);
        assert!(candidate.warnings.iter().any(|warning| {
            warning.contains("recovered length-prefixed class name at offset 0x0000000b")
        }));
    }

    #[test]
    fn ole_object_candidate_recovers_nibble_shifted_length_prefixed_class_name() {
        let bytes = [
            0x54, 0x01, 0x08, 0x99, 0x99, 0x36, 0x10, 0x73, 0x48, 0x97, 0x33, 0x22, 0x64, 0x54,
            0x03, 0x71, 0x47, 0xbb, 0xc5, 0x04, 0x40, 0x20, 0x00, 0x00, 0x00, 0xb0, 0x00, 0x00,
            0x06, 0x57, 0x17, 0x54, 0x17, 0x44, 0x96, 0xf6, 0xe2, 0xe3, 0x30, 0x00,
        ];

        let candidate = parse_ole_object_candidate(&bytes).unwrap();

        assert_eq!(candidate.class_name_hint.as_deref(), Some("equAtIon.3"));
        assert!(candidate.warnings.iter().any(|warning| {
            warning.contains("recovered nibble-shifted malformed RTF objdata byte stream")
        }));
    }
}
