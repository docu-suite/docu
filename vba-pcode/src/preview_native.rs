use std::collections::BTreeMap;

use crate::array_state::PcodeArrayStates;
use crate::host_api::{normalize_pcode_native_procedure_name, normalize_pcode_runtime_call_name};
use crate::model::{PcodeLiftedExpr, PcodeNativeBinding};
use crate::name_map::PcodeNameMap;
use crate::preview::{
    render_pcode_preview_arg_for_member, render_pcode_preview_expr,
    render_pcode_preview_targeted_member,
};
use crate::runtime_model::PcodeRuntimeScalar;
use crate::value_state::{
    PcodeStringState, pcode_array_bytes, pcode_runtime_call_expr_args, render_pcode_bytes,
};
use crate::{
    PcodeStringFunctionSummary, evaluate_pcode_runtime_array_expr,
    evaluate_pcode_runtime_scalar_expr,
};

pub(crate) fn pcode_declared_native_call_name(
    callee: &str,
    expr: &PcodeLiftedExpr,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
) -> Option<String> {
    let arg_count = pcode_runtime_call_expr_args(expr)?.len();
    pcode_declared_native_call_name_from_parts(callee, arg_count, native_bindings)
}

pub(crate) fn pcode_declared_native_call_name_from_parts(
    callee: &str,
    arg_count: usize,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
) -> Option<String> {
    let binding = native_bindings.get(&normalize_pcode_runtime_call_name(callee))?;
    (binding.arg_count == arg_count).then(|| binding.call_name())
}

pub(crate) fn render_pcode_native_assignment_call(
    callee: &str,
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> String {
    if let PcodeLiftedExpr::TargetedMemberCall { target, args, .. }
    | PcodeLiftedExpr::DictionaryCall { target, args, .. } = expr
    {
        return render_pcode_preview_targeted_member(
            callee,
            target,
            args,
            string_states,
            scalar_states,
            array_states,
            &BTreeMap::new(),
            string_function_summaries,
            names,
        );
    }
    let Some(args) = pcode_runtime_call_expr_args(expr) else {
        return render_pcode_preview_expr(
            expr,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        );
    };
    let normalized = normalize_pcode_runtime_call_name(callee);
    let rendered_args = args
        .iter()
        .enumerate()
        .map(|(index, arg)| {
            if let Some(bytes) = render_pcode_native_byte_argument(
                callee,
                index,
                arg,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            ) {
                return bytes;
            }
            if normalized == "writefile"
                && index == 1
                && let Some(bytes) =
                    render_pcode_single_byte_argument(arg, string_states, scalar_states, names)
            {
                return bytes;
            }
            render_pcode_preview_arg_for_member(
                callee,
                arg,
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("{callee}({rendered_args})")
}

pub(crate) fn render_pcode_native_byte_argument(
    callee: &str,
    index: usize,
    arg: &PcodeLiftedExpr,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<String> {
    let procedure = normalize_pcode_native_procedure_name(callee);
    let is_byte_arg = matches!(
        (procedure.as_str(), index),
        ("rtlmovememory" | "rtlcopymemory" | "memcpy" | "memmove", 1)
            | ("writeprocessmemory", 2)
            | ("writefile", 1)
    );
    if !is_byte_arg {
        return None;
    }
    if let Some(bytes) =
        evaluate_pcode_runtime_array_expr(arg, string_states, scalar_states, array_states, names)
            .and_then(|values| pcode_array_bytes(&values))
    {
        return Some(render_pcode_bytes(&bytes));
    }
    let size =
        pcode_native_byte_argument_size(&procedure, args, string_states, scalar_states, names)?;
    (size == 1)
        .then(|| render_pcode_single_byte_argument(arg, string_states, scalar_states, names))?
}

fn pcode_native_byte_argument_size(
    procedure: &str,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<usize> {
    let index = match procedure {
        "rtlmovememory" | "rtlcopymemory" | "memcpy" | "memmove" | "writefile" => 2,
        "writeprocessmemory" => 3,
        _ => return None,
    };
    let Some(PcodeRuntimeScalar::Number(size)) = args.get(index).and_then(|arg| {
        evaluate_pcode_runtime_scalar_expr(arg, string_states, scalar_states, names)
    }) else {
        return None;
    };
    (size >= 0.0 && size.fract() == 0.0).then_some(size as usize)
}

fn render_pcode_single_byte_argument(
    arg: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<String> {
    let Some(PcodeRuntimeScalar::Number(value)) =
        evaluate_pcode_runtime_scalar_expr(arg, string_states, scalar_states, names)
    else {
        return None;
    };
    if value < 0.0 || value > u8::MAX as f64 || value.fract() != 0.0 {
        return None;
    }
    Some(format!("BYTES[1]({:02X})", value as u8))
}
