use std::collections::{BTreeMap, BTreeSet};

use crate::PcodeStringFunctionSummary;
use crate::array_state::PcodeArrayStates;
use crate::environment::evaluate_pcode_environment_call;
use crate::input::PcodeProcedureName;
use crate::model::PcodeLiftedExpr;
use crate::name_map::PcodeNameMap;
use crate::rendering::render_identifier;
use crate::runtime::push_pcode_runtime_operation;
use crate::runtime_model::{PcodeRuntimeOperation, PcodeRuntimeOperationKind, PcodeRuntimeScalar};
use crate::value_state::{PcodeStringState, pcode_array_bytes};

pub(crate) fn expression_children(expr: &PcodeLiftedExpr) -> Vec<&PcodeLiftedExpr> {
    let mut children = Vec::new();
    match expr {
        PcodeLiftedExpr::Call { args, .. }
        | PcodeLiftedExpr::MemberCall { args, .. }
        | PcodeLiftedExpr::BuiltinCall { args, .. }
        | PcodeLiftedExpr::Array { args } => children.extend(args),
        PcodeLiftedExpr::TargetedMemberCall { target, args, .. }
        | PcodeLiftedExpr::DictionaryCall { target, args, .. } => {
            children.push(target.as_ref());
            children.extend(args);
        }
        PcodeLiftedExpr::Binary { left, right, .. } => {
            children.push(left.as_ref());
            children.push(right.as_ref());
        }
        PcodeLiftedExpr::MemberAccess { target, .. }
        | PcodeLiftedExpr::DictionaryAccess { target, .. }
        | PcodeLiftedExpr::FileChannel { value: target }
        | PcodeLiftedExpr::ByVal { value: target }
        | PcodeLiftedExpr::TypeOf { target, .. }
        | PcodeLiftedExpr::Unary { expr: target, .. }
        | PcodeLiftedExpr::NamedArg { value: target, .. } => children.push(target.as_ref()),
        PcodeLiftedExpr::Id { .. }
        | PcodeLiftedExpr::Member { .. }
        | PcodeLiftedExpr::WithMember { .. }
        | PcodeLiftedExpr::String { .. }
        | PcodeLiftedExpr::Integer { .. }
        | PcodeLiftedExpr::Number { .. }
        | PcodeLiftedExpr::Boolean { .. }
        | PcodeLiftedExpr::Null
        | PcodeLiftedExpr::Empty
        | PcodeLiftedExpr::Nothing
        | PcodeLiftedExpr::DefaultArg
        | PcodeLiftedExpr::OmittedArg
        | PcodeLiftedExpr::New { .. }
        | PcodeLiftedExpr::Unknown => {}
    }
    children
}

pub(crate) fn push_pcode_preview_nested_environment_calls(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    line_index: usize,
    procedure: Option<PcodeProcedureName<'_>>,
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) {
    for child in expression_children(expr) {
        if let Some((expression, value)) = evaluate_pcode_environment_call(
            child,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        ) {
            push_pcode_runtime_operation(
                operations,
                module_name,
                line_index,
                procedure,
                PcodeRuntimeOperationKind::EnvEmulation { expression, value },
            );
        } else {
            push_pcode_preview_nested_environment_calls(
                operations,
                module_name,
                line_index,
                procedure,
                child,
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
            );
        }
    }
}

pub(crate) fn push_pcode_preview_argument_values(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    line_index: usize,
    procedure: Option<PcodeProcedureName<'_>>,
    args: &[&PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    emitted_string_values: &mut BTreeMap<u16, String>,
    emitted_byte_values: &mut BTreeMap<u16, Vec<u8>>,
    emitted_scalar_values: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    pending_unresolved_values: &BTreeMap<u16, String>,
    emitted_unresolved_values: &mut BTreeMap<u16, String>,
    names: &PcodeNameMap,
) {
    let mut ids = BTreeSet::<u16>::new();
    for arg in args {
        push_pcode_preview_nested_environment_calls(
            operations,
            module_name,
            line_index,
            procedure,
            arg,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        );
        collect_pcode_preview_string_ids(arg, &mut ids);
    }
    for id in &ids {
        let Some(state) = string_states.get(id) else {
            continue;
        };
        if emitted_string_values.get(id) == Some(&state.value) {
            continue;
        }
        emitted_string_values.insert(*id, state.value.clone());
        push_pcode_runtime_operation(
            operations,
            module_name,
            line_index,
            procedure,
            PcodeRuntimeOperationKind::SetString {
                name: render_identifier(*id, names),
                value: state.value.clone(),
            },
        );
    }
    for id in &ids {
        if string_states.contains_key(id) {
            continue;
        }
        let Some(bytes) = array_states.get(id).and_then(pcode_array_bytes) else {
            continue;
        };
        if emitted_byte_values.get(id) == Some(&bytes) {
            continue;
        }
        emitted_byte_values.insert(*id, bytes.clone());
        push_pcode_runtime_operation(
            operations,
            module_name,
            line_index,
            procedure,
            PcodeRuntimeOperationKind::SetBytes {
                name: render_identifier(*id, names),
                bytes,
            },
        );
    }
    for id in ids {
        if string_states.contains_key(&id) || array_states.contains_key(&id) {
            continue;
        }
        if let Some(value) = scalar_states.get(&id) {
            if emitted_scalar_values.get(&id) == Some(value) {
                continue;
            }
            emitted_scalar_values.insert(id, value.clone());
            push_pcode_runtime_operation(
                operations,
                module_name,
                line_index,
                procedure,
                PcodeRuntimeOperationKind::SetScalar {
                    name: render_identifier(id, names),
                    value: value.clone(),
                },
            );
            continue;
        }
        let Some(expression) = pending_unresolved_values.get(&id) else {
            continue;
        };
        if emitted_unresolved_values.get(&id) == Some(expression) {
            continue;
        }
        emitted_unresolved_values.insert(id, expression.clone());
        push_pcode_runtime_operation(
            operations,
            module_name,
            line_index,
            procedure,
            PcodeRuntimeOperationKind::UnresolvedValue {
                name: render_identifier(id, names),
                expression: expression.clone(),
            },
        );
    }
}

fn collect_pcode_preview_string_ids(expr: &PcodeLiftedExpr, ids: &mut BTreeSet<u16>) {
    match expr {
        PcodeLiftedExpr::Id { id } => {
            ids.insert(*id);
        }
        PcodeLiftedExpr::MemberAccess { target, .. }
        | PcodeLiftedExpr::FileChannel { value: target }
        | PcodeLiftedExpr::ByVal { value: target }
        | PcodeLiftedExpr::TypeOf { target, .. }
        | PcodeLiftedExpr::Unary { expr: target, .. } => {
            collect_pcode_preview_string_ids(target, ids);
        }
        PcodeLiftedExpr::Binary { left, right, .. } => {
            collect_pcode_preview_string_ids(left, ids);
            collect_pcode_preview_string_ids(right, ids);
        }
        PcodeLiftedExpr::Call { args, .. }
        | PcodeLiftedExpr::Array { args }
        | PcodeLiftedExpr::MemberCall { args, .. }
        | PcodeLiftedExpr::BuiltinCall { args, .. } => {
            for arg in args {
                collect_pcode_preview_string_ids(arg, ids);
            }
        }
        PcodeLiftedExpr::TargetedMemberCall { target, args, .. } => {
            collect_pcode_preview_string_ids(target, ids);
            for arg in args {
                collect_pcode_preview_string_ids(arg, ids);
            }
        }
        PcodeLiftedExpr::DictionaryCall { target, args, .. } => {
            collect_pcode_preview_string_ids(target, ids);
            for arg in args {
                collect_pcode_preview_string_ids(arg, ids);
            }
        }
        PcodeLiftedExpr::DictionaryAccess { target, .. } => {
            collect_pcode_preview_string_ids(target, ids);
        }
        PcodeLiftedExpr::NamedArg { value, .. } => collect_pcode_preview_string_ids(value, ids),
        PcodeLiftedExpr::Member { .. }
        | PcodeLiftedExpr::WithMember { .. }
        | PcodeLiftedExpr::String { .. }
        | PcodeLiftedExpr::Integer { .. }
        | PcodeLiftedExpr::Number { .. }
        | PcodeLiftedExpr::Boolean { .. }
        | PcodeLiftedExpr::Null
        | PcodeLiftedExpr::Empty
        | PcodeLiftedExpr::Nothing
        | PcodeLiftedExpr::DefaultArg
        | PcodeLiftedExpr::OmittedArg
        | PcodeLiftedExpr::New { .. }
        | PcodeLiftedExpr::Unknown => {}
    }
}
