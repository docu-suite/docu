use docu_core::excel::{CellRef, Value, column_to_index};

use crate::parser::Expr;

use super::result_utils::partial_text_result;
use super::{EvalResult, EvalStatus, Interpreter, binder, format_number};

impl Interpreter {
    pub(super) fn rows_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(shape) =
            self.eval_bound_reference_shape_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let rows = shape.rows;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(rows),
            format_number(rows),
        )
    }

    pub(super) fn columns_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(shape) =
            self.eval_bound_reference_shape_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let columns = shape.columns;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(columns),
            format_number(columns),
        )
    }

    pub(super) fn areas_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        // Microsoft documents AREAS(reference) as the count of contiguous areas
        // in a reference; a single evaluated cell/range/selection is one area.
        // https://support.microsoft.com/en-us/office/areas-function-8392ba32-7a41-43b3-96b0-3695d2ec6152
        let Some(shape) =
            self.eval_bound_reference_shape_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let areas = shape.areas;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(areas),
            format_number(areas),
        )
    }

    pub(super) fn row_column_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        row_mode: bool,
    ) -> EvalResult {
        let cell = if args.first().is_some() {
            let Some(cell_ref) =
                self.eval_bound_reference_arg(current, args, binding, 0, interactive)
            else {
                return partial_text_result(original_text);
            };
            cell_ref
        } else {
            current.clone()
        };
        let number = if row_mode {
            cell.row as f64
        } else {
            column_to_index(&cell.col).unwrap_or(1) as f64
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(number),
            format_number(number),
        )
    }
}
