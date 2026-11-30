use std::collections::BTreeMap;

use docu_core::biff::{
    BiffCellStyle as BiffXf, BiffFontStyle as BiffFont, BiffRecordIter as RecordIter,
    BiffTextEncoding as Encoding, BiffVersion, RECORD_BLANK, RECORD_BOOL_ERR,
    RECORD_DEFAULT_ROW_HEIGHT, RECORD_DIMENSIONS, RECORD_EOF, RECORD_FORMULA,
    RECORD_FORMULA_STRING, RECORD_LABEL, RECORD_LABEL_SST, RECORD_MUL_BLANK, RECORD_MUL_RK,
    RECORD_NUMBER, RECORD_RK, RECORD_ROW, biff_cell_formula_tokens_hex_lossy,
    is_truncated_biff_record_error_message, parse_biff_blank_cell, parse_biff_bool_error_cell,
    parse_biff_default_row_height, parse_biff_dimensions, parse_biff_formula_cell,
    parse_biff_label_cell, parse_biff_mul_blank_cells, parse_biff_mul_rk_cells,
    parse_biff_number_cell, parse_biff_rk_cell, parse_biff_row_height,
    parse_biff_shared_string_cell, parse_biff_string,
};
use docu_core::excel::{CellFormat, format_twips_as_quarter_points};

use super::biff_metadata::{
    apply_biff_row_heights, build_biff_row_attributes, default_biff_cell_attributes,
    set_biff_cell_metadata,
};
use super::formula_biff::parse_biff_cell_formula;
use super::formula_refs::{ExternalName, Xti};
use super::staging::{
    StagedBinaryCell, set_staged_binary_cell_attribute, set_staged_binary_cell_formula,
    set_staged_binary_cell_value,
};
use crate::error::{Result, XlmError};

pub(super) struct ParsedBiffSheetData {
    pub(super) cells: BTreeMap<String, StagedBinaryCell>,
    pub(super) row_attributes: BTreeMap<u32, BTreeMap<String, String>>,
    pub(super) default_cell_attributes: BTreeMap<String, String>,
    pub(super) default_height: Option<String>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn parse_sheet(
    stream: &[u8],
    shared_strings: &[String],
    sheet_names: &[String],
    defined_names: &[(String, String)],
    xtis: &[Xti],
    external_names: &[ExternalName],
    encoding: Encoding,
    biff: BiffVersion,
    formats: &[CellFormat],
    xfs: &[BiffXf],
    fonts: &[BiffFont],
    is_1904: bool,
) -> Result<ParsedBiffSheetData> {
    let mut cells = BTreeMap::new();
    let mut last_formula_pos = (0u32, 0u32);
    let mut row_heights = BTreeMap::<u32, u16>::new();
    let mut default_row_height = None;
    for record in RecordIter::new(stream) {
        let record = record?;
        match record.typ {
            RECORD_DEFAULT_ROW_HEIGHT => {
                default_row_height = parse_biff_default_row_height(record.data);
                if default_row_height.is_none() {
                    log::warn!("anomaly: BIFF parse: ignoring truncated DefaultRowHeight record");
                }
            }
            RECORD_ROW => {
                if let Some((row, height)) = parse_biff_row_height(record.data) {
                    row_heights.insert(row, height);
                } else {
                    log::warn!("anomaly: BIFF parse: ignoring truncated Row record");
                }
            }
            RECORD_DIMENSIONS => {
                if let Err(error) = parse_biff_dimensions(record.data) {
                    log::warn!(
                        "anomaly: BIFF parse: ignoring malformed Dimensions record: {error}"
                    );
                }
            }
            RECORD_BLANK => {
                let cell = parse_biff_blank_cell(record.data)?;
                set_biff_cell_metadata(&mut cells, cell.row, cell.col, cell.xf_index, xfs, fonts)?;
            }
            RECORD_NUMBER => {
                let cell = parse_biff_number_cell(record.data, formats, is_1904)?;
                set_biff_cell_metadata(&mut cells, cell.row, cell.col, cell.xf_index, xfs, fonts)?;
                set_cell_value(&mut cells, cell.row, cell.col, cell.value)?;
            }
            RECORD_LABEL => {
                let cell = parse_biff_label_cell(record.data, encoding, biff)?;
                set_biff_cell_metadata(&mut cells, cell.row, cell.col, cell.xf_index, xfs, fonts)?;
                set_cell_value(&mut cells, cell.row, cell.col, cell.value)?;
            }
            RECORD_BOOL_ERR => {
                let cell = parse_biff_bool_error_cell(record.data)?;
                set_biff_cell_metadata(&mut cells, cell.row, cell.col, cell.xf_index, xfs, fonts)?;
                set_cell_value(&mut cells, cell.row, cell.col, cell.value_text()?)?;
            }
            RECORD_FORMULA_STRING => {
                let value = parse_biff_string(record.data, encoding, biff)?;
                set_cell_value(&mut cells, last_formula_pos.0, last_formula_pos.1, value)?;
            }
            RECORD_RK => {
                let cell = parse_biff_rk_cell(record.data, formats, is_1904)?;
                set_biff_cell_metadata(&mut cells, cell.row, cell.col, cell.xf_index, xfs, fonts)?;
                set_cell_value(&mut cells, cell.row, cell.col, cell.value)?;
            }
            RECORD_LABEL_SST => {
                let cell = parse_biff_shared_string_cell(record.data)?;
                if let Some(value) = shared_strings
                    .get(cell.index)
                    .filter(|value| !value.is_empty())
                    .cloned()
                {
                    set_biff_cell_metadata(
                        &mut cells,
                        cell.row,
                        cell.col,
                        cell.xf_index,
                        xfs,
                        fonts,
                    )?;
                    set_cell_value(&mut cells, cell.row, cell.col, value)?;
                }
            }
            RECORD_MUL_RK => {
                for cell in parse_biff_mul_rk_cells(record.data, formats, is_1904)? {
                    set_biff_cell_metadata(
                        &mut cells,
                        cell.row,
                        cell.col,
                        cell.xf_index,
                        xfs,
                        fonts,
                    )?;
                    set_cell_value(&mut cells, cell.row, cell.col, cell.value)?;
                }
            }
            RECORD_MUL_BLANK => {
                for cell in parse_biff_mul_blank_cells(record.data)? {
                    set_biff_cell_metadata(
                        &mut cells,
                        cell.row,
                        cell.col,
                        cell.xf_index,
                        xfs,
                        fonts,
                    )?;
                }
            }
            RECORD_FORMULA => {
                let (row, col, xf_index, value, formula, formula_tokens) = parse_formula_record(
                    record.data,
                    sheet_names,
                    defined_names,
                    xtis,
                    external_names,
                    encoding,
                    biff,
                    formats,
                    is_1904,
                )?;
                last_formula_pos = (row, col);
                set_biff_cell_metadata(&mut cells, row, col, xf_index, xfs, fonts)?;
                if let Some(value) = value {
                    set_cell_value(&mut cells, row, col, value)?;
                }
                set_cell_formula(&mut cells, row, col, formula)?;
                set_cell_attribute(
                    &mut cells,
                    row,
                    col,
                    "biff.formula.rgce_hex",
                    formula_tokens,
                )?;
            }
            RECORD_EOF => break,
            _ => {}
        }
    }
    apply_biff_row_heights(&mut cells, &row_heights, default_row_height);
    Ok(ParsedBiffSheetData {
        cells,
        row_attributes: build_biff_row_attributes(&row_heights),
        default_cell_attributes: default_biff_cell_attributes(xfs, fonts),
        default_height: default_row_height.map(format_twips_as_quarter_points),
    })
}

pub(super) fn is_truncated_biff_record_error(error: &XlmError) -> bool {
    matches!(
        error,
        XlmError::InvalidInput(message) if is_truncated_biff_record_error_message(message)
    )
}

fn set_cell_value(
    cells: &mut BTreeMap<String, StagedBinaryCell>,
    row_zero: u32,
    col_zero: u32,
    value: String,
) -> Result<()> {
    set_staged_binary_cell_value(cells, row_zero, col_zero, value, "BIFF")
}

fn set_cell_formula(
    cells: &mut BTreeMap<String, StagedBinaryCell>,
    row_zero: u32,
    col_zero: u32,
    formula: String,
) -> Result<()> {
    set_staged_binary_cell_formula(cells, row_zero, col_zero, formula, "BIFF")
}

fn set_cell_attribute(
    cells: &mut BTreeMap<String, StagedBinaryCell>,
    row_zero: u32,
    col_zero: u32,
    key: &str,
    value: String,
) -> Result<()> {
    set_staged_binary_cell_attribute(cells, row_zero, col_zero, key, value, "BIFF")
}

#[allow(clippy::too_many_arguments)]
fn parse_formula_record(
    data: &[u8],
    sheet_names: &[String],
    defined_names: &[(String, String)],
    xtis: &[Xti],
    external_names: &[ExternalName],
    encoding: Encoding,
    biff: BiffVersion,
    formats: &[CellFormat],
    is_1904: bool,
) -> Result<(u32, u32, usize, Option<String>, String, String)> {
    let cell = parse_biff_formula_cell(data)?;
    let value = cell.value_text(formats, is_1904)?;
    let formula_tokens = biff_cell_formula_tokens_hex_lossy(cell.formula_data);
    let formula = parse_biff_cell_formula(
        cell.formula_data,
        sheet_names,
        defined_names,
        xtis,
        external_names,
        encoding,
        biff,
    )
    .unwrap_or_else(|error| {
        log::warn!(
            "BIFF formula parse failed at row {}, col {}: {error}",
            cell.row,
            cell.col
        );
        format!("PARSE.ERROR({error})")
    });
    Ok((
        cell.row,
        cell.col,
        cell.xf_index,
        value,
        formula,
        formula_tokens,
    ))
}
