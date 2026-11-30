use std::collections::BTreeMap;
use std::iter::repeat_n;

use base64::Engine;

use crate::array_state::PcodeArrayStates;
use crate::environment::{emulated_pcode_curdir, emulated_pcode_environ};
use crate::host_api::normalize_pcode_runtime_call_name;
use crate::host_eval::{
    evaluate_pcode_form_control_property_expr, evaluate_pcode_host_property,
    evaluate_pcode_workbook_cell_expr,
};
use crate::model::{PcodeBinaryOp, PcodeLiftedExpr, PcodeUnaryOp};
use crate::name_map::PcodeNameMap;
use crate::rendering::{render_identifier, render_member};
use crate::value_state::{PcodeStringState, render_vba_str_number};
use crate::{
    PCODE_SIMPLE_FUNCTION_EVAL_MAX_DEPTH, PcodeRuntimeScalar, PcodeStringFunctionSource,
    PcodeStringFunctionSummary, PcodeStringFunctionSummaryKind,
    bind_pcode_simple_function_arguments, evaluate_pcode_runtime_array_expr,
    evaluate_pcode_runtime_array_lookup, evaluate_pcode_runtime_i64,
    evaluate_pcode_runtime_number_expr, evaluate_pcode_runtime_scalar_expr,
    evaluate_pcode_runtime_usize,
};

pub(crate) fn evaluate_pcode_string_expr(
    expr: &PcodeLiftedExpr,
    states: &BTreeMap<u16, PcodeStringState>,
) -> Option<String> {
    match expr {
        PcodeLiftedExpr::Id { id } => states.get(id).map(|state| state.value.clone()),
        PcodeLiftedExpr::String { text } => Some(text.clone()),
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_string_expr(expr, states),
        PcodeLiftedExpr::Binary { op, left, right }
            if matches!(op, PcodeBinaryOp::Add | PcodeBinaryOp::Concat) =>
        {
            let mut value = evaluate_pcode_string_expr(left, states)?;
            value.push_str(&evaluate_pcode_string_expr(right, states)?);
            Some(value)
        }
        _ => None,
    }
}

pub(crate) fn evaluate_pcode_runtime_string_expr(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<String> {
    if let Some(value) =
        evaluate_pcode_form_control_property_expr(expr, string_states, scalar_states, names)
    {
        return Some(value);
    }
    if let Some(value) =
        evaluate_pcode_workbook_cell_expr(expr, string_states, scalar_states, names)
    {
        return Some(value);
    }
    match expr {
        PcodeLiftedExpr::Id { id } => match scalar_states.get(id) {
            Some(PcodeRuntimeScalar::String(value)) => Some(value.clone()),
            _ => evaluate_pcode_string_expr(expr, string_states),
        },
        PcodeLiftedExpr::MemberAccess { .. } => evaluate_pcode_host_property(expr, names),
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            evaluate_pcode_runtime_string_call(
                names.identifier(*id).or_else(|| names.member(*id))?,
                args,
                string_states,
                scalar_states,
                names,
            )
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => {
            evaluate_pcode_runtime_string_call(name, args, string_states, scalar_states, names)
        }
        PcodeLiftedExpr::NamedArg { value, .. } | PcodeLiftedExpr::ByVal { value } => {
            evaluate_pcode_runtime_string_expr(value, string_states, scalar_states, names)
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_runtime_string_expr(expr, string_states, scalar_states, names),
        PcodeLiftedExpr::Binary { op, left, right }
            if matches!(op, PcodeBinaryOp::Add | PcodeBinaryOp::Concat) =>
        {
            let mut value =
                evaluate_pcode_runtime_string_expr(left, string_states, scalar_states, names)?;
            value.push_str(&evaluate_pcode_runtime_string_expr(
                right,
                string_states,
                scalar_states,
                names,
            )?);
            Some(value)
        }
        _ => evaluate_pcode_string_expr(expr, string_states),
    }
}

pub(crate) fn evaluate_pcode_runtime_string_expr_with_arrays(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<String> {
    if let Some(value) =
        evaluate_pcode_form_control_property_expr(expr, string_states, scalar_states, names)
    {
        return Some(value);
    }
    if let Some(value) =
        evaluate_pcode_workbook_cell_expr(expr, string_states, scalar_states, names)
    {
        return Some(value);
    }
    match expr {
        PcodeLiftedExpr::Id { id } => match scalar_states.get(id) {
            Some(PcodeRuntimeScalar::String(value)) => Some(value.clone()),
            _ => string_states.get(id).map(|state| state.value.clone()),
        },
        PcodeLiftedExpr::String { text } => Some(text.clone()),
        PcodeLiftedExpr::MemberAccess { .. } => evaluate_pcode_host_property(expr, names),
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            if let Some(PcodeRuntimeScalar::String(value)) = evaluate_pcode_runtime_array_lookup(
                *id,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            ) {
                return Some(value);
            }
            evaluate_pcode_runtime_string_call_with_arrays(
                names.identifier(*id).or_else(|| names.member(*id))?,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            )
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => {
            evaluate_pcode_runtime_string_call_with_arrays(
                name,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            )
        }
        PcodeLiftedExpr::NamedArg { value, .. } | PcodeLiftedExpr::ByVal { value } => {
            evaluate_pcode_runtime_string_expr_with_arrays(
                value,
                string_states,
                scalar_states,
                array_states,
                names,
            )
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_runtime_string_expr_with_arrays(
            expr,
            string_states,
            scalar_states,
            array_states,
            names,
        ),
        PcodeLiftedExpr::Binary { op, left, right }
            if matches!(op, PcodeBinaryOp::Add | PcodeBinaryOp::Concat) =>
        {
            let mut value = evaluate_pcode_runtime_string_expr_with_arrays(
                left,
                string_states,
                scalar_states,
                array_states,
                names,
            )?;
            value.push_str(&evaluate_pcode_runtime_string_expr_with_arrays(
                right,
                string_states,
                scalar_states,
                array_states,
                names,
            )?);
            Some(value)
        }
        _ => evaluate_pcode_runtime_string_expr(expr, string_states, scalar_states, names),
    }
}

pub(crate) fn evaluate_pcode_runtime_string_expr_with_function_summaries(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
    depth: usize,
) -> Option<String> {
    if depth >= PCODE_SIMPLE_FUNCTION_EVAL_MAX_DEPTH {
        return None;
    }
    if let Some(value) =
        evaluate_pcode_form_control_property_expr(expr, string_states, scalar_states, names)
    {
        return Some(value);
    }
    if let Some(value) =
        evaluate_pcode_workbook_cell_expr(expr, string_states, scalar_states, names)
    {
        return Some(value);
    }
    match expr {
        PcodeLiftedExpr::Id { id } => match scalar_states.get(id) {
            Some(PcodeRuntimeScalar::String(value)) => Some(value.clone()),
            _ => string_states
                .get(id)
                .map(|state| state.value.clone())
                .or_else(|| {
                    evaluate_pcode_zero_arg_string_function_id(
                        *id,
                        string_states,
                        scalar_states,
                        array_states,
                        string_function_summaries,
                        names,
                        depth + 1,
                    )
                }),
        },
        PcodeLiftedExpr::String { text } => Some(text.clone()),
        PcodeLiftedExpr::MemberAccess { .. } => evaluate_pcode_host_property(expr, names),
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            if let Some(PcodeRuntimeScalar::String(value)) = evaluate_pcode_runtime_array_lookup(
                *id,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            ) {
                return Some(value);
            }
            if let Some(value) = evaluate_pcode_string_function_call_with_depth(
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
            evaluate_pcode_runtime_string_call_with_arrays(
                names.identifier(*id).or_else(|| names.member(*id))?,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            )
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => {
            evaluate_pcode_runtime_string_call_with_arrays(
                name,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            )
        }
        PcodeLiftedExpr::NamedArg { value, .. } | PcodeLiftedExpr::ByVal { value } => {
            evaluate_pcode_runtime_string_expr_with_function_summaries(
                value,
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
                depth,
            )
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_runtime_string_expr_with_function_summaries(
            expr,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
            depth,
        ),
        PcodeLiftedExpr::Binary { op, left, right }
            if matches!(op, PcodeBinaryOp::Add | PcodeBinaryOp::Concat) =>
        {
            let mut value = evaluate_pcode_runtime_string_expr_with_function_summaries(
                left,
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
                depth,
            )?;
            value.push_str(&evaluate_pcode_runtime_string_expr_with_function_summaries(
                right,
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
                depth,
            )?);
            Some(value)
        }
        _ => evaluate_pcode_runtime_string_expr(expr, string_states, scalar_states, names),
    }
}

fn evaluate_pcode_runtime_string_call(
    callee: &str,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<String> {
    let normalized = normalize_pcode_runtime_call_name(callee);
    match normalized.as_str() {
        "chr" | "chrw" => {
            let code =
                evaluate_pcode_runtime_i64(args.first()?, string_states, scalar_states, names)?;
            char::from_u32((code as i32 as u32) & 0xffff).map(|ch| ch.to_string())
        }
        "chrb" => {
            let code =
                evaluate_pcode_runtime_i64(args.first()?, string_states, scalar_states, names)?;
            Some((code as u8 as char).to_string())
        }
        "cstr" => {
            evaluate_pcode_runtime_scalar_expr(args.first()?, string_states, scalar_states, names)
                .map(|value| value.render())
                .or_else(|| {
                    evaluate_pcode_runtime_string_expr(
                        args.first()?,
                        string_states,
                        scalar_states,
                        names,
                    )
                })
        }
        "str" | "str$" => render_vba_str_number(evaluate_pcode_runtime_number_expr(
            args.first()?,
            string_states,
            scalar_states,
            names,
        )?),
        "environ" | "environ$" => {
            let key = evaluate_pcode_runtime_string_expr(
                args.first()?,
                string_states,
                scalar_states,
                names,
            )?;
            Some(emulated_pcode_environ(&key))
        }
        "curdir" | "curdir$" if args.is_empty() => Some(emulated_pcode_curdir()),
        "left" => {
            let text = evaluate_pcode_runtime_string_expr(
                args.first()?,
                string_states,
                scalar_states,
                names,
            )?;
            let count =
                evaluate_pcode_runtime_usize(args.get(1)?, string_states, scalar_states, names)?;
            Some(text.chars().take(count).collect())
        }
        "right" => {
            let text = evaluate_pcode_runtime_string_expr(
                args.first()?,
                string_states,
                scalar_states,
                names,
            )?;
            let count =
                evaluate_pcode_runtime_usize(args.get(1)?, string_states, scalar_states, names)?;
            let chars = text.chars().collect::<Vec<_>>();
            let start = chars.len().saturating_sub(count);
            Some(chars[start..].iter().collect())
        }
        "mid" => {
            let text = evaluate_pcode_runtime_string_expr(
                args.first()?,
                string_states,
                scalar_states,
                names,
            )?;
            let start =
                evaluate_pcode_runtime_usize(args.get(1)?, string_states, scalar_states, names)?;
            let zero_based = start.saturating_sub(1);
            let iter = text.chars().skip(zero_based);
            Some(match args.get(2) {
                Some(length) => iter
                    .take(evaluate_pcode_runtime_usize(
                        length,
                        string_states,
                        scalar_states,
                        names,
                    )?)
                    .collect(),
                None => iter.collect(),
            })
        }
        "ucase" => {
            evaluate_pcode_runtime_string_expr(args.first()?, string_states, scalar_states, names)
                .map(|value| value.to_uppercase())
        }
        "lcase" => {
            evaluate_pcode_runtime_string_expr(args.first()?, string_states, scalar_states, names)
                .map(|value| value.to_lowercase())
        }
        "trim" => {
            evaluate_pcode_runtime_string_expr(args.first()?, string_states, scalar_states, names)
                .map(|value| value.trim().to_string())
        }
        "ltrim" => {
            evaluate_pcode_runtime_string_expr(args.first()?, string_states, scalar_states, names)
                .map(|value| value.trim_start().to_string())
        }
        "rtrim" => {
            evaluate_pcode_runtime_string_expr(args.first()?, string_states, scalar_states, names)
                .map(|value| value.trim_end().to_string())
        }
        "replace" => {
            let text = evaluate_pcode_runtime_string_expr(
                args.first()?,
                string_states,
                scalar_states,
                names,
            )?;
            let from = evaluate_pcode_runtime_string_expr(
                args.get(1)?,
                string_states,
                scalar_states,
                names,
            )?;
            let to = evaluate_pcode_runtime_string_expr(
                args.get(2)?,
                string_states,
                scalar_states,
                names,
            )?;
            Some(text.replace(&from, &to))
        }
        "strreverse" => {
            // VBA StrReverse returns the input string in reverse character order:
            // https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/strreverse-function
            evaluate_pcode_runtime_string_expr(args.first()?, string_states, scalar_states, names)
                .map(|value| value.chars().rev().collect())
        }
        "space" => {
            let count =
                evaluate_pcode_runtime_usize(args.first()?, string_states, scalar_states, names)?;
            Some(" ".repeat(count))
        }
        "string" => {
            let count =
                evaluate_pcode_runtime_usize(args.first()?, string_states, scalar_states, names)?;
            let fill = evaluate_pcode_runtime_string_expr(
                args.get(1)?,
                string_states,
                scalar_states,
                names,
            )
            .and_then(|value| value.chars().next())
            .or_else(|| {
                evaluate_pcode_runtime_i64(args.get(1)?, string_states, scalar_states, names)
                    .and_then(|value| char::from_u32((value as i32 as u32) & 0xffff))
            })?;
            Some(repeat_n(fill, count).collect())
        }
        _ => None,
    }
}

fn evaluate_pcode_runtime_string_call_with_arrays(
    callee: &str,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<String> {
    let normalized = normalize_pcode_runtime_call_name(callee);
    match normalized.as_str() {
        "left" | "right" | "mid" | "ucase" | "lcase" | "trim" | "ltrim" | "rtrim" | "replace"
        | "strreverse" | "strconv" => evaluate_pcode_runtime_string_call_with_array_args(
            normalized.as_str(),
            args,
            string_states,
            scalar_states,
            array_states,
            names,
        ),
        _ => evaluate_pcode_runtime_string_call(callee, args, string_states, scalar_states, names),
    }
}

fn evaluate_pcode_runtime_string_call_with_array_args(
    normalized: &str,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<String> {
    match normalized {
        "left" => {
            let text = evaluate_pcode_runtime_string_expr_with_arrays(
                args.first()?,
                string_states,
                scalar_states,
                array_states,
                names,
            )?;
            let count =
                evaluate_pcode_runtime_usize(args.get(1)?, string_states, scalar_states, names)?;
            Some(text.chars().take(count).collect())
        }
        "right" => {
            let text = evaluate_pcode_runtime_string_expr_with_arrays(
                args.first()?,
                string_states,
                scalar_states,
                array_states,
                names,
            )?;
            let count =
                evaluate_pcode_runtime_usize(args.get(1)?, string_states, scalar_states, names)?;
            let chars = text.chars().collect::<Vec<_>>();
            let start = chars.len().saturating_sub(count);
            Some(chars[start..].iter().collect())
        }
        "mid" => {
            let text = evaluate_pcode_runtime_string_expr_with_arrays(
                args.first()?,
                string_states,
                scalar_states,
                array_states,
                names,
            )?;
            let start =
                evaluate_pcode_runtime_usize(args.get(1)?, string_states, scalar_states, names)?;
            let zero_based = start.saturating_sub(1);
            let iter = text.chars().skip(zero_based);
            Some(match args.get(2) {
                Some(length) => iter
                    .take(evaluate_pcode_runtime_usize(
                        length,
                        string_states,
                        scalar_states,
                        names,
                    )?)
                    .collect(),
                None => iter.collect(),
            })
        }
        "ucase" => evaluate_pcode_runtime_string_expr_with_arrays(
            args.first()?,
            string_states,
            scalar_states,
            array_states,
            names,
        )
        .map(|value| value.to_uppercase()),
        "lcase" => evaluate_pcode_runtime_string_expr_with_arrays(
            args.first()?,
            string_states,
            scalar_states,
            array_states,
            names,
        )
        .map(|value| value.to_lowercase()),
        "trim" => evaluate_pcode_runtime_string_expr_with_arrays(
            args.first()?,
            string_states,
            scalar_states,
            array_states,
            names,
        )
        .map(|value| value.trim().to_string()),
        "ltrim" => evaluate_pcode_runtime_string_expr_with_arrays(
            args.first()?,
            string_states,
            scalar_states,
            array_states,
            names,
        )
        .map(|value| value.trim_start().to_string()),
        "rtrim" => evaluate_pcode_runtime_string_expr_with_arrays(
            args.first()?,
            string_states,
            scalar_states,
            array_states,
            names,
        )
        .map(|value| value.trim_end().to_string()),
        "replace" => {
            let text = evaluate_pcode_runtime_string_expr_with_arrays(
                args.first()?,
                string_states,
                scalar_states,
                array_states,
                names,
            )?;
            let from = evaluate_pcode_runtime_string_expr_with_arrays(
                args.get(1)?,
                string_states,
                scalar_states,
                array_states,
                names,
            )?;
            let to = evaluate_pcode_runtime_string_expr_with_arrays(
                args.get(2)?,
                string_states,
                scalar_states,
                array_states,
                names,
            )?;
            Some(text.replace(&from, &to))
        }
        "strreverse" => evaluate_pcode_runtime_string_expr_with_arrays(
            args.first()?,
            string_states,
            scalar_states,
            array_states,
            names,
        )
        .map(|value| value.chars().rev().collect()),
        "strconv" => {
            if !is_pcode_vb_unicode_arg(args.get(1)?, string_states, scalar_states, names) {
                return None;
            }
            let values = evaluate_pcode_runtime_array_expr(
                args.first()?,
                string_states,
                scalar_states,
                array_states,
                names,
            )?;
            let values = values.known_values()?;
            let mut bytes = Vec::with_capacity(values.len());
            for value in values {
                let PcodeRuntimeScalar::Number(number) = value else {
                    return None;
                };
                if number < 0.0 || number > u8::MAX as f64 || number.fract() != 0.0 {
                    return None;
                }
                let byte = number as u8;
                if !byte.is_ascii() {
                    return None;
                }
                bytes.push(byte);
            }
            // VBA `StrConv(bytes, vbUnicode)` widens ANSI bytes to a Unicode string.
            // We currently fold only ASCII byte arrays, which avoids guessing the host
            // Windows code page while covering common compiled string fragments.
            String::from_utf8(bytes).ok()
        }
        _ => None,
    }
}

fn is_pcode_vb_unicode_arg(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> bool {
    match expr {
        PcodeLiftedExpr::Id { id } | PcodeLiftedExpr::Member { id } => {
            normalize_pcode_runtime_call_name(render_identifier(*id, names).as_str()) == "vbunicode"
                || normalize_pcode_runtime_call_name(render_member(*id, names).as_str())
                    == "vbunicode"
        }
        _ => matches!(
            evaluate_pcode_runtime_scalar_expr(expr, string_states, scalar_states, names),
            Some(PcodeRuntimeScalar::Number(value)) if value == 64.0
        ),
    }
}

pub(crate) fn evaluate_pcode_string_function_call(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> Option<String> {
    evaluate_pcode_string_function_call_with_depth(
        expr,
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        names,
        0,
    )
}

fn evaluate_pcode_zero_arg_string_function_id(
    id: u16,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
    depth: usize,
) -> Option<String> {
    let callee = names.identifier(id).or_else(|| names.member(id))?;
    let summary = string_function_summaries.get(&callee.to_ascii_lowercase())?;
    match &summary.kind {
        PcodeStringFunctionSummaryKind::SimpleReturn { parameter_ids, .. }
            if parameter_ids.is_empty() => {}
        _ => return None,
    }
    evaluate_pcode_string_function_call_with_depth(
        &PcodeLiftedExpr::Call {
            id,
            args: Vec::new(),
        },
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        names,
        depth,
    )
}

fn evaluate_pcode_string_function_call_with_depth(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
    depth: usize,
) -> Option<String> {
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
    match &summary.kind {
        PcodeStringFunctionSummaryKind::Base64Decode => {
            let value = evaluate_pcode_runtime_string_expr_with_function_summaries(
                args.first()?,
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
                depth + 1,
            )?;
            let decoded = base64::engine::general_purpose::STANDARD
                .decode(value.as_bytes())
                .ok()?;
            String::from_utf8(decoded).ok()
        }
        PcodeStringFunctionSummaryKind::ReplaceChain(steps) => {
            let mut value = evaluate_pcode_runtime_string_expr_with_function_summaries(
                args.first()?,
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
                depth + 1,
            )?;
            let mut return_value = String::new();
            for step in steps {
                let source = match step.source {
                    PcodeStringFunctionSource::Parameter => &value,
                    PcodeStringFunctionSource::ReturnValue => &return_value,
                };
                return_value = source.replace(&step.from, &step.to);
                value = return_value.clone();
            }
            Some(return_value)
        }
        PcodeStringFunctionSummaryKind::SimpleReturn {
            parameter_ids,
            expr,
        } => {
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
            evaluate_pcode_runtime_string_expr_with_function_summaries(
                expr,
                &bound_strings,
                &bound_scalars,
                array_states,
                string_function_summaries,
                names,
                depth + 1,
            )
        }
    }
}
