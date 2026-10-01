use docu_core::AnalysisOptions;
use serde::Serialize;

use crate::file_info_model::FileInfoRenderOptions;
use crate::file_info_structure::FileStructure;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct OlePackageStructure {
    #[serde(skip_serializing_if = "Option::is_none")]
    stream: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    native_data_size: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    filename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temp_path: Option<String>,
    sha256: String,
    size: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<Box<FileStructure>>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct EmbeddedPackageStructure {
    stream: String,
    sha256: String,
    size: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<Box<FileStructure>>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct EmbeddedDocumentStructure {
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<usize>,
    sha256: String,
    size: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<Box<FileStructure>>,
}

pub(crate) fn ole_package_structure_from_core<F>(
    package: docu_core::ole::OleNativePackage,
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
    mut analyze_embedded_file: F,
) -> Result<Option<OlePackageStructure>, Box<dyn std::error::Error>>
where
    F: FnMut(
        &str,
        &[u8],
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> Result<Option<Box<FileStructure>>, Box<dyn std::error::Error>>,
{
    let name = package
        .source_path
        .as_deref()
        .and_then(file_name_from_path)
        .or(package.filename.as_deref())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("package.bin");
    let file = analyze_embedded_file(name, &package.data, depth, options, render_options)?;
    Ok(Some(OlePackageStructure {
        stream: package.stream,
        native_data_size: package.native_data_size,
        filename: package.filename,
        source_path: package.source_path,
        temp_path: package.temp_path,
        sha256: package.sha256,
        size: package.data.len(),
        file,
    }))
}

pub(crate) fn embedded_package_structure_from_core<F>(
    package: docu_core::cfb::CfbEmbeddedPackage,
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
    mut analyze_embedded_package_file: F,
) -> Result<Option<EmbeddedPackageStructure>, Box<dyn std::error::Error>>
where
    F: FnMut(
        &str,
        &[u8],
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> Result<(Option<Box<FileStructure>>, Vec<String>), Box<dyn std::error::Error>>,
{
    let (file, warnings) =
        analyze_embedded_package_file("Package", &package.data, depth, options, render_options)?;
    Ok(Some(EmbeddedPackageStructure {
        stream: package.stream,
        sha256: package.sha256,
        size: package.data.len(),
        warnings,
        file,
    }))
}

pub(crate) fn embedded_document_structure_from_core<F>(
    document: docu_core::cfb::CfbEmbeddedDocument,
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
    mut analyze_embedded_file: F,
) -> Result<Option<EmbeddedDocumentStructure>, Box<dyn std::error::Error>>
where
    F: FnMut(
        &str,
        &[u8],
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> Result<Option<Box<FileStructure>>, Box<dyn std::error::Error>>,
{
    let file = analyze_embedded_file("", &document.data, depth, options, render_options.clone())?;
    Ok(Some(EmbeddedDocumentStructure {
        offset: render_options.offsets.then_some(document.offset),
        sha256: document.sha256,
        size: document.data.len(),
        file,
    }))
}

fn file_name_from_path(path: &str) -> Option<&str> {
    path.rsplit(['\\', '/'])
        .next()
        .filter(|value| !value.trim().is_empty())
}
