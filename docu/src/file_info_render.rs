use std::fs;
use std::path::Path;
use std::sync::Arc;

use docu_core::{AnalysisOptions, DocumentSummary};

use crate::emul_model::FileInfoOptions;
use crate::file_info_model::FileInfoRenderOptions;
use crate::file_info_tree::render_document_file_info;
use crate::passwords::password_for_bytes;

pub fn render_file_info(
    path: &Path,
    options: &FileInfoOptions,
) -> Result<String, Box<dyn std::error::Error>> {
    if !path.exists() {
        return Err("input file does not exist".into());
    }
    let raw = fs::read(path)?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("document");
    render_file_info_bytes(file_name, &raw, options)
}

pub fn render_file_info_bytes(
    file_name: &str,
    raw: &[u8],
    options: &FileInfoOptions,
) -> Result<String, Box<dyn std::error::Error>> {
    let analysis_options = AnalysisOptions {
        strict: options.strict,
    };
    let summary =
        docu_core::analyze_document_bytes_with_options(file_name, raw, &analysis_options)?;
    render_analyzed_file_info(
        file_name,
        raw,
        &summary,
        &analysis_options,
        options
            .password
            .as_deref()
            .or_else(|| password_for_bytes(&options.passwords, raw)),
        options.offsets,
        Arc::new(options.passwords.clone()),
        options.full,
    )
}

pub(crate) fn render_analyzed_file_info(
    file_name: &str,
    raw: &[u8],
    summary: &DocumentSummary,
    analysis_options: &AnalysisOptions,
    password: Option<&str>,
    offsets: bool,
    passwords: Arc<std::collections::BTreeMap<String, String>>,
    full: bool,
) -> Result<String, Box<dyn std::error::Error>> {
    render_document_file_info(
        file_name,
        raw,
        summary,
        analysis_options,
        password,
        FileInfoRenderOptions {
            offsets,
            full,
            passwords,
        },
    )
}
