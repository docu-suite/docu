use docu_core::excel::{Sheet, SheetType, normalize_defined_name, parse_binary_defined_name_value};

use crate::error::Result;

use crate::model::Workbook;

use super::super::assembly::add_loaded_cell;
use super::super::defined_names::BinaryDefinedNameRecovery;
use super::super::sheet_refs::quote_references_requiring_quotes;
use super::staging::StagedBinaryWorkbook;

pub(super) fn staged_binary_to_workbook(parsed: StagedBinaryWorkbook) -> Result<Workbook> {
    let sheet_names = parsed
        .sheets
        .iter()
        .map(|sheet| sheet.name.clone())
        .collect::<Vec<_>>();
    let mut workbook = Workbook::new(parsed.name);
    workbook.set_applied_password(parsed.applied_password);
    workbook.set_external_function_names(
        parsed
            .external_function_names
            .into_iter()
            .map(|name| name.to_ascii_uppercase()),
    );

    let mut name_recovery = BinaryDefinedNameRecovery::default();
    let mut defined_names = Vec::new();
    for (name, value) in parsed.defined_names {
        let normalized_name = normalize_defined_name(&name);
        let normalized_value = normalize_sheet_references(value.trim(), &sheet_names);
        // BIFF `Lbl`/XLSB `BrtName` records can declare names with no parsed
        // formula bytes. The loader keeps those entries while parsing formulas
        // because `PtgName` indexes the complete name table, but they should not
        // become runtime name values.
        if normalized_value.is_empty() {
            continue;
        }
        let value = parse_binary_defined_name_value(&normalized_value);
        name_recovery.observe(&name, &value);
        defined_names.push((normalized_name, value));
    }

    for (name, value) in defined_names {
        workbook.insert_defined_name(name, value);
    }

    name_recovery.apply(&mut workbook);

    for parsed_sheet in parsed.sheets {
        let sheet_type = match &parsed_sheet.kind {
            SheetType::Macro | SheetType::Worksheet => parsed_sheet.kind.clone(),
            SheetType::Unknown(_) => continue,
        };
        let mut sheet = Sheet::new(&parsed_sheet.name, sheet_type.clone());
        sheet.row_attributes = parsed_sheet.row_attributes;
        sheet.default_cell_attributes = parsed_sheet.default_cell_attributes;
        sheet.default_height = parsed_sheet.default_height;
        for parsed_cell in parsed_sheet.cells.into_values() {
            let formula = parsed_cell
                .formula
                .as_deref()
                .and_then(|formula| normalize_formula(formula, &sheet_names));
            let mut loaded_cell = parsed_cell;
            loaded_cell.formula = formula;
            loaded_cell.mark_set_from_content = false;
            add_loaded_cell(&mut sheet, loaded_cell);
        }

        workbook.insert_sheet(sheet);
    }

    Ok(workbook)
}

fn normalize_formula(formula: &str, sheet_names: &[String]) -> Option<String> {
    let trimmed = formula.trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized = normalize_sheet_references(trimmed.trim_start_matches('='), sheet_names);
    Some(format!("={normalized}"))
}

fn normalize_sheet_references(formula: &str, sheet_names: &[String]) -> String {
    quote_references_requiring_quotes(formula, sheet_names)
}

#[cfg(test)]
mod tests {
    use super::staged_binary_to_workbook;
    use crate::workbook::binary::staging::StagedBinaryWorkbook;

    #[test]
    fn parsed_empty_defined_name_formula_is_not_installed() {
        let workbook = staged_binary_to_workbook(StagedBinaryWorkbook {
            name: "book.xls".to_string(),
            applied_password: None,
            sheets: Vec::new(),
            defined_names: vec![
                ("ARG".to_string(), String::new()),
                ("TARGET".to_string(), "Sheet1!A1".to_string()),
            ],
            external_function_names: Vec::new(),
        })
        .unwrap();

        assert!(!workbook.has_defined_name("arg"));
        assert_eq!(
            workbook
                .defined_name("target")
                .map(|value| value.display_text()),
            Some("'Sheet1'!A1".to_string())
        );
    }
}
