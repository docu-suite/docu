use crate::detect::{DocuCoreError, Result};

use super::super::common::{read_u16_at, read_u32_at};
use super::super::rc4::{Rc4, Rc4CryptoApiInfo};

// [MS-PPT] 2.3.7 restarts RC4 with block number zero for each picture field,
// including the record header, each UID, tag/metafile header, and image data.
// https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-ppt/b0963334-4408-4621-879a-ef9c54551fd8
// [MS-ODRAW] 2.2.23-2.2.30 supplies field sizes and UID variants.
// https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-odraw/c67b883b-8136-4e91-a1a3-2981d16e934f
pub(super) fn decrypt(
    encrypted: &[u8],
    info: &Rc4CryptoApiInfo,
    password: &str,
) -> Result<Vec<u8>> {
    let key = info.make_key(password, 0);
    let mut plain = encrypted.to_vec();
    let mut offset = 0;
    while offset < plain.len() {
        let start = offset;
        let limit = plain.len();
        field(&mut plain, &mut offset, limit, 8, &key)?;
        let options = read_u16_at(&plain, start)?;
        let record_type = read_u16_at(&plain, start + 2)?;
        let length = read_u32_at(&plain, start + 4)? as usize;
        let end = offset
            .checked_add(length)
            .filter(|&end| end <= limit)
            .ok_or_else(|| {
                DocuCoreError::InvalidInput("truncated PowerPoint Pictures record".into())
            })?;
        if record_type == 0xf007 {
            return Err(DocuCoreError::Unsupported(
                "PowerPoint Pictures OfficeArtFBSE wrapper".into(),
            ));
        }
        if options & 15 != 0 {
            return Err(DocuCoreError::InvalidInput(
                "invalid Pictures BLIP record version".into(),
            ));
        }
        let instance = options >> 4;
        let (one_uid_instance, metafile) = match record_type {
            0xf01a => (0x3d4, true),
            0xf01b => (0x216, true),
            0xf01c => (0x542, true),
            0xf01d | 0xf02a => (
                if matches!(instance, 0x6e2 | 0x6e3) {
                    0x6e2
                } else {
                    0x46a
                },
                false,
            ),
            0xf01e => (0x6e0, false),
            0xf01f => (0x7a8, false),
            0xf029 => (0x6e4, false),
            _ => {
                return Err(DocuCoreError::Unsupported(format!(
                    "PowerPoint Pictures record 0x{record_type:04x}"
                )));
            }
        };
        if instance != one_uid_instance && instance != one_uid_instance + 1 {
            return Err(DocuCoreError::InvalidInput(
                "invalid Pictures BLIP UID variant".into(),
            ));
        }
        field(&mut plain, &mut offset, end, 16, &key)?;
        if instance == one_uid_instance + 1 {
            field(&mut plain, &mut offset, end, 16, &key)?;
        }
        // A metafileHeader is one 34-byte field, not independently encrypted scalars.
        field(
            &mut plain,
            &mut offset,
            end,
            if metafile { 34 } else { 1 },
            &key,
        )?;
        let payload_len = end - offset;
        field(&mut plain, &mut offset, end, payload_len, &key)?;
    }
    Ok(plain)
}

fn field(
    plain: &mut [u8],
    offset: &mut usize,
    limit: usize,
    size: usize,
    key: &[u8],
) -> Result<()> {
    let end = offset
        .checked_add(size)
        .filter(|&end| end <= limit)
        .ok_or_else(|| DocuCoreError::InvalidInput("truncated PowerPoint Pictures field".into()))?;
    let bytes = plain
        .get_mut(*offset..end)
        .ok_or_else(|| DocuCoreError::InvalidInput("invalid PowerPoint Pictures range".into()))?;
    bytes.copy_from_slice(&Rc4::new(key).process(bytes));
    *offset = end;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info() -> Rc4CryptoApiInfo {
        Rc4CryptoApiInfo {
            salt: vec![0x42; 16],
            key_size: 128,
            encrypted_verifier: [0; 16],
            encrypted_verifier_hash: vec![0; 20],
        }
    }

    fn record(kind: u16, instance: u16, uids: usize, metafile: bool) -> (Vec<u8>, Vec<u8>) {
        let fields = std::iter::repeat_n(vec![0x37; 16], uids)
            .chain([
                vec![0xff; if metafile { 34 } else { 1 }],
                b"inert image bytes".to_vec(),
            ])
            .collect::<Vec<_>>();
        let mut header = Vec::new();
        header.extend_from_slice(&(instance << 4).to_le_bytes());
        header.extend_from_slice(&kind.to_le_bytes());
        header
            .extend_from_slice(&(fields.iter().map(Vec::len).sum::<usize>() as u32).to_le_bytes());
        let key = info().make_key("test", 0);
        let mut plain = Vec::new();
        let mut encrypted = Vec::new();
        for bytes in std::iter::once(header).chain(fields) {
            encrypted.extend_from_slice(&Rc4::new(&key).process(&bytes));
            plain.extend_from_slice(&bytes);
        }
        (plain, encrypted)
    }

    #[test]
    fn all_blip_families_and_uid_variants_restart_each_field_and_record() {
        let mut expected = Vec::new();
        let mut encrypted = Vec::new();
        for (kind, instance, metafile) in [
            (0xf01a, 0x3d4, true),
            (0xf01b, 0x216, true),
            (0xf01c, 0x542, true),
            (0xf01d, 0x46a, false),
            (0xf01d, 0x6e2, false),
            (0xf02a, 0x46a, false),
            (0xf01e, 0x6e0, false),
            (0xf01f, 0x7a8, false),
            (0xf029, 0x6e4, false),
        ] {
            for extra in 0..=1 {
                let (p, e) = record(kind, instance + extra, 1 + extra as usize, metafile);
                expected.extend(p);
                encrypted.extend(e);
            }
        }
        assert_eq!(decrypt(&encrypted, &info(), "test").unwrap(), expected);
        assert!(decrypt(&encrypted, &info(), "wrong").is_err());
        assert_eq!(decrypt(&[], &info(), "test").unwrap(), []);
    }

    #[test]
    fn rejects_truncation_invalid_lengths_and_unknown_variants() {
        let (_, encrypted) = record(0xf01e, 0x6e0, 1, false);
        for end in 1..encrypted.len() {
            assert!(decrypt(&encrypted[..end], &info(), "test").is_err());
        }
        for (kind, instance) in [(0xf007, 0), (0xf099, 0), (0xf01e, 0)] {
            let (_, e) = record(kind, instance, 1, false);
            assert!(decrypt(&e, &info(), "test").is_err());
        }
        let key = info().make_key("test", 0);
        for len in [0, 16, u32::MAX] {
            let mut e = encrypted.clone();
            let mut h = Rc4::new(&key).process(&e[..8]);
            h[4..8].copy_from_slice(&len.to_le_bytes());
            e[..8].copy_from_slice(&Rc4::new(&key).process(&h));
            assert!(decrypt(&e, &info(), "test").is_err());
        }
    }
}
