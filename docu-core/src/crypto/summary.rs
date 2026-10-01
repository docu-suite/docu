use super::common::{read_u16_at, read_u32_at};
use super::rc4::Rc4CryptoApiInfo;
use crate::detect::{DocuCoreError, Result};

// [MS-OFFCRYPTO] 2.3.5.3-4: header and descriptor array each restart RC4 at block 0.
// https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-offcrypto/032c21fb-1dd9-42d6-8440-f7d74baa21e7
// https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-offcrypto/b13d4d28-69b2-4ba0-884e-44449be17884
pub(super) fn decrypt(
    raw: &[u8],
    info: &Rc4CryptoApiInfo,
    password: &str,
) -> Result<Vec<(String, Vec<u8>)>> {
    let header = info.decrypt_block(
        password,
        raw.get(..8)
            .ok_or_else(|| DocuCoreError::InvalidInput("truncated encrypted summary".into()))?,
        0,
    );
    let offset = read_u32_at(&header, 0)? as usize;
    let size = read_u32_at(&header, 4)? as usize;
    let end = offset
        .checked_add(size)
        .filter(|&e| offset >= 8 && e <= raw.len())
        .ok_or_else(|| {
            DocuCoreError::InvalidInput("invalid encrypted summary descriptor range".into())
        })?;
    let descriptors = info.decrypt_block(password, &raw[offset..end], 0);
    let count = read_u32_at(&descriptors, 0)? as usize;
    if count > descriptors.len() / 18 {
        return Err(DocuCoreError::InvalidInput(
            "invalid summary descriptor count".into(),
        ));
    }
    let mut cursor = 4;
    let mut result = Vec::new();
    for _ in 0..count {
        let position = read_u32_at(&descriptors, cursor)? as usize;
        let length = read_u32_at(&descriptors, cursor + 4)? as usize;
        let block = read_u16_at(&descriptors, cursor + 8)? as u32;
        let fixed = descriptors
            .get(cursor..cursor + 16)
            .ok_or_else(|| DocuCoreError::InvalidInput("truncated summary descriptor".into()))?;
        let chars = fixed[10] as usize;
        if fixed[11] & 1 == 0 {
            return Err(DocuCoreError::Unsupported(
                "encrypted summary contains a nested storage".into(),
            ));
        }
        cursor += 16;
        let name_bytes = descriptors
            .get(cursor..cursor + (chars + 1) * 2)
            .ok_or_else(|| DocuCoreError::InvalidInput("truncated summary stream name".into()))?;
        if !name_bytes.ends_with(&[0, 0]) {
            return Err(DocuCoreError::InvalidInput(
                "unterminated summary stream name".into(),
            ));
        }
        let words: Vec<u16> = name_bytes[..chars * 2]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .collect();
        let name = String::from_utf16(&words)
            .map_err(|_| DocuCoreError::InvalidInput("invalid summary stream name".into()))?;
        // Restore properties only. Do not let encrypted names overwrite document streams or escape a storage.
        if !matches!(
            name.as_str(),
            "\u{0005}SummaryInformation" | "\u{0005}DocumentSummaryInformation"
        ) {
            return Err(DocuCoreError::Unsupported(format!(
                "encrypted auxiliary stream {name:?}"
            )));
        }
        cursor += (chars + 1) * 2;
        let end = position
            .checked_add(length)
            .filter(|&e| position >= 8 && e <= offset)
            .ok_or_else(|| DocuCoreError::InvalidInput("invalid summary stream range".into()))?;
        let path = format!("/{name}");
        if result.iter().any(|(p, _)| p == &path) {
            return Err(DocuCoreError::InvalidInput(
                "duplicate summary stream".into(),
            ));
        }
        result.push((
            path,
            info.decrypt_block(password, &raw[position..end], block),
        ));
    }
    Ok(result)
}
