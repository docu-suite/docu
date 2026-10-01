use std::collections::BTreeMap;

use crate::model::{PcodeBinaryOp, PcodeLiftedExpr, PcodeUnaryOp};
use crate::name_map::PcodeNameMap;
use crate::runtime_model::PcodeRuntimeScalar;
use crate::value_eval::{evaluate_pcode_runtime_string_expr, evaluate_pcode_string_expr};
use crate::value_scalar::evaluate_pcode_runtime_scalar_expr;
use crate::value_state::PcodeStringState;

fn evaluate_pcode_bool_expr(
    expr: &PcodeLiftedExpr,
    states: &BTreeMap<u16, PcodeStringState>,
) -> Option<bool> {
    match expr {
        PcodeLiftedExpr::Boolean { value } => Some(*value),
        PcodeLiftedExpr::Integer { value } => Some(*value != 0),
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_bool_expr(expr, states),
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Not,
            expr,
        } => evaluate_pcode_bool_expr(expr, states).map(|value| !value),
        PcodeLiftedExpr::Binary { op, left, right }
            if matches!(
                op,
                PcodeBinaryOp::And
                    | PcodeBinaryOp::Or
                    | PcodeBinaryOp::Xor
                    | PcodeBinaryOp::Eqv
                    | PcodeBinaryOp::Imp
            ) =>
        {
            let left = evaluate_pcode_bool_expr(left, states)?;
            let right = evaluate_pcode_bool_expr(right, states)?;
            Some(match op {
                PcodeBinaryOp::And => left && right,
                PcodeBinaryOp::Or => left || right,
                PcodeBinaryOp::Xor => left ^ right,
                PcodeBinaryOp::Eqv => left == right,
                PcodeBinaryOp::Imp => !left || right,
                _ => return None,
            })
        }
        PcodeLiftedExpr::Binary { op, left, right }
            if matches!(
                op,
                PcodeBinaryOp::Eq
                    | PcodeBinaryOp::Ne
                    | PcodeBinaryOp::Lt
                    | PcodeBinaryOp::Le
                    | PcodeBinaryOp::Gt
                    | PcodeBinaryOp::Ge
            ) =>
        {
            if let (Some(left), Some(right)) = (
                evaluate_pcode_number_expr(left, states),
                evaluate_pcode_number_expr(right, states),
            ) {
                return Some(compare_ordered_values(*op, left, right));
            }
            if let (Some(left), Some(right)) = (
                evaluate_pcode_string_expr(left, states),
                evaluate_pcode_string_expr(right, states),
            ) {
                return Some(compare_ordered_values(*op, left.as_str(), right.as_str()));
            }
            None
        }
        _ => None,
    }
}

pub(crate) fn evaluate_pcode_runtime_bool_expr(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<bool> {
    match expr {
        PcodeLiftedExpr::Boolean { value } => Some(*value),
        PcodeLiftedExpr::Integer { value } => Some(*value != 0),
        PcodeLiftedExpr::Call { .. }
        | PcodeLiftedExpr::MemberCall { .. }
        | PcodeLiftedExpr::BuiltinCall { .. } => {
            evaluate_pcode_runtime_scalar_expr(expr, string_states, scalar_states, names)
                .and_then(pcode_scalar_truthy)
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_runtime_bool_expr(expr, string_states, scalar_states, names),
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Not,
            expr,
        } => evaluate_pcode_runtime_bool_expr(expr, string_states, scalar_states, names)
            .map(|value| !value),
        PcodeLiftedExpr::Binary { op, left, right }
            if matches!(
                op,
                PcodeBinaryOp::And
                    | PcodeBinaryOp::Or
                    | PcodeBinaryOp::Xor
                    | PcodeBinaryOp::Eqv
                    | PcodeBinaryOp::Imp
            ) =>
        {
            let left = evaluate_pcode_runtime_bool_expr(left, string_states, scalar_states, names)?;
            let right =
                evaluate_pcode_runtime_bool_expr(right, string_states, scalar_states, names)?;
            Some(match op {
                PcodeBinaryOp::And => left && right,
                PcodeBinaryOp::Or => left || right,
                PcodeBinaryOp::Xor => left ^ right,
                PcodeBinaryOp::Eqv => left == right,
                PcodeBinaryOp::Imp => !left || right,
                _ => return None,
            })
        }
        PcodeLiftedExpr::Binary { op, left, right }
            if matches!(
                op,
                PcodeBinaryOp::Eq
                    | PcodeBinaryOp::Ne
                    | PcodeBinaryOp::Lt
                    | PcodeBinaryOp::Le
                    | PcodeBinaryOp::Gt
                    | PcodeBinaryOp::Ge
            ) =>
        {
            if let (Some(left), Some(right)) = (
                evaluate_pcode_runtime_number_expr(left, string_states, scalar_states, names),
                evaluate_pcode_runtime_number_expr(right, string_states, scalar_states, names),
            ) {
                return Some(compare_ordered_values(*op, left, right));
            }
            if let (Some(left), Some(right)) = (
                evaluate_pcode_runtime_string_expr(left, string_states, scalar_states, names),
                evaluate_pcode_runtime_string_expr(right, string_states, scalar_states, names),
            ) {
                return Some(compare_ordered_values(*op, left.as_str(), right.as_str()));
            }
            None
        }
        _ => evaluate_pcode_bool_expr(expr, string_states),
    }
}

fn pcode_scalar_truthy(value: PcodeRuntimeScalar) -> Option<bool> {
    match value {
        PcodeRuntimeScalar::Boolean(value) => Some(value),
        PcodeRuntimeScalar::Number(value) => Some(value != 0.0),
        PcodeRuntimeScalar::String(value) => Some(!value.is_empty()),
        PcodeRuntimeScalar::Empty => Some(false),
        PcodeRuntimeScalar::Null => None,
    }
}

pub(crate) fn evaluate_pcode_logical_scalar(
    op: PcodeBinaryOp,
    left: PcodeRuntimeScalar,
    right: PcodeRuntimeScalar,
) -> Option<PcodeRuntimeScalar> {
    match (left, right) {
        (PcodeRuntimeScalar::Number(left), PcodeRuntimeScalar::Number(right)) => {
            let left = left as i64;
            let right = right as i64;
            let value = match op {
                PcodeBinaryOp::And => left & right,
                PcodeBinaryOp::Or => left | right,
                PcodeBinaryOp::Xor => left ^ right,
                PcodeBinaryOp::Eqv => !(left ^ right),
                PcodeBinaryOp::Imp => !left | right,
                _ => return None,
            };
            Some(PcodeRuntimeScalar::Number(value as f64))
        }
        (left, right) => {
            let left = pcode_scalar_truthy(left)?;
            let right = pcode_scalar_truthy(right)?;
            Some(PcodeRuntimeScalar::Boolean(match op {
                PcodeBinaryOp::And => left && right,
                PcodeBinaryOp::Or => left || right,
                PcodeBinaryOp::Xor => left ^ right,
                PcodeBinaryOp::Eqv => left == right,
                PcodeBinaryOp::Imp => !left || right,
                _ => return None,
            }))
        }
    }
}

fn evaluate_pcode_number_expr(
    expr: &PcodeLiftedExpr,
    states: &BTreeMap<u16, PcodeStringState>,
) -> Option<f64> {
    match expr {
        PcodeLiftedExpr::Integer { value } => Some(*value as f64),
        PcodeLiftedExpr::Number { text } => text.parse::<f64>().ok(),
        PcodeLiftedExpr::Boolean { value } => Some(if *value { -1.0 } else { 0.0 }),
        PcodeLiftedExpr::String { text } => text.parse::<f64>().ok(),
        PcodeLiftedExpr::Id { id } => states
            .get(id)
            .and_then(|state| state.value.parse::<f64>().ok()),
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_number_expr(expr, states),
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Neg,
            expr,
        } => evaluate_pcode_number_expr(expr, states).map(|value| -value),
        _ => None,
    }
}

pub(crate) fn evaluate_pcode_runtime_number_expr(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<f64> {
    match evaluate_pcode_runtime_scalar_expr(expr, string_states, scalar_states, names) {
        Some(PcodeRuntimeScalar::Number(value)) => Some(value),
        Some(PcodeRuntimeScalar::Boolean(value)) => Some(if value { -1.0 } else { 0.0 }),
        Some(PcodeRuntimeScalar::String(value)) => value.parse::<f64>().ok(),
        Some(PcodeRuntimeScalar::Empty) => Some(0.0),
        Some(PcodeRuntimeScalar::Null) => None,
        None => evaluate_pcode_runtime_string_expr(expr, string_states, scalar_states, names)
            .and_then(|value| value.parse::<f64>().ok())
            .or_else(|| evaluate_pcode_number_expr(expr, string_states)),
    }
}

pub(crate) fn evaluate_pcode_runtime_i64(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<i64> {
    evaluate_pcode_runtime_number_expr(expr, string_states, scalar_states, names)
        .map(|value| value as i64)
}

pub(crate) fn evaluate_pcode_runtime_usize(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<usize> {
    let value = evaluate_pcode_runtime_i64(expr, string_states, scalar_states, names)?;
    (value >= 0).then_some(value as usize)
}

fn compare_ordered_values<T>(op: PcodeBinaryOp, left: T, right: T) -> bool
where
    T: PartialOrd + PartialEq,
{
    match op {
        PcodeBinaryOp::Eq => left == right,
        PcodeBinaryOp::Ne => left != right,
        PcodeBinaryOp::Lt => left < right,
        PcodeBinaryOp::Le => left <= right,
        PcodeBinaryOp::Gt => left > right,
        PcodeBinaryOp::Ge => left >= right,
        _ => false,
    }
}
