use crate::array_state::PcodeRuntimeArray;
use crate::model::PcodeLiftedExpr;
use crate::name_map::PcodeNameMap;
use crate::object_model::pcode_create_object_prog_id;
use crate::preview::render_pcode_preview_expr;
use crate::rendering::render_identifier;
use crate::runtime::push_pcode_runtime_operation;
use crate::runtime_assignment::PcodeAssignmentRuntimeContext;
use crate::runtime_model::PcodeRuntimeOperationKind;
use crate::runtime_state::PcodeRuntimeState;
use crate::value_array::{evaluate_pcode_array_indices, set_pcode_runtime_array_index};

fn indices(
    args: &[PcodeLiftedExpr],
    state: &PcodeRuntimeState,
    names: &PcodeNameMap,
) -> Option<Vec<i32>> {
    evaluate_pcode_array_indices(
        args,
        &state.string_states,
        &state.scalar_states,
        &state.array_states,
        names,
    )
}

pub(crate) fn object_reference_type(
    value: &PcodeLiftedExpr,
    state: &PcodeRuntimeState,
    names: &PcodeNameMap,
) -> Option<String> {
    match value {
        PcodeLiftedExpr::Id { id } => state.object_states.get(id).cloned(),
        PcodeLiftedExpr::New { id } => names.constructor_type(*id).map(str::to_owned),
        PcodeLiftedExpr::Call { id, args } if state.indexed_object_states.contains_key(id) => state
            .indexed_object_states
            .get(id)?
            .get(&indices(args, state, names)?)
            .cloned(),
        _ => pcode_create_object_prog_id(value, &state.string_states, &state.scalar_states, names),
    }
}

pub(crate) fn invalidate_indexed_object(
    state: &mut PcodeRuntimeState,
    id: u16,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) {
    if let Some(indices) = indices(args, state, names) {
        if let Some(slots) = state.indexed_object_states.get_mut(&id) {
            slots.remove(&indices);
        }
    } else {
        // An unresolved index may overwrite any previously known element.
        state.indexed_object_states.remove(&id);
    }
}

pub(crate) fn process_indexed_object_assignment(
    context: &mut PcodeAssignmentRuntimeContext<'_>,
    id: u16,
    args: &[PcodeLiftedExpr],
    value: &PcodeLiftedExpr,
) {
    // Set stores an object reference, never its default scalar property.
    // https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/set-statement
    let render = |expr| {
        render_pcode_preview_expr(
            expr,
            &context.state.string_states,
            &context.state.scalar_states,
            &context.state.array_states,
            context.string_function_summaries,
            context.names,
        )
    };
    let target = format!(
        "{}({})",
        render_identifier(id, context.names),
        args.iter().map(render).collect::<Vec<_>>().join(", ")
    );
    let source = render(value);
    let object_type = object_reference_type(value, context.state, context.names);
    let known_indices = indices(args, context.state, context.names);
    invalidate_indexed_object(context.state, id, args, context.names);
    if let Some(array) = context.state.array_states.get_mut(&id) {
        array.invalidate(known_indices.as_deref());
    }
    let known_indices = known_indices.filter(|indices| {
        context
            .state
            .array_states
            .get(&id)
            .and_then(|array| array.bounds())
            .is_none_or(|bounds| crate::array_state::array_contains(&bounds, indices))
    });
    let operation = match (known_indices, object_type) {
        (Some(indices), Some(object_type)) => {
            context
                .state
                .array_states
                .entry(id)
                .or_insert_with(|| PcodeRuntimeArray::Sparse(Default::default()));
            context
                .state
                .indexed_object_states
                .entry(id)
                .or_default()
                .insert(indices, object_type.clone());
            PcodeRuntimeOperationKind::SetObjectFromCall {
                name: target,
                object_type,
                source,
            }
        }
        _ => PcodeRuntimeOperationKind::CallEvaluation {
            text: format!("Set {target} = {source}"),
        },
    };
    push_pcode_runtime_operation(
        context.operations,
        context.module_name,
        context.line_index,
        context.active_procedure,
        operation,
    );
}

pub(crate) fn process_indexed_value_assignment(
    state: &mut PcodeRuntimeState,
    id: u16,
    args: &[PcodeLiftedExpr],
    value: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) {
    invalidate_indexed_object(state, id, args, names);
    if set_pcode_runtime_array_index(
        &mut state.array_states,
        id,
        args,
        value,
        &state.string_states,
        &state.scalar_states,
        names,
    ) {
        state.string_states.remove(&id);
        state.scalar_states.remove(&id);
        state.object_states.remove(&id);
        state.emitted_string_values.remove(&id);
        state.emitted_byte_values.remove(&id);
        state.emitted_scalar_values.remove(&id);
        state.emitted_unresolved_values.remove(&id);
        state.pending_unresolved_values.remove(&id);
    }
}
