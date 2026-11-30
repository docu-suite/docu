use std::collections::BTreeMap;

use crate::array_state::PcodeArrayStates;
use crate::environment::evaluate_pcode_environment_call;
use crate::host_api::{
    is_known_pcode_native_or_host_api, is_pcode_assigned_side_effect_host_action,
    is_pcode_host_action_callee, normalize_pcode_native_procedure_name, pcode_call_operation,
};
use crate::input::PcodeProcedureName;
use crate::model::{PcodeLiftedExpr, PcodeNativeBinding};
use crate::name_map::PcodeNameMap;
use crate::preview::{
    render_pcode_preview_arg_for_member, render_pcode_preview_targeted_member_with_with_target,
};
use crate::preview_native::{
    pcode_declared_native_call_name_from_parts, render_pcode_native_byte_argument,
};
use crate::preview_values::{
    push_pcode_preview_argument_values, push_pcode_preview_nested_environment_calls,
};
use crate::rendering::{
    has_resolved_new_type, normalize_pcode_targeted_member_for_rendering, render_identifier,
    render_member,
};
use crate::runtime::push_pcode_runtime_operation;
use crate::runtime_model::{PcodeRuntimeOperation, PcodeRuntimeOperationKind, PcodeRuntimeScalar};
use crate::value_state::{PcodeStringState, pcode_runtime_call_expr_args};
use crate::{
    PcodeStringFunctionSummary, clear_pcode_runtime_non_scalar_state,
    evaluate_pcode_runtime_scalar_expr_with_arrays, evaluate_pcode_runtime_string_expr_with_arrays,
    evaluate_pcode_string_function_call,
};

pub(crate) fn push_pcode_preview_host_action(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    line_index: usize,
    procedure: Option<PcodeProcedureName<'_>>,
    callee: String,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    emitted_string_values: &mut BTreeMap<u16, String>,
    emitted_byte_values: &mut BTreeMap<u16, Vec<u8>>,
    emitted_scalar_values: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    pending_unresolved_values: &BTreeMap<u16, String>,
    emitted_unresolved_values: &mut BTreeMap<u16, String>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    names: &PcodeNameMap,
) {
    let arg_refs = args.iter().collect::<Vec<_>>();
    push_pcode_preview_argument_values(
        operations,
        module_name,
        line_index,
        procedure,
        &arg_refs,
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        emitted_string_values,
        emitted_byte_values,
        emitted_scalar_values,
        pending_unresolved_values,
        emitted_unresolved_values,
        names,
    );
    if args
        .iter()
        .any(|arg| contains_unresolved_constructor(arg, names))
    {
        return;
    }
    let rendered_callee =
        pcode_declared_native_call_name_from_parts(&callee, args.len(), native_bindings)
            .unwrap_or(callee);
    let rendered_args = args
        .iter()
        .enumerate()
        .map(|(index, arg)| {
            render_pcode_native_byte_argument(
                &rendered_callee,
                index,
                arg,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            )
            .unwrap_or_else(|| {
                render_pcode_preview_arg_for_member(
                    &rendered_callee,
                    arg,
                    string_states,
                    scalar_states,
                    array_states,
                    string_function_summaries,
                    names,
                )
            })
        })
        .collect::<Vec<_>>()
        .join(", ");
    push_pcode_runtime_operation(
        operations,
        module_name,
        line_index,
        procedure,
        pcode_call_operation(
            &rendered_callee,
            args.len(),
            format!("{rendered_callee}({rendered_args})"),
        ),
    );
}

pub(crate) fn push_pcode_preview_rendered_target_host_action(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    line_index: usize,
    procedure: Option<PcodeProcedureName<'_>>,
    target: &str,
    callee: &str,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    emitted_string_values: &mut BTreeMap<u16, String>,
    emitted_byte_values: &mut BTreeMap<u16, Vec<u8>>,
    emitted_scalar_values: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    pending_unresolved_values: &BTreeMap<u16, String>,
    emitted_unresolved_values: &mut BTreeMap<u16, String>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    names: &PcodeNameMap,
) {
    let arg_refs = args.iter().collect::<Vec<_>>();
    push_pcode_preview_argument_values(
        operations,
        module_name,
        line_index,
        procedure,
        &arg_refs,
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        emitted_string_values,
        emitted_byte_values,
        emitted_scalar_values,
        pending_unresolved_values,
        emitted_unresolved_values,
        names,
    );
    if args
        .iter()
        .any(|arg| contains_unresolved_constructor(arg, names))
    {
        return;
    }
    let member = normalize_pcode_targeted_member_for_rendering(target, 0, callee, args, names);
    let rendered_callee =
        pcode_declared_native_call_name_from_parts(&member, args.len(), native_bindings)
            .unwrap_or_else(|| member.into_owned());
    let rendered_args = args
        .iter()
        .enumerate()
        .map(|(index, arg)| {
            render_pcode_native_byte_argument(
                &rendered_callee,
                index,
                arg,
                args,
                string_states,
                scalar_states,
                array_states,
                names,
            )
            .unwrap_or_else(|| {
                render_pcode_preview_arg_for_member(
                    &rendered_callee,
                    arg,
                    string_states,
                    scalar_states,
                    array_states,
                    string_function_summaries,
                    names,
                )
            })
        })
        .collect::<Vec<_>>()
        .join(", ");
    let text = format!("{target}.{rendered_callee}({rendered_args})");
    push_pcode_runtime_operation(
        operations,
        module_name,
        line_index,
        procedure,
        pcode_call_operation(&rendered_callee, args.len(), text),
    );
}

pub(crate) fn push_pcode_preview_targeted_host_action(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    line_index: usize,
    procedure: Option<PcodeProcedureName<'_>>,
    callee: String,
    member_id: u16,
    target: &PcodeLiftedExpr,
    with_target: Option<&str>,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    object_states: &BTreeMap<u16, String>,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    emitted_string_values: &mut BTreeMap<u16, String>,
    emitted_byte_values: &mut BTreeMap<u16, Vec<u8>>,
    emitted_scalar_values: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    pending_unresolved_values: &BTreeMap<u16, String>,
    emitted_unresolved_values: &mut BTreeMap<u16, String>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    names: &PcodeNameMap,
) {
    let mut arg_refs = Vec::with_capacity(args.len() + 1);
    arg_refs.push(target);
    arg_refs.extend(args.iter());
    push_pcode_preview_argument_values(
        operations,
        module_name,
        line_index,
        procedure,
        &arg_refs,
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        emitted_string_values,
        emitted_byte_values,
        emitted_scalar_values,
        pending_unresolved_values,
        emitted_unresolved_values,
        names,
    );
    if contains_unresolved_constructor(target, names)
        || args
            .iter()
            .any(|arg| contains_unresolved_constructor(arg, names))
    {
        return;
    }
    let rendered_callee =
        pcode_declared_native_call_name_from_parts(&callee, args.len(), native_bindings)
            .unwrap_or(callee);
    push_pcode_runtime_operation(
        operations,
        module_name,
        line_index,
        procedure,
        pcode_call_operation(
            &rendered_callee,
            args.len(),
            render_pcode_preview_targeted_member_with_with_target(
                &rendered_callee,
                member_id,
                target,
                with_target,
                args,
                string_states,
                scalar_states,
                array_states,
                object_states,
                string_function_summaries,
                names,
            ),
        ),
    );
}

pub(crate) fn push_pcode_preview_expr_host_actions(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    line_index: usize,
    procedure: Option<PcodeProcedureName<'_>>,
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    object_states: &BTreeMap<u16, String>,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    emitted_string_values: &mut BTreeMap<u16, String>,
    emitted_byte_values: &mut BTreeMap<u16, Vec<u8>>,
    emitted_scalar_values: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    pending_unresolved_values: &BTreeMap<u16, String>,
    emitted_unresolved_values: &mut BTreeMap<u16, String>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    names: &PcodeNameMap,
) {
    if let Some((expression, value)) = evaluate_pcode_environment_call(
        expr,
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
        return;
    }
    push_pcode_preview_nested_environment_calls(
        operations,
        module_name,
        line_index,
        procedure,
        expr,
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        names,
    );
    if evaluate_pcode_runtime_string_expr_with_arrays(
        expr,
        string_states,
        scalar_states,
        array_states,
        names,
    )
    .is_some()
        || evaluate_pcode_runtime_scalar_expr_with_arrays(
            expr,
            string_states,
            scalar_states,
            array_states,
            names,
        )
        .is_some()
        || evaluate_pcode_string_function_call(
            expr,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        )
        .is_some()
    {
        return;
    }
    match expr {
        PcodeLiftedExpr::Call { id, args } => {
            if names.identifier(*id).is_some() {
                push_pcode_preview_host_action(
                    operations,
                    module_name,
                    line_index,
                    procedure,
                    render_identifier(*id, names),
                    args,
                    string_states,
                    scalar_states,
                    array_states,
                    string_function_summaries,
                    emitted_string_values,
                    emitted_byte_values,
                    emitted_scalar_values,
                    pending_unresolved_values,
                    emitted_unresolved_values,
                    native_bindings,
                    names,
                );
            }
            for arg in args {
                push_pcode_preview_expr_host_actions(
                    operations,
                    module_name,
                    line_index,
                    procedure,
                    arg,
                    string_states,
                    scalar_states,
                    array_states,
                    object_states,
                    string_function_summaries,
                    emitted_string_values,
                    emitted_byte_values,
                    emitted_scalar_values,
                    pending_unresolved_values,
                    emitted_unresolved_values,
                    native_bindings,
                    names,
                );
            }
        }
        PcodeLiftedExpr::MemberCall { id, args } => {
            if names.member(*id).is_some() || names.identifier(*id).is_some() {
                push_pcode_preview_host_action(
                    operations,
                    module_name,
                    line_index,
                    procedure,
                    render_member(*id, names),
                    args,
                    string_states,
                    scalar_states,
                    array_states,
                    string_function_summaries,
                    emitted_string_values,
                    emitted_byte_values,
                    emitted_scalar_values,
                    pending_unresolved_values,
                    emitted_unresolved_values,
                    native_bindings,
                    names,
                );
            }
            for arg in args {
                push_pcode_preview_expr_host_actions(
                    operations,
                    module_name,
                    line_index,
                    procedure,
                    arg,
                    string_states,
                    scalar_states,
                    array_states,
                    object_states,
                    string_function_summaries,
                    emitted_string_values,
                    emitted_byte_values,
                    emitted_scalar_values,
                    pending_unresolved_values,
                    emitted_unresolved_values,
                    native_bindings,
                    names,
                );
            }
        }
        PcodeLiftedExpr::TargetedMemberCall { id, target, args } => {
            if names.member(*id).is_some() || names.identifier(*id).is_some() {
                push_pcode_preview_targeted_host_action(
                    operations,
                    module_name,
                    line_index,
                    procedure,
                    render_member(*id, names),
                    *id,
                    target,
                    None,
                    args,
                    string_states,
                    scalar_states,
                    array_states,
                    object_states,
                    string_function_summaries,
                    emitted_string_values,
                    emitted_byte_values,
                    emitted_scalar_values,
                    pending_unresolved_values,
                    emitted_unresolved_values,
                    native_bindings,
                    names,
                );
            }
            push_pcode_preview_expr_host_actions(
                operations,
                module_name,
                line_index,
                procedure,
                target,
                string_states,
                scalar_states,
                array_states,
                object_states,
                string_function_summaries,
                emitted_string_values,
                emitted_byte_values,
                emitted_scalar_values,
                pending_unresolved_values,
                emitted_unresolved_values,
                native_bindings,
                names,
            );
            for arg in args {
                push_pcode_preview_expr_host_actions(
                    operations,
                    module_name,
                    line_index,
                    procedure,
                    arg,
                    string_states,
                    scalar_states,
                    array_states,
                    object_states,
                    string_function_summaries,
                    emitted_string_values,
                    emitted_byte_values,
                    emitted_scalar_values,
                    pending_unresolved_values,
                    emitted_unresolved_values,
                    native_bindings,
                    names,
                );
            }
        }
        PcodeLiftedExpr::DictionaryCall { target, args, .. } => {
            push_pcode_preview_expr_host_actions(
                operations,
                module_name,
                line_index,
                procedure,
                target,
                string_states,
                scalar_states,
                array_states,
                object_states,
                string_function_summaries,
                emitted_string_values,
                emitted_byte_values,
                emitted_scalar_values,
                pending_unresolved_values,
                emitted_unresolved_values,
                native_bindings,
                names,
            );
            for arg in args {
                push_pcode_preview_expr_host_actions(
                    operations,
                    module_name,
                    line_index,
                    procedure,
                    arg,
                    string_states,
                    scalar_states,
                    array_states,
                    object_states,
                    string_function_summaries,
                    emitted_string_values,
                    emitted_byte_values,
                    emitted_scalar_values,
                    pending_unresolved_values,
                    emitted_unresolved_values,
                    native_bindings,
                    names,
                );
            }
        }
        PcodeLiftedExpr::BuiltinCall { args, .. } | PcodeLiftedExpr::Array { args } => {
            for arg in args {
                push_pcode_preview_expr_host_actions(
                    operations,
                    module_name,
                    line_index,
                    procedure,
                    arg,
                    string_states,
                    scalar_states,
                    array_states,
                    object_states,
                    string_function_summaries,
                    emitted_string_values,
                    emitted_byte_values,
                    emitted_scalar_values,
                    pending_unresolved_values,
                    emitted_unresolved_values,
                    native_bindings,
                    names,
                );
            }
        }
        PcodeLiftedExpr::MemberAccess { target, .. }
        | PcodeLiftedExpr::DictionaryAccess { target, .. }
        | PcodeLiftedExpr::FileChannel { value: target }
        | PcodeLiftedExpr::ByVal { value: target }
        | PcodeLiftedExpr::TypeOf { target, .. }
        | PcodeLiftedExpr::Unary { expr: target, .. }
        | PcodeLiftedExpr::NamedArg { value: target, .. } => push_pcode_preview_expr_host_actions(
            operations,
            module_name,
            line_index,
            procedure,
            target,
            string_states,
            scalar_states,
            array_states,
            object_states,
            string_function_summaries,
            emitted_string_values,
            emitted_byte_values,
            emitted_scalar_values,
            pending_unresolved_values,
            emitted_unresolved_values,
            native_bindings,
            names,
        ),
        PcodeLiftedExpr::Binary { left, right, .. } => {
            push_pcode_preview_expr_host_actions(
                operations,
                module_name,
                line_index,
                procedure,
                left,
                string_states,
                scalar_states,
                array_states,
                object_states,
                string_function_summaries,
                emitted_string_values,
                emitted_byte_values,
                emitted_scalar_values,
                pending_unresolved_values,
                emitted_unresolved_values,
                native_bindings,
                names,
            );
            push_pcode_preview_expr_host_actions(
                operations,
                module_name,
                line_index,
                procedure,
                right,
                string_states,
                scalar_states,
                array_states,
                object_states,
                string_function_summaries,
                emitted_string_values,
                emitted_byte_values,
                emitted_scalar_values,
                pending_unresolved_values,
                emitted_unresolved_values,
                native_bindings,
                names,
            );
        }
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
}

fn contains_unresolved_constructor(expr: &PcodeLiftedExpr, names: &PcodeNameMap) -> bool {
    match expr {
        PcodeLiftedExpr::New { id } => !has_resolved_new_type(*id, names),
        PcodeLiftedExpr::ByVal { value }
        | PcodeLiftedExpr::FileChannel { value }
        | PcodeLiftedExpr::NamedArg { value, .. }
        | PcodeLiftedExpr::TypeOf { target: value, .. }
        | PcodeLiftedExpr::Unary { expr: value, .. }
        | PcodeLiftedExpr::DictionaryAccess { target: value, .. }
        | PcodeLiftedExpr::MemberAccess { target: value, .. } => {
            contains_unresolved_constructor(value, names)
        }
        PcodeLiftedExpr::Binary { left, right, .. } => {
            contains_unresolved_constructor(left, names)
                || contains_unresolved_constructor(right, names)
        }
        PcodeLiftedExpr::Call { args, .. }
        | PcodeLiftedExpr::MemberCall { args, .. }
        | PcodeLiftedExpr::BuiltinCall { args, .. }
        | PcodeLiftedExpr::Array { args } => args
            .iter()
            .any(|arg| contains_unresolved_constructor(arg, names)),
        PcodeLiftedExpr::TargetedMemberCall { target, args, .. } => {
            contains_unresolved_constructor(target, names)
                || args
                    .iter()
                    .any(|arg| contains_unresolved_constructor(arg, names))
        }
        PcodeLiftedExpr::DictionaryCall { target, args, .. } => {
            contains_unresolved_constructor(target, names)
                || args
                    .iter()
                    .any(|arg| contains_unresolved_constructor(arg, names))
        }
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
        | PcodeLiftedExpr::Unknown => false,
    }
}

pub(crate) fn should_emit_pcode_unresolved_assignment(
    expr: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> bool {
    match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => names
            .identifier(*id)
            .or_else(|| names.member(*id))
            .is_some_and(|callee| {
                is_pcode_host_action_callee(callee, Some(args.len()))
                    && !is_pcode_void_host_action_assignment(callee, args.len())
            }),
        PcodeLiftedExpr::BuiltinCall { name, args } => {
            is_pcode_host_action_callee(name, Some(args.len()))
                && !is_pcode_void_host_action_assignment(name, args.len())
        }
        PcodeLiftedExpr::TargetedMemberCall { id, args, .. }
        | PcodeLiftedExpr::DictionaryCall { id, args, .. } => names
            .member(*id)
            .or_else(|| names.identifier(*id))
            .is_some_and(|callee| {
                is_pcode_host_action_callee(callee, Some(args.len()))
                    && !is_pcode_void_host_action_assignment(callee, args.len())
            }),
        PcodeLiftedExpr::New { id } => !has_resolved_new_type(*id, names),
        PcodeLiftedExpr::ByVal { value }
        | PcodeLiftedExpr::FileChannel { value }
        | PcodeLiftedExpr::NamedArg { value, .. }
        | PcodeLiftedExpr::TypeOf { target: value, .. }
        | PcodeLiftedExpr::Unary { expr: value, .. }
        | PcodeLiftedExpr::DictionaryAccess { target: value, .. }
        | PcodeLiftedExpr::MemberAccess { target: value, .. } => {
            should_emit_pcode_unresolved_assignment(value, names)
        }
        PcodeLiftedExpr::Binary { left, right, .. } => {
            should_emit_pcode_unresolved_assignment(left, names)
                || should_emit_pcode_unresolved_assignment(right, names)
        }
        PcodeLiftedExpr::Array { args } => args
            .iter()
            .any(|arg| should_emit_pcode_unresolved_assignment(arg, names)),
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
        | PcodeLiftedExpr::Unknown => false,
    }
}

pub(crate) fn should_defer_pcode_unresolved_assignment(
    expr: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> bool {
    match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => names
            .identifier(*id)
            .or_else(|| names.member(*id))
            .is_some_and(|callee| is_pcode_host_action_callee(callee, Some(args.len()))),
        PcodeLiftedExpr::BuiltinCall { name, args } => {
            is_pcode_host_action_callee(name, Some(args.len()))
        }
        PcodeLiftedExpr::TargetedMemberCall { id, args, .. }
        | PcodeLiftedExpr::DictionaryCall { id, args, .. } => names
            .member(*id)
            .or_else(|| names.identifier(*id))
            .is_some_and(|callee| is_pcode_host_action_callee(callee, Some(args.len()))),
        _ => false,
    }
}

pub(crate) fn should_emit_pcode_assigned_native_call_now(
    expr: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> bool {
    match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => names
            .identifier(*id)
            .or_else(|| names.member(*id))
            .is_some_and(|callee| {
                callee.split_once('!').is_some_and(|(_, procedure)| {
                    is_known_pcode_native_or_host_api(procedure, Some(args.len()))
                })
            }),
        PcodeLiftedExpr::BuiltinCall { name, args } => {
            name.split_once('!').is_some_and(|(_, procedure)| {
                is_known_pcode_native_or_host_api(procedure, Some(args.len()))
            })
        }
        _ => false,
    }
}

fn is_pcode_void_host_action_assignment(callee: &str, arg_count: usize) -> bool {
    let normalized = normalize_pcode_native_procedure_name(callee);
    arg_count == 3 && matches!(normalized.as_str(), "rtlmovememory" | "rtlcopymemory")
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_pcode_assigned_side_effect_host_action(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    line_index: usize,
    procedure: Option<PcodeProcedureName<'_>>,
    target: &u16,
    expr: &PcodeLiftedExpr,
    callee: &str,
    rendered_call: &str,
    preview_string_states: &BTreeMap<u16, PcodeStringState>,
    preview_scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    preview_array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    string_states: &mut BTreeMap<u16, PcodeStringState>,
    scalar_states: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &mut PcodeArrayStates,
    emitted_string_values: &mut BTreeMap<u16, String>,
    emitted_byte_values: &mut BTreeMap<u16, Vec<u8>>,
    emitted_scalar_values: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    emitted_unresolved_values: &mut BTreeMap<u16, String>,
    pending_unresolved_values: &mut BTreeMap<u16, String>,
    names: &PcodeNameMap,
) -> bool {
    let Some(args) = pcode_runtime_call_expr_args(expr) else {
        return false;
    };
    if !is_pcode_assigned_side_effect_host_action(callee, args.len()) {
        return false;
    }
    let arg_refs = args.iter().collect::<Vec<_>>();
    push_pcode_preview_argument_values(
        operations,
        module_name,
        line_index,
        procedure,
        &arg_refs,
        preview_string_states,
        preview_scalar_states,
        preview_array_states,
        string_function_summaries,
        emitted_string_values,
        emitted_byte_values,
        emitted_scalar_values,
        pending_unresolved_values,
        emitted_unresolved_values,
        names,
    );
    push_pcode_runtime_operation(
        operations,
        module_name,
        line_index,
        procedure,
        PcodeRuntimeOperationKind::HostAction {
            text: rendered_call.to_string(),
        },
    );
    clear_pcode_runtime_non_scalar_state(
        *target,
        string_states,
        array_states,
        emitted_string_values,
        emitted_byte_values,
        emitted_unresolved_values,
        pending_unresolved_values,
    );
    scalar_states.remove(target);
    emitted_scalar_values.remove(target);
    pending_unresolved_values.insert(*target, rendered_call.to_string());
    true
}
