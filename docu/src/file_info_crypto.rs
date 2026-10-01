use docu_core::crypto::decrypt_ooxml_package;
use docu_core::crypto::{OfficePasswordVerifier, PptPasswordVerifier};
use docu_core::{AnalysisOptions, ContainerKind, DocumentFormat, DocumentSummary};
use serde::Serialize;

use crate::document_input::decrypted_ooxml_name;
use crate::file_info_hash::sha256_hex;
use crate::file_info_model::{
    EncryptionStructure, FileInfoRenderOptions, PowerPointDecryptionStructure,
};
use crate::file_info_structure::FileStructure;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct DecryptedPackageStructure {
    password: String,
    file: Box<FileStructure>,
}

pub(crate) fn build_encryption_structure(
    raw: &[u8],
    summary: &DocumentSummary,
    password: Option<&str>,
) -> EncryptionStructure {
    let scheme = if summary.encrypted {
        OfficePasswordVerifier::from_bytes(raw)
            .ok()
            .and_then(|verifier| verifier.password_scheme().ok().map(str::to_string))
    } else {
        None
    };
    EncryptionStructure {
        encrypted: summary.encrypted,
        scheme,
        password_provided: summary.encrypted && password.is_some(),
    }
}

pub(crate) fn build_powerpoint_decryption_structure(
    raw: &[u8],
    summary: &DocumentSummary,
    password: Option<&str>,
) -> Result<Option<PowerPointDecryptionStructure>, Box<dyn std::error::Error>> {
    if summary.format != DocumentFormat::Ppt || !summary.encrypted {
        return Ok(None);
    }
    let Some(password) = password else {
        return Ok(None);
    };
    let verifier = PptPasswordVerifier::from_bytes(raw)?;
    let decrypted = verifier.decrypt_document(password)?;
    Ok(Some(PowerPointDecryptionStructure {
        password: decrypted.password,
        decrypted_persist_objects: decrypted.decrypted_persist_objects,
        current_user_stream_sha256: sha256_hex(&decrypted.current_user_stream),
        current_user_stream_size: decrypted.current_user_stream.len(),
        document_stream_sha256: sha256_hex(&decrypted.document_stream),
        document_stream_size: decrypted.document_stream.len(),
        pictures_stream_sha256: decrypted.pictures_stream.as_deref().map(sha256_hex),
        pictures_stream_size: decrypted.pictures_stream.as_ref().map(Vec::len),
    }))
}

pub(crate) fn build_decrypted_package_structure<BuildFile>(
    name: &str,
    raw: &[u8],
    summary: &DocumentSummary,
    depth: usize,
    max_depth: usize,
    options: &AnalysisOptions,
    password: Option<&str>,
    render_options: FileInfoRenderOptions,
    mut build_file: BuildFile,
) -> Result<Option<DecryptedPackageStructure>, Box<dyn std::error::Error>>
where
    BuildFile: FnMut(
        &str,
        &[u8],
        &DocumentSummary,
        usize,
        &AnalysisOptions,
        Option<&str>,
        FileInfoRenderOptions,
    ) -> Result<FileStructure, Box<dyn std::error::Error>>,
{
    if depth >= max_depth || summary.container != ContainerKind::OoxmlEncryptedPackage {
        return Ok(None);
    }
    if depth > 0 && password.is_none() {
        return Ok(None);
    }
    match decrypt_ooxml_package(raw, password) {
        Ok(Some(decrypted)) => {
            let decrypted_name = decrypted_ooxml_name(name, &decrypted.package);
            let decrypted_summary = docu_core::analyze_document_bytes_with_options(
                &decrypted_name,
                &decrypted.package,
                options,
            )?;
            Ok(Some(DecryptedPackageStructure {
                password: decrypted.password,
                file: Box::new(build_file(
                    &decrypted_name,
                    &decrypted.package,
                    &decrypted_summary,
                    depth + 1,
                    options,
                    None,
                    render_options,
                )?),
            }))
        }
        Ok(None) => Ok(None),
        Err(error) if options.strict => {
            Err(format!("strict encrypted OOXML structure decrypt failed: {error}").into())
        }
        Err(_) => Ok(None),
    }
}
