use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Seek};

use docu_core::excel::{CellFormat, SheetType};
use docu_core::ooxml::read_zip_bytes;
use docu_core::spreadsheet::parse_xlsb_sheet_cells;
use docu_core::xlsb::{
    BRT_END_SHEET_DATA, BRT_FMLA_BOOL, BRT_FMLA_ERROR, BRT_FMLA_NUM, BRT_FMLA_STRING, BRT_ROW_HDR,
    XlsbRecordIter, parse_xlsb_formula_cached_value, parse_xlsb_formula_token_bytes,
    parse_xlsb_row_header,
};
use zip::ZipArchive;

use crate::error::Result;

use super::formula_xlsb::parse_xlsb_formula;
use super::staging::{
    StagedBinaryCell, set_staged_binary_cell_formula, staged_binary_cells_from_core_sheet,
};

#[allow(clippy::too_many_arguments)]
pub(super) fn read_sheet<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    path_cache: &HashMap<String, String>,
    name: &str,
    path: &str,
    kind: &SheetType,
    strings: &[String],
    formats: &[CellFormat],
    extern_sheets: &[String],
    defined_names: &[(String, String)],
    is_1904: bool,
) -> Result<BTreeMap<String, StagedBinaryCell>> {
    let Some(bytes) = read_zip_bytes(zip, path_cache, path)? else {
        log::warn!("anomaly: XLSB parse: missing sheet part {path}");
        return Ok(BTreeMap::new());
    };
    let mut cells = staged_binary_cells_from_core_sheet(parse_xlsb_sheet_cells(
        name,
        kind.clone(),
        &bytes,
        strings,
        formats,
        is_1904,
    )?);
    let mut row = 0u32;
    for record in XlsbRecordIter::new(&bytes) {
        let record = record?;
        match record.typ {
            BRT_ROW_HDR => {
                if let Some(value) = parse_xlsb_row_header(record.data) {
                    row = value;
                    if row > 0x0010_0000 {
                        log::warn!("anomaly: XLSB parse: stopping at invalid row {row}");
                        break;
                    }
                }
            }
            BRT_FMLA_STRING | BRT_FMLA_NUM | BRT_FMLA_BOOL | BRT_FMLA_ERROR => {
                let (col, formula) = parse_formula_cell(
                    record.typ,
                    record.data,
                    formats,
                    extern_sheets,
                    defined_names,
                    is_1904,
                )?;
                set_cell_formula(&mut cells, row, col, formula)?;
            }
            BRT_END_SHEET_DATA => break,
            _ => {}
        }
    }
    Ok(cells)
}

fn parse_formula_cell(
    typ: u16,
    data: &[u8],
    formats: &[CellFormat],
    extern_sheets: &[String],
    defined_names: &[(String, String)],
    is_1904: bool,
) -> Result<(u32, String)> {
    let cached = parse_xlsb_formula_cached_value(typ, data, formats, is_1904)?;
    let formula_tokens = parse_xlsb_formula_token_bytes(cached.formula_data)?;
    let formula =
        parse_xlsb_formula(formula_tokens, extern_sheets, defined_names).unwrap_or_else(|error| {
            log::warn!(
                "XLSB cell formula parse failed at col {}: {error}",
                cached.col
            );
            format!("PARSE.ERROR({error})")
        });
    Ok((cached.col, formula))
}

fn set_cell_formula(
    cells: &mut BTreeMap<String, StagedBinaryCell>,
    row_zero: u32,
    col_zero: u32,
    formula: String,
) -> Result<()> {
    set_staged_binary_cell_formula(cells, row_zero, col_zero, formula, "XLSB")
}
