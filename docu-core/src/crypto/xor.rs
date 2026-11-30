use crate::detect::{DocuCoreError, Result};

// [MS-OFFCRYPTO] 2.3.7: XOR password verifiers use at most 15 password bytes.
pub(super) const MAX_XOR_PASSWORD_BYTES: usize = 15;

// [MS-OFFCRYPTO] XOR obfuscation Method 1 verifier arrays.
pub(super) const XOR_PAD_ARRAY: [u8; 15] = [
    0xBB, 0xFF, 0xFF, 0xBA, 0xFF, 0xFF, 0xB9, 0x80, 0x00, 0xBE, 0x0F, 0x00, 0xBF, 0x0F, 0x00,
];
pub(super) const XOR_INITIAL_CODE: [u16; MAX_XOR_PASSWORD_BYTES] = [
    0xE1F0, 0x1D0F, 0xCC9C, 0x84C0, 0x110C, 0x0E10, 0xF1CE, 0x313E, 0x1872, 0xE139, 0xD40F, 0x84F9,
    0x280C, 0xA96A, 0x4EC3,
];
pub(super) const XOR_MATRIX: [u16; 105] = [
    0xAEFC, 0x4DD9, 0x9BB2, 0x2745, 0x4E8A, 0x9D14, 0x2A09, 0x7B61, 0xF6C2, 0xFDA5, 0xEB6B, 0xC6F7,
    0x9DCF, 0x2BBF, 0x4563, 0x8AC6, 0x05AD, 0x0B5A, 0x16B4, 0x2D68, 0x5AD0, 0x0375, 0x06EA, 0x0DD4,
    0x1BA8, 0x3750, 0x6EA0, 0xDD40, 0xD849, 0xA0B3, 0x5147, 0xA28E, 0x553D, 0xAA7A, 0x44D5, 0x6F45,
    0xDE8A, 0xAD35, 0x4A4B, 0x9496, 0x390D, 0x721A, 0xEB23, 0xC667, 0x9CEF, 0x29FF, 0x53FE, 0xA7FC,
    0x5FD9, 0x47D3, 0x8FA6, 0x0F6D, 0x1EDA, 0x3DB4, 0x7B68, 0xF6D0, 0xB861, 0x60E3, 0xC1C6, 0x93AD,
    0x377B, 0x6EF6, 0xDDEC, 0x45A0, 0x8B40, 0x06A1, 0x0D42, 0x1A84, 0x3508, 0x6A10, 0xAA51, 0x4483,
    0x8906, 0x022D, 0x045A, 0x08B4, 0x1168, 0x76B4, 0xED68, 0xCAF1, 0x85C3, 0x1BA7, 0x374E, 0x6E9C,
    0x3730, 0x6E60, 0xDCC0, 0xA9A1, 0x4363, 0x86C6, 0x1DAD, 0x3331, 0x6662, 0xCCC4, 0x89A9, 0x0373,
    0x06E6, 0x0DCC, 0x1021, 0x2042, 0x4084, 0x8108, 0x1231, 0x2462, 0x48C4,
];
pub(super) struct XorObfuscationInfo {
    pub(super) key: u16,
    pub(super) verifier: u16,
}

impl XorObfuscationInfo {
    pub(super) fn verify_password(&self, password: &str) -> bool {
        create_xor_key_method1(password) == Some(self.key)
            && create_password_verifier_method1(password) == Some(self.verifier)
    }
}

pub(super) fn decrypt_xor_data(
    password: &str,
    input: &[u8],
    mut xor_array_index: u8,
    output: &mut Vec<u8>,
) -> Result<()> {
    let xor_array = create_xor_array_method1(password).ok_or_else(|| {
        DocuCoreError::InvalidInput("invalid XLS XOR obfuscation password length".to_string())
    })?;
    output.reserve(input.len());
    for byte in input {
        let value = (byte ^ xor_array[xor_array_index as usize]).rotate_right(5);
        output.push(value);
        xor_array_index = xor_array_index.wrapping_add(1) % 16;
    }
    Ok(())
}

pub(super) fn create_password_verifier_method1(password: &str) -> Option<u16> {
    create_password_verifier_method1_bytes(validate_xor_password(password)?)
}

pub(super) fn create_password_verifier_method1_bytes(password: &[u8]) -> Option<u16> {
    let password = validate_xor_password_bytes(password)?;
    let mut verifier = 0u16;
    let mut password_array = Vec::with_capacity(password.len() + 1);
    password_array.push(password.len() as u8);
    password_array.extend_from_slice(password);

    for password_byte in password_array.iter().rev() {
        let intermediate1 = if verifier & 0x4000 == 0 { 0 } else { 1 };
        let intermediate2 = (verifier << 1) & 0x7FFF;
        verifier = (intermediate1 | intermediate2) ^ *password_byte as u16;
    }
    Some(verifier ^ 0xCE4B)
}

pub(super) fn create_xor_array_method1(password: &str) -> Option<[u8; 16]> {
    let password = validate_xor_password(password)?;
    let xor_key = create_xor_key_method1_bytes(password)?;
    let mut obfuscation_array = [0u8; 16];
    let mut index = password.len();

    if index % 2 == 1 {
        let temp = (xor_key >> 8) as u8;
        obfuscation_array[index] = xor_ror(XOR_PAD_ARRAY[0], temp);
        index -= 1;

        let temp = (xor_key & 0xFF) as u8;
        obfuscation_array[index] = xor_ror(password[password.len() - 1], temp);
    }

    while index > 0 {
        index -= 1;
        let temp = (xor_key >> 8) as u8;
        obfuscation_array[index] = xor_ror(password[index], temp);

        if index == 0 {
            break;
        }
        index -= 1;
        let temp = (xor_key & 0xFF) as u8;
        obfuscation_array[index] = xor_ror(password[index], temp);
    }

    let mut index = 15usize;
    let mut pad_index = 15usize - password.len();
    while pad_index > 0 {
        let temp = (xor_key >> 8) as u8;
        obfuscation_array[index] = xor_ror(XOR_PAD_ARRAY[pad_index], temp);
        index = index.saturating_sub(1);
        pad_index -= 1;

        if pad_index == 0 {
            break;
        }
        let temp = (xor_key & 0xFF) as u8;
        obfuscation_array[index] = xor_ror(XOR_PAD_ARRAY[pad_index], temp);
        index = index.saturating_sub(1);
        pad_index -= 1;
    }

    Some(obfuscation_array)
}

pub(super) fn create_xor_key_method1(password: &str) -> Option<u16> {
    create_xor_key_method1_bytes(validate_xor_password(password)?)
}

pub(super) fn create_xor_key_method1_bytes(password: &[u8]) -> Option<u16> {
    let password = validate_xor_password_bytes(password)?;
    let mut xor_key = XOR_INITIAL_CODE[password.len() - 1];
    let mut current_element = XOR_MATRIX.len() as isize - 1;
    for byte in password.iter().rev() {
        let mut ch = *byte;
        for _ in 0..7 {
            if ch & 0x40 != 0 {
                xor_key ^= *XOR_MATRIX.get(current_element as usize)?;
            }
            ch = ch.wrapping_mul(2);
            current_element -= 1;
        }
    }
    Some(xor_key)
}

fn validate_xor_password(password: &str) -> Option<&[u8]> {
    validate_xor_password_bytes(password.as_bytes())
}

fn validate_xor_password_bytes(password: &[u8]) -> Option<&[u8]> {
    if password.is_empty() || password.len() > MAX_XOR_PASSWORD_BYTES {
        None
    } else {
        Some(password)
    }
}

fn xor_ror(byte1: u8, byte2: u8) -> u8 {
    (byte1 ^ byte2).rotate_right(1)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[test]
    fn xor_filepass_verifier_is_not_a_complete_password_oracle() {
        fn visit_candidates(
            prefix: &mut String,
            target_len: usize,
            seen: &mut BTreeMap<(u16, u16), String>,
        ) -> Option<(String, String)> {
            if prefix.len() == target_len {
                let key = create_xor_key_method1(prefix)?;
                let verifier = create_password_verifier_method1(prefix)?;
                let previous = seen.insert((key, verifier), prefix.clone());
                return previous
                    .filter(|previous| {
                        create_xor_array_method1(previous) != create_xor_array_method1(prefix)
                    })
                    .map(|previous| (previous, prefix.clone()));
            }
            for ch in b"0123456789abcdefghijklmnopqrstuvwxyz" {
                prefix.push(*ch as char);
                if let Some(collision) = visit_candidates(prefix, target_len, seen) {
                    return Some(collision);
                }
                prefix.pop();
            }
            None
        }

        let mut seen = BTreeMap::new();
        let mut prefix = String::new();
        let collision = (1..=4).find_map(|len| visit_candidates(&mut prefix, len, &mut seen));
        let (left, right) = collision.expect("short default-charset XOR verifier collision");
        let info = XorObfuscationInfo {
            key: create_xor_key_method1(&left).unwrap(),
            verifier: create_password_verifier_method1(&left).unwrap(),
        };

        assert!(info.verify_password(&left));
        assert!(info.verify_password(&right));
        assert_ne!(
            create_xor_array_method1(&left),
            create_xor_array_method1(&right)
        );
    }
}
