use std::collections::BTreeMap;

use docu_core::excel::{Sheet as CoreSheet, SheetType, index_to_column};

use crate::error::{Result, XlmError};

use super::super::assembly::LoadedCell;

#[derive(Clone, Debug, Default)]
pub(super) struct StagedBinaryWorkbook {
    pub(super) name: String,
    pub(super) applied_password: Option<String>,
    pub(super) sheets: Vec<StagedBinarySheet>,
    pub(super) defined_names: Vec<(String, String)>,
    pub(super) external_function_names: Vec<String>,
}

impl StagedBinaryWorkbook {
    pub(super) fn set_applied_password(&mut self, password: String) {
        self.applied_password = Some(password);
    }
}

#[derive(Clone, Debug)]
pub(super) struct StagedBinarySheet {
    pub(super) name: String,
    pub(super) kind: SheetType,
    pub(super) cells: BTreeMap<String, StagedBinaryCell>,
    pub(super) row_attributes: BTreeMap<u32, BTreeMap<String, String>>,
    pub(super) default_cell_attributes: BTreeMap<String, String>,
    pub(super) default_height: Option<String>,
}

pub(super) type StagedBinaryCell = LoadedCell;

pub(super) fn staged_binary_cell_mut<'a>(
    cells: &'a mut BTreeMap<String, StagedBinaryCell>,
    row_zero: u32,
    col_zero: u32,
    format_name: &str,
) -> Result<&'a mut StagedBinaryCell> {
    let row = row_zero + 1;
    let col_index = col_zero + 1;
    let column = index_to_column(col_index).ok_or_else(|| {
        XlmError::InvalidInput(format!("invalid {format_name} column index {col_index}"))
    })?;
    let key = format!("{column}{row}");
    Ok(cells.entry(key).or_insert_with(|| StagedBinaryCell {
        column,
        row,
        ..StagedBinaryCell::default()
    }))
}

pub(super) fn set_staged_binary_cell_value(
    cells: &mut BTreeMap<String, StagedBinaryCell>,
    row_zero: u32,
    col_zero: u32,
    value: String,
    format_name: &str,
) -> Result<()> {
    let cell = staged_binary_cell_mut(cells, row_zero, col_zero, format_name)?;
    cell.value = Some(value);
    Ok(())
}

pub(super) fn set_staged_binary_cell_formula(
    cells: &mut BTreeMap<String, StagedBinaryCell>,
    row_zero: u32,
    col_zero: u32,
    formula: String,
    format_name: &str,
) -> Result<()> {
    let cell = staged_binary_cell_mut(cells, row_zero, col_zero, format_name)?;
    cell.formula = Some(formula);
    Ok(())
}

pub(super) fn set_staged_binary_cell_attribute(
    cells: &mut BTreeMap<String, StagedBinaryCell>,
    row_zero: u32,
    col_zero: u32,
    key: &str,
    value: String,
    format_name: &str,
) -> Result<()> {
    let cell = staged_binary_cell_mut(cells, row_zero, col_zero, format_name)?;
    cell.attributes.insert(key.to_string(), value);
    Ok(())
}

pub(super) fn staged_binary_cells_from_core_sheet(
    sheet: CoreSheet,
) -> BTreeMap<String, StagedBinaryCell> {
    sheet
        .cells
        .into_iter()
        .map(|(addr, cell)| {
            (
                addr,
                StagedBinaryCell {
                    column: cell.column,
                    row: cell.row,
                    formula: cell.formula,
                    value: cell.value,
                    attributes: cell.attributes,
                    mark_set_from_content: false,
                },
            )
        })
        .collect()
}
