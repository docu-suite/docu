use docu_core::report::escape_report_text;
use docu_core::vba::{
    VbaExtractionOptions, VbaModule, VbaModuleKind, VbaPcodeInspection, VbaProjectEntryKind,
    VbaProjectReference, extract_vba_projects_bytes_with_options,
};
use serde::Serialize;

use crate::file_info_hash::sha256_hex;
use crate::file_info_model::FileInfoRenderOptions;
use crate::pcode_bridge::{decode_module_pcode, name_map_for_pcode, pcode_decode_warnings};
use crate::pcode_stomping::compare_source_with_pcode;
use crate::vba_project::vba_project_source_text;
use crate::{DocuError, DocuResult};

#[derive(Clone, Debug, Serialize)]
pub(crate) struct VbaProjectStructure {
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<String>,
    source_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    codepage: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    protected: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    protection: Option<VbaProtectionStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    entries: Vec<VbaProjectEntryStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    references: Vec<VbaProjectReference>,
    possible_vba_stomping: bool,
    modules: Vec<VbaModuleStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    form_properties: Vec<VbaFormPropertyStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    form_controls: Vec<VbaFormControlStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    form_strings: Vec<VbaFormStringStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
struct VbaProtectionStructure {
    cmg_len: usize,
    dpb_len: usize,
    gc_len: usize,
}

#[derive(Clone, Debug, Serialize)]
struct VbaProjectEntryStructure {
    kind: VbaProjectEntryKind,
    name: String,
    raw_value: String,
}

#[derive(Clone, Debug, Serialize)]
struct VbaModuleStructure {
    name: String,
    kind: VbaModuleKind,
    stream: String,
    sha256: String,
    stream_size: usize,
    stream_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_offset: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pcode: Option<VbaPcodeStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
struct VbaPcodeStructure {
    compiled_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    vba_version: Option<u8>,
    big_endian: bool,
    is_64bit: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    line_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    line_table_offset: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pcode_start: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_comparison: Option<VbaPcodeSourceComparisonStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
struct VbaPcodeSourceComparisonStructure {
    possible_stomping: bool,
    pcode_token_count: usize,
    missing_token_count: usize,
    missing_name_count: usize,
    missing_string_count: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    missing_tokens: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
struct VbaFormStringStructure {
    form: String,
    index: usize,
    value: String,
}

#[derive(Clone, Debug, Serialize)]
struct VbaFormPropertyStructure {
    form: String,
    property: String,
    value: String,
}

#[derive(Clone, Debug, Serialize)]
struct VbaFormControlStructure {
    form: String,
    index: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    property: String,
    value: String,
}

pub(crate) fn build_vba_structure(
    file_name: &str,
    raw: &[u8],
    codepage_hint: Option<u16>,
    render_options: FileInfoRenderOptions,
    strict: bool,
) -> DocuResult<Vec<VbaProjectStructure>> {
    let projects = extract_vba_projects_bytes_with_options(
        file_name,
        raw,
        &VbaExtractionOptions {
            project_codepage_hint: codepage_hint,
        },
    )?;
    projects
        .iter()
        .map(|project| {
            let project_source = vba_project_source_text(project);
            let modules = project
                .modules
                .iter()
                .map(|module| {
                    let pcode = module
                        .pcode
                        .as_ref()
                        .map(|pcode| {
                            build_vba_pcode_structure(
                                module,
                                pcode,
                                project.codepage,
                                &project_source,
                                render_options.clone(),
                                strict,
                            )
                        })
                        .transpose()?;
                    Ok(VbaModuleStructure {
                        name: module.name.clone(),
                        kind: module.kind,
                        stream: module.stream_name.clone(),
                        sha256: sha256_hex(&module.source_bytes),
                        stream_size: module.stream_size,
                        stream_sha256: module.stream_sha256.clone(),
                        source_offset: render_options.offsets.then_some(module.source_offset),
                        pcode,
                        warnings: module.warnings.clone(),
                    })
                })
                .collect::<DocuResult<Vec<_>>>()?;
            let possible_vba_stomping = modules.iter().any(|module| {
                module.pcode.as_ref().is_some_and(|pcode| {
                    pcode
                        .source_comparison
                        .as_ref()
                        .is_some_and(|comparison| comparison.possible_stomping)
                })
            });
            Ok(VbaProjectStructure {
                source: non_empty_string(project.source_path.clone()),
                source_sha256: project.source_sha256.clone(),
                codepage: project.codepage,
                name: project.properties.name.clone(),
                id: project.properties.id.clone(),
                protected: project.protection.is_some(),
                protection: project
                    .protection
                    .as_ref()
                    .map(|protection| VbaProtectionStructure {
                        cmg_len: protection.cmg_len,
                        dpb_len: protection.dpb_len,
                        gc_len: protection.gc_len,
                    }),
                entries: project
                    .entries
                    .iter()
                    .map(|entry| VbaProjectEntryStructure {
                        kind: entry.kind,
                        name: entry.name.clone(),
                        raw_value: entry.raw_value.clone(),
                    })
                    .collect(),
                possible_vba_stomping,
                references: project.reference_details.clone(),
                modules,
                form_properties: project
                    .form_properties
                    .iter()
                    .map(|value| VbaFormPropertyStructure {
                        form: value.form.clone(),
                        property: value.property.clone(),
                        value: escape_report_text(&value.value),
                    })
                    .collect(),
                form_controls: project
                    .form_controls
                    .iter()
                    .map(|value| VbaFormControlStructure {
                        form: value.form.clone(),
                        index: value.index,
                        name: value.name.clone(),
                        property: value.property.clone(),
                        value: escape_report_text(&value.value),
                    })
                    .collect(),
                form_strings: project
                    .form_strings
                    .iter()
                    .map(|value| VbaFormStringStructure {
                        form: value.form.clone(),
                        index: value.index,
                        value: escape_report_text(&value.value),
                    })
                    .collect(),
                warnings: project.warnings.clone(),
            })
        })
        .collect()
}

fn build_vba_pcode_structure(
    module: &VbaModule,
    pcode: &VbaPcodeInspection,
    codepage: Option<u16>,
    source_text: &str,
    render_options: FileInfoRenderOptions,
    strict: bool,
) -> DocuResult<VbaPcodeStructure> {
    let mut warnings = pcode.warnings.clone();
    let source_comparison = match decode_module_pcode(module, pcode, codepage) {
        Ok(decoded) => {
            if strict {
                decoded.validate_decoding().map_err(|error| {
                    DocuError::strict_failure("strict VBA P-code decoding failed", error)
                })?;
            }
            warnings.extend(pcode_decode_warnings(&decoded));
            let comparison = compare_vba_source_with_pcode(&decoded, pcode, source_text);
            comparison.possible_stomping.then_some(comparison)
        }
        Err(error) => {
            if strict {
                return Err(DocuError::strict_failure(
                    format!(
                        "strict VBA P-code decoding failed in module {}",
                        module.name
                    ),
                    error,
                ));
            }
            warnings.push(format!("p-code decoding failed: {error}"));
            None
        }
    };
    Ok(VbaPcodeStructure {
        compiled_sha256: pcode.compiled_sha256.clone(),
        version: pcode.version,
        vba_version: pcode.vba_version,
        big_endian: pcode.big_endian,
        is_64bit: pcode.is_64bit,
        line_count: pcode.line_count,
        line_table_offset: render_options
            .offsets
            .then_some(pcode.line_table_offset)
            .flatten(),
        pcode_start: render_options
            .offsets
            .then_some(pcode.pcode_start)
            .flatten(),
        source_comparison,
        warnings,
    })
}

fn compare_vba_source_with_pcode(
    decoded: &vba_pcode::PcodeModule,
    pcode: &VbaPcodeInspection,
    source_text: &str,
) -> VbaPcodeSourceComparisonStructure {
    let name_map = name_map_for_pcode(pcode);
    let comparison = compare_source_with_pcode(decoded, source_text, &name_map);
    VbaPcodeSourceComparisonStructure {
        possible_stomping: comparison.possible_stomping,
        pcode_token_count: comparison.pcode_token_count,
        missing_token_count: comparison.missing_token_count,
        missing_name_count: comparison.missing_name_count,
        missing_string_count: comparison.missing_string_count,
        missing_tokens: comparison.missing_tokens,
    }
}

fn non_empty_string(value: String) -> Option<String> {
    (!value.is_empty()).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcode_bridge::tests::module_with_unknown_pcode;

    #[test]
    fn static_pcode_inventory_preserves_decode_diagnostics() {
        let module = module_with_unknown_pcode();
        let pcode = module.pcode.as_ref().unwrap();
        let info =
            build_vba_pcode_structure(&module, pcode, Some(1252), "", Default::default(), false)
                .unwrap();
        assert_eq!(
            info.warnings,
            [
                "example layout warning",
                "0x00000000: some p-code bytes are not decoded yet",
            ]
        );
        let yaml = serde_yaml::to_string(&info).unwrap();
        assert!(yaml.contains("some p-code bytes are not decoded yet"));
    }

    #[test]
    fn static_pcode_inventory_reports_decoder_failure() {
        let mut module = module_with_unknown_pcode();
        module.pcode.as_mut().unwrap().pcode_start = Some(100);
        let info = build_vba_pcode_structure(
            &module,
            module.pcode.as_ref().unwrap(),
            Some(1252),
            "",
            Default::default(),
            false,
        )
        .unwrap();
        assert!(
            info.warnings
                .iter()
                .any(|warning| warning.starts_with("p-code decoding failed:"))
        );
        assert!(info.source_comparison.is_none());
    }

    #[test]
    fn strict_static_pcode_inventory_rejects_unknown_and_invalid_bytes() {
        let mut module = module_with_unknown_pcode();
        for invalid_start in [false, true] {
            if invalid_start {
                module.pcode.as_mut().unwrap().pcode_start = Some(100);
            }
            let result = build_vba_pcode_structure(
                &module,
                module.pcode.as_ref().unwrap(),
                Some(1252),
                "",
                Default::default(),
                true,
            );
            let error = result.expect_err("strict must fail").to_string();
            assert!(
                error.contains("strict VBA P-code decoding failed"),
                "{error}"
            );
            assert!(error.contains("module Example"), "{error}");
        }
    }
}
