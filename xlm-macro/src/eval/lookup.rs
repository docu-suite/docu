use docu_core::excel::{CellRef, RangeRef, Value, column_to_index, index_to_column};

use crate::parser::{Expr, ParsedCellRef};

use super::criteria::{lookup_matches, lookup_order_matches};
use super::display_utils::{format_number, unwrap_str_literal};
use super::reference_utils::expand_range;
use super::result_utils::{excel_value_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn match_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(lookup_text) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let array = self.eval_bound_arg(
            current,
            args,
            binding,
            binder::ArgumentMode::Range,
            1,
            interactive,
        );
        let match_type = if args.len() > 2 {
            let Some(match_type) =
                self.eval_bound_number_arg(current, args, binding, 2, interactive)
            else {
                return partial_text_result(original_text);
            };
            match_type
        } else {
            1.0
        };
        if array.status != EvalStatus::FullEvaluation {
            return partial_text_result(original_text);
        }
        if match_type != 0.0 {
            return partial_text_result(original_text);
        }

        let values = match array.value {
            Value::Array(values) => values,
            Value::Range(range) => expand_range(&range.start, &range.end)
                .into_iter()
                .filter_map(|cell_ref| {
                    self.workbook
                        .cell(&cell_ref)
                        .and_then(|cell| cell.value.as_ref())
                        .cloned()
                        .map(Value::Text)
                })
                .collect(),
            _ => {
                self.record_semantic_violation(binding.projection_diagnostic(
                    "reference-coercion",
                    1,
                    "range or array",
                ));
                return partial_text_result(original_text);
            }
        };
        for (index, value) in values.iter().enumerate() {
            let value_text = unwrap_str_literal(&value.display_text());
            if lookup_matches(&lookup_text, &value_text) {
                let position = (index + 1) as f64;
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    Value::Number(position),
                    format_number(position),
                );
            }
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error("#N/A".to_string()),
            "#N/A",
        )
    }

    pub(super) fn lookup_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 2 {
            return partial_text_result(original_text);
        }
        let lookup = self.eval_bound_lookup_value_arg(current, args, binding, interactive);
        let Some(lookup_cells) =
            self.eval_bound_lookup_vector_cells_arg(current, args, binding, 0, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let result_cells = if args.len() > 2 {
            let Some(result_cells) =
                self.eval_bound_lookup_vector_cells_arg(current, args, binding, 1, 2, interactive)
            else {
                return partial_text_result(original_text);
            };
            result_cells
        } else {
            lookup_cells.clone()
        };
        if lookup_cells.is_empty() || lookup_cells.len() != result_cells.len() {
            self.record_semantic_violation(binding.projection_diagnostic(
                "reference-coercion",
                1,
                "same-length one-dimensional range",
            ));
            return partial_text_result(original_text);
        }

        let mut best: Option<CellRef> = None;
        for (lookup_cell, result_cell) in lookup_cells.into_iter().zip(result_cells.into_iter()) {
            let value = self.evaluate_cell(current, &ParsedCellRef::A1(lookup_cell), interactive);
            if lookup_order_matches(&lookup.value, &value.value) {
                best = Some(result_cell);
            }
        }
        let Some(best) = best else {
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Error("#N/A".to_string()),
                "#N/A",
            );
        };
        self.lookup_cell_result(current, best, interactive)
    }

    pub(super) fn hlookup_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 3 {
            return partial_text_result(original_text);
        }

        let Some(lookup_text) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(range) = self.eval_bound_range_arg(current, args, binding, 0, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(row_index) = self.eval_bound_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        let row_index = row_index.max(1.0) as u32;

        let Some(start_col) = column_to_index(&range.start.col) else {
            return partial_text_result(original_text);
        };
        let Some(end_col) = column_to_index(&range.end.col) else {
            return partial_text_result(original_text);
        };
        let target_row = range.start.row + row_index.saturating_sub(1);
        if target_row > range.start.row.max(range.end.row) {
            return excel_value_error();
        }
        for col in start_col.min(end_col)..=start_col.max(end_col) {
            let Some(col_name) = index_to_column(col) else {
                continue;
            };
            let key_ref =
                CellRef::new(range.start.sheet.clone(), col_name.clone(), range.start.row);
            let key = self.evaluate_cell(current, &ParsedCellRef::A1(key_ref), interactive);
            if lookup_matches(&lookup_text, &key.value.display_text()) {
                let target = CellRef::new(range.start.sheet.clone(), col_name, target_row);
                return self.lookup_cell_result(current, target, interactive);
            }
        }

        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error("#N/A".to_string()),
            "#N/A",
        )
    }

    pub(super) fn vlookup_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 3 {
            return partial_text_result(original_text);
        }

        let Some(lookup_text) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(range) = self.eval_bound_range_arg(current, args, binding, 0, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let col_index = self.eval_bound_number_arg(current, args, binding, 2, interactive);
        let range_lookup = if args.len() > 3 {
            self.eval_bound_bool_arg(current, args, binding, 3, interactive)
        } else {
            return partial_text_result(original_text);
        };
        if range_lookup.unwrap_or(true) {
            return partial_text_result(original_text);
        }
        let Some(col_index) = col_index.filter(|value| value.is_finite() && *value >= 1.0) else {
            return excel_value_error();
        };
        let Some(start_col) = column_to_index(&range.start.col) else {
            return partial_text_result(original_text);
        };
        let Some(end_col) = column_to_index(&range.end.col) else {
            return partial_text_result(original_text);
        };
        let min_col = start_col.min(end_col);
        let max_col = start_col.max(end_col);
        let target_col = min_col
            .saturating_add(col_index.trunc() as u32)
            .saturating_sub(1);
        if target_col > max_col {
            return excel_value_error();
        }
        let Some(target_col_name) = index_to_column(target_col) else {
            return partial_text_result(original_text);
        };
        let Some(lookup_col_name) = index_to_column(min_col) else {
            return partial_text_result(original_text);
        };
        for row in range.start.row.min(range.end.row)..=range.start.row.max(range.end.row) {
            let key_ref = CellRef::new(range.start.sheet.clone(), lookup_col_name.clone(), row);
            let key = self.evaluate_cell(current, &ParsedCellRef::A1(key_ref), interactive);
            if lookup_matches(&lookup_text, &key.value.display_text()) {
                let target = CellRef::new(range.start.sheet.clone(), target_col_name.clone(), row);
                return self.lookup_cell_result(current, target, interactive);
            }
        }

        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error("#N/A".to_string()),
            "#N/A",
        )
    }

    fn eval_bound_lookup_vector_cells_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        ordinal: usize,
        default_index: usize,
        interactive: bool,
    ) -> Option<Vec<CellRef>> {
        let choice = binding.nth_argument_with_mode_or_default(
            binder::ArgumentMode::Range,
            ordinal,
            default_index,
        );
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::Range,
            choice.index,
            interactive,
        );
        let result = match evaluated.value {
            Value::Range(range) if evaluated.status == EvalStatus::FullEvaluation => {
                self.lookup_vector_cells(&range)
            }
            _ => None,
        };
        if result.is_none() && args.get(choice.index).is_some() {
            self.record_semantic_violation(binding.projection_diagnostic(
                "reference-coercion",
                choice.index,
                "one-dimensional range",
            ));
        }
        result
    }

    fn eval_bound_lookup_value_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        self.eval_bound_shape_arg(current, args, binding, 0, interactive)
    }

    fn lookup_vector_cells(&self, range: &RangeRef) -> Option<Vec<CellRef>> {
        let start_col = column_to_index(&range.start.col)?;
        let end_col = column_to_index(&range.end.col)?;
        let min_col = start_col.min(end_col);
        let max_col = start_col.max(end_col);
        let min_row = range.start.row.min(range.end.row);
        let max_row = range.start.row.max(range.end.row);
        let sheet = range
            .start
            .sheet
            .clone()
            .or_else(|| range.end.sheet.clone());

        if min_col == max_col {
            let col = index_to_column(min_col)?;
            return Some(
                (min_row..=max_row)
                    .map(|row| CellRef::new(sheet.clone(), col.clone(), row))
                    .collect(),
            );
        }
        if min_row == max_row {
            return Some(
                (min_col..=max_col)
                    .filter_map(|col| {
                        index_to_column(col)
                            .map(|col_name| CellRef::new(sheet.clone(), col_name, min_row))
                    })
                    .collect(),
            );
        }
        None
    }

    fn lookup_cell_result(
        &mut self,
        current: &CellRef,
        target: CellRef,
        interactive: bool,
    ) -> EvalResult {
        let result = self.evaluate_cell(current, &ParsedCellRef::A1(target), interactive);
        // Excel lookup functions surface blank result cells as numeric zero.
        if matches!(result.value, Value::Blank) {
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), "0");
        }
        result
    }
}
