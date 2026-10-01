use docu_core::excel::{Value, parse_number_like};

use super::coercion;
use super::display_utils::unwrap_str_literal;

pub(super) fn lookup_matches(pattern: &str, value: &str) -> bool {
    let pattern = unwrap_str_literal(pattern);
    let value = unwrap_str_literal(value);
    if pattern.contains('*') || pattern.contains('?') {
        if value.is_empty() {
            return false;
        }
        wildcard_matches(&pattern.to_ascii_lowercase(), &value.to_ascii_lowercase())
    } else {
        pattern.eq_ignore_ascii_case(&value)
    }
}

pub(super) fn lookup_order_matches(lookup: &Value, candidate: &Value) -> bool {
    match (
        coercion::coerce_number(lookup),
        coercion::coerce_number(candidate),
    ) {
        (Some(lookup), Some(candidate)) => candidate <= lookup,
        _ => {
            let lookup = unwrap_str_literal(&lookup.display_text()).to_ascii_lowercase();
            let candidate = unwrap_str_literal(&candidate.display_text()).to_ascii_lowercase();
            candidate <= lookup
        }
    }
}

pub(super) fn countif_matches(criterion: &str, value: &str) -> bool {
    let criterion = unwrap_str_literal(criterion);
    let value = unwrap_str_literal(value);
    let (op, operand) = split_countif_criterion(&criterion);
    match (parse_number_like(operand), parse_number_like(&value)) {
        (Some(left), Some(right)) => match op {
            CriteriaOp::Eq => (right - left).abs() <= f64::EPSILON,
            CriteriaOp::Ne => (right - left).abs() > f64::EPSILON,
            CriteriaOp::Gt => right > left,
            CriteriaOp::Ge => right >= left,
            CriteriaOp::Lt => right < left,
            CriteriaOp::Le => right <= left,
        },
        _ => {
            let matched = lookup_matches(operand, &value);
            match op {
                CriteriaOp::Eq => matched,
                CriteriaOp::Ne => !matched,
                CriteriaOp::Gt => value.to_ascii_lowercase() > operand.to_ascii_lowercase(),
                CriteriaOp::Ge => value.to_ascii_lowercase() >= operand.to_ascii_lowercase(),
                CriteriaOp::Lt => value.to_ascii_lowercase() < operand.to_ascii_lowercase(),
                CriteriaOp::Le => value.to_ascii_lowercase() <= operand.to_ascii_lowercase(),
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CriteriaOp {
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
}

fn split_countif_criterion(criterion: &str) -> (CriteriaOp, &str) {
    for (prefix, op) in [
        (">=", CriteriaOp::Ge),
        ("<=", CriteriaOp::Le),
        ("<>", CriteriaOp::Ne),
        (">", CriteriaOp::Gt),
        ("<", CriteriaOp::Lt),
        ("=", CriteriaOp::Eq),
    ] {
        if let Some(rest) = criterion.strip_prefix(prefix) {
            return (op, rest);
        }
    }
    (CriteriaOp::Eq, criterion)
}

fn wildcard_matches(pattern: &str, value: &str) -> bool {
    let pattern = pattern.chars().collect::<Vec<_>>();
    let value = value.chars().collect::<Vec<_>>();
    let mut previous = vec![false; value.len() + 1];
    previous[0] = true;
    for token in pattern {
        let mut current = vec![false; value.len() + 1];
        match token {
            '*' => {
                current[0] = previous[0];
                for index in 1..=value.len() {
                    current[index] = previous[index] || current[index - 1];
                }
            }
            '?' => {
                current[1..(value.len() + 1)].copy_from_slice(&previous[..value.len()]);
            }
            literal => {
                for index in 1..=value.len() {
                    current[index] = previous[index - 1] && value[index - 1] == literal;
                }
            }
        }
        previous = current;
    }
    previous[value.len()]
}
