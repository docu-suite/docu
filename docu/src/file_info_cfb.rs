use docu_core::AnalysisOptions;
use docu_core::ole::OleObjectFormat;
use serde::Serialize;

use crate::file_info_embedded::{
    EmbeddedDocumentStructure, EmbeddedPackageStructure, OlePackageStructure,
    embedded_document_structure_from_core, embedded_package_structure_from_core,
    ole_package_structure_from_core,
};
use crate::file_info_model::FileInfoRenderOptions;
use crate::file_info_outlook::{
    OutlookAttachmentStructure, OutlookMessageStructure, outlook_attachment_structure_from_core,
    outlook_message_structure_from_core,
};
use crate::file_info_tree::{
    MAX_STRUCTURE_DEPTH, analyze_raw_embedded_file, analyze_raw_embedded_package_file,
};
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CfbStructure {
    #[serde(skip_serializing_if = "Option::is_none")]
    minor_version: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    major_version: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    byte_order: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sector_shift: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sector_size: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mini_sector_shift: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mini_sector_size: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fat_sector_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    first_directory_sector: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    root_clsid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    root_clsid_info: Option<ClsidStructure>,
    stream_count: usize,
    storage_count: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
    entries: Vec<CfbEntryStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    package: Option<OlePackageStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    embedded_package: Option<EmbeddedPackageStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    ole_objects: Vec<CfbOleObjectStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    outlook_attachment: Option<OutlookAttachmentStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    outlook_message: Option<OutlookMessageStructure>,
}

#[derive(Clone, Debug, Serialize)]
struct ClsidStructure {
    name: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    references: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
struct CfbEntryStructure {
    path: String,
    #[serde(rename = "type")]
    kind: docu_core::cfb::CfbEntryKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sha256: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    embedded_documents: Vec<EmbeddedDocumentStructure>,
}

#[derive(Clone, Debug, Serialize)]
struct CfbOleObjectStructure {
    storage: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    clsid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    clsid_info: Option<ClsidStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    native_streams: Vec<CfbOleNativeStreamStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    presentation_streams: Vec<CfbOlePresentationStreamStructure>,
}

#[derive(Clone, Debug, Serialize)]
struct CfbOleNativeStreamStructure {
    stream: String,
    size: usize,
    sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    package: Option<OlePackageStructure>,
}

#[derive(Clone, Debug, Serialize)]
struct CfbOlePresentationStreamStructure {
    stream: String,
    size: usize,
    sha256: String,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct OleObjectStructure {
    ole_version: u32,
    format_id: u32,
    format: OleObjectFormat,
    class_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    class_clsid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    class_clsid_info: Option<ClsidStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    topic_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    item_name: Option<String>,
    data_size: usize,
    data_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    package: Option<OlePackageStructure>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct MalformedOleStructure {
    ole_version: u32,
    format_id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    class_name_hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    topic_name_hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    item_name_hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    data_size: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    data_sha256: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
}

pub(crate) fn build_cfb_structure(
    raw: &[u8],
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
) -> Result<Option<CfbStructure>, Box<dyn std::error::Error>> {
    let Some(analysis) = docu_core::cfb::analyze_cfb_with_options(
        raw,
        docu_core::cfb::CfbAnalysisOptions {
            strict: options.strict,
        },
    )
    .map_err(|error| format!("strict CFB structure analysis failed: {error}"))?
    else {
        return Ok(None);
    };
    cfb_structure_from_core(analysis, depth, options, render_options)
}

pub(crate) fn build_ole_object_structure(
    object: &docu_core::ole::OleObject,
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
) -> Result<Option<OleObjectStructure>, Box<dyn std::error::Error>> {
    let mut warnings = Vec::new();
    if object.ole_version != 0x0000_0501 {
        warnings.push(format!(
            "unexpected OLEVersion 0x{:08x}",
            object.ole_version
        ));
    }
    let class_info = docu_core::clsid::lookup_ole_class_clsid(&object.class_name);
    let class_clsid = class_info.map(|info| info.clsid.to_string());
    let class_clsid_info = class_info.map(clsid_structure_from_info);
    let package = if object.class_name.eq_ignore_ascii_case("Package") {
        if docu_core::cfb::looks_like_cfb(&object.data) {
            warnings.push(
                "Package object data is a nested CFB; Ole10Native package metadata is parsed from CFB streams"
                    .to_string(),
            );
        }
        docu_core::ole::parse_ole_native_package(&object.data, None, true)
            .map(|native| {
                ole_package_structure_from_core(
                    native,
                    depth,
                    options,
                    render_options.clone(),
                    analyze_raw_embedded_file,
                )
            })
            .transpose()?
            .flatten()
    } else {
        None
    };
    Ok(Some(OleObjectStructure {
        ole_version: object.ole_version,
        format_id: object.format_id,
        format: object.format,
        class_name: object.class_name.clone(),
        class_clsid,
        class_clsid_info,
        warnings,
        topic_name: object.topic_name.clone(),
        item_name: object.item_name.clone(),
        data_size: object.data.len(),
        data_sha256: object.data_sha256.clone(),
        package,
    }))
}

pub(crate) fn malformed_ole_structure_from_core(
    candidate: docu_core::ole::OleObjectCandidate,
) -> MalformedOleStructure {
    MalformedOleStructure {
        ole_version: candidate.ole_version,
        format_id: candidate.format_id,
        class_name_hint: candidate.class_name_hint,
        topic_name_hint: candidate.topic_name_hint,
        item_name_hint: candidate.item_name_hint,
        data_size: candidate.data_size,
        data_sha256: candidate.data_sha256,
        warnings: candidate.warnings,
    }
}

fn cfb_structure_from_core(
    analysis: docu_core::cfb::CfbAnalysis,
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
) -> Result<Option<CfbStructure>, Box<dyn std::error::Error>> {
    let root_clsid_info = analysis
        .root_clsid
        .as_deref()
        .and_then(clsid_structure_from_value);
    let package = if depth < MAX_STRUCTURE_DEPTH {
        analysis
            .package
            .map(|package| {
                ole_package_structure_from_core(
                    package,
                    depth + 1,
                    options,
                    render_options.clone(),
                    analyze_raw_embedded_file,
                )
            })
            .transpose()?
            .flatten()
    } else {
        None
    };
    let embedded_package = if depth < MAX_STRUCTURE_DEPTH {
        analysis
            .embedded_package
            .map(|package| {
                embedded_package_structure_from_core(
                    package,
                    depth + 1,
                    options,
                    render_options.clone(),
                    analyze_raw_embedded_package_file,
                )
            })
            .transpose()?
            .flatten()
    } else {
        None
    };
    let outlook_attachment = if depth < MAX_STRUCTURE_DEPTH {
        analysis
            .outlook_attachment
            .map(|attachment| {
                outlook_attachment_structure_from_core(
                    attachment,
                    depth + 1,
                    options,
                    render_options.clone(),
                    analyze_raw_embedded_file,
                )
            })
            .transpose()?
    } else {
        None
    };
    let outlook_message = if depth < MAX_STRUCTURE_DEPTH {
        analysis
            .outlook_message
            .map(|message| {
                outlook_message_structure_from_core(
                    message,
                    depth + 1,
                    options,
                    render_options.clone(),
                    analyze_raw_embedded_file,
                )
            })
            .transpose()?
    } else {
        None
    };
    Ok(Some(CfbStructure {
        minor_version: cfb_non_default_header_field(analysis.major_version, analysis.minor_version),
        major_version: cfb_non_default_header_field(analysis.major_version, analysis.major_version),
        byte_order: cfb_non_default_header_field(analysis.major_version, analysis.byte_order),
        sector_shift: cfb_non_default_header_field(analysis.major_version, analysis.sector_shift),
        sector_size: analysis.sector_size,
        mini_sector_shift: cfb_non_default_header_field(
            analysis.major_version,
            analysis.mini_sector_shift,
        ),
        mini_sector_size: cfb_non_default_header_field(
            analysis.major_version,
            analysis.mini_sector_size,
        ),
        fat_sector_count: analysis.fat_sector_count,
        first_directory_sector: analysis.first_directory_sector,
        root_clsid: analysis.root_clsid,
        root_clsid_info,
        stream_count: analysis.stream_count,
        storage_count: analysis.storage_count,
        warnings: analysis.warnings,
        entries: analysis
            .entries
            .into_iter()
            .map(|entry| {
                let embedded_documents = if depth < MAX_STRUCTURE_DEPTH {
                    entry
                        .embedded_documents
                        .into_iter()
                        .map(|document| {
                            embedded_document_structure_from_core(
                                document,
                                depth + 1,
                                options,
                                render_options.clone(),
                                analyze_raw_embedded_file,
                            )
                        })
                        .collect::<Result<Vec<_>, _>>()?
                        .into_iter()
                        .flatten()
                        .collect()
                } else {
                    Vec::new()
                };
                Ok(CfbEntryStructure {
                    path: entry.path,
                    kind: entry.kind,
                    size: entry.size,
                    sha256: entry.sha256,
                    embedded_documents,
                })
            })
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?,
        package,
        embedded_package,
        ole_objects: analysis
            .ole_objects
            .into_iter()
            .map(|object| {
                cfb_ole_object_structure_from_core(
                    object,
                    depth + 1,
                    options,
                    render_options.clone(),
                )
            })
            .collect::<Result<Vec<_>, _>>()?,
        outlook_attachment,
        outlook_message,
    }))
}

fn cfb_non_default_header_field<T>(major_version: Option<u16>, value: Option<T>) -> Option<T> {
    (major_version != Some(3)).then_some(value).flatten()
}

fn cfb_ole_object_structure_from_core(
    object: docu_core::cfb::CfbOleObject,
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
) -> Result<CfbOleObjectStructure, Box<dyn std::error::Error>> {
    let clsid_info = object.clsid.as_deref().and_then(clsid_structure_from_value);
    let native_streams = object
        .native_streams
        .into_iter()
        .map(|stream| {
            let package = stream
                .package
                .map(|package| {
                    ole_package_structure_from_core(
                        package,
                        depth,
                        options,
                        render_options.clone(),
                        analyze_raw_embedded_file,
                    )
                })
                .transpose()?
                .flatten();
            Ok::<_, Box<dyn std::error::Error>>(CfbOleNativeStreamStructure {
                stream: stream.stream,
                size: stream.size,
                sha256: stream.sha256,
                package,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CfbOleObjectStructure {
        storage: object.storage,
        clsid: object.clsid,
        clsid_info,
        native_streams,
        presentation_streams: object
            .presentation_streams
            .into_iter()
            .map(|stream| CfbOlePresentationStreamStructure {
                stream: stream.stream,
                size: stream.size,
                sha256: stream.sha256,
            })
            .collect(),
    })
}

fn clsid_structure_from_value(value: &str) -> Option<ClsidStructure> {
    let info = docu_core::clsid::lookup_clsid(value)?;
    Some(clsid_structure_from_info(info))
}

fn clsid_structure_from_info(info: &docu_core::clsid::ClsidInfo) -> ClsidStructure {
    ClsidStructure {
        name: info.name.to_string(),
        references: info
            .references
            .iter()
            .map(|reference| (*reference).to_string())
            .collect(),
        notes: info.notes.iter().map(|note| (*note).to_string()).collect(),
    }
}
