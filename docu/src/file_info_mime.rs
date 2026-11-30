use docu_core::mime::{MimePart, analyze_internet_message};
use docu_core::{AnalysisOptions, DocumentFormat, DocumentSummary};
use serde::Serialize;

use crate::file_info_model::FileInfoRenderOptions;
use crate::file_info_structure::FileStructure;
use crate::{DocuError, DocuResult};

const MIME_FALLBACK_PART_NAME: &str = "mime-part.bin";

#[derive(Clone, Debug, Serialize)]
pub(crate) struct InternetMessageStructure {
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mime_version: Option<String>,
    headers: usize,
    root: MimePartStructure,
}

#[derive(Clone, Debug, Serialize)]
struct MimePartStructure {
    content_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    content_disposition: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    filename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    transfer_encoding: Option<String>,
    body_size: usize,
    body_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    decoded_size: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    decoded_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<Box<FileStructure>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    external_urls: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    parts: Vec<MimePartStructure>,
}

pub(crate) fn build_internet_message_structure<F>(
    raw: &[u8],
    summary: &DocumentSummary,
    depth: usize,
    max_depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
    mut analyze_embedded_file: F,
) -> DocuResult<Option<InternetMessageStructure>>
where
    F: FnMut(
        &str,
        &[u8],
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> DocuResult<Option<Box<FileStructure>>>,
{
    if summary.format != DocumentFormat::InternetMessage {
        return Ok(None);
    }
    let Some(message) = analyze_internet_message(raw) else {
        if options.strict {
            return Err(DocuError::Strict(
                "strict Internet message parse failed".into(),
            ));
        }
        return Ok(None);
    };
    Ok(Some(InternetMessageStructure {
        from: message.from,
        to: message.to,
        subject: message.subject,
        date: message.date,
        message_id: message.message_id,
        mime_version: message.mime_version,
        headers: message.headers.len(),
        root: mime_part_structure_from_core(
            message.root,
            depth + 1,
            max_depth,
            options,
            render_options,
            &mut analyze_embedded_file,
        )?,
    }))
}

fn mime_part_structure_from_core<F>(
    part: MimePart,
    depth: usize,
    max_depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
    analyze_embedded_file: &mut F,
) -> DocuResult<MimePartStructure>
where
    F: FnMut(
        &str,
        &[u8],
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> DocuResult<Option<Box<FileStructure>>>,
{
    let file = if depth < max_depth {
        part.decoded_data
            .as_deref()
            .filter(|data| !data.is_empty())
            .and_then(|data| {
                let name = part
                    .filename
                    .as_deref()
                    .filter(|value| !value.trim().is_empty())
                    .unwrap_or(MIME_FALLBACK_PART_NAME);
                analyze_embedded_file(name, data, depth, options, render_options.clone())
                    .ok()
                    .flatten()
            })
    } else {
        None
    };
    Ok(MimePartStructure {
        content_type: part.content_type,
        content_disposition: part.content_disposition,
        filename: part.filename,
        transfer_encoding: part.transfer_encoding,
        body_size: part.body_size,
        body_sha256: part.body_sha256,
        decoded_size: part.decoded_size,
        decoded_sha256: part.decoded_sha256,
        file,
        external_urls: part.external_urls,
        parts: part
            .parts
            .into_iter()
            .map(|child| {
                mime_part_structure_from_core(
                    child,
                    depth + 1,
                    max_depth,
                    options,
                    render_options.clone(),
                    analyze_embedded_file,
                )
            })
            .collect::<Result<Vec<_>, _>>()?,
    })
}
