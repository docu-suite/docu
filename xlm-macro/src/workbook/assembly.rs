use std::collections::BTreeMap;

use docu_core::excel::{Cell, Sheet};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct LoadedCell {
    pub(super) column: String,
    pub(super) row: u32,
    pub(super) value: Option<String>,
    pub(super) formula: Option<String>,
    pub(super) attributes: BTreeMap<String, String>,
    pub(super) mark_set_from_content: bool,
}

pub(super) fn add_loaded_cell(sheet: &mut Sheet, loaded: LoadedCell) {
    let mut cell = Cell::new(&sheet.name, loaded.column, loaded.row);
    cell.value = loaded.value;
    cell.formula = loaded.formula;
    cell.attributes = loaded.attributes;
    if loaded.mark_set_from_content {
        cell.is_set = cell.value.is_some() || cell.formula.is_some();
    }
    sheet.add_cell(cell);
}

#[cfg(test)]
mod tests {
    use docu_core::excel::{Sheet, SheetType};

    use crate::model::Workbook;

    use super::{LoadedCell, add_loaded_cell};

    #[test]
    fn inserts_macro_and_worksheet_sheets() {
        let mut workbook = Workbook::new("book");

        workbook.insert_sheet(Sheet::new("Macro1", SheetType::Macro));
        workbook.insert_sheet(Sheet::new("Sheet1", SheetType::Worksheet));
        workbook.insert_sheet(Sheet::new(
            "Chart1",
            SheetType::Unknown("chart".to_string()),
        ));

        assert_eq!(workbook.macro_sheet_count(), 1);
        assert_eq!(workbook.worksheet_count(), 1);
        assert!(workbook.sheet("Macro1").is_some());
        assert!(workbook.sheet("Sheet1").is_some());
        assert!(workbook.sheet("Chart1").is_none());
    }

    #[test]
    fn loaded_cell_uses_sheet_name_and_optional_presence_policy() {
        let mut sheet = Sheet::new("Macro1", SheetType::Macro);

        add_loaded_cell(
            &mut sheet,
            LoadedCell {
                column: "a".to_string(),
                row: 7,
                formula: Some("=HALT()".to_string()),
                mark_set_from_content: true,
                ..LoadedCell::default()
            },
        );

        let cell = sheet.cells.get("A7").unwrap();
        assert_eq!(cell.sheet, "Macro1");
        assert_eq!(cell.formula.as_deref(), Some("=HALT()"));
        assert!(cell.is_set);
    }
}
