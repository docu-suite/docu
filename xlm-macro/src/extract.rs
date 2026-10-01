use serde::{Deserialize, Serialize};

use crate::model::Workbook;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExtractRecord {
    sheet: String,
    sheet_type: String,
    cell_addr: Option<String>,
    formula: Option<String>,
    value: Option<String>,
}

impl ExtractRecord {
    pub fn sheet(&self) -> &str {
        &self.sheet
    }

    pub fn sheet_type(&self) -> &str {
        &self.sheet_type
    }

    pub fn cell_addr(&self) -> Option<&str> {
        self.cell_addr.as_deref()
    }

    pub fn formula(&self) -> Option<&str> {
        self.formula.as_deref()
    }

    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }

    pub fn is_sheet_marker(&self) -> bool {
        self.cell_addr.is_none()
    }
}

pub fn collect_extract_records(workbook: &Workbook, sorted_formulas: bool) -> Vec<ExtractRecord> {
    let mut result = Vec::new();
    for sheet in workbook.macro_sheets() {
        result.push(ExtractRecord {
            sheet: sheet.name.clone(),
            sheet_type: sheet.sheet_type.as_str().to_string(),
            cell_addr: None,
            formula: None,
            value: None,
        });

        let mut formula_cells = sheet
            .cells
            .values()
            .filter(|cell| cell.formula.is_some())
            .collect::<Vec<_>>();
        if sorted_formulas {
            formula_cells.sort_by(|left, right| {
                left.column
                    .cmp(&right.column)
                    .then_with(|| left.row.cmp(&right.row))
            });
        }
        for cell in formula_cells {
            result.push(ExtractRecord {
                sheet: sheet.name.clone(),
                sheet_type: sheet.sheet_type.as_str().to_string(),
                cell_addr: Some(cell.local_addr()),
                formula: cell.formula.clone(),
                value: cell.value.clone(),
            });
        }

        for cell in sheet.cells.values().filter(|cell| cell.formula.is_none()) {
            result.push(ExtractRecord {
                sheet: sheet.name.clone(),
                sheet_type: sheet.sheet_type.as_str().to_string(),
                cell_addr: Some(cell.local_addr()),
                formula: None,
                value: cell.value.clone(),
            });
        }
    }
    result
}
