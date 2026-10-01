use docu_core::{AnalysisOptions, ContainerKind, DocumentSummary};

use crate::file_info_cfb::{
    build_cfb_structure, build_ole_object_structure, malformed_ole_structure_from_core,
};
use crate::file_info_crypto::{
    build_decrypted_package_structure, build_encryption_structure,
    build_powerpoint_decryption_structure,
};
use crate::file_info_hash::sha256_hex;
use crate::file_info_mime::build_internet_message_structure;
use crate::file_info_model::FileInfoRenderOptions;
use crate::file_info_onenote::build_onenote_structure;
use crate::file_info_ooxml::build_ooxml_struct;
use crate::file_info_rtf::build_rtf_structure;
use crate::file_info_structure::{FileInfoSnapshot, FileStructure};
use crate::file_info_summary::{
    build_direct_features, build_inherited_features, build_metadata_structure,
};
use crate::file_info_sylk::build_sylk_structure;
use crate::passwords::password_for_bytes;
use crate::vba_file_info::build_vba_structure;

pub(crate) const MAX_STRUCTURE_DEPTH: usize = 8;

pub(crate) fn render_document_file_info(
    file_name: &str,
    raw: &[u8],
    summary: &DocumentSummary,
    options: &AnalysisOptions,
    password: Option<&str>,
    render_options: FileInfoRenderOptions,
) -> Result<String, Box<dyn std::error::Error>> {
    let full = render_options.full;
    let file_info = FileInfoSnapshot {
        file: build_file_structure(
            file_name,
            raw,
            summary,
            0,
            options,
            password,
            render_options,
        )?,
    };
    render_file_info_yaml(&file_info, full)
}

fn render_file_info_yaml(
    file_info: &FileInfoSnapshot,
    full: bool,
) -> Result<String, Box<dyn std::error::Error>> {
    if full {
        return Ok(serde_yaml::to_string(file_info)?);
    }

    let mut value = serde_yaml::to_value(file_info)?;
    prune_compact_yaml_value(&mut value);
    Ok(serde_yaml::to_string(&value)?)
}

fn prune_compact_yaml_value(value: &mut serde_yaml::Value) -> bool {
    match value {
        serde_yaml::Value::Null => false,
        serde_yaml::Value::Bool(false) => false,
        serde_yaml::Value::Sequence(items) => {
            items.retain_mut(prune_compact_yaml_value);
            !items.is_empty()
        }
        serde_yaml::Value::Mapping(mapping) => {
            let items = std::mem::take(mapping);
            for (key, mut value) in items {
                if prune_compact_yaml_value(&mut value) {
                    mapping.insert(key, value);
                }
            }
            !mapping.is_empty()
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::prune_compact_yaml_value;

    #[test]
    fn compact_file_info_yaml_prunes_empty_false_and_null_values() {
        let mut value: serde_yaml::Value = serde_yaml::from_str(
            r#"
file:
  name: sample.doc
  size: 0
  encrypted: false
  macro: true
  empty_text: ""
  missing: null
  empty_list: []
  empty_map: {}
  nested:
    absent: false
    value: 7
"#,
        )
        .unwrap();

        assert!(prune_compact_yaml_value(&mut value));

        let rendered = serde_yaml::to_string(&value).unwrap();
        assert!(rendered.contains("name: sample.doc"));
        assert!(rendered.contains("size: 0"));
        assert!(rendered.contains("macro: true"));
        assert!(rendered.contains("empty_text: ''"));
        assert!(rendered.contains("value: 7"));
        assert!(!rendered.contains("encrypted"));
        assert!(!rendered.contains("missing"));
        assert!(!rendered.contains("empty_list"));
        assert!(!rendered.contains("empty_map"));
        assert!(!rendered.contains("absent"));
    }
}

fn build_file_structure(
    name: &str,
    raw: &[u8],
    summary: &DocumentSummary,
    depth: usize,
    options: &AnalysisOptions,
    password: Option<&str>,
    render_options: FileInfoRenderOptions,
) -> Result<FileStructure, Box<dyn std::error::Error>> {
    let (relationships, entries) =
        if depth < MAX_STRUCTURE_DEPTH && summary.container == ContainerKind::OoxmlZip {
            build_ooxml_struct(
                raw,
                depth,
                options,
                render_options.clone(),
                analyze_raw_embedded_file,
            )?
        } else {
            (Vec::new(), Vec::new())
        };
    let ole = docu_core::ole::parse_ole_object(raw)
        .map(|object| build_ole_object_structure(&object, depth, options, render_options.clone()))
        .transpose()?
        .flatten();

    Ok(FileStructure {
        name: (!name.trim().is_empty()).then(|| name.to_string()),
        sha256: sha256_hex(raw),
        size: summary.size,
        container: summary.container,
        format: summary.format,
        office_family: summary.office_family,
        encryption: build_encryption_structure(raw, summary, password),
        metadata: build_metadata_structure(&summary.metadata),
        features: build_direct_features(summary),
        inherited_features: build_inherited_features(summary),
        dde: summary.dde.clone(),
        exploits: summary.exploits.clone(),
        warnings: summary.warnings.clone(),
        unsupported_features: summary.unsupported_features.clone(),
        decrypted_package: build_decrypted_package_structure(
            name,
            raw,
            summary,
            depth,
            MAX_STRUCTURE_DEPTH,
            options,
            password,
            render_options.clone(),
            build_file_structure,
        )?,
        powerpoint_decryption: build_powerpoint_decryption_structure(raw, summary, password)?,
        relationships,
        entries,
        rtf: build_rtf_structure(
            raw,
            depth,
            MAX_STRUCTURE_DEPTH,
            options,
            render_options.clone(),
            build_ole_object_structure,
            malformed_ole_structure_from_core,
            build_cfb_structure,
            analyze_raw_embedded_file,
        )?,
        cfb: build_cfb_structure(raw, depth, options, render_options.clone())?,
        ole,
        internet_message: build_internet_message_structure(
            raw,
            summary,
            depth,
            MAX_STRUCTURE_DEPTH,
            options,
            render_options.clone(),
            analyze_raw_embedded_file,
        )?,
        sylk: build_sylk_structure(raw, summary, options)?,
        onenote: build_onenote_structure(
            raw,
            summary,
            depth,
            options,
            render_options.clone(),
            analyze_raw_embedded_file,
        )?,
        vba_projects: if summary.vba_project {
            build_vba_structure(
                name,
                raw,
                summary.metadata.codepage,
                render_options,
                options.strict,
            )?
        } else {
            Vec::new()
        },
    })
}

pub(crate) fn analyze_raw_embedded_file(
    name: &str,
    bytes: &[u8],
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
) -> Result<Option<Box<FileStructure>>, Box<dyn std::error::Error>> {
    if depth > MAX_STRUCTURE_DEPTH {
        return Ok(None);
    }
    let summary = match docu_core::analyze_document_bytes_with_options(name, bytes, options) {
        Ok(summary) => summary,
        Err(_) => return Ok(None),
    };
    if summary.container.to_string() == "unknown" && summary.format.to_string() == "unknown" {
        return Ok(None);
    }
    let password = password_for_bytes(&render_options.passwords, bytes).map(str::to_string);
    Ok(Some(Box::new(build_file_structure(
        name,
        bytes,
        &summary,
        depth,
        options,
        password.as_deref(),
        render_options,
    )?)))
}

pub(crate) fn analyze_raw_embedded_package_file(
    name: &str,
    bytes: &[u8],
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
) -> Result<(Option<Box<FileStructure>>, Vec<String>), Box<dyn std::error::Error>> {
    if depth > MAX_STRUCTURE_DEPTH {
        return Ok((None, Vec::new()));
    }
    let summary = match docu_core::analyze_document_bytes_with_options(name, bytes, options) {
        Ok(summary) => summary,
        Err(error) => {
            return Ok((
                None,
                vec![format!("embedded package analysis skipped: {error}")],
            ));
        }
    };
    if summary.container.to_string() == "unknown" && summary.format.to_string() == "unknown" {
        return Ok((
            None,
            vec!["embedded package analysis skipped: unknown format".to_string()],
        ));
    }
    let password = password_for_bytes(&render_options.passwords, bytes).map(str::to_string);
    Ok((
        Some(Box::new(build_file_structure(
            name,
            bytes,
            &summary,
            depth,
            options,
            password.as_deref(),
            render_options,
        )?)),
        Vec::new(),
    ))
}
