use std::collections::BTreeMap;

use crate::array_state::{PcodeArrayStates, PcodeRuntimeArray};
use crate::host_api::normalize_pcode_runtime_call_name;
use crate::model::PcodeLiftedExpr;
use crate::name_map::PcodeNameMap;
use crate::value_state::PcodeStringState;
use crate::{
    PcodeRuntimeScalar, evaluate_pcode_runtime_scalar_expr_with_arrays,
    evaluate_pcode_runtime_string_expr_with_arrays,
};

pub(crate) fn set_pcode_runtime_array_index(
    array_states: &mut PcodeArrayStates,
    id: u16,
    args: &[PcodeLiftedExpr],
    value: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> bool {
    let indices =
        evaluate_pcode_array_indices(args, string_states, scalar_states, array_states, names);
    let Some(value) = evaluate_pcode_runtime_scalar_expr_with_arrays(
        value,
        string_states,
        scalar_states,
        array_states,
        names,
    )
    .or_else(|| {
        evaluate_pcode_runtime_string_expr_with_arrays(
            value,
            string_states,
            scalar_states,
            array_states,
            names,
        )
        .map(PcodeRuntimeScalar::String)
    }) else {
        if let Some(array) = array_states.get_mut(&id) {
            array.invalidate(indices.as_deref());
        }
        return false;
    };
    let Some(indices) = indices else {
        if let Some(array) = array_states.get_mut(&id) {
            array.invalidate(None);
        }
        return false;
    };
    array_states.entry(id).or_default().set(indices, value)
}

pub(crate) fn evaluate_pcode_runtime_array_expr(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<PcodeRuntimeArray> {
    match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            evaluate_pcode_runtime_array_call(
                names.identifier(*id).or_else(|| names.member(*id))?,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            )
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => evaluate_pcode_runtime_array_call(
            name,
            args,
            string_states,
            scalar_states,
            array_states,
            names,
        ),
        PcodeLiftedExpr::Array { args } => args
            .iter()
            .map(|arg| {
                evaluate_pcode_runtime_scalar_expr_with_arrays(
                    arg,
                    string_states,
                    scalar_states,
                    array_states,
                    names,
                )
            })
            .collect::<Option<Vec<_>>>()
            .map(PcodeRuntimeArray::from),
        PcodeLiftedExpr::Id { id } => array_states.get(id).cloned(),
        _ => None,
    }
}

fn evaluate_pcode_runtime_array_call(
    callee: &str,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<PcodeRuntimeArray> {
    if normalize_pcode_runtime_call_name(callee) != "split" {
        return None;
    }
    let text = evaluate_pcode_runtime_string_expr_with_arrays(
        args.first()?,
        string_states,
        scalar_states,
        array_states,
        names,
    )?;
    let delimiter = match args.get(1) {
        Some(delimiter) => evaluate_pcode_runtime_string_expr_with_arrays(
            delimiter,
            string_states,
            scalar_states,
            array_states,
            names,
        )?,
        None => " ".to_string(),
    };
    // Split returns a zero-based String array, not an array of Variant values.
    // https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/split-function
    Some(PcodeRuntimeArray::typed(
        text.split(&delimiter)
            .map(|value| PcodeRuntimeScalar::String(value.to_string()))
            .collect(),
        "String",
    ))
}

pub(crate) fn evaluate_pcode_runtime_array_lookup(
    id: u16,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<PcodeRuntimeScalar> {
    let values = array_states.get(&id)?;
    let indices =
        evaluate_pcode_array_indices(args, string_states, scalar_states, array_states, names)?;
    values.get(&indices).cloned()
}

pub(crate) fn evaluate_pcode_runtime_array_bound(
    callee: &str,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<PcodeRuntimeScalar> {
    let values = evaluate_pcode_runtime_array_expr(
        args.first()?,
        string_states,
        scalar_states,
        array_states,
        names,
    )?;
    let dimension = if args.len() == 1 {
        1
    } else {
        *evaluate_pcode_array_indices(
            &args[1..],
            string_states,
            scalar_states,
            array_states,
            names,
        )?
        .first()?
    };
    if args.len() > 2 {
        return None;
    }
    let bounds = values.bounds()?;
    let &(lower, upper) = bounds.get(usize::try_from(dimension.checked_sub(1)?).ok()?)?;
    match normalize_pcode_runtime_call_name(callee).as_str() {
        "fnlbound" | "lbound" => Some(PcodeRuntimeScalar::Number(f64::from(lower))),
        "fnubound" | "ubound" => Some(PcodeRuntimeScalar::Number(f64::from(upper))),
        _ => None,
    }
}

pub(crate) fn evaluate_pcode_array_indices(
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<Vec<i32>> {
    if args.is_empty() {
        return None;
    }
    args.iter()
        .map(|arg| {
            let PcodeRuntimeScalar::Number(index) = evaluate_pcode_runtime_scalar_expr_with_arrays(
                arg,
                string_states,
                scalar_states,
                array_states,
                names,
            )?
            else {
                return None;
            };
            (index.is_finite()
                && index.fract() == 0.0
                && index >= f64::from(i32::MIN)
                && index <= f64::from(i32::MAX))
            .then_some(index as i32)
        })
        .collect()
}
