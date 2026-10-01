use docu_core::excel::{Value, parse_bool_like, parse_number_like};

use crate::parser::Expr;

use super::display_utils::unwrap_str_literal;
use super::{EvalResult, EvalStatus, format_number};

pub(super) fn excel_num_error() -> EvalResult {
    EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Error("#NUM!".to_string()),
        "#NUM!",
    )
}

pub(super) fn excel_value_error() -> EvalResult {
    EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Error("#VALUE!".to_string()),
        "#VALUE!",
    )
}

pub(super) fn excel_div_zero_error() -> EvalResult {
    EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Error("#DIV/0!".to_string()),
        "#DIV/0!",
    )
}

pub(super) fn excel_na_error() -> EvalResult {
    EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Error("#N/A".to_string()),
        "#N/A",
    )
}

pub(super) fn excel_ref_error() -> EvalResult {
    EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Error("#REF!".to_string()),
        "#REF!",
    )
}

pub(super) fn result_text_for_string_function(result: &EvalResult) -> String {
    if matches!(result.value, Value::Cell(_)) {
        result.text_unwrapped()
    } else {
        unwrap_str_literal(&result.value.display_text())
    }
}

pub(super) fn evaluate_array_result(original_text: &str, items: Vec<EvalResult>) -> EvalResult {
    let mut values = Vec::with_capacity(items.len());
    let mut status = EvalStatus::FullEvaluation;
    for item in items {
        if item.status != EvalStatus::FullEvaluation {
            status = item.status;
        }
        values.push(item.value);
    }
    EvalResult::new(status, Value::Array(values), original_text.to_string())
}

pub(super) fn partial_expression_result(expr: &Expr) -> EvalResult {
    partial_text_result(&expr.text)
}

pub(super) fn partial_text_result(text: &str) -> EvalResult {
    EvalResult::new(
        EvalStatus::PartialEvaluation,
        Value::Text(text.to_string()),
        text.to_string(),
    )
}

pub(super) fn value_from_text(text: &str) -> Value {
    if let Some(value) = parse_bool_like(text) {
        Value::Bool(value)
    } else if let Some(value) = parse_number_like(text) {
        Value::Number(value)
    } else {
        Value::Text(text.to_string())
    }
}

pub(super) fn number_result(value: f64) -> EvalResult {
    EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Number(value),
        format_number(value),
    )
}
