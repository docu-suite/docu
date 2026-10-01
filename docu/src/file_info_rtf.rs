use docu_core::AnalysisOptions;
use serde::Serialize;

use crate::embedded_runtime::embedded_cfb_payload;
use crate::file_info_cfb::{CfbStructure, MalformedOleStructure, OleObjectStructure};
use crate::file_info_hash::sha256_hex;
use crate::file_info_model::FileInfoRenderOptions;
use crate::file_info_structure::FileStructure;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct RtfStructure {
    object_groups: usize,
    objdata_groups: usize,
    has_obfuscated_objdata: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    objects: Vec<RtfObjectStructure>,
}

#[derive(Clone, Debug, Serialize)]
struct RtfObjectStructure {
    id: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    index: Option<String>,
    sha256: String,
    size: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    ole: Option<OleObjectStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    malformed_ole: Option<MalformedOleStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cfb_offset: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cfb: Option<CfbStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<Box<FileStructure>>,
}

pub(crate) fn build_rtf_structure<BuildOle, BuildMalformedOle, BuildCfb, AnalyzeEmbedded>(
    raw: &[u8],
    depth: usize,
    max_depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
    mut build_ole_object: BuildOle,
    mut malformed_ole_structure: BuildMalformedOle,
    mut build_cfb: BuildCfb,
    mut analyze_embedded_file: AnalyzeEmbedded,
) -> Result<Option<RtfStructure>, Box<dyn std::error::Error>>
where
    BuildOle: FnMut(
        &docu_core::ole::OleObject,
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> Result<Option<OleObjectStructure>, Box<dyn std::error::Error>>,
    BuildMalformedOle: FnMut(docu_core::ole::OleObjectCandidate) -> MalformedOleStructure,
    BuildCfb: FnMut(
        &[u8],
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> Result<Option<CfbStructure>, Box<dyn std::error::Error>>,
    AnalyzeEmbedded: FnMut(
        &str,
        &[u8],
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> Result<Option<Box<FileStructure>>, Box<dyn std::error::Error>>,
{
    let Some(summary) = docu_core::rtf::analyze_rtf_bytes(raw) else {
        return Ok(None);
    };
    let objects = if depth >= max_depth {
        Vec::new()
    } else {
        docu_core::rtf::extract_objdata(raw)
            .into_iter()
            .map(|object| {
                let parsed_ole = docu_core::ole::parse_ole_object(&object.bytes);
                let ole = parsed_ole
                    .as_ref()
                    .and_then(|ole| {
                        build_ole_object(ole, depth + 1, options, render_options.clone())
                            .transpose()
                    })
                    .transpose()?;
                let malformed_ole = if parsed_ole.is_none() {
                    docu_core::ole::parse_ole_object_candidate(&object.bytes)
                        .map(&mut malformed_ole_structure)
                } else {
                    None
                };
                let payload = parsed_ole
                    .as_ref()
                    .map(|ole| ole.data.as_slice())
                    .unwrap_or(object.bytes.as_slice());
                let cfb_payload = embedded_cfb_payload(&payload);
                let (cfb_offset, cfb, file) = if let Some((offset, bytes)) = cfb_payload {
                    (
                        render_options.offsets.then_some(offset),
                        build_cfb(bytes, depth + 1, options, render_options.clone())?,
                        analyze_embedded_file(
                            "",
                            bytes,
                            depth + 1,
                            options,
                            render_options.clone(),
                        )?,
                    )
                } else {
                    (
                        None,
                        None,
                        if parsed_ole.is_none() {
                            analyze_embedded_file(
                                "",
                                &object.bytes,
                                depth + 1,
                                options,
                                render_options.clone(),
                            )?
                        } else {
                            None
                        },
                    )
                };
                Ok(RtfObjectStructure {
                    id: object.index.saturating_sub(1),
                    index: render_options
                        .offsets
                        .then(|| rtfobj_index_label(object.source_offset)),
                    sha256: sha256_hex(&object.bytes),
                    size: object.bytes.len(),
                    ole,
                    malformed_ole,
                    cfb_offset,
                    cfb,
                    file,
                })
            })
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
    };

    Ok(Some(RtfStructure {
        object_groups: summary.object_groups,
        objdata_groups: summary.objdata_groups,
        has_obfuscated_objdata: summary.has_obfuscated_objdata,
        objects,
    }))
}

fn rtfobj_index_label(offset: usize) -> String {
    format!("{offset:08X}h")
}
