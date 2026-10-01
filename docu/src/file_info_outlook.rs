use docu_core::AnalysisOptions;
use serde::Serialize;

use crate::file_info_model::FileInfoRenderOptions;
use crate::file_info_structure::FileStructure;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct OutlookAttachmentStructure {
    #[serde(skip_serializing_if = "Option::is_none")]
    filename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    extension: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    description_strings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    contents: Option<OutlookAttachmentContentsStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    presentation_streams: Vec<OutlookAttachmentStreamStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    marker_stream: Option<OutlookAttachmentStreamStructure>,
}

#[derive(Clone, Debug, Serialize)]
struct OutlookAttachmentContentsStructure {
    stream: String,
    sha256: String,
    size: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<Box<FileStructure>>,
}

#[derive(Clone, Debug, Serialize)]
struct OutlookAttachmentStreamStructure {
    stream: String,
    size: usize,
    sha256: String,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct OutlookMessageStructure {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    properties: Vec<OutlookPropertyStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    recipients: Vec<OutlookPropertyGroupStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    attachments: Vec<OutlookMsgAttachmentStructure>,
}

#[derive(Clone, Debug, Serialize)]
struct OutlookPropertyGroupStructure {
    storage: String,
    properties: Vec<OutlookPropertyStructure>,
}

#[derive(Clone, Debug, Serialize)]
struct OutlookMsgAttachmentStructure {
    storage: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    filename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    long_filename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mime_tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    extension: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    properties: Vec<OutlookPropertyStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<OutlookAttachmentContentsStructure>,
}

#[derive(Clone, Debug, Serialize)]
struct OutlookPropertyStructure {
    stream: String,
    property_id: String,
    property_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    value: OutlookPropertyValueStructure,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
enum OutlookPropertyValueStructure {
    String(String),
    Boolean(bool),
    Integer32(i32),
    Integer64(i64),
    Binary { size: usize, sha256: String },
}

pub(crate) fn outlook_attachment_structure_from_core<F>(
    attachment: docu_core::oxmsg::OutlookAttachmentObject,
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
    mut analyze_embedded_file: F,
) -> Result<OutlookAttachmentStructure, Box<dyn std::error::Error>>
where
    F: FnMut(
        &str,
        &[u8],
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> Result<Option<Box<FileStructure>>, Box<dyn std::error::Error>>,
{
    let contents = attachment
        .contents
        .map(|contents| {
            let name = attachment
                .filename
                .as_deref()
                .filter(|value| !value.trim().is_empty())
                .unwrap_or("AttachContents");
            let file = analyze_embedded_file(name, &contents.data, depth, options, render_options)?;
            Ok::<_, Box<dyn std::error::Error>>(OutlookAttachmentContentsStructure {
                stream: contents.stream,
                sha256: contents.sha256,
                size: contents.data.len(),
                file,
            })
        })
        .transpose()?;
    Ok(OutlookAttachmentStructure {
        filename: attachment.filename,
        extension: attachment.extension,
        description_strings: attachment.description_strings,
        contents,
        presentation_streams: attachment
            .presentation_streams
            .into_iter()
            .map(outlook_attachment_stream_structure_from_core)
            .collect(),
        marker_stream: attachment
            .marker_stream
            .map(outlook_attachment_stream_structure_from_core),
    })
}

pub(crate) fn outlook_message_structure_from_core<F>(
    message: docu_core::oxmsg::OutlookMessageObject,
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
    mut analyze_embedded_file: F,
) -> Result<OutlookMessageStructure, Box<dyn std::error::Error>>
where
    F: FnMut(
        &str,
        &[u8],
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> Result<Option<Box<FileStructure>>, Box<dyn std::error::Error>>,
{
    let attachments = message
        .attachments
        .into_iter()
        .map(|attachment| {
            outlook_msg_attachment_structure_from_core(
                attachment,
                depth,
                options,
                render_options.clone(),
                &mut analyze_embedded_file,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(OutlookMessageStructure {
        properties: message
            .properties
            .into_iter()
            .map(outlook_property_structure_from_core)
            .collect(),
        recipients: message
            .recipients
            .into_iter()
            .map(|group| OutlookPropertyGroupStructure {
                storage: group.storage,
                properties: group
                    .properties
                    .into_iter()
                    .map(outlook_property_structure_from_core)
                    .collect(),
            })
            .collect(),
        attachments,
    })
}

fn outlook_attachment_stream_structure_from_core(
    stream: docu_core::oxmsg::OutlookAttachmentStream,
) -> OutlookAttachmentStreamStructure {
    OutlookAttachmentStreamStructure {
        stream: stream.stream,
        size: stream.size,
        sha256: stream.sha256,
    }
}

fn outlook_msg_attachment_structure_from_core<F>(
    attachment: docu_core::oxmsg::OutlookAttachmentStorage,
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
    analyze_embedded_file: &mut F,
) -> Result<OutlookMsgAttachmentStructure, Box<dyn std::error::Error>>
where
    F: FnMut(
        &str,
        &[u8],
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> Result<Option<Box<FileStructure>>, Box<dyn std::error::Error>>,
{
    let data = attachment
        .data
        .map(|contents| {
            let name = attachment
                .long_filename
                .as_deref()
                .or(attachment.filename.as_deref())
                .filter(|value| !value.trim().is_empty())
                .unwrap_or("attachment.bin");
            let file = analyze_embedded_file(name, &contents.data, depth, options, render_options)?;
            Ok::<_, Box<dyn std::error::Error>>(OutlookAttachmentContentsStructure {
                stream: contents.stream,
                sha256: contents.sha256,
                size: contents.data.len(),
                file,
            })
        })
        .transpose()?;
    Ok(OutlookMsgAttachmentStructure {
        storage: attachment.storage,
        filename: attachment.filename,
        long_filename: attachment.long_filename,
        mime_tag: attachment.mime_tag,
        extension: attachment.extension,
        properties: attachment
            .properties
            .into_iter()
            .map(outlook_property_structure_from_core)
            .collect(),
        data,
    })
}

fn outlook_property_structure_from_core(
    property: docu_core::oxmsg::OutlookProperty,
) -> OutlookPropertyStructure {
    OutlookPropertyStructure {
        stream: property.stream,
        property_id: format!("0x{:04X}", property.property_id),
        property_type: format!("0x{:04X}", property.property_type),
        name: property.name.map(|value| value.to_string()),
        value: match property.value {
            docu_core::oxmsg::OutlookPropertyValue::String(value) => {
                OutlookPropertyValueStructure::String(value)
            }
            docu_core::oxmsg::OutlookPropertyValue::Boolean(value) => {
                OutlookPropertyValueStructure::Boolean(value)
            }
            docu_core::oxmsg::OutlookPropertyValue::Integer32(value) => {
                OutlookPropertyValueStructure::Integer32(value)
            }
            docu_core::oxmsg::OutlookPropertyValue::Integer64(value) => {
                OutlookPropertyValueStructure::Integer64(value)
            }
            docu_core::oxmsg::OutlookPropertyValue::Binary {
                data: _,
                size,
                sha256,
            } => OutlookPropertyValueStructure::Binary { size, sha256 },
        },
    }
}
