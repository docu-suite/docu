use std::collections::BTreeMap;

use docu_core::spreadsheet::parse_spreadsheet_sheet_cells;
use roxmltree::Document;

use crate::error::Result;
use docu_core::excel::{Cell, Sheet, SheetType, parse_cell_addr};

use super::sheet_refs::quote_references_to_listed_sheets;

pub(super) fn load_spreadsheet_sheet(
    name: &str,
    sheet_type: SheetType,
    xml: &str,
    shared_strings: &[String],
    macro_names: &[String],
) -> Result<Sheet> {
    let doc = Document::parse(xml)?;
    let mut sheet = parse_spreadsheet_sheet_cells(name, sheet_type, xml, shared_strings);

    for row in doc.descendants().filter(|node| node.has_tag_name("row")) {
        for c in row.children().filter(|node| node.has_tag_name("c")) {
            let Some(location) = c.attribute("r") else {
                continue;
            };
            let Some(cell_ref) = parse_cell_addr(location) else {
                continue;
            };

            let mut formula_text = None;
            if let Some(f) = c.children().find(|node| node.has_tag_name("f")) {
                let formula_body = f.text().unwrap_or_default().trim();
                if f.attribute("bx") == Some("1") {
                    if let Some(eq_index) = formula_body.find('=') {
                        let label = &formula_body[..eq_index];
                        let value = &formula_body[eq_index + 1..];
                        formula_text = Some(format!("=SET.NAME(\"{}\",{})", label, value));
                    }
                } else if !formula_body.is_empty() {
                    formula_text = Some(format!("={formula_body}"));
                }
            }

            if let Some(formula) = formula_text.as_mut() {
                *formula = quote_references_to_listed_sheets(formula, macro_names);
            }

            let mut attributes = BTreeMap::new();
            for attr in c.attributes() {
                if attr.name() != "r" {
                    attributes.insert(attr.name().to_string(), attr.value().to_string());
                }
            }

            let formula = (c.attribute("t") != Some("str"))
                .then_some(formula_text)
                .flatten();
            if formula.is_none() && attributes.is_empty() {
                continue;
            }

            let addr = cell_ref.local_addr();
            let cell = sheet
                .cells
                .entry(addr)
                .or_insert_with(|| Cell::new(name, cell_ref.col, cell_ref.row));
            if let Some(formula) = formula {
                cell.formula = Some(formula);
            }
            cell.attributes.extend(attributes);
        }
    }

    Ok(sheet)
}

#[cfg(test)]
mod tests {
    use super::load_spreadsheet_sheet;
    use docu_core::excel::SheetType;

    #[test]
    fn overlays_ooxml_formulas_attributes_and_macro_sheet_references() {
        let xml = br#"<worksheet><sheetData><row r="1"><c r="A1" t="n" s="7"><f>Macro1!A2</f><v>3</v></c><c r="B1" t="str"><f>cached text</f><v>ignored</v></c><c r="C1"><f bx="1">Auto_Open=Macro1!A1</f></c></row></sheetData></worksheet>"#;
        let xml = std::str::from_utf8(xml).unwrap();
        let sheet = load_spreadsheet_sheet(
            "Macro1",
            SheetType::Macro,
            xml,
            &[],
            &["Macro1".to_string()],
        )
        .unwrap();

        assert_eq!(
            sheet
                .cells
                .get("A1")
                .and_then(|cell| cell.formula.as_deref()),
            Some("='Macro1'!A2")
        );
        assert_eq!(
            sheet
                .cells
                .get("A1")
                .and_then(|cell| cell.attributes.get("s"))
                .map(String::as_str),
            Some("7")
        );
        assert_eq!(
            sheet
                .cells
                .get("B1")
                .and_then(|cell| cell.formula.as_deref()),
            None
        );
        assert_eq!(
            sheet
                .cells
                .get("C1")
                .and_then(|cell| cell.formula.as_deref()),
            Some("=SET.NAME(\"Auto_Open\",'Macro1'!A1)")
        );
    }
}
