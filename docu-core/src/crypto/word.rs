use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::Path;

mod word95;

use super::common::{hex_bytes, read_u16_at, read_u32_at, take_array};
use super::rc4::{Rc4CryptoApiInfo, Rc4Info, parse_cryptoapi_encryption_payload};
use super::xor::{
    MAX_XOR_PASSWORD_BYTES, create_password_verifier_method1_bytes, create_xor_key_method1_bytes,
};
use crate::detect::{DocuCoreError, Result};

// [MS-DOC] FibBase fields in the WordDocument stream.
const WORD_FIB_NFIB_OFFSET: usize = 0x02;
const WORD_FIB_FLAGS_OFFSET: usize = 0x0A;
const WORD_FIB_IKEY_OFFSET: usize = 0x0E;
const WORD_FIB_WORD97_NFIB: u16 = 0x00C1;
const WORD_FIB_ENCRYPTED: u16 = 0x0100;
const WORD_FIB_WHICH_TABLE_STREAM: u16 = 0x0200;
const WORD_FIB_OBFUSCATION: u16 = 0x8000;
pub struct WordPasswordVerifier {
    encryption: WordEncryption,
}

/// Decrypt the supported Word 95 XOR layout, preserving unrelated CFB streams.
/// Only the Word 95 nFib=0x0068 layout is supported, not Word 97-2003 layouts.
pub fn decrypt_word95_document(raw: &[u8], password: &str) -> Result<Vec<u8>> {
    let mut input = cfb::CompoundFile::open(Cursor::new(raw))?;
    if ["/0Table", "/1Table", "/Data", "/Encryption"]
        .iter()
        .any(|p| input.is_stream(p))
    {
        return Err(DocuCoreError::Unsupported(
            "Word 95 auxiliary document streams".into(),
        ));
    }
    let word = super::common::read_cfb_stream(&mut input, "/WordDocument")?;
    let plain = word95::decrypt(&word, password)?;
    super::common::replace_cfb_streams(raw, vec![("/WordDocument".into(), plain)], &[])
}

impl WordPasswordVerifier {
    pub fn open(path: &Path) -> Result<Self> {
        let file = File::open(path)?;
        let mut input = cfb::CompoundFile::open(file)
            .map_err(|error| DocuCoreError::InvalidInput(format!("CFB open error: {error}")))?;
        Self::from_compound(&mut input)
    }

    pub(super) fn from_compound<R: Read + Seek>(input: &mut cfb::CompoundFile<R>) -> Result<Self> {
        Ok(Self {
            encryption: read_word_encryption(input)?,
        })
    }

    pub fn from_bytes(raw: &[u8]) -> Result<Self> {
        let mut input = cfb::CompoundFile::open(Cursor::new(raw))
            .map_err(|error| DocuCoreError::InvalidInput(format!("CFB open error: {error}")))?;
        Self::from_compound(&mut input)
    }

    pub fn verify(&self, password: &str) -> Result<bool> {
        Ok(match &self.encryption {
            WordEncryption::XorObfuscation(info) => info.verify_password(password),
            WordEncryption::Rc4(info) => info.verify_password(password),
            WordEncryption::Rc4CryptoApi(info) => info.verify_password(password),
        })
    }

    pub fn password_scheme(&self) -> Result<&'static str> {
        Ok(match &self.encryption {
            WordEncryption::XorObfuscation(info) => info.scheme_name(),
            WordEncryption::Rc4(_) => "Word 97-2003 RC4",
            WordEncryption::Rc4CryptoApi(_) => "Word 97-2003 RC4 CryptoAPI",
        })
    }

    pub fn hashcat_hash(&self) -> Result<Option<(u32, String)>> {
        Ok(match &self.encryption {
            WordEncryption::XorObfuscation(_) => None,
            WordEncryption::Rc4(info) => Some((
                9700,
                format!(
                    "$oldoffice$0*{}*{}*{}",
                    hex_bytes(&info.salt),
                    hex_bytes(&info.encrypted_verifier),
                    hex_bytes(&info.encrypted_verifier_hash)
                ),
            )),
            WordEncryption::Rc4CryptoApi(info) => {
                let typ = if info.key_size == 40 { 3 } else { 4 };
                Some((
                    9800,
                    format!(
                        "$oldoffice${typ}*{}*{}*{}",
                        hex_bytes(&info.salt),
                        hex_bytes(&info.encrypted_verifier),
                        hex_bytes(&info.encrypted_verifier_hash)
                    ),
                ))
            }
        })
    }

    pub fn verify_loads(&self, password: &str) -> Result<bool> {
        self.verify(password)
    }
}
fn read_word_encryption<R: Read + Seek>(
    input: &mut cfb::CompoundFile<R>,
) -> Result<WordEncryption> {
    // [MS-DOC] WordDocument starts with FibBase; FibBase.fEncrypted and
    // FibBase.fObfuscation determine whether encryption metadata is meaningful.
    let mut word_document = Vec::new();
    input
        .open_stream("/WordDocument")
        .map_err(|error| {
            DocuCoreError::InvalidInput(format!("CFB WordDocument stream open error: {error}"))
        })?
        .read_to_end(&mut word_document)?;
    if word_document.len() < WORD_FIB_IKEY_OFFSET + 4 {
        return Err(DocuCoreError::InvalidInput(
            "truncated WordDocument FibBase".to_string(),
        ));
    }
    let n_fib = read_u16_at(&word_document, WORD_FIB_NFIB_OFFSET)?;
    let flags = read_u16_at(&word_document, WORD_FIB_FLAGS_OFFSET)?;
    if flags & WORD_FIB_ENCRYPTED == 0 {
        return Err(DocuCoreError::InvalidInput(
            "Word document is not encrypted".to_string(),
        ));
    }
    let l_key = read_u32_at(&word_document, WORD_FIB_IKEY_OFFSET)?;
    if n_fib < WORD_FIB_WORD97_NFIB {
        return Ok(WordEncryption::XorObfuscation(WordXorObfuscationInfo {
            verifier: l_key,
            kind: WordXorObfuscationKind::Word95Fib,
        }));
    }
    if flags & WORD_FIB_OBFUSCATION != 0 {
        // [MS-DOC] FibBase.lKey stores the XOR password verifier when both
        // fEncrypted and fObfuscated are set. [MS-OFFCRYPTO] 2.3.7.4 Method 2
        // defines the verifier value.
        return Ok(WordEncryption::XorObfuscation(WordXorObfuscationInfo {
            verifier: l_key,
            kind: WordXorObfuscationKind::FibObfuscated,
        }));
    }
    let header_size = l_key as usize;
    let table_stream = if flags & WORD_FIB_WHICH_TABLE_STREAM != 0 {
        "/1Table"
    } else {
        "/0Table"
    };
    if !input.is_stream(table_stream) {
        return Err(DocuCoreError::Unsupported(format!(
            "unsupported Word encryption header: nFib=0x{n_fib:04x}, selected table stream {table_stream} is missing"
        )));
    }
    let mut table = Vec::new();
    input
        .open_stream(table_stream)
        .map_err(|error| {
            DocuCoreError::InvalidInput(format!("CFB {table_stream} stream open error: {error}"))
        })?
        .read_to_end(&mut table)?;
    parse_word_encryption_header(&table, header_size)
}
fn parse_word_encryption_header(table: &[u8], header_size: usize) -> Result<WordEncryption> {
    if table.len() < 4 {
        return Err(DocuCoreError::InvalidInput(
            "truncated Word encryption version".to_string(),
        ));
    }
    // [MS-DOC] FibBase.lKey is the encryption header size; the selected table
    // stream starts with the [MS-OFFCRYPTO] Version structure.
    if header_size != 0 && table.len() < header_size {
        return Err(DocuCoreError::InvalidInput(format!(
            "truncated Word encryption header: expected {header_size} bytes, got {}",
            table.len()
        )));
    }
    let major = read_u16_at(table, 0)?;
    let minor = read_u16_at(table, 2)?;
    if major == 1 && minor == 1 {
        return parse_word_rc4_header(&table[4..]).map(WordEncryption::Rc4);
    }
    if matches!(major, 2..=4) && minor == 2 {
        return parse_cryptoapi_encryption_payload(&table[4..], "Word")
            .map(WordEncryption::Rc4CryptoApi);
    }
    Err(DocuCoreError::Unsupported(format!(
        "unsupported Word encryption version {major}.{minor}"
    )))
}

enum WordEncryption {
    XorObfuscation(WordXorObfuscationInfo),
    Rc4(Rc4Info),
    Rc4CryptoApi(Rc4CryptoApiInfo),
}

struct WordXorObfuscationInfo {
    verifier: u32,
    kind: WordXorObfuscationKind,
}

#[derive(Clone, Copy)]
enum WordXorObfuscationKind {
    Word95Fib,
    FibObfuscated,
}

impl WordXorObfuscationInfo {
    fn scheme_name(&self) -> &'static str {
        match self.kind {
            WordXorObfuscationKind::Word95Fib => "Word 95 XOR obfuscation",
            WordXorObfuscationKind::FibObfuscated => "Word XOR obfuscation",
        }
    }

    fn verify_password(&self, password: &str) -> bool {
        word_xor_password_byte_strings(password)
            .into_iter()
            .filter_map(|bytes| create_password_verifier_method2_bytes(&bytes))
            .any(|verifier| verifier == self.verifier)
    }
}

fn create_password_verifier_method2_bytes(password: &[u8]) -> Option<u32> {
    // [MS-OFFCRYPTO] 2.3.7.4 Method 2 packs Method 1's XOR key into the high
    // word and Method 1's password verifier into the low word.
    let key_high = create_xor_key_method1_bytes(password)? as u32;
    let key_low = create_password_verifier_method1_bytes(password)? as u32;
    Some((key_high << 16) | key_low)
}

fn word_xor_password_byte_strings(password: &str) -> Vec<Vec<u8>> {
    // [MS-OFFCRYPTO] 2.3.7.4 says readers try both an ANSI byte string and a
    // low-byte/high-byte Unicode transform. Use Windows-1252 for the ANSI
    // fallback, not UTF-8; other historical ANSI codepages are not covered.
    let mut candidates = Vec::new();
    let (ansi, _, errors) = encoding_rs::WINDOWS_1252.encode(password);
    if !errors {
        candidates.push(ansi.iter().copied().take(MAX_XOR_PASSWORD_BYTES).collect());
    }
    let utf16_low_or_high: Vec<u8> = password
        .encode_utf16()
        .map(|code_unit| {
            let low = code_unit as u8;
            if low == 0 {
                (code_unit >> 8) as u8
            } else {
                low
            }
        })
        .take(MAX_XOR_PASSWORD_BYTES)
        .collect();
    if !candidates.iter().any(|bytes| bytes == &utf16_low_or_high) {
        candidates.push(utf16_low_or_high);
    }
    candidates
}

fn parse_word_rc4_header(data: &[u8]) -> Result<Rc4Info> {
    if data.len() < 48 {
        return Err(DocuCoreError::InvalidInput(
            "truncated Word RC4 encryption header".to_string(),
        ));
    }
    let mut cursor = 0usize;
    Ok(Rc4Info {
        salt: take_array::<16>(data, &mut cursor, "Word RC4 salt")?,
        encrypted_verifier: take_array::<16>(data, &mut cursor, "Word RC4 encrypted verifier")?,
        encrypted_verifier_hash: take_array::<16>(
            data,
            &mut cursor,
            "Word RC4 encrypted verifier hash",
        )?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_rc4_header_exports_oldoffice_hash() {
        let table = [
            0x01, 0x00, 0x01, 0x00, 0xF5, 0xDD, 0x11, 0xD3, 0x15, 0x33, 0x9D, 0xAC, 0x76, 0x20,
            0xC3, 0x99, 0x05, 0x02, 0x55, 0x21, 0x5B, 0x4B, 0x50, 0x58, 0xB8, 0xCE, 0x52, 0x51,
            0xC0, 0xC2, 0x90, 0xB4, 0x74, 0x54, 0x46, 0x40, 0x78, 0x69, 0x8B, 0x36, 0x0B, 0x07,
            0x00, 0x2E, 0xE1, 0xE4, 0x9C, 0xAA, 0x80, 0xDE, 0xE6, 0x0F,
        ];
        let encryption = parse_word_encryption_header(&table, 52).unwrap();
        let verifier = WordPasswordVerifier { encryption };

        assert_eq!(verifier.password_scheme().unwrap(), "Word 97-2003 RC4");
        assert_eq!(
            verifier.hashcat_hash().unwrap(),
            Some((
                9700,
                "$oldoffice$0*f5dd11d315339dac7620c39905025521*5b4b5058b8ce5251c0c290b474544640*78698b360b07002ee1e49caa80dee60f".to_string()
            ))
        );
        assert!(!verifier.verify("VelvetSweatshop").unwrap());
    }

    #[test]
    fn word95_method2_verifier_matches_xor_password() {
        let info = WordXorObfuscationInfo {
            verifier: 0x9254_8DA9,
            kind: WordXorObfuscationKind::Word95Fib,
        };

        assert_eq!(info.scheme_name(), "Word 95 XOR obfuscation");
        assert!(info.verify_password("infected"));
        assert!(!info.verify_password("password"));
        assert_eq!(
            create_password_verifier_method2_bytes(b"infected"),
            Some(0x9254_8DA9)
        );
    }

    #[test]
    fn word_fobfuscated_method2_verifier_matches_public_openwall_sample() {
        let info = WordXorObfuscationInfo {
            verifier: 0xCABE_F705,
            kind: WordXorObfuscationKind::FibObfuscated,
        };

        assert_eq!(info.scheme_name(), "Word XOR obfuscation");
        assert!(info.verify_password("myhovercraftisfullofeels"));
        assert!(info.verify_password("myhovercraftisf"));
        assert!(!info.verify_password("password"));
        assert_eq!(
            create_password_verifier_method2_bytes(b"myhovercraftisf"),
            Some(0xCABE_F705)
        );
    }
}
