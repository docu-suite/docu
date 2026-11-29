use std::collections::{BTreeMap, BTreeSet};

use crate::PcodeProcedureName;
use crate::model::{PcodeAssignmentKind, PcodeLiftedExpr, PcodeNativeBinding};
use crate::name_map::PcodeNameMap;
use crate::object_model::{
    pcode_assignment_allows_object_state, pcode_create_object_prog_id, pcode_get_object_source,
    pcode_known_host_object_expr, pcode_object_returning_member_call,
    pcode_wmi_moniker_object_call,
};
use crate::preview::{render_pcode_preview_expr, render_pcode_unresolved_assignment_expr};
use crate::preview_host::{
    emit_pcode_assigned_side_effect_host_action, push_pcode_preview_expr_host_actions,
    should_defer_pcode_unresolved_assignment, should_emit_pcode_assigned_native_call_now,
    should_emit_pcode_unresolved_assignment,
};
use crate::preview_native::{pcode_declared_native_call_name, render_pcode_native_assignment_call};
use crate::preview_values::push_pcode_preview_argument_values;
use crate::rendering::render_identifier;
use crate::replay_state::apply_pcode_known_native_assignment;
use crate::runtime::push_pcode_runtime_operation;
use crate::runtime_model::{PcodeRuntimeOperation, PcodeRuntimeOperationKind};
use crate::runtime_state::PcodeRuntimeState;
use crate::string_functions::{
    PcodeStringFunctionSummary, pcode_assignment_runtime_name,
    pcode_deferred_string_function_return_assignment, pcode_string_function_return_assignment,
};
use crate::value_array::evaluate_pcode_runtime_array_expr;
use crate::value_eval::{
    evaluate_pcode_runtime_string_expr_with_function_summaries, evaluate_pcode_string_function_call,
};
use crate::value_scalar::{
    evaluate_pcode_runtime_scalar_expr_with_arrays, evaluate_pcode_scalar_function_call,
};
use crate::value_state::set_pcode_string_state;
use crate::value_state::{pcode_runtime_call_expr_args, pcode_runtime_call_expr_callee};

pub(crate) struct PcodeAssignmentRuntimeContext<'a> {
    pub(crate) operations: &'a mut Vec<PcodeRuntimeOperation>,
    pub(crate) module_name: &'a str,
    pub(crate) line_index: usize,
    pub(crate) active_procedure: Option<PcodeProcedureName<'a>>,
    pub(crate) state: &'a mut PcodeRuntimeState,
    pub(crate) string_function_summaries: &'a BTreeMap<String, PcodeStringFunctionSummary>,
    pub(crate) names: &'a PcodeNameMap,
}

pub(crate) fn try_pcode_object_assignment(
    context: &mut PcodeAssignmentRuntimeContext<'_>,
    assignment: PcodeAssignmentKind,
    target: u16,
    value: &PcodeLiftedExpr,
) -> bool {
    if !pcode_assignment_allows_object_state(assignment) {
        return false;
    }

    if let Some(prog_id) = pcode_create_object_prog_id(
        value,
        &context.state.string_states,
        &context.state.scalar_states,
        context.names,
    ) {
        context.state.clear_value(target);
        context.state.object_states.insert(target, prog_id.clone());
        push_pcode_runtime_operation(
            context.operations,
            context.module_name,
            context.line_index,
            context.active_procedure,
            PcodeRuntimeOperationKind::SetObject {
                name: render_identifier(target, context.names),
                prog_id,
            },
        );
        return true;
    }

    if let Some((object_type, source)) = pcode_wmi_moniker_object_call(
        value,
        &context.state.string_states,
        &context.state.scalar_states,
        &context.state.array_states,
        context.string_function_summaries,
        context.names,
    ) {
        push_object_from_call(context, target, object_type, source);
        return true;
    }

    if let Some(source) = pcode_get_object_source(
        value,
        &context.state.string_states,
        &context.state.scalar_states,
        &context.state.array_states,
        context.string_function_summaries,
        context.names,
    ) {
        push_object_from_call(context, target, "External.COM.Object".to_string(), source);
        return true;
    }

    if let Some((object_type, source)) = pcode_object_returning_member_call(
        value,
        &context.state.string_states,
        &context.state.scalar_states,
        &context.state.array_states,
        &context.state.object_states,
        context.string_function_summaries,
        context.names,
    ) {
        push_object_from_call(context, target, object_type, source);
        return true;
    }

    if let Some((object_type, source)) = pcode_known_host_object_expr(
        value,
        &context.state.string_states,
        &context.state.scalar_states,
        &context.state.array_states,
        context.string_function_summaries,
        context.names,
    ) {
        push_object_from_call(context, target, object_type, source);
        return true;
    }

    if let Some(object_type) =
        crate::runtime_indexed_object::object_reference_type(value, context.state, context.names)
    {
        let source = render_pcode_preview_expr(
            value,
            &context.state.string_states,
            &context.state.scalar_states,
            &context.state.array_states,
            context.string_function_summaries,
            context.names,
        );
        push_object_from_call(context, target, object_type, source);
        return true;
    }

    false
}

pub(crate) fn try_pcode_assigned_native_call(
    context: &mut PcodeAssignmentRuntimeContext<'_>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    target: u16,
    value: &PcodeLiftedExpr,
) -> bool {
    let Some(callee) = pcode_runtime_call_expr_callee(value, context.names) else {
        return false;
    };
    let rendered_callee = pcode_declared_native_call_name(&callee, value, native_bindings)
        .unwrap_or_else(|| callee.clone());
    let rendered_call = render_pcode_native_assignment_call(
        &rendered_callee,
        value,
        &context.state.string_states,
        &context.state.scalar_states,
        &context.state.array_states,
        context.string_function_summaries,
        context.names,
    );
    let preview_string_states = context.state.string_states.clone();
    let preview_scalar_states = context.state.scalar_states.clone();
    let preview_array_states = context.state.array_states.clone();

    let args = pcode_runtime_call_expr_args(value).unwrap_or(&[]);
    let needs_host_address = matches!(
        (
            crate::host_api::normalize_pcode_native_procedure_name(&rendered_callee).as_str(),
            args.len()
        ),
        ("virtualalloc", 4) | ("virtualallocex", 5)
    );
    let updates = if needs_host_address {
        // Allocation addresses belong to the replay path, not the module preview.
        context.state.clear_value(target);
        Some(Vec::new())
    } else {
        apply_pcode_known_native_assignment(
            &rendered_callee,
            context.line_index,
            &target,
            value,
            &mut context.state.string_states,
            &mut context.state.scalar_states,
            &mut context.state.array_states,
            &mut context.state.emitted_string_values,
            &mut context.state.emitted_byte_values,
            &mut context.state.emitted_scalar_values,
            &mut context.state.emitted_unresolved_values,
            &mut context.state.pending_unresolved_values,
            context.names,
        )
    };
    if let Some(updates) = updates {
        context.state.object_states.remove(&target);
        context.state.indexed_object_states.remove(&target);
        let arg_refs = args.iter().collect::<Vec<_>>();
        push_pcode_preview_argument_values(
            context.operations,
            context.module_name,
            context.line_index,
            context.active_procedure,
            &arg_refs,
            &preview_string_states,
            &preview_scalar_states,
            &preview_array_states,
            context.string_function_summaries,
            &mut context.state.emitted_string_values,
            &mut context.state.emitted_byte_values,
            &mut context.state.emitted_scalar_values,
            &context.state.pending_unresolved_values,
            &mut context.state.emitted_unresolved_values,
            context.names,
        );
        if needs_host_address {
            push_pcode_runtime_operation(
                context.operations,
                context.module_name,
                context.line_index,
                context.active_procedure,
                PcodeRuntimeOperationKind::UnresolvedValue {
                    name: render_identifier(target, context.names),
                    expression: rendered_call.clone(),
                },
            );
        }
        push_pcode_runtime_operation(
            context.operations,
            context.module_name,
            context.line_index,
            context.active_procedure,
            PcodeRuntimeOperationKind::HostAction {
                text: rendered_call,
            },
        );
        for update in updates {
            push_pcode_runtime_operation(
                context.operations,
                context.module_name,
                context.line_index,
                context.active_procedure,
                update,
            );
        }
        return true;
    }

    if emit_pcode_assigned_side_effect_host_action(
        context.operations,
        context.module_name,
        context.line_index,
        context.active_procedure,
        &target,
        value,
        &rendered_callee,
        &rendered_call,
        &preview_string_states,
        &preview_scalar_states,
        &preview_array_states,
        context.string_function_summaries,
        &mut context.state.string_states,
        &mut context.state.scalar_states,
        &mut context.state.array_states,
        &mut context.state.emitted_string_values,
        &mut context.state.emitted_byte_values,
        &mut context.state.emitted_scalar_values,
        &mut context.state.emitted_unresolved_values,
        &mut context.state.pending_unresolved_values,
        context.names,
    ) {
        context.state.object_states.remove(&target);
        context.state.indexed_object_states.remove(&target);
        return true;
    }

    false
}

pub(crate) fn try_pcode_array_assignment(
    state: &mut PcodeRuntimeState,
    target: u16,
    value: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> bool {
    let Some(array) = evaluate_pcode_runtime_array_expr(
        value,
        &state.string_states,
        &state.scalar_states,
        &state.array_states,
        names,
    ) else {
        return false;
    };
    // Capture both kinds of elements before clearing the destination, including
    // self-assignment. The copied array owns its slots, not the referenced objects.
    let objects = match value {
        PcodeLiftedExpr::Id { id } => state.indexed_object_states.get(id).cloned(),
        _ => None,
    };
    state.clear_value(target);
    state.array_states.insert(target, array);
    if let Some(objects) = objects {
        state.indexed_object_states.insert(target, objects);
    }
    true
}

pub(crate) fn process_pcode_value_assignment(
    context: &mut PcodeAssignmentRuntimeContext<'_>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    known_string_function_names: &BTreeSet<String>,
    target: u16,
    value: &PcodeLiftedExpr,
) {
    if try_pcode_array_assignment(context.state, target, value, context.names) {
        return;
    }
    context.state.indexed_object_states.remove(&target);

    let string_value = evaluate_pcode_runtime_string_expr_with_function_summaries(
        value,
        &context.state.string_states,
        &context.state.scalar_states,
        &context.state.array_states,
        context.string_function_summaries,
        context.names,
        0,
    )
    .or_else(|| {
        evaluate_pcode_string_function_call(
            value,
            &context.state.string_states,
            &context.state.scalar_states,
            &context.state.array_states,
            context.string_function_summaries,
            context.names,
        )
    });
    if let Some(resolved_value) = string_value {
        set_resolved_string_assignment(
            context,
            known_string_function_names,
            target,
            value,
            resolved_value,
        );
        push_assignment_expression_host_actions(context, native_bindings, value);
        return;
    }

    let deferred_expression = render_pcode_preview_expr(
        value,
        &context.state.string_states,
        &context.state.scalar_states,
        &context.state.array_states,
        context.string_function_summaries,
        context.names,
    );
    if pcode_deferred_string_function_return_assignment(
        context.active_procedure,
        target,
        context.names,
        value,
        context.string_function_summaries,
        known_string_function_names,
    ) {
        context.state.clear_value(target);
        push_pcode_runtime_operation(
            context.operations,
            context.module_name,
            context.line_index,
            context.active_procedure,
            PcodeRuntimeOperationKind::SetStringExpression {
                name: pcode_assignment_runtime_name(
                    context.active_procedure,
                    target,
                    context.names,
                    true,
                ),
                expression: deferred_expression,
            },
        );
        return;
    }

    let unresolved_expression =
        should_emit_pcode_unresolved_assignment(value, context.names).then(|| {
            render_pcode_unresolved_assignment_expr(
                value,
                &context.state.string_states,
                &context.state.scalar_states,
                &context.state.array_states,
                &context.state.object_states,
                context.string_function_summaries,
                context.names,
            )
        });
    context.state.string_states.remove(&target);
    context.state.emitted_string_values.remove(&target);
    match evaluate_pcode_runtime_scalar_expr_with_arrays(
        value,
        &context.state.string_states,
        &context.state.scalar_states,
        &context.state.array_states,
        context.names,
    )
    .or_else(|| {
        evaluate_pcode_scalar_function_call(
            value,
            &context.state.string_states,
            &context.state.scalar_states,
            &context.state.array_states,
            context.string_function_summaries,
            context.names,
        )
    }) {
        Some(scalar_value) => {
            context.state.array_states.remove(&target);
            context.state.scalar_states.insert(target, scalar_value);
            context.state.object_states.remove(&target);
            context.state.emitted_unresolved_values.remove(&target);
            context.state.pending_unresolved_values.remove(&target);
            context.state.emitted_byte_values.remove(&target);
        }
        None => {
            context.state.array_states.remove(&target);
            context.state.scalar_states.remove(&target);
            context.state.object_states.remove(&target);
            context.state.emitted_scalar_values.remove(&target);
            let silent_assignment = unresolved_expression.is_none();
            if handle_unresolved_assignment(
                context,
                native_bindings,
                target,
                value,
                unresolved_expression,
            ) {
                return;
            }
            if silent_assignment
                || context
                    .state
                    .pending_unresolved_values
                    .contains_key(&target)
            {
                push_assignment_expression_host_actions(context, native_bindings, value);
                push_pcode_runtime_operation(
                    context.operations,
                    context.module_name,
                    context.line_index,
                    context.active_procedure,
                    PcodeRuntimeOperationKind::InvalidateValue {
                        name: render_identifier(target, context.names),
                    },
                );
                return;
            }
        }
    }

    push_assignment_expression_host_actions(context, native_bindings, value);
}

fn set_resolved_string_assignment(
    context: &mut PcodeAssignmentRuntimeContext<'_>,
    known_string_function_names: &BTreeSet<String>,
    target: u16,
    value: &PcodeLiftedExpr,
    resolved_value: String,
) {
    let return_assignment = pcode_string_function_return_assignment(
        context.active_procedure,
        target,
        context.names,
        value,
        context.string_function_summaries,
        known_string_function_names,
    );
    set_pcode_string_state(
        &mut context.state.string_states,
        target,
        resolved_value.clone(),
        context.line_index,
    );
    context.state.array_states.remove(&target);
    context.state.scalar_states.remove(&target);
    context.state.object_states.remove(&target);
    context.state.emitted_scalar_values.remove(&target);
    context.state.emitted_byte_values.remove(&target);
    context.state.emitted_unresolved_values.remove(&target);
    context.state.pending_unresolved_values.remove(&target);
    if return_assignment
        && context.state.emitted_string_values.get(&target) != Some(&resolved_value)
    {
        context
            .state
            .emitted_string_values
            .insert(target, resolved_value.clone());
        push_pcode_runtime_operation(
            context.operations,
            context.module_name,
            context.line_index,
            context.active_procedure,
            PcodeRuntimeOperationKind::SetString {
                name: pcode_assignment_runtime_name(
                    context.active_procedure,
                    target,
                    context.names,
                    return_assignment,
                ),
                value: resolved_value,
            },
        );
    }
}

fn handle_unresolved_assignment(
    context: &mut PcodeAssignmentRuntimeContext<'_>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    target: u16,
    value: &PcodeLiftedExpr,
    unresolved_expression: Option<String>,
) -> bool {
    let Some(expression) = unresolved_expression else {
        context.state.emitted_unresolved_values.remove(&target);
        context.state.pending_unresolved_values.remove(&target);
        return false;
    };

    if should_defer_pcode_unresolved_assignment(value, context.names) {
        if should_emit_pcode_assigned_native_call_now(value, context.names) {
            context.state.pending_unresolved_values.remove(&target);
            push_pcode_runtime_operation(
                context.operations,
                context.module_name,
                context.line_index,
                context.active_procedure,
                PcodeRuntimeOperationKind::UnresolvedValue {
                    name: render_identifier(target, context.names),
                    expression,
                },
            );
            push_assignment_expression_host_actions(context, native_bindings, value);
            return true;
        } else {
            context
                .state
                .pending_unresolved_values
                .insert(target, expression);
        }
        return false;
    }

    context.state.pending_unresolved_values.remove(&target);
    let changed = context.state.emitted_unresolved_values.get(&target) != Some(&expression);
    if changed {
        context
            .state
            .emitted_unresolved_values
            .insert(target, expression.clone());
        push_pcode_runtime_operation(
            context.operations,
            context.module_name,
            context.line_index,
            context.active_procedure,
            PcodeRuntimeOperationKind::UnresolvedValue {
                name: render_identifier(target, context.names),
                expression,
            },
        );
    }
    false
}

fn push_assignment_expression_host_actions(
    context: &mut PcodeAssignmentRuntimeContext<'_>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    value: &PcodeLiftedExpr,
) {
    push_pcode_preview_expr_host_actions(
        context.operations,
        context.module_name,
        context.line_index,
        context.active_procedure,
        value,
        &context.state.string_states,
        &context.state.scalar_states,
        &context.state.array_states,
        &context.state.object_states,
        context.string_function_summaries,
        &mut context.state.emitted_string_values,
        &mut context.state.emitted_byte_values,
        &mut context.state.emitted_scalar_values,
        &context.state.pending_unresolved_values,
        &mut context.state.emitted_unresolved_values,
        native_bindings,
        context.names,
    );
}

fn push_object_from_call(
    context: &mut PcodeAssignmentRuntimeContext<'_>,
    target: u16,
    object_type: String,
    source: String,
) {
    context.state.clear_value(target);
    context
        .state
        .object_states
        .insert(target, object_type.clone());
    push_pcode_runtime_operation(
        context.operations,
        context.module_name,
        context.line_index,
        context.active_procedure,
        PcodeRuntimeOperationKind::SetObjectFromCall {
            name: render_identifier(target, context.names),
            object_type,
            source,
        },
    );
}
