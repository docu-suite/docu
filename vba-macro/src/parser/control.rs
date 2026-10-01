use crate::ast::{CaseClause, ForControl, LoopCondition};
use crate::expr::parse_expression;

use super::{split_keyword_top_level, split_top_level, split_top_level_once, strip_keyword};

pub(super) fn parse_block_if_header(code: &str) -> Option<String> {
    let rest = strip_keyword(code, "If")?.trim();
    let (condition, then_part) = split_keyword_top_level(rest, "Then")?;
    if then_part.trim().is_empty() {
        Some(condition.trim().to_string())
    } else {
        None
    }
}

pub(super) fn parse_single_line_if(code: &str) -> Option<(String, String, String)> {
    let rest = strip_keyword(code, "If")?.trim();
    let (condition, then_part) = split_keyword_top_level(rest, "Then")?;
    if then_part.trim().is_empty() {
        return None;
    }
    let (then_part, else_part) = split_keyword_top_level(then_part, "Else")
        .map(|(left, right)| (left, right))
        .unwrap_or((then_part, ""));
    Some((
        condition.trim().to_string(),
        then_part.trim().to_string(),
        else_part.trim().to_string(),
    ))
}

pub(super) fn parse_for_control(header: &str) -> ForControl {
    if let Some(control) = parse_for_each_control(header) {
        return control;
    }
    if let Some(control) = parse_for_counter_control(header) {
        return control;
    }
    ForControl::Raw {
        header: header.to_string(),
    }
}

fn parse_for_each_control(header: &str) -> Option<ForControl> {
    let rest = strip_keyword(header, "Each")?.trim();
    let (variable, collection) = split_keyword_top_level(rest, "In")?;
    let variable = variable.trim();
    let collection = collection.trim();
    (!variable.is_empty() && !collection.is_empty()).then(|| ForControl::Each {
        variable: variable.to_string(),
        collection: parse_expression(collection),
    })
}

fn parse_for_counter_control(header: &str) -> Option<ForControl> {
    let (variable, after_equals) = split_top_level_once(header, '=')?;
    let (start, after_to) = split_keyword_top_level(after_equals, "To")?;
    let (end, step) = split_keyword_top_level(after_to, "Step")
        .map(|(end, step)| (end.trim(), Some(step.trim().to_string())))
        .unwrap_or((after_to.trim(), None));
    let variable = variable.trim();
    let start = start.trim();
    if variable.is_empty() || start.is_empty() || end.is_empty() {
        return None;
    }
    Some(ForControl::Counter {
        variable: variable.to_string(),
        start: parse_expression(start),
        end: parse_expression(end),
        step: step.as_deref().map(parse_expression),
    })
}

pub(super) fn parse_loop_condition(text: &str) -> Option<LoopCondition> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    if let Some(condition) = strip_keyword(text, "While") {
        return Some(LoopCondition::While {
            condition: parse_expression(condition.trim()),
        });
    }
    if let Some(condition) = strip_keyword(text, "Until") {
        return Some(LoopCondition::Until {
            condition: parse_expression(condition.trim()),
        });
    }
    Some(LoopCondition::Raw {
        text: text.to_string(),
    })
}

pub(super) fn parse_else_if_header(code: &str) -> Option<String> {
    let rest = strip_keyword(code, "ElseIf")?.trim();
    let (condition, _) = split_keyword_top_level(rest, "Then")?;
    Some(condition.trim().to_string())
}

pub(super) fn parse_pp_if_header(code: &str) -> Option<String> {
    let rest = strip_keyword(code, "#If")?.trim();
    let (condition, _) = split_keyword_top_level(rest, "Then")?;
    Some(condition.trim().to_string())
}

pub(super) fn parse_pp_else_if_header(code: &str) -> Option<String> {
    let rest = strip_keyword(code, "#ElseIf")?.trim();
    let (condition, _) = split_keyword_top_level(rest, "Then")?;
    Some(condition.trim().to_string())
}

pub(super) fn parse_select_header(code: &str) -> Option<String> {
    let rest = strip_keyword(code, "Select Case")?;
    Some(rest.trim().to_string()).filter(|value| !value.is_empty())
}

pub(super) fn parse_case_header(code: &str) -> Option<Vec<CaseClause>> {
    let rest = strip_keyword(code, "Case")?;
    let rest = rest.trim();
    if rest.is_empty() {
        return None;
    }
    Some(parse_case_clauses(rest))
}

fn parse_case_clauses(text: &str) -> Vec<CaseClause> {
    if text.eq_ignore_ascii_case("Else") {
        return vec![CaseClause::Else];
    }
    split_top_level(text, ',')
        .into_iter()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(parse_case_clause)
        .collect()
}

fn parse_case_clause(text: &str) -> CaseClause {
    let text = text.trim();
    if text.eq_ignore_ascii_case("Else") {
        return CaseClause::Else;
    }
    let comparison = strip_keyword(text, "Is").map(str::trim).unwrap_or(text);
    for operator in [">=", "<=", "<>", ">", "<", "="] {
        if let Some(value) = comparison.strip_prefix(operator) {
            let value = value.trim();
            if !value.is_empty() {
                return CaseClause::Comparison {
                    operator: operator.to_string(),
                    value: parse_expression(value),
                };
            }
        }
    }
    if let Some((start, end)) = split_keyword_top_level(text, "To") {
        let start = start.trim();
        let end = end.trim();
        if !start.is_empty() && !end.is_empty() {
            return CaseClause::Range {
                start: parse_expression(start),
                end: parse_expression(end),
            };
        }
    }
    CaseClause::Expression {
        value: parse_expression(text),
    }
}
