use docu_core::excel::{CellRef, Value, column_to_index, index_to_column};

use crate::model::Workbook;

use super::display_utils::unwrap_str_literal;

pub(super) fn sheet_name_from_value(current: &CellRef, value: &Value) -> Option<String> {
    match value {
        Value::Cell(cell_ref) => cell_ref.sheet.clone().or_else(|| current.sheet.clone()),
        Value::Range(range) => range
            .start
            .sheet
            .clone()
            .or_else(|| range.end.sheet.clone())
            .or_else(|| current.sheet.clone()),
        Value::Text(text) | Value::BinaryString { text, .. } => {
            let text = unwrap_str_literal(text).trim().to_string();
            if text.is_empty() {
                None
            } else if let Some((sheet, _)) = text.rsplit_once('!') {
                Some(sheet.trim_matches('\'').to_string())
            } else {
                Some(text)
            }
        }
        _ => None,
    }
}

pub(super) fn workbook_sheet_index(workbook: &Workbook, sheet_name: &str) -> Option<usize> {
    let normalized = sheet_name.trim_matches('\'');
    workbook
        .sheet_names()
        .position(|name| name.eq_ignore_ascii_case(normalized))
        .map(|index| index + 1)
}

pub(super) fn apply_r1c1_offset(base: &CellRef, offset: &str) -> Option<String> {
    let text = offset.trim().to_ascii_uppercase();
    let row_part = text.split('C').next()?.trim_start_matches('R');
    let col_part = text.split('C').nth(1)?;
    let row_offset = parse_r1c1_offset_part(row_part)?;
    let col_offset = parse_r1c1_offset_part(col_part)?;
    let col = column_to_index(&base.col)? as i32 + col_offset;
    let row = base.row as i32 + row_offset;
    if col < 1 || row < 1 {
        return None;
    }
    Some(format!("{}{}", index_to_column(col as u32)?, row))
}

pub(super) fn format_r1c1_relative_offset(base: &CellRef, target: &CellRef) -> Option<String> {
    let base_col = column_to_index(&base.col)? as i32;
    let target_col = column_to_index(&target.col)? as i32;
    let row_delta = target.row as i32 - base.row as i32;
    let col_delta = target_col - base_col;
    Some(format!(
        "{}{}",
        format_r1c1_part('R', row_delta),
        format_r1c1_part('C', col_delta)
    ))
}

fn format_r1c1_part(axis: char, delta: i32) -> String {
    if delta == 0 {
        axis.to_string()
    } else {
        format!("{axis}[{delta}]")
    }
}

fn parse_r1c1_offset_part(part: &str) -> Option<i32> {
    if part.is_empty() {
        Some(0)
    } else {
        part.trim_matches(&['[', ']'][..]).parse().ok()
    }
}

pub(super) fn address_a1_local(col_name: &str, row_num: u32, abs_num: i32) -> Option<String> {
    match abs_num {
        1 => Some(format!("${col_name}${row_num}")),
        2 => Some(format!("{col_name}${row_num}")),
        3 => Some(format!("${col_name}{row_num}")),
        4 => Some(format!("{col_name}{row_num}")),
        _ => None,
    }
}

pub(super) fn address_r1c1_local(row_num: u32, col_num: u32, abs_num: i32) -> Option<String> {
    match abs_num {
        1 => Some(format!("R{row_num}C{col_num}")),
        2 => Some(format!("R{row_num}C[{col_num}]")),
        3 => Some(format!("R[{row_num}]C{col_num}")),
        4 => Some(format!("R[{row_num}]C[{col_num}]")),
        _ => None,
    }
}

pub(super) fn address_sheet_prefix(sheet_name: &str) -> String {
    if sheet_name
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    {
        sheet_name.to_string()
    } else {
        format!("'{}'", sheet_name.replace('\'', "''"))
    }
}

pub(super) fn first_selection_ref(text: &str) -> String {
    unwrap_str_literal(text)
        .split(':')
        .next()
        .unwrap_or_default()
        .trim()
        .to_string()
}
