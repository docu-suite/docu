use std::collections::HashMap;
use std::io::{Read, Seek};

use docu_core::excel::SheetType;
use docu_core::ooxml::{
    OoxmlRelationship, binary_spreadsheet_workbook_path, build_zip_path_cache,
    read_content_types_part, read_relationships_part, read_zip_bytes, relationship_part_for_source,
    zip_archive_from_bytes,
};
use docu_core::xlsb::{
    BRT_EXTERN_SHEET, BRT_NAME, XlsbMissingRelationship, XlsbRecordIter, XlsbSheetPathKind,
    parse_xlsb_defined_name, parse_xlsb_extern_sheet_refs, parse_xlsb_workbook_metadata,
    read_xlsb_shared_strings_part, read_xlsb_styles_part, resolve_xlsb_bundle_sheets,
};
use zip::ZipArchive;

// `.xlsb` uses the OOXML package/relationship structure with binary workbook
// parts. Record identifiers and payload layouts below follow [MS-XLSB]:
// https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-xlsb/
// The XML relationship plumbing follows the OPC conventions used by OOXML parts.

use crate::error::{Result, XlmError};

use super::formula_xlsb::parse_xlsb_formula;
use super::staging::{StagedBinarySheet, StagedBinaryWorkbook};
use super::xlsb_sheet::read_sheet;

pub(super) fn load_bytes(name: &str, raw: &[u8]) -> Result<StagedBinaryWorkbook> {
    let mut zip = zip_archive_from_bytes(raw)?;
    load_archive(&mut zip, name.to_string())
}

fn load_archive<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    workbook_name: String,
) -> Result<StagedBinaryWorkbook> {
    let path_cache = build_zip_path_cache(zip);
    let content_types = read_content_types_part(zip)?.unwrap_or_default();
    let workbook_path = binary_spreadsheet_workbook_path(&content_types);
    let rels_path = relationship_part_for_source(&workbook_path);
    let relationships = read_relationships_part(zip, &rels_path)?.unwrap_or_default();
    let strings = read_xlsb_shared_strings_part(zip, &path_cache, &workbook_path, &relationships)?;
    let formats = read_xlsb_styles_part(zip, &path_cache, &workbook_path, &relationships)?;
    let (sheets, defined_names, extern_sheets, is_1904) =
        read_workbook(zip, &path_cache, &workbook_path, &relationships)?;

    let parsed_sheets = sheets
        .into_iter()
        .map(|sheet| {
            let cells = read_sheet(
                zip,
                &path_cache,
                &sheet.name,
                &sheet.path,
                &sheet.kind,
                &strings,
                &formats,
                &extern_sheets,
                &defined_names,
                is_1904,
            )?;
            Ok(StagedBinarySheet {
                name: sheet.name,
                kind: sheet.kind,
                cells,
                row_attributes: Default::default(),
                default_cell_attributes: Default::default(),
                default_height: None,
            })
        })
        .collect::<Result<Vec<_>>>()?;

    Ok(StagedBinaryWorkbook {
        name: workbook_name,
        applied_password: None,
        sheets: parsed_sheets,
        defined_names,
        external_function_names: Vec::new(),
    })
}

#[derive(Clone, Debug)]
struct WorkbookSheet {
    name: String,
    path: String,
    kind: SheetType,
}

fn read_workbook<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    path_cache: &HashMap<String, String>,
    workbook_path: &str,
    relationships: &[OoxmlRelationship],
) -> Result<(Vec<WorkbookSheet>, Vec<(String, String)>, Vec<String>, bool)> {
    let bytes = read_zip_bytes(zip, path_cache, workbook_path)?
        .ok_or_else(|| XlmError::InvalidInput("XLSB workbook.bin not found".to_string()))?;
    let mut defined_names = Vec::new();
    let mut extern_sheets = Vec::new();
    let metadata = parse_xlsb_workbook_metadata(&bytes)?;
    let sheets = resolve_workbook_sheets(metadata.sheets, relationships)?;
    for record in XlsbRecordIter::new(&bytes) {
        let record = record?;
        match record.typ {
            BRT_EXTERN_SHEET => {
                extern_sheets = parse_extern_sheets(record.data, &sheets);
            }
            BRT_NAME => {
                if let Some((name, formula)) =
                    parse_defined_name(record.data, &extern_sheets, &defined_names)?
                {
                    defined_names.push((name, formula));
                }
            }
            _ => {}
        }
    }
    Ok((sheets, defined_names, extern_sheets, metadata.is_1904))
}

fn resolve_workbook_sheets(
    sheets: Vec<docu_core::xlsb::XlsbBundleSheet>,
    relationships: &[OoxmlRelationship],
) -> Result<Vec<WorkbookSheet>> {
    resolve_xlsb_bundle_sheets(
        sheets,
        relationships,
        XlsbMissingRelationship::UseRelationshipIdAsPath,
    )
    .into_iter()
    .map(|sheet| {
        if sheet.relationship_missing {
            log::warn!(
                "anomaly: XLSB parse: missing relationship {:?}, using relationship id as path",
                sheet.rel_id
            );
        }
        let kind = match sheet.path_kind {
            XlsbSheetPathKind::Dialog => SheetType::Worksheet,
            XlsbSheetPathKind::Unknown(other) => {
                return Err(XlmError::InvalidInput(format!(
                    "unknown sheet path segment {other:?}"
                )));
            }
            _ => sheet
                .path_kind
                .sheet_type()
                .ok_or_else(|| XlmError::InvalidInput("unknown sheet path segment".to_string()))?,
        };
        Ok(WorkbookSheet {
            name: sheet.name,
            path: sheet.path,
            kind,
        })
    })
    .collect()
}

fn parse_extern_sheets(data: &[u8], sheets: &[WorkbookSheet]) -> Vec<String> {
    parse_xlsb_extern_sheet_refs(data)
        .into_iter()
        .map(|sheet_ref| match sheet_ref.itab_first {
            -2 => "#ThisWorkbook".to_string(),
            -1 => "#InvalidWorkSheet".to_string(),
            index if index >= 0 => sheets
                .get(index as usize)
                .map_or("#Unknown".to_string(), |sheet| sheet.name.clone()),
            _ => "#Unknown".to_string(),
        })
        .collect()
}

fn parse_defined_name(
    data: &[u8],
    extern_sheets: &[String],
    defined_names: &[(String, String)],
) -> Result<Option<(String, String)>> {
    let Some(defined_name) = parse_xlsb_defined_name(data)? else {
        return Ok(None);
    };
    let name = defined_name.name;
    if defined_name.formula_data.is_empty() {
        return Ok(Some((name, String::new())));
    }
    let formula = parse_xlsb_formula(defined_name.formula_data, extern_sheets, defined_names)
        .unwrap_or_else(|error| {
            log::warn!("XLSB defined-name formula parse failed for {name:?}: {error}");
            format!("PARSE.ERROR({error})")
        });
    Ok(Some((name, formula)))
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use docu_core::excel::SheetType;
    use docu_core::xlsb::{BRT_FMLA_NUM, BRT_ROW_HDR};
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use super::load_bytes;

    #[test]
    fn xlsb_loader_uses_shared_cached_cells_and_overlays_formulas() {
        let raw = sample_xlsb_with_cached_formula_cell();
        let workbook = load_bytes("book.xlsb", &raw).unwrap();

        assert_eq!(workbook.sheets.len(), 1);
        let sheet = &workbook.sheets[0];
        assert_eq!(sheet.name, "Macro1");
        assert!(matches!(sheet.kind, SheetType::Macro));
        assert_eq!(
            sheet.cells.get("A1").and_then(|cell| cell.value.as_deref()),
            Some("cached text")
        );
        let formula_cell = sheet.cells.get("B1").unwrap();
        assert_eq!(formula_cell.value.as_deref(), Some("42"));
        assert_eq!(formula_cell.formula.as_deref(), Some("7"));
    }

    fn sample_xlsb_with_cached_formula_cell() -> Vec<u8> {
        let mut raw = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut raw);
            let options = SimpleFileOptions::default();
            zip.start_file(docu_core::ooxml::CONTENT_TYPES_PART, options)
                .unwrap();
            zip.write_all(
                format!(
                    r#"<Types><Override PartName="/xl/workbook.bin" ContentType="{}"/></Types>"#,
                    docu_core::ooxml::XLSB_WORKBOOK_CT
                )
                .as_bytes(),
            )
            .unwrap();
            zip.start_file("xl/_rels/workbook.bin.rels", options)
                .unwrap();
            zip.write_all(
                br#"<Relationships><Relationship Id="rId1" Type="http://schemas.microsoft.com/office/2006/relationships/xlMacrosheet" Target="macrosheets/sheet1.bin"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.bin"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.bin"/></Relationships>"#,
            )
            .unwrap();

            let mut workbook = Vec::new();
            let mut bundle = vec![0; 8];
            let rel_units = "rId1".encode_utf16().collect::<Vec<_>>();
            bundle.extend_from_slice(&(rel_units.len() as u32).to_le_bytes());
            for unit in rel_units {
                bundle.extend_from_slice(&unit.to_le_bytes());
            }
            bundle.extend(wide_string("Macro1"));
            workbook.extend(record(docu_core::xlsb::BRT_BUNDLE_SH, &bundle));
            zip.start_file("xl/workbook.bin", options).unwrap();
            zip.write_all(&workbook).unwrap();

            let mut strings = Vec::new();
            let mut item = vec![0];
            item.extend(wide_string("cached text"));
            strings.extend(record(docu_core::xlsb::BRT_SST_ITEM, &item));
            zip.start_file("xl/sharedStrings.bin", options).unwrap();
            zip.write_all(&strings).unwrap();

            let mut styles = Vec::new();
            styles.extend(record(docu_core::xlsb::BRT_XF, &[0, 0, 0, 0]));
            zip.start_file("xl/styles.bin", options).unwrap();
            zip.write_all(&styles).unwrap();

            let mut sheet = Vec::new();
            sheet.extend(record(BRT_ROW_HDR, &0u32.to_le_bytes()));
            let mut shared = cell_prefix(0);
            shared.extend_from_slice(&0u32.to_le_bytes());
            sheet.extend(record(docu_core::xlsb::BRT_CELL_ISST, &shared));
            let mut formula = cell_prefix(1);
            formula.extend_from_slice(&42.0f64.to_le_bytes());
            formula.extend_from_slice(&[0, 0]);
            formula.extend_from_slice(&3u32.to_le_bytes());
            formula.extend_from_slice(&[0x1e, 7, 0]);
            sheet.extend(record(BRT_FMLA_NUM, &formula));
            zip.start_file("xl/macrosheets/sheet1.bin", options)
                .unwrap();
            zip.write_all(&sheet).unwrap();
            zip.finish().unwrap();
        }
        raw.into_inner()
    }

    fn record(typ: u16, data: &[u8]) -> Vec<u8> {
        let mut output = var_u16(typ);
        output.extend(var_usize(data.len()));
        output.extend_from_slice(data);
        output
    }

    fn var_u16(mut value: u16) -> Vec<u8> {
        let mut output = Vec::new();
        loop {
            let mut byte = (value & 0x7f) as u8;
            value >>= 7;
            if value != 0 {
                byte |= 0x80;
            }
            output.push(byte);
            if value == 0 {
                break;
            }
        }
        output
    }

    fn var_usize(mut value: usize) -> Vec<u8> {
        let mut output = Vec::new();
        loop {
            let mut byte = (value & 0x7f) as u8;
            value >>= 7;
            if value != 0 {
                byte |= 0x80;
            }
            output.push(byte);
            if value == 0 {
                break;
            }
        }
        output
    }

    fn wide_string(text: &str) -> Vec<u8> {
        let units = text.encode_utf16().collect::<Vec<_>>();
        let mut output = (units.len() as u32).to_le_bytes().to_vec();
        for unit in units {
            output.extend_from_slice(&unit.to_le_bytes());
        }
        output
    }

    fn cell_prefix(col_zero: u32) -> Vec<u8> {
        let mut output = col_zero.to_le_bytes().to_vec();
        output.extend_from_slice(&[0, 0, 0, 0]);
        output
    }
}
