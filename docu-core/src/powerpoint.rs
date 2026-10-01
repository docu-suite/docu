use std::io::{Cursor, Read};

use encoding_rs::WINDOWS_1252;

use crate::{DocuCoreError, Result};

const CFB_POWERPOINT_DOCUMENT_STREAM: &str = "/PowerPoint Document";
const CFB_MAGIC: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
const PPT_RECORD_HEADER_LEN: usize = 8;
const PPT_RECORD_VER_CONTAINER: u16 = 0x000F;
const PPT_RECORD_TYPE_TEXT_CHARS_ATOM: u16 = 0x0FA0;
const PPT_RECORD_TYPE_TEXT_BYTES_ATOM: u16 = 0x0FA8;
const MAX_PPT_RECORD_DEPTH: usize = 32;

pub fn extract_powerpoint_document_text_bytes(raw: &[u8]) -> Result<Option<String>> {
    if !raw.starts_with(CFB_MAGIC) {
        // [MS-PPT] 2.1 stores binary PowerPoint presentations in a CFB
        // container. OOXML PowerPoint packages are ZIP/OPC documents and are
        // handled by the package analyzer, not this binary stream extractor.
        return Ok(None);
    }
    let mut compound = match cfb::CompoundFile::open(Cursor::new(raw)) {
        Ok(compound) => compound,
        Err(error) => return Err(error.into()),
    };
    if !compound.is_stream(CFB_POWERPOINT_DOCUMENT_STREAM) {
        return Ok(None);
    }
    let mut stream = compound.open_stream(CFB_POWERPOINT_DOCUMENT_STREAM)?;
    let mut document = Vec::new();
    stream.read_to_end(&mut document)?;
    let mut chunks = Vec::new();
    collect_powerpoint_text_records(&document, 0, &mut chunks)?;
    if chunks.is_empty() {
        return Ok(None);
    }
    Ok(Some(chunks.join("\n")))
}

fn collect_powerpoint_text_records(
    bytes: &[u8],
    depth: usize,
    chunks: &mut Vec<String>,
) -> Result<()> {
    if depth > MAX_PPT_RECORD_DEPTH {
        return Ok(());
    }
    let mut offset = 0usize;
    while offset + PPT_RECORD_HEADER_LEN <= bytes.len() {
        // [MS-PPT] 2.3.1 RecordHeader: recVer/recInstance, recType,
        // and recLen precede every PowerPoint binary record.
        let record_version_instance = read_ppt_u16(bytes, offset)?;
        let record_type = read_ppt_u16(bytes, offset + 2)?;
        let record_len = read_ppt_u32(bytes, offset + 4)? as usize;
        let payload_start = offset + PPT_RECORD_HEADER_LEN;
        let Some(payload_end) = payload_start.checked_add(record_len) else {
            return Err(DocuCoreError::InvalidInput(
                "PowerPoint record length overflow".to_string(),
            ));
        };
        if payload_end > bytes.len() {
            return Err(DocuCoreError::InvalidInput(
                "truncated PowerPoint record payload".to_string(),
            ));
        }
        let payload = &bytes[payload_start..payload_end];
        match record_type {
            PPT_RECORD_TYPE_TEXT_CHARS_ATOM => {
                // [MS-PPT] RecordType RT_TextCharsAtom (0x0FA0) stores UTF-16
                // text following a TextHeaderAtom.
                let text = decode_ppt_utf16_text(payload);
                if !text.trim().is_empty() {
                    chunks.push(text);
                }
            }
            PPT_RECORD_TYPE_TEXT_BYTES_ATOM => {
                // [MS-PPT] RecordType RT_TextBytesAtom (0x0FA8) stores
                // single-byte text following a TextHeaderAtom.
                let text = decode_ppt_ansi_text(payload);
                if !text.trim().is_empty() {
                    chunks.push(text);
                }
            }
            _ if record_version(record_version_instance) == PPT_RECORD_VER_CONTAINER => {
                collect_powerpoint_text_records(payload, depth + 1, chunks)?;
            }
            _ => {}
        }
        offset = payload_end;
    }
    Ok(())
}

fn decode_ppt_utf16_text(bytes: &[u8]) -> String {
    let mut units = Vec::with_capacity(bytes.len() / 2);
    for chunk in bytes.chunks_exact(2) {
        units.push(u16::from_le_bytes([chunk[0], chunk[1]]));
    }
    String::from_utf16_lossy(&units)
}

fn decode_ppt_ansi_text(bytes: &[u8]) -> String {
    WINDOWS_1252.decode(bytes).0.into_owned()
}

fn record_version(record_version_instance: u16) -> u16 {
    record_version_instance & 0x000F
}

fn read_ppt_u16(bytes: &[u8], offset: usize) -> Result<u16> {
    let slice = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| DocuCoreError::InvalidInput("truncated PowerPoint u16".to_string()))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_ppt_u32(bytes: &[u8], offset: usize) -> Result<u32> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| DocuCoreError::InvalidInput("truncated PowerPoint u32".to_string()))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

#[cfg(test)]
mod tests {
    use super::extract_powerpoint_document_text_bytes;

    #[test]
    fn ignores_ooxml_powerpoint_packages() {
        let text = extract_powerpoint_document_text_bytes(b"PK\x03\x04\x14\x00\x06\x00").unwrap();
        assert_eq!(text, None);
    }
}
