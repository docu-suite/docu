use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::Path;

mod pictures;

use super::common::{hex_bytes, read_u16_at, read_u32_at, write_u32_at};
use super::rc4::{Rc4CryptoApiInfo, parse_cryptoapi_encryption_payload};
use crate::detect::{DocuCoreError, Result};

// [MS-PPT] 2.3 record types used to locate `CryptSession10Container`.
const PPT_RECORD_USER_EDIT_ATOM: u16 = 0x0FF5;
const PPT_RECORD_PERSIST_DIRECTORY_ATOM: u16 = 0x1772;
const PPT_RECORD_CRYPT_SESSION10_CONTAINER: u16 = 0x2F14;
const PPT_CURRENT_USER_HEADER_ENCRYPTED: u32 = 0xF3D1_C4DF;
const PPT_CURRENT_USER_HEADER_UNENCRYPTED: u32 = 0xE391_C05F;
const PPT_CURRENT_USER_OFFSET_TO_CURRENT_EDIT: usize = 8;
const PPT_CURRENT_USER_HEADER_TOKEN_STREAM_OFFSET: usize = 12;
const PPT_RECORD_HEADER_SIZE: usize = 8;
const PPT_USER_EDIT_OFFSET_PERSIST_DIRECTORY: usize = 12;
const PPT_USER_EDIT_ENCRYPT_SESSION_PERSIST_ID_REF: usize = 28;
const PPT_USER_EDIT_ENCRYPT_SESSION_PERSIST_ID_STREAM_OFFSET: usize =
    PPT_RECORD_HEADER_SIZE + PPT_USER_EDIT_ENCRYPT_SESSION_PERSIST_ID_REF;
#[derive(Clone, Debug)]
pub struct DecryptedPptDocument {
    pub current_user_stream: Vec<u8>,
    pub document_stream: Vec<u8>,
    pub pictures_stream: Option<Vec<u8>>,
    pub password: String,
    pub decrypted_persist_objects: usize,
}
pub struct PptPasswordVerifier {
    encryption: Rc4CryptoApiInfo,
    current_user_stream: Vec<u8>,
    document_stream: Vec<u8>,
    pictures_stream: Option<Vec<u8>>,
    persist_objects: Vec<PptPersistObject>,
    user_edit_offset: usize,
    persist_directory_offset: usize,
    encryption_persist_id: u32,
}

/// Return a complete decrypted CFB, including Pictures and encrypted properties.
/// Unsupported picture/property layouts fail without returning a partial file.
pub fn decrypt_ppt_document(raw: &[u8], password: &str) -> Result<Vec<u8>> {
    let mut input = cfb::CompoundFile::open(Cursor::new(raw))?;
    let verifier = PptPasswordVerifier::from_compound(&mut input)?;
    let changes = verifier.decrypt_streams(&mut input, password)?;
    super::common::replace_cfb_streams(raw, changes, &["/EncryptedSummary"])
}

impl PptPasswordVerifier {
    pub fn open(path: &Path) -> Result<Self> {
        let mut input = cfb::CompoundFile::open(File::open(path)?)?;
        Self::from_compound(&mut input)
    }

    pub fn from_bytes(raw: &[u8]) -> Result<Self> {
        let mut input = cfb::CompoundFile::open(Cursor::new(raw))?;
        Self::from_compound(&mut input)
    }

    pub fn hashcat_hash(&self) -> Result<Option<(u32, String)>> {
        let typ = if self.encryption.key_size == 40 { 3 } else { 4 };
        Ok(Some((
            9800,
            format!(
                "$oldoffice${typ}*{}*{}*{}",
                hex_bytes(&self.encryption.salt),
                hex_bytes(&self.encryption.encrypted_verifier),
                hex_bytes(&self.encryption.encrypted_verifier_hash)
            ),
        )))
    }

    pub fn verify_loads(&self, password: &str) -> Result<bool> {
        self.verify(password)
    }

    pub(crate) fn decrypt_streams<R: Read + Seek>(
        &self,
        input: &mut cfb::CompoundFile<R>,
        password: &str,
    ) -> Result<Vec<(String, Vec<u8>)>> {
        let doc = self.decrypt_document(password)?;
        let mut result = vec![
            ("/Current User".into(), doc.current_user_stream),
            ("/PowerPoint Document".into(), doc.document_stream),
        ];
        if let Some(pictures) = doc.pictures_stream {
            result.push(("/Pictures".into(), pictures));
        }
        if input.is_stream("/EncryptedSummary") {
            result.extend(super::summary::decrypt(
                &super::common::read_cfb_stream(input, "/EncryptedSummary")?,
                &self.encryption,
                password,
            )?);
        }
        Ok(result)
    }

    pub(super) fn from_compound<R: Read + Seek>(input: &mut cfb::CompoundFile<R>) -> Result<Self> {
        let encryption = read_ppt_encryption(input)?;
        Ok(Self {
            pictures_stream: if input.is_stream("/Pictures") {
                Some(super::common::read_cfb_stream(input, "/Pictures")?)
            } else {
                None
            },
            current_user_stream: encryption.current_user_stream,
            document_stream: encryption.document_stream,
            persist_objects: encryption.persist_objects,
            encryption: encryption.info,
            user_edit_offset: encryption.user_edit_offset,
            persist_directory_offset: encryption.persist_directory_offset,
            encryption_persist_id: encryption.encryption_persist_id,
        })
    }

    pub fn verify(&self, password: &str) -> Result<bool> {
        Ok(self.encryption.verify_password(password))
    }

    pub fn password_scheme(&self) -> Result<&'static str> {
        Ok("PowerPoint 97-2003 RC4 CryptoAPI")
    }

    pub fn decrypt_document(&self, password: &str) -> Result<DecryptedPptDocument> {
        if !self.verify(password)? {
            return Err(DocuCoreError::InvalidInput("incorrect password".into()));
        }
        let mut current_user = self.current_user_stream.clone();
        let mut decrypted = self.document_stream.clone();

        // [MS-PPT] CurrentUserAtom.headerToken 0xE391C05F marks a presentation
        // that SHOULD NOT be interpreted as encrypted after decryption.
        write_u32_at(
            &mut current_user,
            PPT_CURRENT_USER_HEADER_TOKEN_STREAM_OFFSET,
            PPT_CURRENT_USER_HEADER_UNENCRYPTED,
        )?;

        self.clear_user_edit_encryption_reference(&mut decrypted)?;
        self.clear_persist_directory_encryption_reference(&mut decrypted)?;

        let mut objects = self.persist_objects.clone();
        let mut count = 0;
        objects.sort_by_key(|object| object.offset);
        for (index, object) in objects.iter().enumerate() {
            let next_offset = objects.get(index + 1).map(|next| next.offset);
            if object
                .offset
                .checked_add(PPT_RECORD_HEADER_SIZE)
                .is_none_or(|end| end > self.document_stream.len())
            {
                return Err(DocuCoreError::InvalidInput(
                    "truncated PowerPoint persist object header".to_string(),
                ));
            }
            if object.persist_id == self.encryption_persist_id {
                let len = ppt_record_total_len(&self.document_stream, object.offset)?;
                decrypted[object.offset..object.offset + len].fill(0);
                continue;
            }
            let end = self.encrypted_persist_object_end(password, object, next_offset)?;
            // [MS-PPT] 2.3.7: each persist ID derives its own key. Decrypt the
            // header first, then exactly that record; gaps are not cipher data.
            let plain = self.encryption.decrypt_block(
                password,
                &self.document_stream[object.offset..end],
                object.persist_id,
            );
            decrypted[object.offset..end].copy_from_slice(&plain);
            count += 1;
        }
        Ok(DecryptedPptDocument {
            current_user_stream: current_user,
            document_stream: decrypted,
            pictures_stream: self
                .pictures_stream
                .as_deref()
                .map(|bytes| pictures::decrypt(bytes, &self.encryption, password))
                .transpose()?,
            password: password.to_string(),
            decrypted_persist_objects: count,
        })
    }

    fn clear_user_edit_encryption_reference(&self, stream: &mut [u8]) -> Result<()> {
        let record_type = read_u16_at(stream, self.user_edit_offset + 2)?;
        if record_type != PPT_RECORD_USER_EDIT_ATOM {
            return Err(DocuCoreError::InvalidInput(format!(
                "PowerPoint UserEditAtom rewrite found record 0x{record_type:04X}"
            )));
        }
        let record_len = read_u32_at(stream, self.user_edit_offset + 4)?;
        if record_len != 32 {
            return Err(DocuCoreError::InvalidInput(
                "truncated PowerPoint UserEditAtom encryption reference".to_string(),
            ));
        }
        write_u32_at(stream, self.user_edit_offset + 4, record_len - 4)?;
        write_u32_at(
            stream,
            self.user_edit_offset + PPT_USER_EDIT_ENCRYPT_SESSION_PERSIST_ID_STREAM_OFFSET,
            0,
        )
    }

    fn clear_persist_directory_encryption_reference(&self, stream: &mut [u8]) -> Result<()> {
        let record_type = read_u16_at(stream, self.persist_directory_offset + 2)?;
        if record_type != PPT_RECORD_PERSIST_DIRECTORY_ATOM {
            return Err(DocuCoreError::InvalidInput(format!(
                "PowerPoint PersistDirectoryAtom rewrite found record 0x{record_type:04X}"
            )));
        }
        let original_len = ppt_record_total_len(stream, self.persist_directory_offset)?;
        let mut entries = Vec::new();
        let mut objects = self
            .persist_objects
            .iter()
            .filter(|o| o.persist_id != self.encryption_persist_id)
            .peekable();
        while let Some(first) = objects.next() {
            let mut offsets = vec![first.offset as u32];
            while offsets.len() < 4095
                && objects
                    .peek()
                    .is_some_and(|o| o.persist_id == first.persist_id + offsets.len() as u32)
            {
                offsets.push(objects.next().unwrap().offset as u32);
            }
            entries.extend_from_slice(
                &(first.persist_id | ((offsets.len() as u32) << 20)).to_le_bytes(),
            );
            for offset in offsets {
                entries.extend_from_slice(&offset.to_le_bytes());
            }
        }
        let start = self.persist_directory_offset + 8;
        if entries.len() > original_len - 8 {
            return Err(DocuCoreError::InvalidInput(
                "persist directory rewrite grew unexpectedly".into(),
            ));
        }
        stream[start..self.persist_directory_offset + original_len].fill(0);
        stream[start..start + entries.len()].copy_from_slice(&entries);
        write_u32_at(
            stream,
            self.persist_directory_offset + 4,
            entries.len() as u32,
        )
    }

    fn encrypted_persist_object_end(
        &self,
        password: &str,
        object: &PptPersistObject,
        next_offset: Option<usize>,
    ) -> Result<usize> {
        let plain_header = self.encryption.decrypt_block(
            password,
            &self.document_stream[object.offset..object.offset + PPT_RECORD_HEADER_SIZE],
            object.persist_id,
        );
        let record_len = read_u32_at(&plain_header, 4)? as usize;
        let end = object
            .offset
            .checked_add(PPT_RECORD_HEADER_SIZE)
            .and_then(|value| value.checked_add(record_len))
            .filter(|end| *end <= self.document_stream.len())
            .ok_or_else(|| {
                DocuCoreError::InvalidInput(
                    "truncated encrypted PowerPoint persist object".to_string(),
                )
            })?;
        if next_offset.is_some_and(|next| end > next) {
            return Err(DocuCoreError::InvalidInput(
                "overlapping encrypted persist objects".into(),
            ));
        }
        for plain_offset in [self.user_edit_offset, self.persist_directory_offset] {
            if plain_offset >= object.offset && plain_offset < end {
                return Err(DocuCoreError::InvalidInput(
                    "encrypted persist overlaps an edit/directory record".into(),
                ));
            }
        }
        Ok(end)
    }
}
struct PptEncryption {
    info: Rc4CryptoApiInfo,
    current_user_stream: Vec<u8>,
    document_stream: Vec<u8>,
    persist_objects: Vec<PptPersistObject>,
    user_edit_offset: usize,
    persist_directory_offset: usize,
    encryption_persist_id: u32,
}

#[derive(Clone, Copy, Debug)]
struct PptPersistObject {
    persist_id: u32,
    offset: usize,
}

fn read_ppt_encryption<R: Read + Seek>(input: &mut cfb::CompoundFile<R>) -> Result<PptEncryption> {
    // [MS-PPT] encrypted presentations leave the Current User stream and
    // selected edit records unencrypted. CurrentUserAtom.offsetToCurrentEdit
    // points to the latest UserEditAtom in the PowerPoint Document stream.
    let current_user = super::common::read_cfb_stream(input, "/Current User")?;
    let current_user_data = ppt_record_data(&current_user, 0, "CurrentUserAtom")?;
    let header_token = read_u32_at(current_user_data, 4)?;
    let user_edit_offset =
        read_u32_at(current_user_data, PPT_CURRENT_USER_OFFSET_TO_CURRENT_EDIT)? as usize;

    let document = super::common::read_cfb_stream(input, "/PowerPoint Document")?;
    let user_edit = ppt_record_data(&document, user_edit_offset, "UserEditAtom")?;
    let user_edit_type = read_u16_at(&document, user_edit_offset + 2)?;
    if user_edit_type != PPT_RECORD_USER_EDIT_ATOM {
        return Err(DocuCoreError::InvalidInput(format!(
            "PowerPoint CurrentUserAtom points to record 0x{user_edit_type:04X}, expected UserEditAtom"
        )));
    }
    let persist_directory_offset =
        read_u32_at(user_edit, PPT_USER_EDIT_OFFSET_PERSIST_DIRECTORY)? as usize;
    let encryption_persist_id =
        read_u32_at(user_edit, PPT_USER_EDIT_ENCRYPT_SESSION_PERSIST_ID_REF)?;
    if encryption_persist_id == 0 {
        return Err(DocuCoreError::InvalidInput(
            "PowerPoint UserEditAtom has no encryption session persist id".to_string(),
        ));
    }
    if header_token != PPT_CURRENT_USER_HEADER_ENCRYPTED {
        // special case: some WPS-authored binary presentations keep an
        // unencrypted CurrentUserAtom header token but still use the encrypted
        // UserEditAtom shape where recLen includes encryptSessionPersistIdRef.
        // sha256: 3c465729e75c3c644ad1c1e4fe621314fda5e3204b900a04c6f39af42777bc05
        if header_token != PPT_CURRENT_USER_HEADER_UNENCRYPTED {
            return Err(DocuCoreError::InvalidInput(format!(
                "PowerPoint CurrentUserAtom has unexpected header token 0x{header_token:08X}"
            )));
        }
    }
    let persist_objects = ppt_persist_object_offsets(&document, persist_directory_offset)?;
    let encryption_offset = persist_objects
        .iter()
        .find(|object| object.persist_id == encryption_persist_id)
        .map(|object| object.offset)
        .ok_or_else(|| {
            DocuCoreError::InvalidInput(format!(
                "PowerPoint persist id {encryption_persist_id} not found"
            ))
        })?;
    let record_type = read_u16_at(&document, encryption_offset + 2)?;
    if record_type != PPT_RECORD_CRYPT_SESSION10_CONTAINER {
        return Err(DocuCoreError::InvalidInput(format!(
            "PowerPoint encryption persist object is record 0x{record_type:04X}, expected CryptSession10Container"
        )));
    }
    let crypt_session = ppt_record_data(&document, encryption_offset, "CryptSession10Container")?;
    Ok(PptEncryption {
        info: parse_ppt_crypt_session10_container(crypt_session)?,
        current_user_stream: current_user,
        document_stream: document,
        persist_objects,
        user_edit_offset,
        persist_directory_offset,
        encryption_persist_id,
    })
}

fn parse_ppt_crypt_session10_container(data: &[u8]) -> Result<Rc4CryptoApiInfo> {
    if data.len() < 4 {
        return Err(DocuCoreError::InvalidInput(
            "truncated PowerPoint CryptSession10Container".to_string(),
        ));
    }
    // [MS-PPT] 2.3.7 stores an [MS-OFFCRYPTO] EncryptionHeader record in the
    // CryptSession10Container data. The only supported method is Office Binary
    // Document RC4 CryptoAPI, identified by version 4.2 here.
    let major = read_u16_at(data, 0)?;
    let minor = read_u16_at(data, 2)?;
    if !(matches!(major, 2..=4) && minor == 2) {
        return Err(DocuCoreError::Unsupported(format!(
            "unsupported PowerPoint encryption version {major}.{minor}"
        )));
    }
    parse_cryptoapi_encryption_payload(&data[4..], "PowerPoint")
}

fn ppt_record_data<'a>(stream: &'a [u8], offset: usize, _context: &str) -> Result<&'a [u8]> {
    let len = ppt_record_total_len(stream, offset)?;
    Ok(&stream[offset + PPT_RECORD_HEADER_SIZE..offset + len])
}

fn ppt_record_total_len(stream: &[u8], offset: usize) -> Result<usize> {
    if offset.checked_add(8).is_none_or(|end| end > stream.len()) {
        return Err(DocuCoreError::InvalidInput(
            "truncated PowerPoint record header".to_string(),
        ));
    }
    let record_len = read_u32_at(stream, offset + 4)? as usize;
    let data_start = offset + PPT_RECORD_HEADER_SIZE;
    let data_end = data_start.checked_add(record_len).ok_or_else(|| {
        DocuCoreError::InvalidInput("PowerPoint record length overflow".to_string())
    })?;
    if data_end > stream.len() {
        return Err(DocuCoreError::InvalidInput(
            "truncated PowerPoint record data".to_string(),
        ));
    }
    Ok(data_end - offset)
}

fn ppt_persist_object_offsets(
    document: &[u8],
    directory_offset: usize,
) -> Result<Vec<PptPersistObject>> {
    let directory = ppt_record_data(document, directory_offset, "PersistDirectoryAtom")?;
    let record_type = read_u16_at(document, directory_offset + 2)?;
    if record_type != PPT_RECORD_PERSIST_DIRECTORY_ATOM {
        return Err(DocuCoreError::InvalidInput(format!(
            "PowerPoint persist directory offset points to record 0x{record_type:04X}"
        )));
    }
    let mut objects = Vec::new();
    let mut cursor = 0usize;
    while cursor + 4 <= directory.len() {
        let header = read_u32_at(directory, cursor)?;
        cursor += 4;
        // [MS-PPT] PersistDirectoryEntry packs persistId in the low 20 bits
        // and cPersist in the high 12 bits.
        let first_id = header & 0x000F_FFFF;
        let count = header >> 20;
        let offsets_len = (count as usize).checked_mul(4).ok_or_else(|| {
            DocuCoreError::InvalidInput("PowerPoint persist directory overflow".to_string())
        })?;
        if cursor + offsets_len > directory.len() {
            return Err(DocuCoreError::InvalidInput(
                "truncated PowerPoint persist directory offsets".to_string(),
            ));
        }
        for index in 0..count {
            objects.push(PptPersistObject {
                persist_id: first_id + index,
                offset: read_u32_at(directory, cursor + index as usize * 4)? as usize,
            });
        }
        cursor += offsets_len;
    }
    Ok(objects)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypted_record_length_excludes_gaps_and_rejects_overlaps() {
        let mut plain = vec![0; 12];
        plain[2..4].copy_from_slice(&0x03e8u16.to_le_bytes());
        plain[4..8].copy_from_slice(&4u32.to_le_bytes());
        plain[8..12].copy_from_slice(b"test");
        let encryption = Rc4CryptoApiInfo {
            salt: vec![1; 16],
            key_size: 40,
            encrypted_verifier: [0; 16],
            encrypted_verifier_hash: vec![0; 20],
        };
        let mut document_stream = encryption.decrypt_block("test", &plain, 7);
        document_stream.extend_from_slice(&[0x33; 8]);
        let verifier = PptPasswordVerifier {
            encryption,
            current_user_stream: vec![],
            document_stream,
            pictures_stream: None,
            persist_objects: vec![],
            user_edit_offset: 20,
            persist_directory_offset: 20,
            encryption_persist_id: 8,
        };
        let object = PptPersistObject {
            persist_id: 7,
            offset: 0,
        };
        assert_eq!(
            verifier
                .encrypted_persist_object_end("test", &object, Some(20))
                .unwrap(),
            12
        );
        assert!(
            verifier
                .encrypted_persist_object_end("test", &object, Some(10))
                .is_err()
        );
        assert!(ppt_record_total_len(&[], usize::MAX).is_err());
    }

    #[test]
    fn removes_session_by_id_even_in_the_middle_of_a_directory_run() {
        let mut directory = vec![0; 8];
        directory[2..4].copy_from_slice(&PPT_RECORD_PERSIST_DIRECTORY_ATOM.to_le_bytes());
        directory[4..8].copy_from_slice(&16u32.to_le_bytes());
        directory.extend_from_slice(&(1u32 | (3 << 20)).to_le_bytes());
        for offset in [100u32, 200, 300] {
            directory.extend_from_slice(&offset.to_le_bytes());
        }
        let verifier = PptPasswordVerifier {
            encryption: Rc4CryptoApiInfo {
                salt: vec![0; 16],
                key_size: 128,
                encrypted_verifier: [0; 16],
                encrypted_verifier_hash: vec![0; 20],
            },
            current_user_stream: vec![],
            document_stream: vec![],
            pictures_stream: None,
            user_edit_offset: 0,
            persist_directory_offset: 0,
            encryption_persist_id: 2,
            persist_objects: vec![
                PptPersistObject {
                    persist_id: 1,
                    offset: 100,
                },
                PptPersistObject {
                    persist_id: 2,
                    offset: 200,
                },
                PptPersistObject {
                    persist_id: 3,
                    offset: 300,
                },
            ],
        };
        verifier
            .clear_persist_directory_encryption_reference(&mut directory)
            .unwrap();
        let objects = ppt_persist_object_offsets(&directory, 0).unwrap();
        assert_eq!(
            objects
                .iter()
                .map(|o| (o.persist_id, o.offset))
                .collect::<Vec<_>>(),
            vec![(1, 100), (3, 300)]
        );
    }
}
