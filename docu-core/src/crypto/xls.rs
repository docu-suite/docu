use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::Path;

use crate::biff::{
    RECORD_BOF_BIFF5_OR_8 as RECORD_BOF, RECORD_BOUND_SHEET8, RECORD_FILE_LOCK, RECORD_FILE_PASS,
    RECORD_INTERFACE_HDR, RECORD_RRD_HEAD, RECORD_RRD_INFO, RECORD_USR_EXCL,
    has_biff_workbook_stream, is_biff_bof_record, looks_like_biff_workbook_stream,
    looks_like_raw_biff_workbook, read_biff_workbook_stream,
};
use crate::detect::{DocuCoreError, Result};

use super::common::{hex_bytes, read_u16_at, take_array};
use super::rc4::{Rc4CryptoApiInfo, Rc4Info, parse_cryptoapi_encryption_payload};
use super::xor::{XorObfuscationInfo, decrypt_xor_data};

// [MS-OFFCRYPTO] Binary Document RC4 derives a new key every 1024 bytes.
const XLS_RC4_BLOCK_SIZE: usize = 1024;
pub fn decrypt_xls_workbook_stream(stream: &[u8], password: &str) -> Result<Vec<u8>> {
    match parse_file_pass(find_file_pass(stream)?)? {
        XlsFilePass::Xor(info) => decrypt_xor_workbook_stream(stream, password, &info),
        XlsFilePass::Rc4(info) => decrypt_rc4_workbook_stream(stream, password, &info),
        XlsFilePass::Rc4CryptoApi(info) => {
            decrypt_rc4_cryptoapi_workbook_stream(stream, password, &info)
        }
    }
}

pub fn verify_xls_workbook_password(stream: &[u8], password: &str) -> Result<bool> {
    Ok(match parse_file_pass(find_file_pass(stream)?)? {
        XlsFilePass::Xor(info) => info.verify_password(password),
        XlsFilePass::Rc4(info) => info.verify_password(password),
        XlsFilePass::Rc4CryptoApi(info) => info.verify_password(password),
    })
}

pub fn xls_workbook_password_scheme(stream: &[u8]) -> Result<&'static str> {
    Ok(match parse_file_pass(find_file_pass(stream)?)? {
        XlsFilePass::Xor(_) => "XLS XOR obfuscation",
        XlsFilePass::Rc4(_) => "XLS BIFF8 RC4",
        XlsFilePass::Rc4CryptoApi(_) => "XLS BIFF8 RC4 CryptoAPI",
    })
}

pub fn xls_workbook_hashcat_hash(stream: &[u8]) -> Result<Option<(u32, String)>> {
    let (data, data_end) = find_file_pass_record(stream)?;
    Ok(match parse_file_pass(data)? {
        XlsFilePass::Xor(_) => None,
        XlsFilePass::Rc4(info) => Some((
            9700,
            format!(
                "$oldoffice$0*{}*{}*{}",
                hex_bytes(&info.salt),
                hex_bytes(&info.encrypted_verifier),
                hex_bytes(&info.encrypted_verifier_hash)
            ),
        )),
        XlsFilePass::Rc4CryptoApi(info) => {
            let typ = if info.key_size == 40 { 3 } else { 4 };
            let mut hash = format!(
                "$oldoffice${typ}*{}*{}*{}",
                hex_bytes(&info.salt),
                hex_bytes(&info.encrypted_verifier),
                hex_bytes(&info.encrypted_verifier_hash)
            );
            if typ == 3 && data_end < XLS_RC4_BLOCK_SIZE {
                let second_block_start = XLS_RC4_BLOCK_SIZE;
                let second_block_end = second_block_start + 32;
                if stream.len() < second_block_end {
                    return Err(DocuCoreError::InvalidInput(
                        "XLS CryptoAPI 40-bit hashcat export needs second encrypted block bytes"
                            .to_string(),
                    ));
                }
                hash.push('*');
                hash.push_str(&hex_bytes(&stream[second_block_start..second_block_end]));
            }
            Some((9800, hash))
        }
    })
}
pub struct XlsPasswordVerifier {
    direct_stream: Vec<u8>,
}

impl XlsPasswordVerifier {
    pub fn open(path: &Path) -> Result<Self> {
        let file = File::open(path)?;
        let mut input = cfb::CompoundFile::open(file)
            .map_err(|error| DocuCoreError::InvalidInput(format!("CFB open error: {error}")))?;
        Self::from_compound(&mut input)
    }

    pub(super) fn from_compound<R: Read + Seek>(input: &mut cfb::CompoundFile<R>) -> Result<Self> {
        Ok(Self {
            direct_stream: read_biff_workbook_stream(input)?,
        })
    }

    pub fn from_bytes(raw: &[u8]) -> Result<Self> {
        if looks_like_raw_biff_workbook(raw) && find_file_pass(raw).is_ok() {
            return Ok(Self {
                direct_stream: raw.to_vec(),
            });
        }
        let mut input = cfb::CompoundFile::open(Cursor::new(raw))
            .map_err(|error| DocuCoreError::InvalidInput(format!("CFB open error: {error}")))?;
        Self::from_compound(&mut input)
    }

    pub fn from_workbook_stream(direct_stream: Vec<u8>) -> Self {
        Self { direct_stream }
    }

    pub fn verify(&self, password: &str) -> Result<bool> {
        verify_xls_workbook_password(&self.direct_stream, password)
    }

    pub fn password_scheme(&self) -> Result<&'static str> {
        xls_workbook_password_scheme(&self.direct_stream)
    }

    pub fn hashcat_hash(&self) -> Result<Option<(u32, String)>> {
        xls_workbook_hashcat_hash(&self.direct_stream)
    }

    pub fn decrypt(&self, password: &str) -> Result<Vec<u8>> {
        decrypt_xls_workbook_stream(&self.direct_stream, password)
    }

    pub fn verify_loads(&self, password: &str) -> Result<bool> {
        if !self.verify(password)? {
            return Ok(false);
        }
        let decrypted = self.decrypt(password)?;
        Ok(looks_like_biff_workbook_stream(&decrypted))
    }
}
pub(super) fn has_xls_workbook_stream<R: Read + Seek>(input: &cfb::CompoundFile<R>) -> bool {
    has_biff_workbook_stream(input)
}

fn find_file_pass(stream: &[u8]) -> Result<&[u8]> {
    find_file_pass_record(stream).map(|(data, _)| data)
}

fn find_file_pass_record(stream: &[u8]) -> Result<(&[u8], usize)> {
    let mut position = 0usize;
    while position + 4 <= stream.len() {
        let record_type = read_u16_at(stream, position)?;
        let record_len = read_u16_at(stream, position + 2)? as usize;
        let data_start = position + 4;
        let data_end = checked_record_end(stream, record_type, data_start, record_len)?;
        if record_type == RECORD_FILE_PASS {
            return Ok((&stream[data_start..data_end], data_end));
        }
        position = data_end;
    }
    Err(DocuCoreError::InvalidInput(
        "XLS FilePass record not found".to_string(),
    ))
}

fn decrypt_xor_workbook_stream(
    stream: &[u8],
    password: &str,
    info: &XorObfuscationInfo,
) -> Result<Vec<u8>> {
    if !info.verify_password(password) {
        return Err(DocuCoreError::InvalidInput(
            "invalid XLS password for XOR obfuscation".to_string(),
        ));
    }

    let mut decrypted = Vec::with_capacity(stream.len());
    let has_bound_sheet_offsets = stream.starts_with(&RECORD_BOF.to_le_bytes());
    let biff4_workbook =
        stream.starts_with(&[0x09, 0x04]) && stream.get(6..8) == Some(&[0x00, 0x01]);
    let mut section_start = 0;
    let mut position = 0usize;
    while position + 4 <= stream.len() {
        let record_type = read_u16_at(stream, position)?;
        let record_len = read_u16_at(stream, position + 2)? as usize;
        let data_start = position + 4;
        let data_end = checked_record_end(stream, record_type, data_start, record_len)?;

        // special case: BIFF4W XOR positions restart at each embedded sheet's
        // SHEETHDR, including its body, unlike BIFF5/8 BoundSheet8 offsets.
        // Format structure: https://www.openoffice.org/sc/excelfileformat.pdf sections 4.19.1, 10.1.1.
        // Verified against all 16 sheet boundaries and names.
        // sha256: 13d7a509463aa86ec67e509d4a01ccfe5a93731d324338d688d6775780d9b25c
        if biff4_workbook && record_type == crate::biff::RECORD_SHEET_HDR {
            section_start = position;
        }

        if record_type == RECORD_FILE_PASS {
            decrypted.extend_from_slice(&[0, 0, stream[position + 2], stream[position + 3]]);
            decrypted.extend(std::iter::repeat_n(0, record_len));
        } else {
            decrypted.extend_from_slice(&stream[position..data_start]);
            if record_len == 0 || is_xor_plain_record(record_type) {
                decrypted.extend_from_slice(&stream[data_start..data_end]);
            } else if record_type == RECORD_BOUND_SHEET8 && has_bound_sheet_offsets {
                let clear_len = record_len.min(4);
                let clear_end = data_start + clear_len;
                decrypted.extend_from_slice(&stream[data_start..clear_end]);
                let xor_index = ((data_start + record_len + clear_len) % 16) as u8;
                decrypt_xor_data(
                    password,
                    &stream[clear_end..data_end],
                    xor_index,
                    &mut decrypted,
                )?;
            } else {
                let xor_index = ((data_start - section_start + record_len) % 16) as u8;
                decrypt_xor_data(
                    password,
                    &stream[data_start..data_end],
                    xor_index,
                    &mut decrypted,
                )?;
            }
        }

        position = data_end;
    }
    Ok(decrypted)
}

fn decrypt_rc4_cryptoapi_workbook_stream(
    stream: &[u8],
    password: &str,
    crypto: &Rc4CryptoApiInfo,
) -> Result<Vec<u8>> {
    decrypt_rc4_like_workbook_stream(
        stream,
        password,
        |password| crypto.verify_password(password),
        |password, encrypted| crypto.decrypt_stream(password, encrypted, XLS_RC4_BLOCK_SIZE),
        "invalid XLS password for RC4 CryptoAPI encryption",
    )
}

fn decrypt_rc4_workbook_stream(stream: &[u8], password: &str, rc4: &Rc4Info) -> Result<Vec<u8>> {
    decrypt_rc4_like_workbook_stream(
        stream,
        password,
        |password| rc4.verify_password(password),
        |password, encrypted| rc4.decrypt_stream(password, encrypted, XLS_RC4_BLOCK_SIZE),
        "invalid XLS password for RC4 encryption",
    )
}

fn decrypt_rc4_like_workbook_stream(
    stream: &[u8],
    password: &str,
    verify_password: impl FnOnce(&str) -> bool,
    decrypt_stream: impl FnOnce(&str, &[u8]) -> Vec<u8>,
    invalid_password_message: &str,
) -> Result<Vec<u8>> {
    let mut encrypted = vec![0u8; stream.len()];
    let mut overrides = vec![None; stream.len()];
    let mut position = 0usize;

    while position + 4 <= stream.len() {
        let record_type = read_u16_at(stream, position)?;
        let record_len = read_u16_at(stream, position + 2)? as usize;
        let data_start = position + 4;
        let data_end = checked_record_end(stream, record_type, data_start, record_len)?;

        match record_type {
            RECORD_FILE_PASS => {
                overrides[position] = Some(0);
                overrides[position + 1] = Some(0);
                overrides[position + 2] = Some(stream[position + 2]);
                overrides[position + 3] = Some(stream[position + 3]);
                for item in overrides.iter_mut().take(data_end).skip(data_start) {
                    *item = Some(0);
                }
            }
            RECORD_BOF | RECORD_INTERFACE_HDR | RECORD_RRD_HEAD | RECORD_USR_EXCL
            | RECORD_FILE_LOCK | RECORD_RRD_INFO => {
                override_original(stream, &mut overrides, position, data_end);
            }
            RECORD_BOUND_SHEET8 => {
                let clear_end = data_start + record_len.min(4);
                override_original(stream, &mut overrides, position, clear_end);
                if clear_end < data_end {
                    encrypted[clear_end..data_end].copy_from_slice(&stream[clear_end..data_end]);
                }
            }
            _ => {
                override_original(stream, &mut overrides, position, data_start);
                encrypted[data_start..data_end].copy_from_slice(&stream[data_start..data_end]);
            }
        }

        position = data_end;
    }

    if !verify_password(password) {
        return Err(DocuCoreError::InvalidInput(
            invalid_password_message.to_string(),
        ));
    }

    let mut decrypted = decrypt_stream(password, &encrypted);
    for (index, value) in overrides.into_iter().enumerate() {
        if let Some(value) = value {
            decrypted[index] = value;
        }
    }
    Ok(decrypted)
}

fn checked_record_end(
    stream: &[u8],
    record_type: u16,
    data_start: usize,
    record_len: usize,
) -> Result<usize> {
    let data_end = data_start
        .checked_add(record_len)
        .ok_or_else(|| DocuCoreError::InvalidInput("BIFF record length overflow".to_string()))?;
    if data_end > stream.len() {
        return Err(DocuCoreError::InvalidInput(format!(
            "BIFF record 0x{record_type:04X} extends past workbook stream"
        )));
    }
    Ok(data_end)
}

fn override_original(stream: &[u8], overrides: &mut [Option<u8>], start: usize, end: usize) {
    for index in start..end {
        overrides[index] = Some(stream[index]);
    }
}

fn is_xor_plain_record(record_type: u16) -> bool {
    // [MS-OFFCRYPTO] XOR obfuscation leaves selected BIFF records unencrypted.
    is_biff_bof_record(record_type)
        || matches!(
            record_type,
            RECORD_FILE_PASS
                | RECORD_INTERFACE_HDR
                | RECORD_RRD_HEAD
                | RECORD_USR_EXCL
                | RECORD_FILE_LOCK
                | RECORD_RRD_INFO
        )
}

enum XlsFilePass {
    Xor(XorObfuscationInfo),
    Rc4(Rc4Info),
    Rc4CryptoApi(Rc4CryptoApiInfo),
}

fn parse_file_pass(data: &[u8]) -> Result<XlsFilePass> {
    if data.len() < 2 {
        return Err(DocuCoreError::InvalidInput(
            "truncated XLS FilePass record".to_string(),
        ));
    }
    if data.len() == 4 {
        return parse_four_byte_xor_file_pass(data).map(XlsFilePass::Xor);
    }
    // [MS-XLS] FilePass begins with wEncryptionType: 0=XOR, 1=RC4 family.
    let encryption_type = read_u16_at(data, 0)?;
    if encryption_type == 0 {
        return parse_xor_file_pass(data).map(XlsFilePass::Xor);
    }
    if encryption_type != 1 {
        return Err(DocuCoreError::Unsupported(format!(
            "unsupported XLS FilePass encryption type 0x{encryption_type:04X}"
        )));
    }
    let major = read_u16_at(data, 2)?;
    let minor = read_u16_at(data, 4)?;
    if major == 1 && minor == 1 {
        return parse_rc4_file_pass(data).map(XlsFilePass::Rc4);
    }

    parse_cryptoapi_file_pass(data).map(XlsFilePass::Rc4CryptoApi)
}

fn parse_four_byte_xor_file_pass(data: &[u8]) -> Result<XorObfuscationInfo> {
    // [MS-XLS] 2.4.117 documents the BIFF8 FilePass shape with
    // `wEncryptionType`. BIFF5 workbooks in the wild can store only the
    // password verifier words. Treat a 4-byte FilePass as XOR obfuscation rather
    // than interpreting the first verifier word as an unsupported encryption
    // type.
    Ok(XorObfuscationInfo {
        key: read_u16_at(data, 0)?,
        verifier: read_u16_at(data, 2)?,
    })
}

fn parse_xor_file_pass(data: &[u8]) -> Result<XorObfuscationInfo> {
    if data.len() < 6 {
        return Err(DocuCoreError::InvalidInput(
            "truncated XLS XOR FilePass record".to_string(),
        ));
    }
    Ok(XorObfuscationInfo {
        // [MS-OFFCRYPTO] XOR FilePass stores key and verifier after type.
        key: read_u16_at(data, 2)?,
        verifier: read_u16_at(data, 4)?,
    })
}

fn parse_rc4_file_pass(data: &[u8]) -> Result<Rc4Info> {
    if data.len() < 54 {
        return Err(DocuCoreError::InvalidInput(
            "truncated XLS RC4 FilePass record".to_string(),
        ));
    }

    // MS-OFFCRYPTO Binary Document RC4 Encryption stores the 1.1 version pair
    // followed by salt, encrypted verifier, and encrypted verifier hash.
    let mut cursor = 6usize;
    Ok(Rc4Info {
        salt: take_array::<16>(data, &mut cursor, "RC4 salt")?,
        encrypted_verifier: take_array::<16>(data, &mut cursor, "RC4 encrypted verifier")?,
        encrypted_verifier_hash: take_array::<16>(
            data,
            &mut cursor,
            "RC4 encrypted verifier hash",
        )?,
    })
}

fn parse_cryptoapi_file_pass(data: &[u8]) -> Result<Rc4CryptoApiInfo> {
    if data.len() < 14 {
        return Err(DocuCoreError::InvalidInput(
            "truncated XLS RC4 encryption header".to_string(),
        ));
    }

    // [MS-OFFCRYPTO] CryptoAPI FilePass stores VersionMajor/VersionMinor.
    let major = read_u16_at(data, 2)?;
    let minor = read_u16_at(data, 4)?;
    if !(matches!(major, 2..=4) && minor == 2) {
        return Err(DocuCoreError::Unsupported(format!(
            "unsupported XLS RC4 encryption version {major}.{minor}"
        )));
    }

    parse_cryptoapi_encryption_payload(&data[6..], "XLS")
}

#[cfg(test)]
mod tests {
    use super::super::xor::{create_password_verifier_method1, create_xor_key_method1};
    use super::*;

    #[test]
    fn four_byte_filepass_is_xor_obfuscation() {
        let parsed = parse_file_pass(&[0x59, 0xB3, 0x0A, 0x9A]).unwrap();
        let XlsFilePass::Xor(info) = parsed else {
            panic!("expected XOR FilePass");
        };

        assert_eq!(info.key, 0xB359);
        assert_eq!(info.verifier, 0x9A0A);
    }

    #[test]
    fn xor_decryption_neutralizes_filepass_record() {
        let password = "VelvetSweatshop";
        let info = XorObfuscationInfo {
            key: create_xor_key_method1(password).unwrap(),
            verifier: create_password_verifier_method1(password).unwrap(),
        };
        let mut stream = Vec::new();
        stream.extend_from_slice(&RECORD_BOF.to_le_bytes());
        stream.extend_from_slice(&8u16.to_le_bytes());
        stream.extend_from_slice(&[0, 5, 5, 0, 0x0A, 0x54, 0xCD, 0x07]);
        stream.extend_from_slice(&RECORD_FILE_PASS.to_le_bytes());
        stream.extend_from_slice(&4u16.to_le_bytes());
        stream.extend_from_slice(&info.key.to_le_bytes());
        stream.extend_from_slice(&info.verifier.to_le_bytes());

        let decrypted = decrypt_xor_workbook_stream(&stream, password, &info).unwrap();

        assert_eq!(&decrypted[12..16], &[0x00, 0x00, 0x04, 0x00]);
        assert_eq!(&decrypted[16..20], &[0x00, 0x00, 0x00, 0x00]);
    }
}
