use docu_core::onenote::{OneNotePayloadKind, analyze_onenote_bytes};
use docu_core::report::escape_report_text;
use docu_core::{AnalysisOptions, DocumentFormat, DocumentSummary};
use serde::Serialize;

use crate::file_info_model::FileInfoRenderOptions;
use crate::file_info_structure::FileStructure;
use crate::{DocuError, DocuResult};

#[derive(Clone, Debug, Serialize)]
pub(crate) struct OneNoteStructure {
    file_data_store_objects: Vec<OneNoteFileDataStoreObjectStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
struct OneNoteFileDataStoreObjectStructure {
    #[serde(skip_serializing_if = "Option::is_none")]
    guid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    data_offset: Option<usize>,
    size: usize,
    sha256: String,
    payload_kind: OneNotePayloadKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    embedded_file_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    extension: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    binding: Option<OneNoteFileBindingStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<Box<FileStructure>>,
}

#[derive(Clone, Debug, Serialize)]
struct OneNoteFileBindingStructure {
    #[serde(skip_serializing_if = "Option::is_none")]
    embedded_file_node_offset: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    file_data_declaration_offset: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    file_data_object_reference_offset: Option<usize>,
}

pub(crate) fn build_onenote_structure(
    raw: &[u8],
    summary: &DocumentSummary,
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
    mut analyze_embedded_file: impl FnMut(
        &str,
        &[u8],
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> DocuResult<Option<Box<FileStructure>>>,
) -> DocuResult<Option<OneNoteStructure>> {
    if summary.format != DocumentFormat::OneNoteSection {
        return Ok(None);
    }
    let analysis = match analyze_onenote_bytes(raw, options.strict) {
        Ok(analysis) => analysis,
        Err(error) if options.strict => {
            return Err(DocuError::strict_failure(
                "strict OneNote structure parse failed",
                error,
            ));
        }
        Err(_) => return Ok(None),
    };
    let mut objects = Vec::new();
    for (index, object) in analysis.file_data_store_objects.into_iter().enumerate() {
        let data = raw
            .get(object.data_offset..object.data_offset + object.size)
            .unwrap_or_default();
        let name = object
            .embedded_file_name
            .as_deref()
            .filter(|name| !name.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| onenote_payload_name(index, object.payload_kind));
        let file = analyze_embedded_file(&name, data, depth + 1, options, render_options.clone())?
            .filter(|file| file.format != DocumentFormat::Unknown);
        objects.push(OneNoteFileDataStoreObjectStructure {
            guid: object.guid,
            offset: render_options.offsets.then_some(object.offset),
            data_offset: render_options.offsets.then_some(object.data_offset),
            size: object.size,
            sha256: object.sha256,
            payload_kind: object.payload_kind,
            embedded_file_name: object
                .embedded_file_name
                .map(|value| escape_report_text(&value)),
            source_path: object.source_path.map(|value| escape_report_text(&value)),
            extension: object.extension,
            binding: render_options
                .offsets
                .then(|| {
                    object.binding.map(|binding| OneNoteFileBindingStructure {
                        embedded_file_node_offset: Some(binding.embedded_file_node_offset),
                        file_data_declaration_offset: Some(binding.file_data_declaration_offset),
                        file_data_object_reference_offset: Some(
                            binding.file_data_object_reference_offset,
                        ),
                    })
                })
                .flatten(),
            warnings: object.warnings,
            file,
        });
    }
    Ok(Some(OneNoteStructure {
        file_data_store_objects: objects,
        warnings: analysis.warnings,
    }))
}

fn onenote_payload_name(index: usize, kind: OneNotePayloadKind) -> String {
    format!("onenote-file-data-{}.{}", index + 1, kind.extension())
}
