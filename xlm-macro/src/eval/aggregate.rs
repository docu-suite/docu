use docu_core::excel::{CellRef, Value};

use crate::parser::{Expr, ParsedCellRef};

use super::reference_utils::expand_range;
use super::result_utils::partial_text_result;
use super::{EvalResult, EvalStatus, Interpreter, binder, coercion, format_number};

impl Interpreter {
    pub(super) fn sum_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let mut total = 0.0;
        let mut status = EvalStatus::FullEvaluation;
        for index in 0..args.len() {
            let value = self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::Range,
                index,
                interactive,
            );
            if value.status != EvalStatus::FullEvaluation {
                status = value.status;
            }
            total += self.sum_numeric_values(current, value.value, interactive);
        }
        EvalResult::new(status, Value::Number(total), format_number(total))
    }

    fn sum_numeric_values(&mut self, current: &CellRef, value: Value, interactive: bool) -> f64 {
        // SUM uses numeric scalars directly, but expands references/ranges and
        // ignores cells that do not project to a numeric value.
        // https://support.microsoft.com/en-us/office/sum-function-043e1c7d-7726-4e80-8f32-07b23e057f89
        match value {
            Value::Array(values) => values
                .iter()
                .filter_map(coercion::coerce_number)
                .sum::<f64>(),
            Value::Matrix(rows) => rows
                .iter()
                .flatten()
                .filter_map(coercion::coerce_number)
                .sum::<f64>(),
            Value::Range(range) => expand_range(&range.start, &range.end)
                .into_iter()
                .filter_map(|cell_ref| {
                    let value =
                        self.evaluate_cell(current, &ParsedCellRef::A1(cell_ref), interactive);
                    (value.status == EvalStatus::FullEvaluation)
                        .then(|| coercion::coerce_number(&value.value))
                        .flatten()
                })
                .sum::<f64>(),
            value => coercion::coerce_number(&value).unwrap_or(0.0),
        }
    }

    pub(super) fn count_range_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        blank_mode: bool,
    ) -> EvalResult {
        let Some(range) = self.eval_bound_range_arg(current, args, binding, 0, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let count = expand_range(&range.start, &range.end)
            .iter()
            .filter(|cell_ref| {
                let is_blank = self
                    .workbook
                    .cell(cell_ref)
                    .and_then(|cell| cell.value.as_ref())
                    .is_none_or(|value| value.is_empty());
                is_blank == blank_mode
            })
            .count() as f64;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(count),
            format_number(count),
        )
    }

    pub(super) fn count_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let mut count = 0.0;
        for index in 0..args.len() {
            let evaluated = self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::Range,
                index,
                interactive,
            );
            if evaluated.status != EvalStatus::FullEvaluation {
                return partial_text_result(original_text);
            }
            count += self.count_numeric_values(&evaluated.value) as f64;
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(count),
            format_number(count),
        )
    }

    pub(super) fn count_numeric_values(&mut self, value: &Value) -> usize {
        // COUNT evaluates each argument and counts only numeric-compatible
        // values; ranges and arrays are expanded before counting. Microsoft
        // documents value1 as required and describes the range/argument rules:
        // https://support.microsoft.com/en-us/office/count-function-a59cd7fc-b623-4d93-87a4-d23bf411294c
        match value {
            Value::Array(values) => values
                .iter()
                .filter(|value| coercion::coerce_number(value).is_some())
                .count(),
            Value::Range(range) => expand_range(&range.start, &range.end)
                .iter()
                .filter(|cell_ref| {
                    self.workbook
                        .cell(cell_ref)
                        .and_then(|cell| cell.value.as_deref())
                        .and_then(coercion::coerce_count_cell_number)
                        .is_some()
                })
                .count(),
            value => usize::from(coercion::coerce_number(value).is_some()),
        }
    }
}
