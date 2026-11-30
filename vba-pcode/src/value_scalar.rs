use std::collections::BTreeMap;

use crate::array_state::PcodeArrayStates;
use crate::host_api::normalize_pcode_runtime_call_name;
use crate::host_eval::{
    evaluate_pcode_form_control_property_expr, evaluate_pcode_workbook_cell_expr,
};
use crate::model::{PcodeBinaryOp, PcodeLiftedExpr, PcodeUnaryOp};
use crate::name_map::PcodeNameMap;
use crate::value_state::{PcodeStringState, set_pcode_string_state};
use crate::{
    PCODE_SIMPLE_FUNCTION_EVAL_MAX_DEPTH, PcodeRuntimeScalar, PcodeStringFunctionSummary,
    PcodeStringFunctionSummaryKind, evaluate_pcode_logical_scalar,
    evaluate_pcode_runtime_array_bound, evaluate_pcode_runtime_array_lookup,
    evaluate_pcode_runtime_i64, evaluate_pcode_runtime_number_expr,
    evaluate_pcode_runtime_string_expr, evaluate_pcode_runtime_string_expr_with_function_summaries,
    evaluate_pcode_runtime_usize,
};

fn evaluate_pcode_scalar_expr(
    expr: &PcodeLiftedExpr,
    states: &BTreeMap<u16, PcodeRuntimeScalar>,
) -> Option<PcodeRuntimeScalar> {
    match expr {
        PcodeLiftedExpr::Id { id } => states.get(id).cloned(),
        PcodeLiftedExpr::Integer { value } => Some(PcodeRuntimeScalar::Number(*value as f64)),
        PcodeLiftedExpr::Number { text } => {
            text.parse::<f64>().ok().map(PcodeRuntimeScalar::Number)
        }
        PcodeLiftedExpr::Boolean { value } => Some(PcodeRuntimeScalar::Boolean(*value)),
        PcodeLiftedExpr::Null => Some(PcodeRuntimeScalar::Null),
        PcodeLiftedExpr::Empty => Some(PcodeRuntimeScalar::Empty),
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_scalar_expr(expr, states),
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Neg,
            expr,
        } => match evaluate_pcode_scalar_expr(expr, states)? {
            PcodeRuntimeScalar::Number(value) => Some(PcodeRuntimeScalar::Number(-value)),
            _ => None,
        },
        PcodeLiftedExpr::Binary { op, left, right }
            if matches!(
                op,
                PcodeBinaryOp::Add
                    | PcodeBinaryOp::Sub
                    | PcodeBinaryOp::Mul
                    | PcodeBinaryOp::Div
                    | PcodeBinaryOp::IDiv
                    | PcodeBinaryOp::Mod
            ) =>
        {
            let PcodeRuntimeScalar::Number(left) = evaluate_pcode_scalar_expr(left, states)? else {
                return None;
            };
            let PcodeRuntimeScalar::Number(right) = evaluate_pcode_scalar_expr(right, states)?
            else {
                return None;
            };
            let value = match op {
                PcodeBinaryOp::Add => left + right,
                PcodeBinaryOp::Sub => left - right,
                PcodeBinaryOp::Mul => left * right,
                PcodeBinaryOp::Div => left / right,
                PcodeBinaryOp::IDiv if right != 0.0 => (left as i64 / right as i64) as f64,
                PcodeBinaryOp::Mod if right != 0.0 => (left as i64 % right as i64) as f64,
                _ => return None,
            };
            value
                .is_finite()
                .then_some(PcodeRuntimeScalar::Number(value))
        }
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
            let left = evaluate_pcode_scalar_expr(left, states)?;
            let right = evaluate_pcode_scalar_expr(right, states)?;
            evaluate_pcode_logical_scalar(*op, left, right)
        }
        _ => None,
    }
}

pub(crate) fn evaluate_pcode_runtime_scalar_expr(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<PcodeRuntimeScalar> {
    if let Some(value) =
        evaluate_pcode_form_control_property_expr(expr, string_states, scalar_states, names)
    {
        return Some(PcodeRuntimeScalar::String(value));
    }
    if let Some(value) =
        evaluate_pcode_workbook_cell_expr(expr, string_states, scalar_states, names)
    {
        return Some(PcodeRuntimeScalar::String(value));
    }
    match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            evaluate_pcode_runtime_scalar_call(
                names.identifier(*id).or_else(|| names.member(*id))?,
                args,
                string_states,
                scalar_states,
                names,
            )
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => {
            evaluate_pcode_runtime_scalar_call(name, args, string_states, scalar_states, names)
        }
        PcodeLiftedExpr::NamedArg { value, .. } | PcodeLiftedExpr::ByVal { value } => {
            evaluate_pcode_runtime_scalar_expr(value, string_states, scalar_states, names)
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_runtime_scalar_expr(expr, string_states, scalar_states, names),
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Neg,
            expr,
        } => match evaluate_pcode_runtime_scalar_expr(expr, string_states, scalar_states, names)? {
            PcodeRuntimeScalar::Number(value) => Some(PcodeRuntimeScalar::Number(-value)),
            _ => None,
        },
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::FnLen | PcodeUnaryOp::FnLenB,
            expr,
        } => Some(PcodeRuntimeScalar::Number(
            evaluate_pcode_runtime_string_expr(expr, string_states, scalar_states, names)?
                .chars()
                .count() as f64,
        )),
        PcodeLiftedExpr::Binary { op, left, right }
            if matches!(
                op,
                PcodeBinaryOp::Add
                    | PcodeBinaryOp::Sub
                    | PcodeBinaryOp::Mul
                    | PcodeBinaryOp::Div
                    | PcodeBinaryOp::IDiv
                    | PcodeBinaryOp::Mod
            ) =>
        {
            let PcodeRuntimeScalar::Number(left) =
                evaluate_pcode_runtime_scalar_expr(left, string_states, scalar_states, names)?
            else {
                return None;
            };
            let PcodeRuntimeScalar::Number(right) =
                evaluate_pcode_runtime_scalar_expr(right, string_states, scalar_states, names)?
            else {
                return None;
            };
            let value = match op {
                PcodeBinaryOp::Add => left + right,
                PcodeBinaryOp::Sub => left - right,
                PcodeBinaryOp::Mul => left * right,
                PcodeBinaryOp::Div => left / right,
                PcodeBinaryOp::IDiv if right != 0.0 => (left as i64 / right as i64) as f64,
                PcodeBinaryOp::Mod if right != 0.0 => (left as i64 % right as i64) as f64,
                _ => return None,
            };
            value
                .is_finite()
                .then_some(PcodeRuntimeScalar::Number(value))
        }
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
            let left =
                evaluate_pcode_runtime_scalar_expr(left, string_states, scalar_states, names)?;
            let right =
                evaluate_pcode_runtime_scalar_expr(right, string_states, scalar_states, names)?;
            evaluate_pcode_logical_scalar(*op, left, right)
        }
        _ => evaluate_pcode_scalar_expr(expr, scalar_states),
    }
}

pub(crate) fn evaluate_pcode_runtime_scalar_expr_with_arrays(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<PcodeRuntimeScalar> {
    if let Some(value) =
        evaluate_pcode_form_control_property_expr(expr, string_states, scalar_states, names)
    {
        return Some(PcodeRuntimeScalar::String(value));
    }
    if let Some(value) =
        evaluate_pcode_workbook_cell_expr(expr, string_states, scalar_states, names)
    {
        return Some(PcodeRuntimeScalar::String(value));
    }
    match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            if let Some(value) = evaluate_pcode_runtime_array_lookup(
                *id,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            ) {
                return Some(value);
            }
            evaluate_pcode_runtime_scalar_expr(expr, string_states, scalar_states, names)
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => {
            if let Some(value) = evaluate_pcode_runtime_array_bound(
                name,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            ) {
                return Some(value);
            }
            evaluate_pcode_runtime_scalar_expr(expr, string_states, scalar_states, names)
        }
        PcodeLiftedExpr::Binary { op, left, right }
            if matches!(
                op,
                PcodeBinaryOp::Add
                    | PcodeBinaryOp::Sub
                    | PcodeBinaryOp::Mul
                    | PcodeBinaryOp::Div
                    | PcodeBinaryOp::IDiv
                    | PcodeBinaryOp::Mod
            ) =>
        {
            let PcodeRuntimeScalar::Number(left) = evaluate_pcode_runtime_scalar_expr_with_arrays(
                left,
                string_states,
                scalar_states,
                array_states,
                names,
            )?
            else {
                return None;
            };
            let PcodeRuntimeScalar::Number(right) = evaluate_pcode_runtime_scalar_expr_with_arrays(
                right,
                string_states,
                scalar_states,
                array_states,
                names,
            )?
            else {
                return None;
            };
            let value = match op {
                PcodeBinaryOp::Add => left + right,
                PcodeBinaryOp::Sub => left - right,
                PcodeBinaryOp::Mul => left * right,
                PcodeBinaryOp::Div => left / right,
                PcodeBinaryOp::IDiv if right != 0.0 => (left as i64 / right as i64) as f64,
                PcodeBinaryOp::Mod if right != 0.0 => (left as i64 % right as i64) as f64,
                _ => return None,
            };
            value
                .is_finite()
                .then_some(PcodeRuntimeScalar::Number(value))
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_runtime_scalar_expr_with_arrays(
            expr,
            string_states,
            scalar_states,
            array_states,
            names,
        ),
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Neg,
            expr,
        } => match evaluate_pcode_runtime_scalar_expr_with_arrays(
            expr,
            string_states,
            scalar_states,
            array_states,
            names,
        )? {
            PcodeRuntimeScalar::Number(value) => Some(PcodeRuntimeScalar::Number(-value)),
            _ => None,
        },
        PcodeLiftedExpr::NamedArg { value, .. } | PcodeLiftedExpr::ByVal { value } => {
            evaluate_pcode_runtime_scalar_expr_with_arrays(
                value,
                string_states,
                scalar_states,
                array_states,
                names,
            )
        }
        _ => evaluate_pcode_runtime_scalar_expr(expr, string_states, scalar_states, names),
    }
}

pub(crate) fn evaluate_pcode_runtime_scalar_expr_with_function_summaries(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
    depth: usize,
) -> Option<PcodeRuntimeScalar> {
    if depth >= PCODE_SIMPLE_FUNCTION_EVAL_MAX_DEPTH {
        return None;
    }
    match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            if let Some(value) = evaluate_pcode_runtime_array_lookup(
                *id,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            ) {
                return Some(value);
            }
            if let Some(value) = evaluate_pcode_scalar_function_call_with_depth(
                expr,
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
                depth + 1,
            ) {
                return Some(value);
            }
            evaluate_pcode_runtime_scalar_call(
                names.identifier(*id).or_else(|| names.member(*id))?,
                args,
                string_states,
                scalar_states,
                names,
            )
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => {
            if let Some(value) = evaluate_pcode_runtime_array_bound(
                name,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            ) {
                return Some(value);
            }
            evaluate_pcode_runtime_scalar_call(name, args, string_states, scalar_states, names)
        }
        PcodeLiftedExpr::Binary { op, left, right }
            if matches!(
                op,
                PcodeBinaryOp::Add
                    | PcodeBinaryOp::Sub
                    | PcodeBinaryOp::Mul
                    | PcodeBinaryOp::Div
                    | PcodeBinaryOp::IDiv
                    | PcodeBinaryOp::Mod
            ) =>
        {
            let PcodeRuntimeScalar::Number(left) =
                evaluate_pcode_runtime_scalar_expr_with_function_summaries(
                    left,
                    string_states,
                    scalar_states,
                    array_states,
                    string_function_summaries,
                    names,
                    depth,
                )?
            else {
                return None;
            };
            let PcodeRuntimeScalar::Number(right) =
                evaluate_pcode_runtime_scalar_expr_with_function_summaries(
                    right,
                    string_states,
                    scalar_states,
                    array_states,
                    string_function_summaries,
                    names,
                    depth,
                )?
            else {
                return None;
            };
            let value = match op {
                PcodeBinaryOp::Add => left + right,
                PcodeBinaryOp::Sub => left - right,
                PcodeBinaryOp::Mul => left * right,
                PcodeBinaryOp::Div => left / right,
                PcodeBinaryOp::IDiv if right != 0.0 => (left as i64 / right as i64) as f64,
                PcodeBinaryOp::Mod if right != 0.0 => (left as i64 % right as i64) as f64,
                _ => return None,
            };
            value
                .is_finite()
                .then_some(PcodeRuntimeScalar::Number(value))
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_runtime_scalar_expr_with_function_summaries(
            expr,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
            depth,
        ),
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Neg,
            expr,
        } => match evaluate_pcode_runtime_scalar_expr_with_function_summaries(
            expr,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
            depth,
        )? {
            PcodeRuntimeScalar::Number(value) => Some(PcodeRuntimeScalar::Number(-value)),
            _ => None,
        },
        PcodeLiftedExpr::NamedArg { value, .. } | PcodeLiftedExpr::ByVal { value } => {
            evaluate_pcode_runtime_scalar_expr_with_function_summaries(
                value,
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
                depth,
            )
        }
        _ => evaluate_pcode_runtime_scalar_expr(expr, string_states, scalar_states, names),
    }
}

pub(crate) fn evaluate_pcode_scalar_function_call(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> Option<PcodeRuntimeScalar> {
    evaluate_pcode_scalar_function_call_with_depth(
        expr,
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        names,
        0,
    )
}

fn evaluate_pcode_scalar_function_call_with_depth(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
    depth: usize,
) -> Option<PcodeRuntimeScalar> {
    if depth >= PCODE_SIMPLE_FUNCTION_EVAL_MAX_DEPTH {
        return None;
    }
    let (callee, args) = match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            (names.identifier(*id).or_else(|| names.member(*id))?, args)
        }
        _ => return None,
    };
    let summary = string_function_summaries.get(&callee.to_ascii_lowercase())?;
    let PcodeStringFunctionSummaryKind::SimpleReturn {
        parameter_ids,
        expr,
    } = &summary.kind
    else {
        return None;
    };
    let (bound_strings, bound_scalars) = bind_pcode_simple_function_arguments(
        parameter_ids,
        args,
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        names,
        depth + 1,
    )?;
    evaluate_pcode_runtime_scalar_expr_with_function_summaries(
        expr,
        &bound_strings,
        &bound_scalars,
        array_states,
        string_function_summaries,
        names,
        depth + 1,
    )
}

pub(crate) fn bind_pcode_simple_function_arguments(
    parameter_ids: &[u16],
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
    depth: usize,
) -> Option<(
    BTreeMap<u16, PcodeStringState>,
    BTreeMap<u16, PcodeRuntimeScalar>,
)> {
    if parameter_ids.len() != args.len() {
        return None;
    }
    let mut bound_strings = BTreeMap::new();
    let mut bound_scalars = BTreeMap::new();
    for (parameter_id, arg) in parameter_ids.iter().copied().zip(args) {
        if let Some(value) = evaluate_pcode_runtime_scalar_expr_with_function_summaries(
            arg,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
            depth,
        ) {
            bound_scalars.insert(parameter_id, value);
            continue;
        }
        let value = evaluate_pcode_runtime_string_expr_with_function_summaries(
            arg,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
            depth,
        )?;
        set_pcode_string_state(&mut bound_strings, parameter_id, value, 0);
    }
    Some((bound_strings, bound_scalars))
}

fn evaluate_pcode_runtime_scalar_call(
    callee: &str,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<PcodeRuntimeScalar> {
    let normalized = normalize_pcode_runtime_call_name(callee);
    match normalized.as_str() {
        "len" => Some(PcodeRuntimeScalar::Number(
            evaluate_pcode_runtime_string_expr(args.first()?, string_states, scalar_states, names)?
                .chars()
                .count() as f64,
        )),
        "instr" => {
            let (start, text_arg, needle_arg) = if args.len() >= 3 {
                (
                    evaluate_pcode_runtime_usize(
                        args.first()?,
                        string_states,
                        scalar_states,
                        names,
                    )?
                    .saturating_sub(1),
                    args.get(1)?,
                    args.get(2)?,
                )
            } else {
                (0, args.first()?, args.get(1)?)
            };
            let text =
                evaluate_pcode_runtime_string_expr(text_arg, string_states, scalar_states, names)?;
            let needle = evaluate_pcode_runtime_string_expr(
                needle_arg,
                string_states,
                scalar_states,
                names,
            )?;
            let tail = text.get(start..)?;
            let position = tail
                .find(&needle)
                .map(|offset| start + offset + 1)
                .unwrap_or(0);
            Some(PcodeRuntimeScalar::Number(position as f64))
        }
        "instrrev" => {
            let text = evaluate_pcode_runtime_string_expr(
                args.first()?,
                string_states,
                scalar_states,
                names,
            )?;
            let needle = evaluate_pcode_runtime_string_expr(
                args.get(1)?,
                string_states,
                scalar_states,
                names,
            )?;
            let char_len = text.chars().count();
            let end = match args.get(2) {
                Some(start) => {
                    let start =
                        evaluate_pcode_runtime_i64(start, string_states, scalar_states, names)?;
                    if start < 0 {
                        char_len
                    } else {
                        (start as usize).min(char_len)
                    }
                }
                None => char_len,
            };
            let haystack = text.chars().take(end).collect::<String>();
            let position = haystack
                .rfind(&needle)
                .map(|offset| haystack[..offset].chars().count() + 1)
                .unwrap_or(0);
            Some(PcodeRuntimeScalar::Number(position as f64))
        }
        "asc" | "ascw" => Some(PcodeRuntimeScalar::Number(
            evaluate_pcode_runtime_string_expr(args.first()?, string_states, scalar_states, names)?
                .chars()
                .next()? as u32 as f64,
        )),
        "ascb" => Some(PcodeRuntimeScalar::Number(
            evaluate_pcode_runtime_string_expr(args.first()?, string_states, scalar_states, names)?
                .bytes()
                .next()? as f64,
        )),
        "val" => {
            evaluate_pcode_runtime_string_expr(args.first()?, string_states, scalar_states, names)
                .and_then(|value| value.trim_start().parse::<f64>().ok())
                .map(PcodeRuntimeScalar::Number)
        }
        "cint" | "clng" | "fix" | "int" => Some(PcodeRuntimeScalar::Number(
            evaluate_pcode_runtime_number_expr(args.first()?, string_states, scalar_states, names)?
                .trunc(),
        )),
        "cdbl" | "csng" | "ccur" => Some(PcodeRuntimeScalar::Number(
            evaluate_pcode_runtime_number_expr(args.first()?, string_states, scalar_states, names)?,
        )),
        "cbool" => Some(PcodeRuntimeScalar::Boolean(
            evaluate_pcode_runtime_number_expr(args.first()?, string_states, scalar_states, names)?
                != 0.0,
        )),
        "isnumeric" => Some(PcodeRuntimeScalar::Boolean(
            evaluate_pcode_runtime_string_expr(args.first()?, string_states, scalar_states, names)?
                .trim()
                .parse::<f64>()
                .is_ok(),
        )),
        _ => None,
    }
}
