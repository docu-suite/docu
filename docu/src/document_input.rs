use docu_core::crypto::decrypt_ooxml_package;
use docu_core::{AnalysisOptions, ContainerKind, DocumentSummary};

use crate::{DocuError, DocuResult};

pub(crate) struct EffectiveDocument {
    pub(crate) file_name: String,
    pub(crate) raw: Vec<u8>,
    pub(crate) summary: DocumentSummary,
}

pub(crate) fn emulation_analysis_options(strict: bool) -> AnalysisOptions {
    AnalysisOptions { strict }
}

pub(crate) fn effective_document(
    file_name: &str,
    raw: &[u8],
    summary: &DocumentSummary,
    options: &AnalysisOptions,
    password: Option<&str>,
) -> DocuResult<EffectiveDocument> {
    if summary.container == ContainerKind::OoxmlEncryptedPackage {
        match decrypt_ooxml_package(raw, password) {
            Ok(Some(decrypted)) => {
                let decrypted_name = decrypted_ooxml_name(file_name, &decrypted.package);
                let decrypted_summary = docu_core::analyze_document_bytes_with_options(
                    &decrypted_name,
                    &decrypted.package,
                    options,
                )?;
                return Ok(EffectiveDocument {
                    file_name: decrypted_name,
                    raw: decrypted.package,
                    summary: decrypted_summary,
                });
            }
            Ok(None) => {}
            Err(error) if options.strict => {
                return Err(DocuError::strict_failure(
                    "strict encrypted OOXML decrypt failed",
                    error,
                ));
            }
            Err(_) => {}
        }
    }
    Ok(EffectiveDocument {
        file_name: file_name.to_string(),
        raw: raw.to_vec(),
        summary: summary.clone(),
    })
}

pub(crate) fn decrypted_ooxml_name(file_name: &str, package: &[u8]) -> String {
    match docu_core::analyze_document_bytes(file_name, package) {
        Ok(summary) => summary
            .format
            .extension()
            .map(|extension| format!("{file_name}.{extension}"))
            .unwrap_or_else(|| format!("{file_name}.decrypted")),
        Err(_) => format!("{file_name}.decrypted"),
    }
}

#[cfg(test)]
mod tests {
    use super::{decrypted_ooxml_name, emulation_analysis_options};

    #[test]
    fn emulation_analysis_options_preserves_strict_flag() {
        assert!(emulation_analysis_options(true).strict);
        assert!(!emulation_analysis_options(false).strict);
    }

    #[test]
    fn decrypted_ooxml_name_falls_back_for_unrecognized_packages() {
        assert_eq!(
            decrypted_ooxml_name("locked.bin", b"not a package"),
            "locked.bin.decrypted"
        );
    }
}
