use md5::Md5;
use sha1::{Digest, Sha1};

use crate::detect::{DocuCoreError, Result};

use super::common::{read_u32_at, take_array};

pub(super) fn parse_cryptoapi_encryption_payload(
    data: &[u8],
    context: &str,
) -> Result<Rc4CryptoApiInfo> {
    if data.len() < 8 {
        return Err(DocuCoreError::InvalidInput(format!(
            "truncated {context} RC4 CryptoAPI encryption payload"
        )));
    }

    // [MS-OFFCRYPTO] RC4 CryptoAPI payload starts with EncryptionHeaderFlags
    // and EncryptionHeaderSize after the Version structure.
    let header_size = read_u32_at(data, 4)? as usize;
    let header_start = 8usize;
    let header_end = header_start.checked_add(header_size).ok_or_else(|| {
        DocuCoreError::InvalidInput(format!("{context} encryption header overflow"))
    })?;
    if header_end > data.len() || header_size < 32 {
        return Err(DocuCoreError::InvalidInput(format!(
            "truncated {context} encryption header"
        )));
    }

    let header = &data[header_start..header_end];
    // [MS-OFFCRYPTO] RC4 CryptoAPI header stores ALG_ID and HashAlgorithm.
    let algorithm_id = read_u32_at(header, 8)?;
    let hash_algorithm_id = read_u32_at(header, 12)?;
    let key_size = read_u32_at(header, 16)?;
    if algorithm_id != 0x0000_6801 || hash_algorithm_id != 0x0000_8004 {
        return Err(DocuCoreError::Unsupported(format!(
            "unsupported {context} CryptoAPI algorithms alg=0x{algorithm_id:08X} hash=0x{hash_algorithm_id:08X}"
        )));
    }
    if !(key_size == 40 || (key_size > 0 && key_size <= 160 && key_size % 8 == 0)) {
        return Err(DocuCoreError::Unsupported(format!(
            "unsupported {context} RC4 key size {key_size}"
        )));
    }

    // [MS-OFFCRYPTO] EncryptionVerifier follows the variable-size header.
    let mut cursor = header_end;
    let salt_size = read_u32_at(data, cursor)? as usize;
    cursor += 4;
    if salt_size == 0 || cursor + salt_size + 20 > data.len() {
        return Err(DocuCoreError::InvalidInput(format!(
            "truncated {context} encryption verifier"
        )));
    }
    let salt = data[cursor..cursor + salt_size].to_vec();
    cursor += salt_size;
    let encrypted_verifier = take_array::<16>(data, &mut cursor, "encrypted verifier")?;
    let verifier_hash_size = read_u32_at(data, cursor)? as usize;
    cursor += 4;
    if cursor + verifier_hash_size > data.len() {
        return Err(DocuCoreError::InvalidInput(format!(
            "truncated {context} encrypted verifier hash"
        )));
    }
    let encrypted_verifier_hash = data[cursor..cursor + verifier_hash_size].to_vec();

    Ok(Rc4CryptoApiInfo {
        salt,
        key_size,
        encrypted_verifier,
        encrypted_verifier_hash,
    })
}
pub(super) struct Rc4CryptoApiInfo {
    pub(super) salt: Vec<u8>,
    pub(super) key_size: u32,
    pub(super) encrypted_verifier: [u8; 16],
    pub(super) encrypted_verifier_hash: Vec<u8>,
}

pub(super) struct Rc4Info {
    pub(super) salt: [u8; 16],
    pub(super) encrypted_verifier: [u8; 16],
    pub(super) encrypted_verifier_hash: [u8; 16],
}

impl Rc4Info {
    pub(super) fn verify_password(&self, password: &str) -> bool {
        let key = make_rc4_key(password, &self.salt, 0);
        let mut rc4 = Rc4::new(&key);
        let verifier = rc4.process(&self.encrypted_verifier);
        let verifier_hash = rc4.process(&self.encrypted_verifier_hash);
        let actual_hash = Md5::digest(&verifier);
        verifier_hash.as_slice() == actual_hash.as_slice()
    }

    pub(super) fn decrypt_stream(
        &self,
        password: &str,
        encrypted: &[u8],
        block_size: usize,
    ) -> Vec<u8> {
        let mut output = Vec::with_capacity(encrypted.len());
        for (block, chunk) in encrypted.chunks(block_size).enumerate() {
            let key = make_rc4_key(password, &self.salt, block as u32);
            let mut rc4 = Rc4::new(&key);
            output.extend_from_slice(&rc4.process(chunk));
        }
        output
    }
}

impl Rc4CryptoApiInfo {
    pub(super) fn verify_password(&self, password: &str) -> bool {
        let key = self.make_key(password, 0);
        let mut rc4 = Rc4::new(&key);
        let verifier = rc4.process(&self.encrypted_verifier);
        let verifier_hash = rc4.process(&self.encrypted_verifier_hash);
        let actual_hash = Sha1::digest(&verifier);
        verifier_hash.as_slice() == actual_hash.as_slice()
    }

    pub(super) fn decrypt_stream(
        &self,
        password: &str,
        encrypted: &[u8],
        block_size: usize,
    ) -> Vec<u8> {
        let mut output = Vec::with_capacity(encrypted.len());
        for (block, chunk) in encrypted.chunks(block_size).enumerate() {
            let key = self.make_key(password, block as u32);
            let mut rc4 = Rc4::new(&key);
            output.extend_from_slice(&rc4.process(chunk));
        }
        output
    }

    pub(super) fn decrypt_block(&self, password: &str, encrypted: &[u8], block: u32) -> Vec<u8> {
        let key = self.make_key(password, block);
        let mut rc4 = Rc4::new(&key);
        rc4.process(encrypted)
    }

    pub(super) fn make_key(&self, password: &str, block: u32) -> Vec<u8> {
        make_rc4_cryptoapi_key(password, &self.salt, self.key_size, block)
    }
}

fn make_rc4_key(password: &str, salt: &[u8; 16], block: u32) -> Vec<u8> {
    let mut password_utf16 = Vec::with_capacity(password.len() * 2);
    for unit in password.encode_utf16() {
        password_utf16.extend_from_slice(&unit.to_le_bytes());
    }

    let h0 = Md5::digest(&password_utf16);
    let truncated_h0 = &h0[..5];

    let mut intermediate = Vec::with_capacity(16 * (truncated_h0.len() + salt.len()));
    for _ in 0..16 {
        intermediate.extend_from_slice(truncated_h0);
        intermediate.extend_from_slice(salt);
    }
    let h1 = Md5::digest(&intermediate);

    let mut final_input = Vec::with_capacity(9);
    final_input.extend_from_slice(&h1[..5]);
    final_input.extend_from_slice(&block.to_le_bytes());
    Md5::digest(final_input).to_vec()
}

fn make_rc4_cryptoapi_key(password: &str, salt: &[u8], key_size: u32, block: u32) -> Vec<u8> {
    let mut password_utf16 = Vec::with_capacity(password.len() * 2);
    for unit in password.encode_utf16() {
        password_utf16.extend_from_slice(&unit.to_le_bytes());
    }

    let mut sha1 = Sha1::new();
    sha1.update(salt);
    sha1.update(password_utf16);
    let h0 = sha1.finalize();

    let mut sha1 = Sha1::new();
    sha1.update(h0);
    sha1.update(block.to_le_bytes());
    let hfinal = sha1.finalize();

    if key_size == 40 {
        let mut key = Vec::with_capacity(16);
        key.extend_from_slice(&hfinal[..5]);
        key.resize(16, 0);
        key
    } else {
        hfinal[..(key_size as usize / 8)].to_vec()
    }
}

pub(super) struct Rc4 {
    state: [u8; 256],
    i: u8,
    j: u8,
}

impl Rc4 {
    pub(super) fn new(key: &[u8]) -> Self {
        let mut state = [0u8; 256];
        for (index, item) in state.iter_mut().enumerate() {
            *item = index as u8;
        }

        let mut j = 0u8;
        for i in 0..256 {
            j = j.wrapping_add(state[i]).wrapping_add(key[i % key.len()]);
            state.swap(i, j as usize);
        }

        Self { state, i: 0, j: 0 }
    }

    pub(super) fn process(&mut self, input: &[u8]) -> Vec<u8> {
        let mut output = Vec::with_capacity(input.len());
        for byte in input {
            self.i = self.i.wrapping_add(1);
            self.j = self.j.wrapping_add(self.state[self.i as usize]);
            self.state.swap(self.i as usize, self.j as usize);
            let index = self.state[self.i as usize].wrapping_add(self.state[self.j as usize]);
            output.push(byte ^ self.state[index as usize]);
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc4_filepass_verifier_uses_continuous_cipher_state() {
        let password = "secret";
        let salt = *b"0123456789abcdef";
        let verifier = *b"verify-plaintext";
        let verifier_hash = Md5::digest(verifier);

        let key = make_rc4_key(password, &salt, 0);
        let mut rc4 = Rc4::new(&key);
        let encrypted_verifier = rc4.process(&verifier);
        let encrypted_hash = rc4.process(&verifier_hash);

        let info = Rc4Info {
            salt,
            encrypted_verifier: encrypted_verifier.try_into().unwrap(),
            encrypted_verifier_hash: encrypted_hash.try_into().unwrap(),
        };

        assert!(info.verify_password(password));
        assert!(!info.verify_password("wrong"));
    }
}
