use docu_core::excel::{
    DefinedNameValue, Sheet, SheetType, index_to_column, normalize_defined_name,
    parse_sheet_defined_name_cell,
};
use docu_core::sylk::parse_sylk;

use super::assembly::{LoadedCell, add_loaded_cell};
use crate::error::{Result, XlmError};
use crate::model::Workbook;

const SHEET_NAME: &str = "Sheet1";

pub(super) fn load_sylk_bytes(name: &str, raw: &[u8]) -> Result<Workbook> {
    let parsed = parse_sylk(raw).map_err(|error| XlmError::InvalidInput(error.to_string()))?;
    let sheet_type = if parsed.macro_sheet {
        SheetType::Macro
    } else {
        SheetType::Worksheet
    };
    let mut sheet = Sheet::new(SHEET_NAME, sheet_type.clone());
    for parsed_cell in parsed.cells {
        let Some(column) = index_to_column(parsed_cell.col) else {
            return Err(XlmError::InvalidInput(format!(
                "invalid SYLK column index {}",
                parsed_cell.col
            )));
        };
        add_loaded_cell(
            &mut sheet,
            LoadedCell {
                column,
                row: parsed_cell.row,
                value: parsed_cell.value,
                formula: parsed_cell.formula,
                attributes: Default::default(),
                mark_set_from_content: true,
            },
        );
    }

    let mut workbook = Workbook::new(name);
    for name in parsed.names {
        workbook.insert_defined_name(
            normalize_defined_name(&name.name),
            parse_sheet_defined_name_cell(&name.expression, SHEET_NAME)
                .unwrap_or_else(|| DefinedNameValue::Text(name.expression)),
        );
    }
    workbook.insert_sheet(sheet);
    Ok(workbook)
}

#[cfg(test)]
mod tests {
    use super::{SHEET_NAME, load_sylk_bytes};

    #[test]
    fn loads_auto_open_macro_sheet() {
        let raw = br#"ID;PWXL;N;E
O;L;E;D;V0;K47;G100 0.001
NN;NAuto_Open;ER1C1
C;Y1;X1;KFALSE;EALERT("This is a sample Excel 4 macro")
C;Y2;KTRUE;EHALT()
E
"#;
        let workbook = load_sylk_bytes("sample.slk", raw).unwrap();
        assert_eq!(workbook.macro_sheet_count(), 1);
        assert_eq!(
            workbook.defined_name("auto_open").unwrap().display_text(),
            "'Sheet1'!A1"
        );
        let cell = workbook.sheet(SHEET_NAME).unwrap().cells.get("A1").unwrap();
        assert_eq!(
            cell.formula.as_deref(),
            Some("=ALERT(\"This is a sample Excel 4 macro\")")
        );
    }
}
