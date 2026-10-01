use crate::detect::{DocuCoreError, Result};

use super::super::common::{read_u16_at, read_u32_at};
use super::super::xor::{XOR_PAD_ARRAY, create_xor_key_method1_bytes};
use super::{create_password_verifier_method2_bytes, word_xor_password_byte_strings};

pub(super) fn decrypt(word: &[u8], password: &str) -> Result<Vec<u8>> {
    if read_u16_at(word, 0)? != 0xA5DC || read_u16_at(word, 2)? != 0x0068 {
        return Err(DocuCoreError::Unsupported(
            "Word FIB version (expected Word 95 nFib=0x0068)".into(),
        ));
    }
    let flags = read_u16_at(word, 10)?;
    if flags & 0x0100 == 0 {
        return Err(DocuCoreError::InvalidInput(
            "Word document is not encrypted".into(),
        ));
    }
    let verifier = read_u32_at(word, 14)?;
    let password = word_xor_password_byte_strings(password)
        .into_iter()
        .find(|p| create_password_verifier_method2_bytes(p) == Some(verifier))
        .ok_or(DocuCoreError::InvalidInput("incorrect password".into()))?;

    // special case: the nFib=0x0068 file has a clear header through cbMac (offset 32),
    // zero reserved bytes at 36..52, and obfuscated ccpText at 52. Accept only
    // this Word 95 layout; the Word 97-2003 68-byte prefix would leave ccpText
    // encrypted. Other FIB versions need their own layout validation.
    // sha256: 794075626eb600f4febf6ef5b920dca537c99c4eb145803302b631d647729007
    read_u32_at(word, 52)?;
    let reserved = &word[36..52];
    if reserved.iter().any(|&b| b != 0) {
        return Err(DocuCoreError::Unsupported(
            "Word 95 nonzero reserved FIB bytes".into(),
        ));
    }
    let first = read_u32_at(word, 24)? as usize;
    let last = read_u32_at(word, 28)? as usize;
    let size = read_u32_at(word, 32)? as usize;
    if first < 52 || first > last || last > size || size > word.len() {
        return Err(DocuCoreError::InvalidInput(
            "invalid Word 95 FIB document bounds".into(),
        ));
    }

    // [MS-OFFCRYPTO] 2.3.7.5-6: Method 2 array and zero-preserving XOR.
    // https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-offcrypto/06494548-8c5c-4697-bce1-e2a9fe1c4de4
    // https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-offcrypto/5e09eb75-9135-4585-b7fb-031261c25920
    let key = create_xor_key_method1_bytes(&password)
        .ok_or(DocuCoreError::InvalidInput("incorrect password".into()))?
        .to_le_bytes();
    let mut array = [0; 16];
    for (i, value) in array.iter_mut().enumerate() {
        let source = if i < password.len() {
            password[i]
        } else {
            XOR_PAD_ARRAY[i - password.len()]
        };
        *value = (source ^ key[i % 2]).rotate_right(1);
    }
    let mut plain = word.to_vec();
    for (offset, byte) in plain.iter_mut().enumerate().skip(52) {
        let transformed = *byte ^ array[offset % 16];
        if *byte != 0 && transformed != 0 {
            *byte = transformed;
        }
    }
    // Clear only fEncrypted in the Word 95 FIB; bit 15 is not the
    // Word 97-2003 fObfuscated flag here.
    plain[10..12].copy_from_slice(&(flags & !0x0100).to_le_bytes());
    plain[14..18].fill(0);
    Ok(plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<u8> {
        let mut word = vec![0; 96];
        word[..2].copy_from_slice(&0xa5dcu16.to_le_bytes());
        word[2..4].copy_from_slice(&0x0068u16.to_le_bytes());
        word[10..12].copy_from_slice(&0x8100u16.to_le_bytes());
        word[14..18].copy_from_slice(&0x92548da9u32.to_le_bytes());
        word[24..28].copy_from_slice(&80u32.to_le_bytes());
        word[28..32].copy_from_slice(&85u32.to_le_bytes());
        word[32..36].copy_from_slice(&96u32.to_le_bytes());
        // Known Method 2 vector for "infected": ccpText=5, body="test\r".
        word[52] = 0x9e;
        word[80..85].copy_from_slice(&[0xea, 0x1b, 0x6a, 0x8f, 0x96]);
        word[95] = 0x09; // Equal to array[15], so it must stay nonzero.
        word
    }

    #[test]
    fn word95_prefix_absolute_key_position_and_zero_preservation() {
        let word = fixture();
        let plain = decrypt(&word, "infected").unwrap();
        assert_eq!(&plain[18..52], &word[18..52]);
        assert_eq!(read_u32_at(&plain, 52).unwrap(), 5);
        assert_eq!(&plain[80..85], b"test\r");
        assert_eq!(plain[94], 0);
        assert_eq!(plain[95], 0x09);
        assert_eq!(read_u16_at(&plain, 10).unwrap(), 0x8000);
        assert_eq!(read_u32_at(&plain, 14).unwrap(), 0);
        assert!(decrypt(&word, "wrong").is_err());
    }

    #[test]
    fn rejects_unknown_layouts_bounds_and_truncation() {
        let original = fixture();
        for length in 0..56 {
            assert!(decrypt(&original[..length], "infected").is_err());
        }
        for (offset, value) in [(2, 0x65), (36, 1), (32, 0xff), (24, 0)] {
            let mut word = original.clone();
            word[offset] = value;
            assert!(decrypt(&word, "infected").is_err());
        }
    }
}
