use std::io::{Read, Seek};

use docu_core::excel::SheetType;
use docu_core::ooxml::{
    parse_spreadsheet_workbook_metadata, read_content_types_part, read_relationships_part,
    read_spreadsheet_shared_strings_part, read_zip_text, relationship_part_for_source,
    resolve_spreadsheet_workbook_sheets, xml_spreadsheet_workbook_path, zip_archive_from_bytes,
};
use zip::ZipArchive;

use super::defined_names::parse_spreadsheet_defined_names;
use super::ooxml_sheet::load_spreadsheet_sheet;
use crate::error::{Result, XlmError};
use crate::model::Workbook;

pub(super) fn load_xlsm_bytes(name: &str, raw: &[u8]) -> Result<Workbook> {
    let mut archive = zip_archive_from_bytes(raw)?;
    load_xlsm_archive(&mut archive, name.to_string())
}

fn load_xlsm_archive<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    workbook_name: String,
) -> Result<Workbook> {
    // [ECMA-376] OPC packages identify the workbook part via `[Content_Types].xml`.
    let content_types = read_content_types_part(archive)?
        .ok_or_else(|| XlmError::InvalidInput("missing [Content_Types].xml".to_string()))?;
    let workbook_path = xml_spreadsheet_workbook_path(&content_types);

    let workbook_xml = read_zip_text(archive, &workbook_path)?
        .ok_or_else(|| XlmError::InvalidInput(format!("missing workbook part {workbook_path}")))?;
    let rels_path = relationship_part_for_source(&workbook_path);
    let relationships_vec = read_relationships_part(archive, &rels_path)?
        .ok_or_else(|| XlmError::InvalidInput(format!("missing workbook rels part {rels_path}")))?;

    let workbook_metadata = parse_spreadsheet_workbook_metadata(&workbook_xml)?;
    let defined_names = parse_spreadsheet_defined_names(&workbook_metadata.defined_names);
    let sheets = resolve_spreadsheet_workbook_sheets(workbook_metadata.sheets, &relationships_vec);
    let shared_strings =
        read_spreadsheet_shared_strings_part(archive, &workbook_path, &relationships_vec)?
            .unwrap_or_default();

    let mut workbook = Workbook::new(workbook_name);
    workbook.set_defined_names(defined_names);

    let macro_names = sheets
        .iter()
        .filter(|sheet| sheet.relationship_kind.is_xlm_macro())
        .map(|sheet| sheet.name.clone())
        .collect::<Vec<_>>();

    for sheet_info in sheets {
        let Some(sheet_type) = sheet_info.relationship_kind.spreadsheet_sheet_type() else {
            continue;
        };
        if !matches!(sheet_type, SheetType::Macro | SheetType::Worksheet) {
            continue;
        }

        let sheet_path = sheet_info.target.as_str();
        let Some(sheet_xml) = read_zip_text(archive, &sheet_path)? else {
            continue;
        };
        let sheet = load_spreadsheet_sheet(
            &sheet_info.name,
            sheet_type.clone(),
            &sheet_xml,
            &shared_strings,
            &macro_names,
        )?;
        workbook.insert_sheet(sheet);
    }

    Ok(workbook)
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use super::load_xlsm_bytes;

    #[test]
    fn load_xlsm_decodes_spreadsheet_escaped_cached_values() {
        let mut raw = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut raw);
            let options = SimpleFileOptions::default();
            zip.start_file(docu_core::ooxml::CONTENT_TYPES_PART, options)
                .unwrap();
            zip.write_all(
                format!(
                    r#"<Types><Override PartName="/xl/workbook.xml" ContentType="{}"/></Types>"#,
                    docu_core::ooxml::XLSM_WORKBOOK_CT
                )
                .as_bytes(),
            )
            .unwrap();
            zip.start_file("xl/workbook.xml", options).unwrap();
            zip.write_all(
                br#"<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Macro1" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
            )
            .unwrap();
            zip.start_file("xl/_rels/workbook.xml.rels", options)
                .unwrap();
            zip.write_all(
                br#"<Relationships><Relationship Id="rId1" Type="http://schemas.microsoft.com/office/2006/relationships/xlMacrosheet" Target="macrosheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#,
            )
            .unwrap();
            zip.start_file("xl/sharedStrings.xml", options).unwrap();
            zip.write_all(br#"<sst><si><t>hello_x001F__x005F_x001F_</t></si></sst>"#)
                .unwrap();
            zip.start_file("xl/macrosheets/sheet1.xml", options)
                .unwrap();
            zip.write_all(
                br#"<worksheet><sheetFormatPr defaultRowHeight="12.75"/><sheetData><row r="1" ht="14.5" spans="1:3"><c r="A1" t="s" s="7"><f>HALT()</f><v>0</v></c></row></sheetData></worksheet>"#,
            )
            .unwrap();
            zip.finish().unwrap();
        }

        let workbook = load_xlsm_bytes("escaped.xlsm", &raw.into_inner()).unwrap();
        let sheet = workbook.sheet("Macro1").unwrap();

        assert_eq!(sheet.default_height.as_deref(), Some("12.75"));
        assert_eq!(
            sheet
                .row_attributes
                .get(&1)
                .and_then(|attrs| attrs.get("Height"))
                .map(String::as_str),
            Some("14.5")
        );
        assert_eq!(
            sheet
                .row_attributes
                .get(&1)
                .and_then(|attrs| attrs.get("Spans"))
                .map(String::as_str),
            Some("1:3")
        );
        assert_eq!(
            sheet.cells.get("A1").and_then(|cell| cell.value.as_deref()),
            Some("hello\u{001f}_x001F_")
        );
        assert_eq!(
            sheet
                .cells
                .get("A1")
                .and_then(|cell| cell.formula.as_deref()),
            Some("=HALT()")
        );
        assert_eq!(
            sheet
                .cells
                .get("A1")
                .and_then(|cell| cell.attributes.get("s"))
                .map(String::as_str),
            Some("7")
        );
    }
}
