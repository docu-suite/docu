use docu_core::excel::{CellRef, RangeRef, Value, column_to_index, index_to_column};

use crate::parser::{Expr, ParsedCellRef};

use super::reference_utils::format_relative_cell_ref;
use super::result_utils::{excel_ref_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn index_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let array = self.eval_bound_arg(
            current,
            args,
            binding,
            binder::ArgumentMode::Range,
            0,
            interactive,
        );
        let Some(index) = self
            .eval_bound_number_arg(current, args, binding, 1, interactive)
            .and_then(index_number)
        else {
            return excel_ref_error();
        };
        let column_index = if args.len() > 2 {
            let Some(column_index) = self
                .eval_bound_number_arg(current, args, binding, 2, interactive)
                .and_then(index_number)
            else {
                return excel_ref_error();
            };
            column_index
        } else {
            1
        };
        match array.value {
            Value::Matrix(rows) => matrix_index_result(rows, index, column_index),
            Value::Array(values) => {
                let value = if index == 0 || column_index > 1 {
                    Value::Error("#REF!".to_string())
                } else {
                    values
                        .get(index.saturating_sub(1) as usize)
                        .cloned()
                        .unwrap_or(Value::Error("#REF!".to_string()))
                };
                let text = value.display_text();
                EvalResult::new(EvalStatus::FullEvaluation, value, text)
            }
            Value::Range(range) => {
                self.index_range_result(current, &range, index, column_index, interactive)
            }
            _ => {
                self.record_semantic_violation(binding.projection_diagnostic(
                    "reference-coercion",
                    0,
                    "range or array",
                ));
                partial_text_result(original_text)
            }
        }
    }

    fn index_range_result(
        &mut self,
        current: &CellRef,
        range: &RangeRef,
        row_index: u32,
        column_index: u32,
        interactive: bool,
    ) -> EvalResult {
        let Some(start_col) = column_to_index(&range.start.col) else {
            return excel_ref_error();
        };
        let Some(end_col) = column_to_index(&range.end.col) else {
            return excel_ref_error();
        };
        let min_col = start_col.min(end_col);
        let max_col = start_col.max(end_col);
        let min_row = range.start.row.min(range.end.row);
        let max_row = range.start.row.max(range.end.row);
        let row_count = max_row - min_row + 1;
        let col_count = max_col - min_col + 1;
        let sheet = range
            .start
            .sheet
            .clone()
            .or_else(|| range.end.sheet.clone());

        if row_index > row_count || column_index > col_count {
            return excel_ref_error();
        }

        match (row_index, column_index) {
            (0, 0) => {
                let normalized = normalized_range(sheet, min_col, max_col, min_row, max_row);
                range_result(current, normalized)
            }
            (0, column_index) => {
                let col = min_col + column_index - 1;
                let normalized = normalized_range(sheet, col, col, min_row, max_row);
                range_result(current, normalized)
            }
            (row_index, 0) => {
                let row = min_row + row_index - 1;
                let normalized = normalized_range(sheet, min_col, max_col, row, row);
                range_result(current, normalized)
            }
            (row_index, column_index) => {
                let row = min_row + row_index - 1;
                let col = min_col + column_index - 1;
                let Some(col_name) = index_to_column(col) else {
                    return excel_ref_error();
                };
                let cell_ref = CellRef::new(sheet, col_name, row);
                self.evaluate_cell(current, &ParsedCellRef::A1(cell_ref), interactive)
            }
        }
    }
}

fn index_number(value: f64) -> Option<u32> {
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    Some(value.trunc() as u32)
}

fn matrix_index_result(rows: Vec<Vec<Value>>, row_index: u32, column_index: u32) -> EvalResult {
    let Some(first_row) = rows.first() else {
        return excel_ref_error();
    };
    let row_count = rows.len() as u32;
    let col_count = first_row.len() as u32;
    if row_index > row_count || column_index > col_count {
        return excel_ref_error();
    }

    let value = match (row_index, column_index) {
        (0, 0) => Value::Matrix(rows),
        (0, column_index) => {
            let index = column_index.saturating_sub(1) as usize;
            Value::Array(
                rows.into_iter()
                    .map(|row| row.get(index).cloned().unwrap_or(Value::Blank))
                    .collect(),
            )
        }
        (row_index, 0) => rows
            .get(row_index.saturating_sub(1) as usize)
            .cloned()
            .map(Value::Array)
            .unwrap_or_else(|| Value::Error("#REF!".to_string())),
        (row_index, column_index) => rows
            .get(row_index.saturating_sub(1) as usize)
            .and_then(|row| row.get(column_index.saturating_sub(1) as usize))
            .cloned()
            .unwrap_or_else(|| Value::Error("#REF!".to_string())),
    };
    let text = value.display_text();
    EvalResult::new(EvalStatus::FullEvaluation, value, text)
}

fn normalized_range(
    sheet: Option<String>,
    start_col: u32,
    end_col: u32,
    start_row: u32,
    end_row: u32,
) -> RangeRef {
    let start = CellRef::new(
        sheet.clone(),
        index_to_column(start_col).unwrap_or_else(|| "A".to_string()),
        start_row,
    );
    let end = CellRef::new(
        sheet,
        index_to_column(end_col).unwrap_or_else(|| "A".to_string()),
        end_row,
    );
    RangeRef {
        start,
        end,
        selected: None,
    }
}

fn range_result(current: &CellRef, range: RangeRef) -> EvalResult {
    let start = format_relative_cell_ref(current, &range.start);
    let end = format_relative_cell_ref(current, &range.end);
    EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Range(range),
        format!("{start}:{end}"),
    )
}
