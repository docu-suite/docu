use docu_core::excel::Value;

use super::byte_string::{append_text_bytes, display_text_or_bytes};
use super::coercion;
use super::display_utils::{format_number, unwrap_str_literal};
use super::formula_source::{
    compact_formula_source_parts, concat_formula_parts, format_formula_source_parts,
};
use super::result_utils::partial_text_result;
use super::{EvalResult, EvalStatus};

pub(super) fn evaluate_unary_result(
    op: &str,
    original_text: &str,
    evaluated: EvalResult,
) -> EvalResult {
    if evaluated.status == EvalStatus::FullEvaluation {
        if let Some(number) = coercion::coerce_number(&evaluated.value) {
            let value = match op {
                "-" => -number,
                "%" => number / 100.0,
                _ => number,
            };
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(value),
                format_number(value),
            );
        }
    }
    partial_text_result(original_text)
}

pub(super) fn evaluate_binary_result(
    op: &str,
    left_res: EvalResult,
    right_res: EvalResult,
) -> EvalResult {
    if op == "&" {
        if left_res.status == EvalStatus::FullEvaluation
            && matches!(left_res.value, Value::Error(_))
        {
            return left_res;
        }
        if right_res.status == EvalStatus::FullEvaluation
            && matches!(right_res.value, Value::Error(_))
        {
            return right_res;
        }
        let mut formula_source_parts = concat_formula_parts(&left_res);
        formula_source_parts.extend(concat_formula_parts(&right_res));
        let formula_source_parts = compact_formula_source_parts(formula_source_parts);
        let formula_source = format_formula_source_parts(&formula_source_parts, "&");
        let mut collapsed_text = String::new();
        let mut bytes = Vec::new();
        let mut has_binary = false;
        append_text_bytes(
            &mut collapsed_text,
            &mut bytes,
            &mut has_binary,
            &left_res.value,
        );
        append_text_bytes(
            &mut collapsed_text,
            &mut bytes,
            &mut has_binary,
            &right_res.value,
        );
        let value = if has_binary {
            Value::BinaryString {
                text: collapsed_text.clone(),
                bytes: bytes.clone(),
            }
        } else {
            Value::Text(collapsed_text.clone())
        };
        let display =
            display_text_or_bytes(&collapsed_text, has_binary.then_some(bytes.as_slice()));
        if left_res.status == EvalStatus::FullEvaluation
            && right_res.status == EvalStatus::FullEvaluation
        {
            return EvalResult::new(EvalStatus::FullEvaluation, value, display)
                .with_formula_source_parts(formula_source, formula_source_parts);
        }
        return EvalResult::new(EvalStatus::PartialEvaluation, value, display)
            .with_formula_source_parts(formula_source, formula_source_parts);
    }

    if left_res.status == EvalStatus::FullEvaluation && matches!(left_res.value, Value::Error(_)) {
        return left_res;
    }
    if right_res.status == EvalStatus::FullEvaluation && matches!(right_res.value, Value::Error(_))
    {
        return right_res;
    }

    if left_res.status == EvalStatus::FullEvaluation
        && right_res.status == EvalStatus::FullEvaluation
    {
        let numeric_values = if is_comparison_operator(op) {
            match (
                result_as_comparison_number(&left_res),
                result_as_comparison_number(&right_res),
            ) {
                (Some(left), Some(right)) => Some((left, right)),
                _ => None,
            }
        } else {
            match (
                coercion::coerce_number(&left_res.value),
                coercion::coerce_number(&right_res.value),
            ) {
                (Some(left), Some(right)) => Some((left, right)),
                _ => None,
            }
        };
        if let Some((left_num, right_num)) = numeric_values {
            let value = match op {
                "+" => Value::Number(left_num + right_num),
                "-" => Value::Number(left_num - right_num),
                "*" => Value::Number(left_num * right_num),
                "/" => Value::Number(left_num / right_num),
                "^" => Value::Number(left_num.powf(right_num)),
                ">" => Value::Bool(left_num > right_num),
                "<" => Value::Bool(left_num < right_num),
                "<>" => Value::Bool((left_num - right_num).abs() > f64::EPSILON),
                "=" => Value::Bool((left_num - right_num).abs() <= f64::EPSILON),
                ">=" => Value::Bool(left_num >= right_num),
                "<=" => Value::Bool(left_num <= right_num),
                _ => Value::Text(format!(
                    "{}{}{}",
                    left_res.value.display_text(),
                    op,
                    right_res.value.display_text()
                )),
            };
            let text = value.display_text();
            return EvalResult::new(EvalStatus::FullEvaluation, value, text);
        }

        let left_text = result_text_for_comparison(&left_res);
        let right_text = result_text_for_comparison(&right_res);
        let left_cmp = left_text.to_lowercase();
        let right_cmp = right_text.to_lowercase();
        let value = match op {
            ">" => Value::Bool(left_cmp > right_cmp),
            "<" => Value::Bool(left_cmp < right_cmp),
            "<>" => Value::Bool(left_cmp != right_cmp),
            "=" => Value::Bool(left_cmp == right_cmp),
            ">=" => Value::Bool(left_cmp >= right_cmp),
            "<=" => Value::Bool(left_cmp <= right_cmp),
            _ => Value::Text(format!("{}{}{}", left_res.text, op, right_res.text)),
        };
        let text = value.display_text();
        return EvalResult::new(EvalStatus::FullEvaluation, value, text);
    }

    let text = format!("{}{}{}", left_res.text, op, right_res.text);
    EvalResult::new(
        EvalStatus::PartialEvaluation,
        Value::Text(text.clone()),
        text,
    )
}

fn is_comparison_operator(op: &str) -> bool {
    matches!(op, ">" | "<" | "<>" | "=" | ">=" | "<=")
}

fn result_as_comparison_number(result: &EvalResult) -> Option<f64> {
    let cell_text = matches!(result.value, Value::Cell(_)).then(|| result.text_unwrapped());
    coercion::coerce_comparison_number(&result.value, cell_text.as_deref())
}

fn result_text_for_comparison(result: &EvalResult) -> String {
    if matches!(result.value, Value::Cell(_)) {
        result.text_unwrapped()
    } else {
        unwrap_str_literal(&result.value.display_text())
    }
}
