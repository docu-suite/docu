use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::coercion;
use super::criteria::countif_matches;
use super::display_utils::unwrap_str_literal;
use super::result_utils::{
    excel_div_zero_error, excel_num_error, excel_value_error, number_result, partial_text_result,
};
use super::statistics_descriptive::variance_from_numbers;
use super::{EvalResult, EvalStatus, Interpreter, binder};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DatabaseFunctionKind {
    Average,
    Count,
    CountA,
    Get,
    Max,
    Min,
    Product,
    StDev,
    StDevP,
    Sum,
    Var,
    VarP,
}

impl Interpreter {
    // Excel database functions use a table with a header row, a selected field,
    // and a criteria range whose rows are OR alternatives and whose columns are
    // AND predicates. The support docs document this shared shape for the D*
    // family, e.g. DSUM/DGET/DCOUNT.
    // https://support.microsoft.com/en-us/office/dsum-function-53181285-0c4b-4f5a-aaa3-529a322be41b
    // https://support.microsoft.com/en-us/office/dget-function-455568bf-4eef-45f7-90f0-ec250d00892e
    // https://support.microsoft.com/en-us/office/dcount-function-c1fc7b93-fb0d-4d8d-97db-8d5f076eaeb1
    pub(super) fn database_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: DatabaseFunctionKind,
    ) -> EvalResult {
        if args.len() != 3 {
            return partial_text_result(original_text);
        }
        let Some(database) =
            self.eval_bound_range_matrix_arg(current, args, binding, 0, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(criteria) =
            self.eval_bound_range_matrix_arg(current, args, binding, 1, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        if database.len() < 2 || database[0].is_empty() || criteria.is_empty() {
            return excel_value_error();
        }
        let field = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            1,
            interactive,
        );
        if field.status != EvalStatus::FullEvaluation {
            return partial_text_result(original_text);
        }
        let Some(field_index) = database_field_index(&database[0], &field.value) else {
            return excel_value_error();
        };

        let mut selected = Vec::new();
        for row in database.iter().skip(1) {
            if database_record_matches(row, &database[0], &criteria) {
                selected.push(row.get(field_index).cloned().unwrap_or(Value::Blank));
            }
        }

        match kind {
            DatabaseFunctionKind::Count => {
                let count = selected
                    .iter()
                    .filter(|value| coercion::coerce_finite_number(value).is_some())
                    .count() as f64;
                number_result(count)
            }
            DatabaseFunctionKind::CountA => {
                let count = selected
                    .iter()
                    .filter(|value| {
                        !matches!(value, Value::Blank) && !value.display_text().is_empty()
                    })
                    .count() as f64;
                number_result(count)
            }
            DatabaseFunctionKind::Get => match selected.len() {
                1 => {
                    let value = selected.into_iter().next().unwrap_or(Value::Blank);
                    let text = value.display_text();
                    EvalResult::new(EvalStatus::FullEvaluation, value, text)
                }
                0 => excel_value_error(),
                _ => excel_num_error(),
            },
            _ => {
                let numbers = selected
                    .iter()
                    .filter_map(coercion::coerce_finite_number)
                    .collect::<Vec<_>>();
                finish_database_numeric(kind, &numbers)
            }
        }
    }
}

fn database_field_index(headers: &[Value], field: &Value) -> Option<usize> {
    if let Some(index) = coercion::coerce_number(field) {
        let truncated = index.trunc();
        if truncated >= 1.0 && (truncated - index).abs() <= f64::EPSILON {
            return usize::try_from(truncated as i64 - 1)
                .ok()
                .filter(|index| *index < headers.len());
        }
    }
    let field_text = unwrap_str_literal(&field.display_text());
    headers.iter().position(|header| {
        unwrap_str_literal(&header.display_text()).eq_ignore_ascii_case(&field_text)
    })
}

fn database_record_matches(row: &[Value], headers: &[Value], criteria: &[Vec<Value>]) -> bool {
    if criteria.len() <= 1 {
        return true;
    }
    let criteria_headers = &criteria[0];
    criteria.iter().skip(1).any(|criteria_row| {
        criteria_row
            .iter()
            .enumerate()
            .all(|(criteria_index, criterion)| {
                let criterion_text = criterion.display_text();
                if criterion_text.is_empty() {
                    return true;
                }
                let Some(header) = criteria_headers.get(criteria_index) else {
                    return false;
                };
                let header_text = unwrap_str_literal(&header.display_text());
                let Some(field_index) = headers.iter().position(|candidate| {
                    unwrap_str_literal(&candidate.display_text()).eq_ignore_ascii_case(&header_text)
                }) else {
                    return false;
                };
                let value = row
                    .get(field_index)
                    .map(Value::display_text)
                    .unwrap_or_default();
                countif_matches(&criterion_text, &value)
            })
    })
}

fn finish_database_numeric(kind: DatabaseFunctionKind, numbers: &[f64]) -> EvalResult {
    if numbers.is_empty() {
        return match kind {
            DatabaseFunctionKind::Product => number_result(0.0),
            _ => excel_div_zero_error(),
        };
    }
    let value = match kind {
        DatabaseFunctionKind::Average => numbers.iter().sum::<f64>() / numbers.len() as f64,
        DatabaseFunctionKind::Max => numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        DatabaseFunctionKind::Min => numbers.iter().copied().fold(f64::INFINITY, f64::min),
        DatabaseFunctionKind::Product => numbers.iter().product(),
        DatabaseFunctionKind::Sum => numbers.iter().sum(),
        DatabaseFunctionKind::Var | DatabaseFunctionKind::StDev => {
            if numbers.len() < 2 {
                return excel_div_zero_error();
            }
            let variance = variance_from_numbers(numbers, false);
            if kind == DatabaseFunctionKind::StDev {
                variance.sqrt()
            } else {
                variance
            }
        }
        DatabaseFunctionKind::VarP | DatabaseFunctionKind::StDevP => {
            let variance = variance_from_numbers(numbers, true);
            if kind == DatabaseFunctionKind::StDevP {
                variance.sqrt()
            } else {
                variance
            }
        }
        DatabaseFunctionKind::Count | DatabaseFunctionKind::CountA | DatabaseFunctionKind::Get => {
            unreachable!("non-numeric database functions are handled before aggregation")
        }
    };
    number_result(value)
}
