use std::io::{Cursor, Read};
use std::str::from_utf8;

use aes::cipher::generic_array::GenericArray;
use aes::cipher::{BlockDecrypt, KeyInit};
use aes::{Aes128, Aes192, Aes256};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use cbc::cipher::block_padding::NoPadding;
use cbc::cipher::{BlockDecryptMut, KeyIvInit};
use roxmltree::Document;
use sha1::{Digest, Sha1};
use sha2::{Sha256, Sha384, Sha512};

use super::common::{read_u16_at, read_u32_at, read_u64_at};
use crate::cfb::{looks_like_cfb, recover_cfb_streams};
use crate::detect::{DocuCoreError, Result};
use crate::ooxml::ZIP_LOCAL_FILE_HEADER_SIGNATURE;

// [MS-OFFCRYPTO] 2.3.4.5 ECMA-376 Document Encryption wraps an OPC package in
// a CFB container with `EncryptionInfo` and `EncryptedPackage` streams.
const OOXML_ENCRYPTION_INFO_STREAM: &str = "/EncryptionInfo";
const OOXML_ENCRYPTED_PACKAGE_STREAM: &str = "/EncryptedPackage";
// [MS-OFFCRYPTO] Standard and Agile encryption both store package data in
// 4096-byte segments before padding/encryption.
const OOXML_ENCRYPTED_SEGMENT_LENGTH: usize = 4096;
// [MS-OFFCRYPTO] Agile `EncryptionInfo` header uses flags value 0x40.
const OOXML_AGILE_HEADER_FLAGS: u32 = 0x40;
const OOXML_AGILE_BLOCK_SIZE: usize = 16;
const OOXML_AGILE_ENCRYPTED_KEY_VALUE_BLOCK_KEY: [u8; 8] =
    [0x14, 0x6E, 0x0B, 0xE7, 0xAB, 0xAC, 0xD0, 0xD6];

// [MS-OFFCRYPTO] 2.3.4.11 and 2.3.4.12: extend short Agile keys and IVs to their target size.
// https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-offcrypto/74d60145-a0f0-44be-99ce-c65d211b4eb7
// https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-offcrypto/11672b8c-b9f0-4bb7-9b2d-3f1695286436
const AGILE_KEY_AND_IV_PADDING_BYTE: u8 = 0x36;

// [MS-OFFCRYPTO] 2.3.4.7: Standard hashes the password, then XORs the final
// digest into two differently padded buffers before hashing each buffer.
// https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-offcrypto/84f1cce1-1e82-4e05-bc8e-91456ad44823
const STANDARD_PASSWORD_HASH_ROUNDS: u32 = 50_000;
const STANDARD_KEY_PAD_BYTES: usize = 64;
const STANDARD_X1_PAD_BYTE: u8 = 0x36;
const STANDARD_X2_PAD_BYTE: u8 = 0x5C;

type Aes128CbcDec = cbc::Decryptor<Aes128>;
type Aes192CbcDec = cbc::Decryptor<Aes192>;
type Aes256CbcDec = cbc::Decryptor<Aes256>;

#[derive(Clone, Debug)]
pub struct DecryptedOoxmlPackage {
    pub package: Vec<u8>,
    pub password: String,
}
pub fn decrypt_ooxml_package(
    raw: &[u8],
    password: Option<&str>,
) -> Result<Option<DecryptedOoxmlPackage>> {
    if !looks_like_cfb(raw) {
        return Ok(None);
    }
    let Some((encryption_info, encrypted_package)) = read_ooxml_encryption_streams(raw)? else {
        return Ok(None);
    };

    let info = parse_ooxml_encryption_info(&encryption_info)?;
    let mut errors = Vec::new();
    for candidate in ooxml_password_candidates(password) {
        match decrypt_ooxml_encrypted_package(&info, &encrypted_package, candidate) {
            Ok(package) if package.starts_with(ZIP_LOCAL_FILE_HEADER_SIGNATURE) => {
                return Ok(Some(DecryptedOoxmlPackage {
                    package,
                    password: candidate.to_string(),
                }));
            }
            Ok(_) => errors.push(format!(
                "password candidate {candidate:?} decrypted package with invalid OOXML ZIP magic"
            )),
            Err(error) => errors.push(format!("password candidate {candidate:?}: {error}")),
        }
    }

    Err(DocuCoreError::InvalidInput(format!(
        "OOXML package is encrypted; decryption failed: {}",
        errors.join("; ")
    )))
}
pub struct OoxmlPasswordVerifier {
    raw: Vec<u8>,
}

impl OoxmlPasswordVerifier {
    pub(super) fn looks_encrypted(raw: &[u8]) -> bool {
        if !looks_like_cfb(raw) {
            return false;
        }
        // [MS-OFFCRYPTO] encrypted OOXML packages are CFB containers with
        // `EncryptionInfo` and `EncryptedPackage` streams.
        read_ooxml_encryption_streams(raw).is_ok_and(|streams| streams.is_some())
    }

    pub fn from_bytes(raw: Vec<u8>) -> Self {
        Self { raw }
    }

    pub fn verify_loads(&self, password: &str) -> Result<bool> {
        Ok(matches!(
            decrypt_ooxml_package(&self.raw, Some(password)),
            Ok(Some(_))
        ))
    }

    pub fn password_scheme(&self) -> Result<&'static str> {
        Ok("OOXML encrypted package")
    }

    pub fn hashcat_hash(&self) -> Result<Option<(u32, String)>> {
        Ok(None)
    }
}

fn read_ooxml_encryption_streams(raw: &[u8]) -> Result<Option<(Vec<u8>, Vec<u8>)>> {
    match cfb::CompoundFile::open(Cursor::new(raw)) {
        Ok(mut input) => {
            if !input.is_stream(OOXML_ENCRYPTION_INFO_STREAM)
                || !input.is_stream(OOXML_ENCRYPTED_PACKAGE_STREAM)
            {
                return Ok(None);
            }
            let mut encryption_info = Vec::new();
            input
                .open_stream(OOXML_ENCRYPTION_INFO_STREAM)
                .map_err(|error| {
                    DocuCoreError::InvalidInput(format!(
                        "CFB EncryptionInfo stream open error: {error}"
                    ))
                })?
                .read_to_end(&mut encryption_info)?;

            let mut encrypted_package = Vec::new();
            input
                .open_stream(OOXML_ENCRYPTED_PACKAGE_STREAM)
                .map_err(|error| {
                    DocuCoreError::InvalidInput(format!(
                        "CFB EncryptedPackage stream open error: {error}"
                    ))
                })?
                .read_to_end(&mut encrypted_package)?;
            Ok(Some((encryption_info, encrypted_package)))
        }
        Err(strict_error) => {
            // special case: encrypted OOXML wrappers can retain recoverable
            // `EncryptionInfo`/`EncryptedPackage` directory entries while FAT
            // metadata is malformed.
            // sha256: 2c085a1f806f8e03a2327b0cb6cb1dd8d1da132bc09f06f6b94cefff5c023cbc
            let mut encryption_info = None;
            let mut encrypted_package = None;
            for stream in recover_cfb_streams(raw) {
                match stream.path.as_str() {
                    OOXML_ENCRYPTION_INFO_STREAM => encryption_info = Some(stream.data),
                    OOXML_ENCRYPTED_PACKAGE_STREAM => encrypted_package = Some(stream.data),
                    _ => {}
                }
            }
            match (encryption_info, encrypted_package) {
                (Some(encryption_info), Some(encrypted_package)) => {
                    Ok(Some((encryption_info, encrypted_package)))
                }
                _ => Err(DocuCoreError::InvalidInput(format!(
                    "CFB open error: {strict_error}"
                ))),
            }
        }
    }
}
fn ooxml_password_candidates(password: Option<&str>) -> Vec<&str> {
    match password {
        Some(password) => vec![password],
        None => {
            // [MS-OFFCRYPTO] documents the transparent Excel and PowerPoint
            // package passwords. Try the Office defaults when callers did not
            // provide an explicit password.
            vec!["VelvetSweatshop", "/01Hannes Ruescher/01"]
        }
    }
}

fn parse_ooxml_encryption_info(data: &[u8]) -> Result<OoxmlEncryptionInfo> {
    if data.len() < 8 {
        return Err(DocuCoreError::InvalidInput(
            "truncated OOXML EncryptionInfo stream".to_string(),
        ));
    }
    // [MS-OFFCRYPTO] 2.3.4.5 `EncryptionInfo` starts with version and flags.
    let major = read_u16_at(data, 0)?;
    let minor = read_u16_at(data, 2)?;
    let flags = read_u32_at(data, 4)?;
    match (major, minor) {
        (4, 4) if flags == OOXML_AGILE_HEADER_FLAGS => {
            parse_ooxml_agile_encryption_info_payload(data).map(OoxmlEncryptionInfo::Agile)
        }
        (2..=4, 2) => {
            parse_ooxml_standard_encryption_info_payload(data).map(OoxmlEncryptionInfo::Standard)
        }
        (3..=4, 3) => Err(DocuCoreError::Unsupported(
            "unsupported OOXML EncryptionInfo version for Extensible Encryption".to_string(),
        )),
        _ => Err(DocuCoreError::Unsupported(format!(
            "unsupported OOXML EncryptionInfo version {major}.{minor} flags=0x{flags:08X}"
        ))),
    }
}

fn parse_ooxml_agile_encryption_info_payload(data: &[u8]) -> Result<OoxmlAgileInfo> {
    // [MS-OFFCRYPTO] Agile EncryptionInfo payload after the header is XML.
    let xml = from_utf8(&data[8..]).map_err(|error| {
        DocuCoreError::InvalidInput(format!(
            "OOXML Agile EncryptionInfo XML is not UTF-8: {error}"
        ))
    })?;
    let doc = Document::parse(xml)?;
    let key_data = doc
        .descendants()
        .find(|node| node.has_tag_name("keyData"))
        .ok_or_else(|| DocuCoreError::InvalidInput("OOXML Agile keyData is missing".to_string()))?;
    let encrypted_key = doc
        .descendants()
        .find(|node| node.has_tag_name("encryptedKey"))
        .ok_or_else(|| {
            DocuCoreError::InvalidInput("OOXML Agile encryptedKey is missing".to_string())
        })?;

    let key_data_params = parse_ooxml_agile_cipher_params(key_data)?;
    let password_params = parse_ooxml_agile_cipher_params(encrypted_key)?;
    if !key_data_params.same_algorithm(&password_params) {
        return Err(DocuCoreError::Unsupported(
            "unsupported OOXML Agile encryption with differing keyData/password algorithms"
                .to_string(),
        ));
    }
    if !matches!(key_data_params.key_bits, 128 | 192 | 256)
        || key_data_params.block_size != OOXML_AGILE_BLOCK_SIZE
        || !is_supported_ooxml_agile_hash(&key_data_params.hash_algorithm)
        || key_data_params.cipher_algorithm != "AES"
        || key_data_params.cipher_chaining != "ChainingModeCBC"
    {
        return Err(DocuCoreError::Unsupported(format!(
            "unsupported OOXML Agile encryption algorithm cipher={} chaining={} hash={} keyBits={} blockSize={}",
            key_data_params.cipher_algorithm,
            key_data_params.cipher_chaining,
            key_data_params.hash_algorithm,
            key_data_params.key_bits,
            key_data_params.block_size
        )));
    }

    Ok(OoxmlAgileInfo {
        key_data_salt: key_data_params.salt_value,
        key_data_hash_algorithm: key_data_params.hash_algorithm,
        key_data_key_bits: key_data_params.key_bits,
        password_salt: password_params.salt_value,
        password_hash_algorithm: password_params.hash_algorithm,
        password_key_bits: password_params.key_bits,
        spin_count: attr_usize(encrypted_key, "spinCount")?,
        encrypted_key_value: attr_base64(encrypted_key, "encryptedKeyValue")?,
    })
}

fn parse_ooxml_standard_encryption_info_payload(data: &[u8]) -> Result<OoxmlStandardInfo> {
    if data.len() < 12 {
        return Err(DocuCoreError::InvalidInput(
            "truncated OOXML Standard EncryptionInfo stream".to_string(),
        ));
    }
    // [MS-OFFCRYPTO] 2.3.4.5 Standard EncryptionInfo stores an
    // EncryptionHeaderFlags field, an EncryptionHeader byte count, then
    // EncryptionHeader and EncryptionVerifier records.
    let header_flags = read_u32_at(data, 4)?;
    let header_size = read_u32_at(data, 8)? as usize;
    let header_start = 12usize;
    let header_end = header_start
        .checked_add(header_size)
        .filter(|end| *end <= data.len())
        .ok_or_else(|| {
            DocuCoreError::InvalidInput("truncated OOXML Standard EncryptionHeader".to_string())
        })?;
    let header = parse_ooxml_standard_header(&data[header_start..header_end])?;
    let verifier = parse_ooxml_standard_verifier(&data[header_end..], header.hash_size())?;
    if header_flags & 0x20 == 0 || header_flags & 0x04 == 0 {
        return Err(DocuCoreError::Unsupported(format!(
            "unsupported OOXML Standard flags=0x{header_flags:08X}"
        )));
    }
    if !matches!(header.alg_id, 0x0000_660E | 0x0000_660F | 0x0000_6610)
        || header.alg_id_hash != 0x0000_8004
        || !matches!(header.key_size, 128 | 192 | 256)
    {
        return Err(DocuCoreError::Unsupported(format!(
            "unsupported OOXML Standard algorithm algId=0x{:08X} algIdHash=0x{:08X} keySize={}",
            header.alg_id, header.alg_id_hash, header.key_size
        )));
    }
    if verifier.salt.len() != verifier.salt_size {
        return Err(DocuCoreError::InvalidInput(format!(
            "OOXML Standard verifier salt size mismatch: declared {}, actual {}",
            verifier.salt_size,
            verifier.salt.len()
        )));
    }
    Ok(OoxmlStandardInfo { header, verifier })
}

fn parse_ooxml_standard_header(data: &[u8]) -> Result<OoxmlStandardHeader> {
    if data.len() < 32 {
        return Err(DocuCoreError::InvalidInput(
            "truncated OOXML Standard EncryptionHeader".to_string(),
        ));
    }
    Ok(OoxmlStandardHeader {
        alg_id: read_u32_at(data, 8)?,
        alg_id_hash: read_u32_at(data, 12)?,
        key_size: read_u32_at(data, 16)? as usize,
    })
}

fn parse_ooxml_standard_verifier(data: &[u8], hash_size: usize) -> Result<OoxmlStandardVerifier> {
    if data.len() < 40 {
        return Err(DocuCoreError::InvalidInput(
            "truncated OOXML Standard EncryptionVerifier".to_string(),
        ));
    }
    let salt_size = read_u32_at(data, 0)? as usize;
    if salt_size != 16 || data.len() < 4 + salt_size + 16 + 4 {
        return Err(DocuCoreError::InvalidInput(format!(
            "unsupported OOXML Standard verifier salt size {salt_size}"
        )));
    }
    let salt_start = 4usize;
    let encrypted_verifier_start = salt_start + salt_size;
    let encrypted_verifier_hash_size_offset = encrypted_verifier_start + 16;
    let verifier_hash_size = read_u32_at(data, encrypted_verifier_hash_size_offset)? as usize;
    let encrypted_hash_start = encrypted_verifier_hash_size_offset + 4;
    let encrypted_hash_len = verifier_hash_size.next_multiple_of(OOXML_AGILE_BLOCK_SIZE);
    if verifier_hash_size != hash_size || encrypted_hash_start + encrypted_hash_len > data.len() {
        return Err(DocuCoreError::InvalidInput(
            "truncated OOXML Standard encrypted verifier hash".to_string(),
        ));
    }
    Ok(OoxmlStandardVerifier {
        salt_size,
        salt: data[salt_start..salt_start + salt_size].to_vec(),
        encrypted_verifier: data[encrypted_verifier_start..encrypted_verifier_start + 16].to_vec(),
        encrypted_verifier_hash: data
            [encrypted_hash_start..encrypted_hash_start + encrypted_hash_len]
            .to_vec(),
    })
}

fn parse_ooxml_agile_cipher_params(
    node: roxmltree::Node<'_, '_>,
) -> Result<OoxmlAgileCipherParams> {
    Ok(OoxmlAgileCipherParams {
        block_size: attr_usize(node, "blockSize")?,
        key_bits: attr_usize(node, "keyBits")?,
        cipher_algorithm: attr_string(node, "cipherAlgorithm")?,
        cipher_chaining: attr_string(node, "cipherChaining")?,
        hash_algorithm: attr_string(node, "hashAlgorithm")?,
        salt_value: attr_base64(node, "saltValue")?,
    })
}

fn decrypt_ooxml_encrypted_package(
    info: &OoxmlEncryptionInfo,
    encrypted_package: &[u8],
    password: &str,
) -> Result<Vec<u8>> {
    match info {
        OoxmlEncryptionInfo::Agile(info) => {
            decrypt_ooxml_agile_encrypted_package(info, encrypted_package, password)
        }
        OoxmlEncryptionInfo::Standard(info) => {
            decrypt_ooxml_standard_encrypted_package(info, encrypted_package, password)
        }
    }
}

fn decrypt_ooxml_agile_encrypted_package(
    info: &OoxmlAgileInfo,
    encrypted_package: &[u8],
    password: &str,
) -> Result<Vec<u8>> {
    if encrypted_package.len() < 8 {
        return Err(DocuCoreError::InvalidInput(
            "truncated OOXML EncryptedPackage stream".to_string(),
        ));
    }
    // [MS-OFFCRYPTO] EncryptedPackage stream starts with the decrypted size.
    let package_size = read_u64_at(encrypted_package, 0)? as usize;
    let secret_key = ooxml_agile_secret_key(info, password)?;
    let mut output = Vec::with_capacity(package_size);

    for (block, encrypted) in encrypted_package[8..]
        .chunks(OOXML_ENCRYPTED_SEGMENT_LENGTH)
        .enumerate()
    {
        let mut iv_input = Vec::with_capacity(info.key_data_salt.len() + 4);
        iv_input.extend_from_slice(&info.key_data_salt);
        iv_input.extend_from_slice(&(block as u32).to_le_bytes());
        let iv = resize_agile_key_material(
            &ooxml_agile_hash(&info.key_data_hash_algorithm, &iv_input)?,
            OOXML_AGILE_BLOCK_SIZE,
        );
        let decrypted = aes_cbc_decrypt(encrypted, &secret_key, &iv)?;
        let remaining = package_size.saturating_sub(output.len());
        output.extend_from_slice(&decrypted[..decrypted.len().min(remaining)]);
        if output.len() >= package_size {
            break;
        }
    }

    if output.len() != package_size {
        return Err(DocuCoreError::InvalidInput(format!(
            "OOXML Agile decrypt produced {} bytes, expected {package_size}",
            output.len()
        )));
    }
    Ok(output)
}

fn decrypt_ooxml_standard_encrypted_package(
    info: &OoxmlStandardInfo,
    encrypted_package: &[u8],
    password: &str,
) -> Result<Vec<u8>> {
    if encrypted_package.len() < 8 {
        return Err(DocuCoreError::InvalidInput(
            "truncated OOXML Standard EncryptedPackage stream".to_string(),
        ));
    }
    let key = ooxml_standard_key(info, password)?;
    if !ooxml_standard_verify_key(info, &key)? {
        return Err(DocuCoreError::InvalidInput(
            "invalid OOXML Standard password".to_string(),
        ));
    }
    // [MS-OFFCRYPTO] 2.3.4.14 `EncryptedPackage` starts with StreamSize
    // followed by AES-ECB encrypted package bytes.
    let package_size = read_u64_at(encrypted_package, 0)? as usize;
    let decrypted = aes_ecb_decrypt(&encrypted_package[8..], &key)?;
    if decrypted.len() < package_size {
        return Err(DocuCoreError::InvalidInput(format!(
            "OOXML Standard decrypt produced {} bytes, expected {package_size}",
            decrypted.len()
        )));
    }
    Ok(decrypted[..package_size].to_vec())
}

fn ooxml_agile_secret_key(info: &OoxmlAgileInfo, password: &str) -> Result<Vec<u8>> {
    let iterated_hash = ooxml_agile_iterated_hash(
        &info.password_hash_algorithm,
        password,
        &info.password_salt,
        info.spin_count,
    )?;
    let key = ooxml_agile_encryption_key(
        &info.password_hash_algorithm,
        &iterated_hash,
        &OOXML_AGILE_ENCRYPTED_KEY_VALUE_BLOCK_KEY,
        info.password_key_bits,
    )?;
    let mut secret_key = aes_cbc_decrypt(&info.encrypted_key_value, &key, &info.password_salt)?;
    secret_key.truncate(info.key_data_key_bits / 8);
    Ok(secret_key)
}

fn ooxml_agile_iterated_hash(
    hash_algorithm: &str,
    password: &str,
    salt: &[u8],
    spin_count: usize,
) -> Result<Vec<u8>> {
    let mut password_utf16 = Vec::with_capacity(password.len() * 2);
    for unit in password.encode_utf16() {
        password_utf16.extend_from_slice(&unit.to_le_bytes());
    }
    let mut input = Vec::with_capacity(salt.len() + password_utf16.len());
    input.extend_from_slice(salt);
    input.extend_from_slice(&password_utf16);
    let mut hash = ooxml_agile_hash(hash_algorithm, &input)?;
    for round in 0..spin_count {
        let mut round_input = Vec::with_capacity(4 + hash.len());
        round_input.extend_from_slice(&(round as u32).to_le_bytes());
        round_input.extend_from_slice(&hash);
        hash = ooxml_agile_hash(hash_algorithm, &round_input)?;
    }
    Ok(hash)
}

fn ooxml_agile_encryption_key(
    hash_algorithm: &str,
    hash: &[u8],
    block_key: &[u8],
    key_bits: usize,
) -> Result<Vec<u8>> {
    let mut input = Vec::with_capacity(hash.len() + block_key.len());
    input.extend_from_slice(hash);
    input.extend_from_slice(block_key);
    let key = ooxml_agile_hash(hash_algorithm, &input)?;
    Ok(resize_agile_key_material(&key, key_bits / 8))
}

fn ooxml_standard_key(info: &OoxmlStandardInfo, password: &str) -> Result<Vec<u8>> {
    let mut password_utf16 = Vec::with_capacity(password.len() * 2);
    for unit in password.encode_utf16() {
        password_utf16.extend_from_slice(&unit.to_le_bytes());
    }
    let mut input = Vec::with_capacity(info.verifier.salt.len() + password_utf16.len());
    input.extend_from_slice(&info.verifier.salt);
    input.extend_from_slice(&password_utf16);
    let mut hash = Sha1::digest(&input).to_vec();
    for round in 0..STANDARD_PASSWORD_HASH_ROUNDS {
        let mut round_input = Vec::with_capacity(4 + hash.len());
        round_input.extend_from_slice(&round.to_le_bytes());
        round_input.extend_from_slice(&hash);
        hash = Sha1::digest(&round_input).to_vec();
    }
    let mut final_input = Vec::with_capacity(hash.len() + 4);
    final_input.extend_from_slice(&hash);
    final_input.extend_from_slice(&0u32.to_le_bytes());
    let final_hash = Sha1::digest(&final_input);
    let x1 = ooxml_standard_pad_hash(&final_hash, STANDARD_X1_PAD_BYTE);
    let x2 = ooxml_standard_pad_hash(&final_hash, STANDARD_X2_PAD_BYTE);
    let mut key = Vec::with_capacity(x1.len() + x2.len());
    key.extend_from_slice(&x1);
    key.extend_from_slice(&x2);
    key.truncate(info.header.key_size / 8);
    Ok(key)
}

fn ooxml_standard_pad_hash(hash: &[u8], pad: u8) -> Vec<u8> {
    let mut buffer = [pad; STANDARD_KEY_PAD_BYTES];
    for (index, byte) in hash.iter().enumerate() {
        buffer[index] ^= byte;
    }
    Sha1::digest(buffer).to_vec()
}

fn ooxml_standard_verify_key(info: &OoxmlStandardInfo, key: &[u8]) -> Result<bool> {
    let verifier = aes_ecb_decrypt(&info.verifier.encrypted_verifier, key)?;
    let expected_hash = Sha1::digest(&verifier);
    let verifier_hash = aes_ecb_decrypt(&info.verifier.encrypted_verifier_hash, key)?;
    Ok(verifier_hash
        .get(..info.header.hash_size())
        .is_some_and(|actual| actual == expected_hash.as_slice()))
}

fn aes_cbc_decrypt(data: &[u8], key: &[u8], iv: &[u8]) -> Result<Vec<u8>> {
    if !matches!(key.len(), 16 | 24 | 32) || iv.len() != OOXML_AGILE_BLOCK_SIZE {
        return Err(DocuCoreError::InvalidInput(
            "invalid OOXML Agile AES key or IV size".to_string(),
        ));
    }
    if data.len() % OOXML_AGILE_BLOCK_SIZE != 0 {
        return Err(DocuCoreError::InvalidInput(
            "OOXML Agile AES-CBC input is not block aligned".to_string(),
        ));
    }
    let mut buffer = data.to_vec();
    let plaintext = match key.len() {
        16 => Aes128CbcDec::new_from_slices(key, iv)
            .map_err(|error| {
                DocuCoreError::InvalidInput(format!("OOXML Agile AES init failed: {error}"))
            })?
            .decrypt_padded_mut::<NoPadding>(&mut buffer)
            .map_err(|_| {
                DocuCoreError::InvalidInput("OOXML Agile AES decrypt failed".to_string())
            })?,
        24 => Aes192CbcDec::new_from_slices(key, iv)
            .map_err(|error| {
                DocuCoreError::InvalidInput(format!("OOXML Agile AES init failed: {error}"))
            })?
            .decrypt_padded_mut::<NoPadding>(&mut buffer)
            .map_err(|_| {
                DocuCoreError::InvalidInput("OOXML Agile AES decrypt failed".to_string())
            })?,
        32 => Aes256CbcDec::new_from_slices(key, iv)
            .map_err(|error| {
                DocuCoreError::InvalidInput(format!("OOXML Agile AES init failed: {error}"))
            })?
            .decrypt_padded_mut::<NoPadding>(&mut buffer)
            .map_err(|_| {
                DocuCoreError::InvalidInput("OOXML Agile AES decrypt failed".to_string())
            })?,
        _ => unreachable!(),
    };
    Ok(plaintext.to_vec())
}

fn aes_ecb_decrypt(data: &[u8], key: &[u8]) -> Result<Vec<u8>> {
    if !matches!(key.len(), 16 | 24 | 32) {
        return Err(DocuCoreError::InvalidInput(
            "invalid OOXML Standard AES key size".to_string(),
        ));
    }
    if data.len() % OOXML_AGILE_BLOCK_SIZE != 0 {
        return Err(DocuCoreError::InvalidInput(
            "OOXML Standard AES-ECB input is not block aligned".to_string(),
        ));
    }
    let mut output = data.to_vec();
    match key.len() {
        16 => {
            let cipher = Aes128::new_from_slice(key).map_err(|error| {
                DocuCoreError::InvalidInput(format!("OOXML Standard AES init failed: {error}"))
            })?;
            for block in output.chunks_exact_mut(OOXML_AGILE_BLOCK_SIZE) {
                cipher.decrypt_block(GenericArray::from_mut_slice(block));
            }
        }
        24 => {
            let cipher = Aes192::new_from_slice(key).map_err(|error| {
                DocuCoreError::InvalidInput(format!("OOXML Standard AES init failed: {error}"))
            })?;
            for block in output.chunks_exact_mut(OOXML_AGILE_BLOCK_SIZE) {
                cipher.decrypt_block(GenericArray::from_mut_slice(block));
            }
        }
        32 => {
            let cipher = Aes256::new_from_slice(key).map_err(|error| {
                DocuCoreError::InvalidInput(format!("OOXML Standard AES init failed: {error}"))
            })?;
            for block in output.chunks_exact_mut(OOXML_AGILE_BLOCK_SIZE) {
                cipher.decrypt_block(GenericArray::from_mut_slice(block));
            }
        }
        _ => unreachable!(),
    }
    Ok(output)
}

fn is_supported_ooxml_agile_hash(name: &str) -> bool {
    matches!(
        name.to_ascii_uppercase().as_str(),
        "SHA1" | "SHA256" | "SHA384" | "SHA512"
    )
}

fn ooxml_agile_hash(name: &str, data: &[u8]) -> Result<Vec<u8>> {
    Ok(match name.to_ascii_uppercase().as_str() {
        "SHA1" => Sha1::digest(data).to_vec(),
        "SHA256" => Sha256::digest(data).to_vec(),
        "SHA384" => Sha384::digest(data).to_vec(),
        "SHA512" => Sha512::digest(data).to_vec(),
        _ => {
            return Err(DocuCoreError::Unsupported(format!(
                "unsupported OOXML Agile hash algorithm {name}"
            )));
        }
    })
}

fn attr_string(node: roxmltree::Node<'_, '_>, name: &str) -> Result<String> {
    node.attribute(name).map(str::to_string).ok_or_else(|| {
        DocuCoreError::InvalidInput(format!("OOXML Agile attribute {name} is missing"))
    })
}

fn attr_usize(node: roxmltree::Node<'_, '_>, name: &str) -> Result<usize> {
    attr_string(node, name)?.parse::<usize>().map_err(|error| {
        DocuCoreError::InvalidInput(format!("OOXML Agile attribute {name} is invalid: {error}"))
    })
}

fn attr_base64(node: roxmltree::Node<'_, '_>, name: &str) -> Result<Vec<u8>> {
    STANDARD.decode(attr_string(node, name)?).map_err(|error| {
        DocuCoreError::InvalidInput(format!(
            "OOXML Agile attribute {name} is invalid base64: {error}"
        ))
    })
}

fn resize_agile_key_material(material: &[u8], target_bytes: usize) -> Vec<u8> {
    let mut result = material.to_vec();
    result.resize(target_bytes, AGILE_KEY_AND_IV_PADDING_BYTE);
    result
}

#[derive(Clone, Debug)]
enum OoxmlEncryptionInfo {
    Agile(OoxmlAgileInfo),
    Standard(OoxmlStandardInfo),
}

#[derive(Clone, Debug)]
struct OoxmlAgileInfo {
    key_data_salt: Vec<u8>,
    key_data_hash_algorithm: String,
    key_data_key_bits: usize,
    password_salt: Vec<u8>,
    password_hash_algorithm: String,
    password_key_bits: usize,
    spin_count: usize,
    encrypted_key_value: Vec<u8>,
}

#[derive(Clone, Debug)]
struct OoxmlStandardInfo {
    header: OoxmlStandardHeader,
    verifier: OoxmlStandardVerifier,
}

#[derive(Clone, Debug)]
struct OoxmlStandardHeader {
    alg_id: u32,
    alg_id_hash: u32,
    key_size: usize,
}

impl OoxmlStandardHeader {
    fn hash_size(&self) -> usize {
        20
    }
}

#[derive(Clone, Debug)]
struct OoxmlStandardVerifier {
    salt_size: usize,
    salt: Vec<u8>,
    encrypted_verifier: Vec<u8>,
    encrypted_verifier_hash: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct OoxmlAgileCipherParams {
    block_size: usize,
    key_bits: usize,
    cipher_algorithm: String,
    cipher_chaining: String,
    hash_algorithm: String,
    salt_value: Vec<u8>,
}

impl OoxmlAgileCipherParams {
    fn same_algorithm(&self, other: &Self) -> bool {
        self.block_size == other.block_size
            && self.key_bits == other.key_bits
            && self.cipher_algorithm == other.cipher_algorithm
            && self.cipher_chaining == other.cipher_chaining
            && self.hash_algorithm == other.hash_algorithm
    }
}

#[cfg(test)]
mod tests {
    use super::resize_agile_key_material;

    #[test]
    fn agile_material_is_padded_unchanged_or_truncated_to_the_requested_size() {
        let material = [0xAB, 0xCD];
        assert_eq!(
            resize_agile_key_material(&material, 4),
            [0xAB, 0xCD, 0x36, 0x36]
        );
        assert_eq!(resize_agile_key_material(&material, 2), material);
        assert_eq!(resize_agile_key_material(&material, 1), [0xAB]);
    }
}
