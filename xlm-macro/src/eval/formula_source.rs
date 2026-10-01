use docu_core::excel::{FormulaSourcePart, Value, parse_number_like};

use crate::parser::{Expr, ExprKind, parse_formula};

use super::display_utils::unwrap_str_literal;
use super::{EvalResult, EvalStatus};

pub(super) fn set_name_display_value(result: &EvalResult) -> String {
    let text = result.text_unwrapped();
    display_formula_body_text(&text)
}

pub(super) fn should_store_formula_text_definition(text: &str, value_expr: Option<&Expr>) -> bool {
    let trimmed = text.trim_start();
    if !trimmed.starts_with('=') {
        return false;
    }
    if matches!(value_expr.map(|expr| &expr.kind), Some(ExprKind::Text(_))) {
        return true;
    }
    parse_formula(trimmed)
        .ok()
        .is_some_and(|expr| matches!(expr.kind, ExprKind::Array(_)))
}

pub(super) fn display_formula_body_text(text: &str) -> String {
    if text.starts_with('=') && text.len() > 2 {
        text[1..].to_string()
    } else {
        text.to_string()
    }
}

pub(super) fn concat_formula_operand(result: &EvalResult) -> String {
    if let Some(source) = result.formula_source() {
        return source.to_string();
    }
    match &result.value {
        Value::Text(text) if result.status == EvalStatus::FullEvaluation => {
            formula_text_literal(text)
        }
        Value::BinaryString { text, .. } if result.status == EvalStatus::FullEvaluation => {
            formula_text_literal(text)
        }
        Value::Blank => "\"\"".to_string(),
        _ => result.text.clone(),
    }
}

pub(super) fn concat_formula_parts(result: &EvalResult) -> Vec<FormulaSourcePart> {
    if let Some(parts) = &result.formula_source_parts {
        return parts.clone();
    }
    match &result.value {
        Value::Text(text) if result.status == EvalStatus::FullEvaluation => {
            vec![FormulaSourcePart::Literal(text.clone())]
        }
        Value::BinaryString { text, .. } if result.status == EvalStatus::FullEvaluation => {
            vec![FormulaSourcePart::Literal(text.clone())]
        }
        Value::Blank => vec![FormulaSourcePart::Literal(String::new())],
        _ => vec![FormulaSourcePart::Expression(concat_formula_operand(
            result,
        ))],
    }
}

pub(super) fn compact_formula_source_parts(
    parts: Vec<FormulaSourcePart>,
) -> Vec<FormulaSourcePart> {
    let mut compact = Vec::new();
    for part in parts {
        match part {
            FormulaSourcePart::Literal(text) => {
                if text.is_empty() && !compact.is_empty() {
                    continue;
                }
                if let Some(FormulaSourcePart::Literal(existing)) = compact.last_mut() {
                    existing.push_str(&text);
                } else {
                    compact.push(FormulaSourcePart::Literal(text));
                }
            }
            FormulaSourcePart::Expression(text) => {
                compact.push(FormulaSourcePart::Expression(text))
            }
        }
    }
    compact
}

pub(super) fn format_formula_source_parts(parts: &[FormulaSourcePart], separator: &str) -> String {
    let rendered = parts
        .iter()
        .map(format_formula_source_part)
        .collect::<Vec<_>>();
    if rendered.is_empty() {
        "\"\"".to_string()
    } else {
        rendered.join(separator)
    }
}

pub(super) fn formula_source_parts_value_text(parts: &[FormulaSourcePart]) -> String {
    let mut text = String::new();
    for part in parts {
        match part {
            FormulaSourcePart::Literal(value) | FormulaSourcePart::Expression(value) => {
                text.push_str(value)
            }
        }
    }
    text
}

fn format_formula_source_part(part: &FormulaSourcePart) -> String {
    match part {
        FormulaSourcePart::Literal(text) => formula_text_literal(text),
        FormulaSourcePart::Expression(text) => text.clone(),
    }
}

pub(super) fn formula_text_literal(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

pub(super) fn formula_source_install_text(source: &EvalResult) -> String {
    if source.status == EvalStatus::PartialEvaluation {
        if let Some(parts) = formula_source_install_parts(source) {
            return formula_source_parts_value_text(&parts);
        }
    }
    let text = source.value.display_text();
    if let Some(trimmed) = trim_trailing_negative_char_text(&text) {
        return trimmed.to_string();
    }
    source.value.display_text()
}

pub(super) fn formula_source_install_parts(source: &EvalResult) -> Option<Vec<FormulaSourcePart>> {
    if source.status != EvalStatus::PartialEvaluation {
        return None;
    }
    let parts = source.formula_source_parts.as_deref()?;
    let end = parts_without_trailing_negative_char(parts).unwrap_or(parts.len());
    (end > 0).then(|| compact_formula_source_parts(parts[..end].to_vec()))
}

pub(super) fn formula_source_display_text(source: &EvalResult) -> String {
    if source.status != EvalStatus::PartialEvaluation {
        if let Value::Text(text) = &source.value {
            return formula_text_literal(&display_formula_body_text(text));
        }
        return display_formula_body_text(&source.text);
    }
    if let Some(parts) = source.formula_source_parts.as_deref()
        && formula_source_parts_have_expressions(parts)
    {
        return format_formula_source_parts(parts, " & ");
    }
    source.text.clone()
}

pub(super) fn value_source_display_text(source: &EvalResult) -> String {
    if source.status != EvalStatus::PartialEvaluation
        && let Value::Text(text) = &source.value
    {
        return formula_text_literal(text);
    }
    source.text.clone()
}

pub(super) fn formula_source_parts_have_expressions(parts: &[FormulaSourcePart]) -> bool {
    parts
        .iter()
        .any(|part| matches!(part, FormulaSourcePart::Expression(_)))
}

pub(super) fn should_install_partial_formula_source(
    source: &EvalResult,
    set_value_only: bool,
) -> bool {
    if set_value_only || source.status != EvalStatus::PartialEvaluation {
        return false;
    }
    let text = source.value.display_text();
    if source.formula_source().is_none() || text.is_empty() {
        return false;
    }
    true
}

pub(super) fn partial_formula_source_installs_as_formula(source: &EvalResult) -> bool {
    if source.status != EvalStatus::PartialEvaluation {
        return false;
    }
    let Some(parts) = source.formula_source_parts.as_deref() else {
        return false;
    };
    if formula_source_parts_have_expressions(parts) {
        return false;
    }
    let text = formula_source_install_text(source);
    let text = unwrap_str_literal(&text);
    text.trim_start().starts_with('=') && parse_formula(&text).is_ok()
}

fn parts_without_trailing_negative_char(parts: &[FormulaSourcePart]) -> Option<usize> {
    let mut end = parts.len();
    while end > 0 && is_negative_char_expression(&parts[end - 1]) {
        end -= 1;
    }
    if end == parts.len() || end == 0 {
        return None;
    }
    Some(end)
}

fn is_negative_char_expression(part: &FormulaSourcePart) -> bool {
    let FormulaSourcePart::Expression(text) = part else {
        return false;
    };
    let text = text.trim();
    let Some(inner) = text
        .strip_prefix("CHAR(")
        .and_then(|text| text.strip_suffix(')'))
    else {
        return false;
    };
    parse_number_like(inner.trim()).is_some_and(|value| value < 0.0)
}

fn trim_trailing_negative_char_text(text: &str) -> Option<&str> {
    let before_close = text.trim_end().strip_suffix(')')?;
    let start = before_close.rfind("CHAR(")?;
    let inner = &before_close[start + "CHAR(".len()..];
    if parse_number_like(inner.trim()).is_some_and(|value| value < 0.0) {
        let prefix = &before_close[..start];
        if !prefix.is_empty() {
            return Some(prefix);
        }
    }
    None
}

pub(super) fn should_use_cached_value_for_partial_formula(
    formula: &str,
    partial_text: &str,
) -> bool {
    formula.to_ascii_uppercase().contains("USER(#NAME?")
        || partial_text.to_ascii_uppercase().contains("USER(#NAME?")
}

pub(super) fn should_use_cached_value_for_literal_formula(
    expr: &Expr,
    cached_value: &str,
    result: &EvalResult,
) -> bool {
    if result.status != EvalStatus::FullEvaluation {
        return false;
    }

    // MS-XLS Formula records carry both the parsed expression and a cached
    // result value; for string results the cached text can arrive through the
    // following String record. A literal formula with a different cached string
    // is workbook state, not a recomputation opportunity for the deobfuscator.
    // See MS-XLS Formula/FormulaValue and CellParsedFormula records:
    // https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-xls/
    matches!(&expr.kind, ExprKind::Text(text) if text != cached_value)
}
