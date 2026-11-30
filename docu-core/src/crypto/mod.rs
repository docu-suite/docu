use std::fs::read;
use std::io::Cursor;
use std::path::Path;

mod common;
mod ooxml;
mod ppt;
mod rc4;
mod summary;
mod word;
mod xls;
mod xor;

// Office document protection/encryption data is format-specific but reuses the
// same [MS-OFFCRYPTO] method families. XLS stores encryption metadata in BIFF
// `FilePass`; Word XOR obfuscation stores the verifier in [MS-DOC]
// FibBase.lKey; Word 97+ RC4 stores metadata in the selected table stream;
// PowerPoint binary presentations store it in [MS-PPT]
// `CryptSession10Container`. This module covers the corpus-required XOR
// obfuscation, Binary Document RC4, Binary Document RC4 CryptoAPI, and OOXML
// Agile package wrapper paths:
// https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-offcrypto/

pub use ooxml::{DecryptedOoxmlPackage, OoxmlPasswordVerifier, decrypt_ooxml_package};
pub use ppt::{DecryptedPptDocument, PptPasswordVerifier, decrypt_ppt_document};
pub use word::{WordPasswordVerifier, decrypt_word95_document};
pub use xls::{
    XlsPasswordVerifier, decrypt_xls_workbook_stream, verify_xls_workbook_password,
    xls_workbook_hashcat_hash, xls_workbook_password_scheme,
};

use crate::detect::{DocuCoreError, Result};

/// Decrypt a complete file in one of the layouts supported by the suite CLI.
/// A decrypted BIFF workbook stream is not a replacement for its outer CFB.
pub fn decrypt_office_document(raw: &[u8], password: &str) -> Result<(Vec<u8>, &'static str)> {
    if let Some(package) = decrypt_ooxml_package(raw, Some(password))? {
        return Ok((package.package, "OOXML encrypted package"));
    }
    let verifier = OfficePasswordVerifier::from_bytes(raw)?;
    let scheme = verifier.password_scheme()?;
    let bytes = match verifier {
        OfficePasswordVerifier::Word(_) => decrypt_word95_document(raw, password)?,
        OfficePasswordVerifier::Ppt(_) => decrypt_ppt_document(raw, password)?,
        _ => return Err(DocuCoreError::Unsupported(
            "complete file decryption supports OOXML, Word 95 XOR, and PowerPoint RC4 CryptoAPI"
                .into(),
        )),
    };
    Ok((bytes, scheme))
}

pub enum OfficePasswordVerifier {
    Xls(XlsPasswordVerifier),
    Word(WordPasswordVerifier),
    Ppt(PptPasswordVerifier),
    Ooxml(OoxmlPasswordVerifier),
}

impl OfficePasswordVerifier {
    pub fn open(path: &Path) -> Result<Self> {
        let raw = read(path)?;
        Self::from_bytes(&raw)
    }

    pub fn from_bytes(raw: &[u8]) -> Result<Self> {
        if OoxmlPasswordVerifier::looks_encrypted(raw) {
            return Ok(Self::Ooxml(OoxmlPasswordVerifier::from_bytes(raw.to_vec())));
        }
        if let Ok(verifier) = XlsPasswordVerifier::from_bytes(raw)
            && verifier.password_scheme().is_ok()
        {
            return Ok(Self::Xls(verifier));
        }
        let mut input = cfb::CompoundFile::open(Cursor::new(raw))
            .map_err(|error| DocuCoreError::InvalidInput(format!("CFB open error: {error}")))?;
        if xls::has_xls_workbook_stream(&input) {
            return Ok(Self::Xls(XlsPasswordVerifier::from_compound(&mut input)?));
        }
        if input.is_stream("/WordDocument") {
            return Ok(Self::Word(WordPasswordVerifier::from_compound(&mut input)?));
        }
        if input.is_stream("/PowerPoint Document") && input.is_stream("/Current User") {
            return Ok(Self::Ppt(PptPasswordVerifier::from_compound(&mut input)?));
        }
        Err(DocuCoreError::InvalidInput(
            "encrypted Office stream not found".to_string(),
        ))
    }

    pub fn verify_loads(&self, password: &str) -> Result<bool> {
        match self {
            Self::Xls(verifier) => verifier.verify_loads(password),
            Self::Word(verifier) => verifier.verify_loads(password),
            Self::Ppt(verifier) => verifier.verify_loads(password),
            Self::Ooxml(verifier) => verifier.verify_loads(password),
        }
    }

    pub fn password_scheme(&self) -> Result<&'static str> {
        match self {
            Self::Xls(verifier) => verifier.password_scheme(),
            Self::Word(verifier) => verifier.password_scheme(),
            Self::Ppt(verifier) => verifier.password_scheme(),
            Self::Ooxml(verifier) => verifier.password_scheme(),
        }
    }

    pub fn hashcat_hash(&self) -> Result<Option<(u32, String)>> {
        match self {
            Self::Xls(verifier) => verifier.hashcat_hash(),
            Self::Word(verifier) => verifier.hashcat_hash(),
            Self::Ppt(verifier) => verifier.hashcat_hash(),
            Self::Ooxml(verifier) => verifier.hashcat_hash(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_encrypted_package_never_verifies_a_password() {
        let verifier = OoxmlPasswordVerifier::from_bytes(Vec::new());
        assert!(!verifier.verify_loads("example").unwrap());
    }

    #[test]
    fn office_verifier_accepts_raw_biff_xor_filepass() {
        let mut stream = Vec::new();
        stream.extend_from_slice(&0x0409u16.to_le_bytes());
        stream.extend_from_slice(&6u16.to_le_bytes());
        stream.extend_from_slice(&[0x00, 0x04, 0x00, 0x01, 0x3D, 0x11]);
        stream.extend_from_slice(&0x002Fu16.to_le_bytes());
        stream.extend_from_slice(&4u16.to_le_bytes());
        stream.extend_from_slice(&[0x59, 0xB3, 0x0A, 0x9A]);
        stream.extend_from_slice(&0x000Au16.to_le_bytes());
        stream.extend_from_slice(&0u16.to_le_bytes());

        let verifier = OfficePasswordVerifier::from_bytes(&stream).unwrap();

        assert_eq!(verifier.password_scheme().unwrap(), "XLS XOR obfuscation");
        assert!(verifier.verify_loads("VelvetSweatshop").unwrap());
        assert!(!verifier.verify_loads("infected").unwrap());
    }
}
