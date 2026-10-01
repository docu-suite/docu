use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::coercion;
use super::criteria::countif_matches;
use super::display_utils::format_number;
use super::reference_utils::expand_range;
use super::result_utils::{excel_div_zero_error, excel_value_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ConditionalAggregateKind {
    Average,
    Count,
    Sum,
}

impl Interpreter {
    pub(super) fn countif_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let target = self.eval_bound_arg(
            current,
            args,
            binding,
            binder::ArgumentMode::Range,
            0,
            interactive,
        );
        let Some(criterion_text) =
            self.eval_criteria_text_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        if target.status != EvalStatus::FullEvaluation {
            return partial_text_result(original_text);
        }

        let values = match target.value {
            Value::Range(range) => expand_range(&range.start, &range.end)
                .iter()
                .map(|cell_ref| {
                    self.workbook
                        .cell(cell_ref)
                        .and_then(|cell| cell.value.clone())
                        .unwrap_or_default()
                })
                .collect::<Vec<_>>(),
            _ => vec![target.value.display_text()],
        };
        let count = values
            .iter()
            .filter(|value| countif_matches(&criterion_text, value))
            .count() as f64;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(count),
            format_number(count),
        )
    }

    // Excel documents IF-style aggregate functions as criteria ranges paired
    // with criteria expressions, and optional/leading ranges that supply the
    // numeric values to sum or average.
    // https://support.microsoft.com/en-us/office/sumif-function-169b8c99-c05c-4483-a712-1697a653039b
    // https://support.microsoft.com/en-us/office/sumifs-function-c9e748f5-7ea7-455d-9406-611cebce642b
    // https://support.microsoft.com/en-us/office/countifs-function-dda3dc6e-f74e-4aee-88bc-aa8c2a866842
    // https://support.microsoft.com/en-us/office/averageif-function-faec8e2e-0dec-4308-af69-f5576d8ac642
    // https://support.microsoft.com/en-us/office/averageifs-function-48910c45-1fc0-4389-a028-f7c5c3001690
    pub(super) fn conditional_aggregate_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: ConditionalAggregateKind,
        multi_criteria: bool,
    ) -> EvalResult {
        if multi_criteria {
            return self.conditional_aggregate_multi_handler(
                current,
                args,
                binding,
                interactive,
                original_text,
                kind,
            );
        }
        if args.len() < 2 {
            return partial_text_result(original_text);
        }

        let criteria_values = match self.eval_bound_values_arg(
            current,
            args,
            binding,
            binder::ArgumentMode::Range,
            0,
            0,
            interactive,
        ) {
            Some(values) => values,
            None => return partial_text_result(original_text),
        };
        let Some(criterion_text) =
            self.eval_criteria_text_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let measure_values = if args.len() > 2 {
            match self.eval_bound_values_arg(
                current,
                args,
                binding,
                binder::ArgumentMode::Range,
                1,
                2,
                interactive,
            ) {
                Some(values) => values,
                None => return partial_text_result(original_text),
            }
        } else {
            criteria_values.clone()
        };
        if measure_values.len() != criteria_values.len() {
            return partial_text_result(original_text);
        }

        self.finish_conditional_aggregate(
            kind,
            &measure_values,
            &[(criteria_values, criterion_text)],
        )
    }

    pub(super) fn conditional_aggregate_multi_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: ConditionalAggregateKind,
    ) -> EvalResult {
        let (measure_values, criteria_start) = if kind == ConditionalAggregateKind::Count {
            if args.len() < 2 || args.len() % 2 != 0 {
                return partial_text_result(original_text);
            }
            (Vec::new(), 0)
        } else {
            if args.len() < 3 || args.len() % 2 == 0 {
                return partial_text_result(original_text);
            }
            let Some(values) = self.eval_bound_values_arg(
                current,
                args,
                binding,
                binder::ArgumentMode::Range,
                0,
                0,
                interactive,
            ) else {
                return partial_text_result(original_text);
            };
            (values, 1)
        };

        let mut criteria = Vec::new();
        let mut index = criteria_start;
        let mut range_ordinal = if kind == ConditionalAggregateKind::Count {
            0
        } else {
            1
        };
        while index + 1 < args.len() {
            let Some(values) = self.eval_bound_values_arg(
                current,
                args,
                binding,
                binder::ArgumentMode::Range,
                range_ordinal,
                index,
                interactive,
            ) else {
                return partial_text_result(original_text);
            };
            let Some(criterion_text) =
                self.eval_criteria_text_arg(current, args, binding, index + 1, interactive)
            else {
                return partial_text_result(original_text);
            };
            criteria.push((values, criterion_text));
            index += 2;
            range_ordinal += 1;
        }
        let Some(first_len) = criteria.first().map(|(values, _)| values.len()) else {
            return partial_text_result(original_text);
        };
        if criteria.iter().any(|(values, _)| values.len() != first_len) {
            return excel_value_error();
        }
        let measure_values = if kind == ConditionalAggregateKind::Count {
            vec![Value::Number(1.0); first_len]
        } else {
            if measure_values.len() != first_len {
                return excel_value_error();
            }
            measure_values
        };

        self.finish_conditional_aggregate(kind, &measure_values, &criteria)
    }

    fn eval_criteria_text_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> Option<String> {
        let criterion = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        (criterion.status == EvalStatus::FullEvaluation).then(|| criterion.text_unwrapped())
    }

    pub(super) fn finish_conditional_aggregate(
        &self,
        kind: ConditionalAggregateKind,
        measure_values: &[Value],
        criteria: &[(Vec<Value>, String)],
    ) -> EvalResult {
        let mut count = 0.0;
        let mut total = 0.0;
        for (index, value) in measure_values.iter().enumerate() {
            if !criteria.iter().all(|(values, criterion)| {
                values
                    .get(index)
                    .is_some_and(|candidate| countif_matches(criterion, &candidate.display_text()))
            }) {
                continue;
            }
            if kind == ConditionalAggregateKind::Count {
                count += 1.0;
                continue;
            }
            if let Some(number) = coercion::coerce_finite_number(value) {
                count += 1.0;
                total += number;
            }
        }
        let value = match kind {
            ConditionalAggregateKind::Count => count,
            ConditionalAggregateKind::Sum => total,
            ConditionalAggregateKind::Average => {
                if count == 0.0 {
                    return excel_div_zero_error();
                }
                total / count
            }
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }
}
