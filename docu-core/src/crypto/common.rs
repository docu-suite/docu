use std::io::{Cursor, Read, Seek, Write};

use crate::cfb::read_to_end_with_limit;
use crate::detect::{DocuCoreError, Result};

// Per-stream memory budget for decrypting Office documents, not a CFB format limit.
const MAX_ENCRYPTED_STREAM_MIB: usize = 128;
const MAX_ENCRYPTED_STREAM_BYTES: usize = MAX_ENCRYPTED_STREAM_MIB * 1024 * 1024;

pub(super) fn read_cfb_stream<R: Read + Seek>(
    input: &mut cfb::CompoundFile<R>,
    path: &str,
) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut stream = input.open_stream(path)?;
    if read_to_end_with_limit(&mut stream, MAX_ENCRYPTED_STREAM_BYTES, &mut bytes)? {
        return Err(DocuCoreError::InvalidInput(format!(
            "encrypted Office stream exceeds {MAX_ENCRYPTED_STREAM_MIB} MiB limit"
        )));
    }
    Ok(bytes)
}

pub(super) fn replace_cfb_streams(
    raw: &[u8],
    changes: Vec<(String, Vec<u8>)>,
    removed: &[&str],
) -> Result<Vec<u8>> {
    let mut output = cfb::CompoundFile::open(Cursor::new(raw.to_vec()))?;
    for (path, bytes) in changes {
        output.create_stream(path)?.write_all(&bytes)?;
    }
    for path in removed {
        if output.is_stream(path) {
            output.remove_stream(path)?;
        }
    }
    output.flush()?;
    Ok(output.into_inner().into_inner())
}

pub(super) fn take_array<const N: usize>(
    data: &[u8],
    cursor: &mut usize,
    name: &str,
) -> Result<[u8; N]> {
    if *cursor + N > data.len() {
        return Err(DocuCoreError::InvalidInput(format!("truncated XLS {name}")));
    }
    let mut value = [0u8; N];
    value.copy_from_slice(&data[*cursor..*cursor + N]);
    *cursor += N;
    Ok(value)
}

pub(super) fn read_u16_at(data: &[u8], offset: usize) -> Result<u16> {
    if offset + 2 > data.len() {
        return Err(DocuCoreError::InvalidInput(
            "unexpected end of encrypted Office data".to_string(),
        ));
    }
    Ok(u16::from_le_bytes([data[offset], data[offset + 1]]))
}

pub(super) fn read_u32_at(data: &[u8], offset: usize) -> Result<u32> {
    if offset + 4 > data.len() {
        return Err(DocuCoreError::InvalidInput(
            "unexpected end of encrypted Office data".to_string(),
        ));
    }
    Ok(u32::from_le_bytes([
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ]))
}

pub(super) fn write_u32_at(data: &mut [u8], offset: usize, value: u32) -> Result<()> {
    if offset + 4 > data.len() {
        return Err(DocuCoreError::InvalidInput(
            "unexpected end of encrypted Office data".to_string(),
        ));
    }
    data[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

pub(super) fn read_u64_at(data: &[u8], offset: usize) -> Result<u64> {
    if offset + 8 > data.len() {
        return Err(DocuCoreError::InvalidInput(
            "unexpected end of OOXML encrypted stream".to_string(),
        ));
    }
    Ok(u64::from_le_bytes([
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
        data[offset + 4],
        data[offset + 5],
        data[offset + 6],
        data[offset + 7],
    ]))
}

pub(super) fn hex_bytes(data: &[u8]) -> String {
    let mut output = String::with_capacity(data.len() * 2);
    for byte in data {
        output.push_str(&format!("{byte:02x}"));
    }
    output
}
