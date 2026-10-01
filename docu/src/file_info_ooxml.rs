use std::collections::BTreeMap;

use docu_core::AnalysisOptions;
use docu_core::ooxml::{
    OoxmlPackageEntries, OoxmlPartKind, OoxmlRelationship as CoreOoxmlRelationship,
    OoxmlRelationshipKind, is_embedded_document_part, parse_content_types,
    read_ooxml_package_entries,
};
use serde::Serialize;

use crate::file_info_hash::sha256_hex;
use crate::file_info_model::{FileInfoRenderOptions, is_false};
use crate::file_info_structure::FileStructure;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct StructureRelationship {
    #[serde(skip)]
    pub(crate) source: String,
    pub(crate) id: String,
    #[serde(rename = "type")]
    pub(crate) raw_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) role: Option<OoxmlRelationshipKind>,
    #[serde(skip_serializing_if = "is_false")]
    pub(crate) unknown_type: bool,
    pub(crate) target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) target_mode: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct StructEntry {
    path: String,
    sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    content_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    part_kind: Option<OoxmlPartKind>,
    #[serde(skip_serializing_if = "is_false")]
    pub(crate) unknown_part: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    relationships: Vec<StructureRelationship>,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<Box<FileStructure>>,
}

impl StructureRelationship {
    fn from_core(relationship: CoreOoxmlRelationship) -> Self {
        let raw_kind = relationship
            .relationship_type
            .rsplit('/')
            .next()
            .unwrap_or(relationship.relationship_type.as_str())
            .to_string();
        let role = relationship
            .kind
            .is_known()
            .then_some(relationship.kind)
            .filter(|role| !relationship_role_repeats_type(role.label(), &raw_kind));
        Self {
            source: relationship.source,
            id: relationship.id,
            raw_type: raw_kind,
            role,
            unknown_type: !relationship.kind.is_known(),
            target: relationship.target,
            target_mode: relationship.target_mode,
        }
    }
}

pub(crate) fn collect_ooxml_relationships_from_entries(
    entries: &OoxmlPackageEntries,
    options: &AnalysisOptions,
) -> Result<BTreeMap<String, Vec<StructureRelationship>>, Box<dyn std::error::Error>> {
    let mut relationships = BTreeMap::<String, Vec<StructureRelationship>>::new();
    for entry in &entries.entries {
        if !entry.name.ends_with(".rels") {
            continue;
        }
        let text = String::from_utf8_lossy(&entry.bytes);
        for relationship in docu_core::ooxml::parse_relationships(&entry.name, &text) {
            if options.strict && !relationship.kind.is_known() {
                return Err(format!(
                    "strict OOXML relationship type unknown: {} {} {}",
                    entry.name, relationship.id, relationship.relationship_type
                )
                .into());
            }
            let relationship = StructureRelationship::from_core(relationship);
            relationships
                .entry(relationship.source.clone())
                .or_default()
                .push(relationship);
        }
    }
    for values in relationships.values_mut() {
        values.sort_by(|left, right| left.id.cmp(&right.id));
    }
    Ok(relationships)
}

pub(crate) fn build_ooxml_struct<AnalyzeEmbedded>(
    raw: &[u8],
    depth: usize,
    options: &AnalysisOptions,
    render_options: FileInfoRenderOptions,
    mut analyze_embedded_file: AnalyzeEmbedded,
) -> Result<(Vec<StructureRelationship>, Vec<StructEntry>), Box<dyn std::error::Error>>
where
    AnalyzeEmbedded: FnMut(
        &str,
        &[u8],
        usize,
        &AnalysisOptions,
        FileInfoRenderOptions,
    ) -> Result<Option<Box<FileStructure>>, Box<dyn std::error::Error>>,
{
    let ooxml_entries = read_ooxml_package_entries(raw)?;
    let content_types = ooxml_entries
        .entry_text(docu_core::ooxml::CONTENT_TYPES_PART)
        .map(|text| parse_content_types(&text))
        .unwrap_or_default();
    let mut relationships_by_source =
        collect_ooxml_relationships_from_entries(&ooxml_entries, options)?;
    let root_relationships = relationships_by_source.remove("/").unwrap_or_default();
    let mut entries = Vec::new();
    for entry in &ooxml_entries.entries {
        let name = entry.name.clone();
        let bytes = entry.bytes.clone();
        let content_type = content_types.for_part(&name).map(str::to_string);
        let part_kind = docu_core::ooxml::classify_part(&name, content_types.for_part(&name));
        if options.strict && part_kind == OoxmlPartKind::Unknown && content_type.is_some() {
            return Err(format!(
                "strict OOXML part kind unknown: {name} ({})",
                content_type.as_deref().unwrap_or("no content type")
            )
            .into());
        }
        let file = if is_embedded_document_part(&name, &content_types) {
            let embedded_name = name.rsplit('/').next().unwrap_or(&name);
            analyze_embedded_file(
                embedded_name,
                &bytes,
                depth + 1,
                options,
                render_options.clone(),
            )?
        } else {
            None
        };
        entries.push(StructEntry {
            path: name.clone(),
            sha256: sha256_hex(&bytes),
            content_type,
            part_kind: part_kind_for_report(part_kind),
            unknown_part: part_kind == OoxmlPartKind::Unknown
                && content_types.for_part(&name).is_some(),
            relationships: relationships_by_source
                .remove(name.as_str())
                .unwrap_or_default(),
            file,
        });
    }

    entries.sort_by(|left, right| left.path.cmp(&right.path));
    Ok((root_relationships, entries))
}

fn relationship_role_repeats_type(role: &str, raw_kind: &str) -> bool {
    let role_key = compact_ooxml_label(role);
    let type_key = compact_ooxml_label(raw_kind);
    role_key == type_key
        || matches!(
            (role_key.as_str(), type_key.as_str()),
            ("activex", "activexcontrol")
                | ("activex", "activexcontrolbinary")
                | ("externallink", "externallink")
                | ("vmldrawing", "vmldrawing")
                | ("sheetmetadata", "sheetmetadata")
                | ("printersettings", "printersettings")
                | ("binaryindex", "xlbinaryindex")
                | ("calcchain", "calcchain")
                | ("fonttable", "fonttable")
                | ("customproperties", "customproperties")
                | ("themeoverride", "themeoverride")
                | ("chartstyle", "chartstyle")
                | ("chartstyle", "chartcolorstyle")
                | ("chartex", "chartex")
                | ("dialogsheet", "dialogsheet")
                | ("vbadata", "wordvbadata")
                | ("attachedtoolbars", "attachedtoolbars")
        )
}

fn compact_ooxml_label(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn part_kind_for_report(kind: OoxmlPartKind) -> Option<OoxmlPartKind> {
    kind.is_known().then_some(kind)
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write as IoWrite};

    use docu_core::AnalysisOptions;
    use docu_core::ooxml::{OoxmlPackageEntries, OoxmlPackageEntry};
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use crate::file_info_model::FileInfoRenderOptions;
    use crate::file_info_structure::FileStructure;

    use super::{build_ooxml_struct, collect_ooxml_relationships_from_entries};

    fn zip_package(entries: &[(&str, &str)]) -> Vec<u8> {
        let mut raw = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut raw);
            let options = SimpleFileOptions::default();
            for (name, text) in entries {
                zip.start_file(*name, options).unwrap();
                zip.write_all(text.as_bytes()).unwrap();
            }
            zip.finish().unwrap();
        }
        raw.into_inner()
    }

    fn no_embedded_file(
        _name: &str,
        _bytes: &[u8],
        _depth: usize,
        _options: &AnalysisOptions,
        _render_options: FileInfoRenderOptions,
    ) -> Result<Option<Box<FileStructure>>, Box<dyn std::error::Error>> {
        Ok(None)
    }

    #[test]
    fn ooxml_relationship_projection_compacts_redundant_role_labels() {
        let entries = OoxmlPackageEntries {
            entries: vec![OoxmlPackageEntry {
                name: "_rels/.rels".to_string(),
                bytes: br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/oleObject" Target="embeddings/oleObject1.bin"/>
<Relationship Id="rId3" Type="http://example.invalid/customRelationship" Target="custom.bin"/>
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/vmlDrawing" Target="drawings/vmlDrawing1.vml"/>
</Relationships>"#
                    .to_vec(),
            }],
        };

        let mut relationships =
            collect_ooxml_relationships_from_entries(&entries, &AnalysisOptions::default())
                .unwrap();
        let root = relationships.remove("/").expect("root relationships");

        assert_eq!(root[0].id, "rId1");
        assert_eq!(root[0].raw_type, "vmlDrawing");
        assert_eq!(root[0].role, None);
        assert_eq!(root[1].id, "rId2");
        assert_eq!(root[1].raw_type, "oleObject");
        assert_eq!(root[1].role, None);
        assert_eq!(root[2].id, "rId3");
        assert_eq!(root[2].raw_type, "customRelationship");
        assert!(root[2].unknown_type);
    }

    #[test]
    fn strict_ooxml_structure_rejects_unknown_part_kind() {
        let raw = zip_package(&[
            (
                "[Content_Types].xml",
                r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Override PartName="/custom/unknown.xml" ContentType="application/x-docu-test-unknown"/>
</Types>"#,
            ),
            ("custom/unknown.xml", "<x/>"),
        ]);

        let tolerant = build_ooxml_struct(
            &raw,
            0,
            &AnalysisOptions { strict: false },
            FileInfoRenderOptions::default(),
            no_embedded_file,
        )
        .unwrap();
        assert!(tolerant.1.iter().any(|entry| entry.unknown_part));

        let error = build_ooxml_struct(
            &raw,
            0,
            &AnalysisOptions { strict: true },
            FileInfoRenderOptions::default(),
            no_embedded_file,
        )
        .expect_err("strict mode should reject unknown OOXML part vocabulary");
        assert!(error.to_string().contains("strict OOXML part kind unknown"));
    }

    #[test]
    fn strict_ooxml_structure_rejects_unknown_relationship_type() {
        let raw = zip_package(&[
            (
                "[Content_Types].xml",
                r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="xml" ContentType="application/xml"/>
</Types>"#,
            ),
            (
                "_rels/.rels",
                r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://example.invalid/relationships/unknownDocuRel" Target="custom.xml"/>
</Relationships>"#,
            ),
            ("custom.xml", "<x/>"),
        ]);

        let tolerant = build_ooxml_struct(
            &raw,
            0,
            &AnalysisOptions { strict: false },
            FileInfoRenderOptions::default(),
            no_embedded_file,
        )
        .unwrap();
        assert!(
            tolerant
                .0
                .iter()
                .any(|relationship| relationship.unknown_type)
        );

        let error = build_ooxml_struct(
            &raw,
            0,
            &AnalysisOptions { strict: true },
            FileInfoRenderOptions::default(),
            no_embedded_file,
        )
        .expect_err("strict mode should reject unknown OOXML relationship vocabulary");
        assert!(
            error
                .to_string()
                .contains("strict OOXML relationship type unknown")
        );
    }
}
