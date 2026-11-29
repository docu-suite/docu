use std::collections::BTreeSet;

use crate::control_flow::{
    PcodeLoopKind, collect_loop_ranges, collect_structured_else_skip_targets,
    collect_structured_if_false_targets, is_structured_if_condition,
};
use crate::input::{PcodeProcedureContext, PcodeProcedureName};
use crate::loop_replay::*;
use crate::model::{PcodeLiftedStatement, PcodeModule};
use crate::name_map::PcodeNameMap;
use crate::object_model::{
    pcode_call_target_contexts, pcode_module_me_object_type,
    seed_pcode_declared_parameter_object_states,
};
use crate::preview::*;
use crate::preview_values::push_pcode_preview_argument_values;
use crate::rendering::{pcode_for_variable_id, render_identifier, render_special_value_operands};
use crate::runtime::{push_pcode_runtime_operation, scheduled_execution_lines};
use crate::runtime_assignment::{
    PcodeAssignmentRuntimeContext, process_pcode_value_assignment, try_pcode_assigned_native_call,
    try_pcode_object_assignment,
};
use crate::runtime_declarations::PcodeModuleDeclarations;
use crate::runtime_host_call::{
    PcodeHostCallRuntimeContext, try_pcode_call_host_action, try_pcode_member_call_host_action,
    try_pcode_targeted_member_call_host_action, try_pcode_with_member_call_host_action,
};
use crate::runtime_model::{PcodeRuntimeOperation, PcodeRuntimeOperationKind};
use crate::runtime_selection::annotate_pcode_local_procedure_calls;
use crate::runtime_state::{PcodeRuntimeState, pcode_array_reset_targets};
use crate::string_functions::*;
use crate::value_coercion::evaluate_pcode_runtime_bool_expr;
use crate::value_scalar::evaluate_pcode_runtime_scalar_expr_with_arrays;

impl PcodeModule {
    pub fn runtime_operations_with_procedure_contexts_and_call_targets(
        &self,
        procedure_contexts: &[PcodeProcedureContext<'_>],
        call_target_names: &[PcodeProcedureName<'_>],
        names: &PcodeNameMap,
    ) -> Vec<PcodeRuntimeOperation> {
        let mut operations = self.runtime_operations_for_project(
            procedure_contexts,
            call_target_names,
            &[],
            names,
            &Default::default(),
        );
        operations
            .retain(|op| !matches!(op.kind, PcodeRuntimeOperationKind::InvalidateValue { .. }));
        operations
    }

    /// Includes binding invalidations for stateful replay. Project function names
    /// keep deferred returns symbolic without binding them to the current module.
    pub fn runtime_operations_for_project(
        &self,
        procedure_contexts: &[PcodeProcedureContext<'_>],
        call_target_names: &[PcodeProcedureName<'_>],
        project_functions: &[&str],
        names: &PcodeNameMap,
        scope: &crate::PcodeProjectScope,
    ) -> Vec<PcodeRuntimeOperation> {
        let names = self.with_module_constructor_types(names);
        let procedure_names = procedure_contexts
            .iter()
            .map(PcodeProcedureContext::name_only)
            .collect::<Vec<_>>();
        let mut operations = Vec::new();
        let mut procedure_index = 0usize;
        let mut active_procedure = None::<PcodeProcedureName<'_>>;
        let mut state = PcodeRuntimeState::default();
        let lifted_lines = self.lift_lines();
        let declarations =
            PcodeModuleDeclarations::collect(self, &lifted_lines, procedure_contexts, &names);
        let native_bindings = self.declaration_context.native_bindings_by_local_name(
            &names,
            self.big_endian,
            self.vba_version,
            self.is_64bit,
        );
        let string_function_summaries = collect_pcode_string_function_summaries(
            &lifted_lines,
            procedure_contexts,
            &procedure_names,
            &names,
        );
        let mut known_string_function_names =
            pcode_known_string_function_names(&string_function_summaries, call_target_names);
        known_string_function_names.extend(
            project_functions
                .iter()
                .map(|name| crate::host_api::normalize_pcode_runtime_call_name(name)),
        );
        let scheduled_lines = scheduled_execution_lines(&self.control_flow_summary());
        let loop_ranges = collect_loop_ranges(&lifted_lines);
        let if_false_targets = collect_structured_if_false_targets(&lifted_lines);
        let else_skip_targets = collect_structured_else_skip_targets(&lifted_lines);
        let mut uncertain_return = false;
        let mut uncertain_writes = BTreeSet::new();
        let mut branch_states = crate::runtime_branches::BranchStates::default();
        let mut skip_until_line = None::<usize>;
        let mut proven_true_else_lines = BTreeSet::<usize>::new();

        for line in &lifted_lines {
            if scheduled_lines
                .as_ref()
                .is_some_and(|lines| !lines.contains(&line.index))
            {
                continue;
            }
            branch_states.advance(line.index, &mut state, PcodeRuntimeState::join_branch);
            let arrived_from_skip = skip_until_line == Some(line.index);
            if let Some(target) = skip_until_line {
                if line.index < target {
                    continue;
                }
                skip_until_line = None;
            }
            // An earlier arm already ran. Skip the ElseIf condition itself, including its calls.
            if !arrived_from_skip
                && proven_true_else_lines.remove(&line.index)
                && let Some(&end) = else_skip_targets.get(&line.index)
            {
                skip_until_line = Some(end);
                continue;
            }
            let mut pending_for_variable = None::<u16>;
            for statement in &line.statements {
                if let Some(targets) = pcode_array_reset_targets(statement) {
                    if matches!(
                        statement,
                        PcodeLiftedStatement::FixedAndStackOperands {
                            name: "Redim" | "RedimAs",
                            ..
                        }
                    ) {
                        if let Some(operation) = self.process_redim(statement, &mut state, &names) {
                            push_pcode_runtime_operation(
                                &mut operations,
                                &self.module_name,
                                line.index,
                                active_procedure,
                                operation,
                            );
                        }
                        continue;
                    }
                    for id in targets {
                        state.erase_array(id);
                    }
                    continue;
                }
                let replay = crate::runtime_scope::ReplayExpression {
                    scope,
                    module: &self.module_name,
                    procedure: active_procedure,
                    names: &names,
                    summaries: &string_function_summaries,
                };
                let value_calls = replay.value_calls(statement, &mut state);
                for kind in value_calls {
                    push_pcode_runtime_operation(
                        &mut operations,
                        &self.module_name,
                        line.index,
                        active_procedure,
                        kind,
                    );
                }
                match statement {
                    PcodeLiftedStatement::ProcedureStart { .. } => {
                        uncertain_return = false;
                        uncertain_writes.clear();
                        branch_states.clear();
                        let active_context = procedure_contexts.get(procedure_index);
                        active_procedure = active_context.map(PcodeProcedureContext::name_only);
                        declarations.seed_procedure(self, procedure_index, &mut state, &names);
                        if let Some(p) = active_context
                            && scope.procedure(&self.module_name, p.name).is_some()
                        {
                            for arg in &p.parameters {
                                state.replay_values.extend(names.identifier_ids(arg.name));
                            }
                        }
                        procedure_index += 1;
                        proven_true_else_lines.clear();
                        if let Some(object_type) = pcode_module_me_object_type(&self.module_name) {
                            state.object_states.insert(0xffff, object_type.to_string());
                        }
                        if let Some(context) = active_context {
                            seed_pcode_declared_parameter_object_states(
                                context,
                                &names,
                                &mut state.object_states,
                            );
                        }
                    }
                    PcodeLiftedStatement::Marker {
                        name: "OnError",
                        id: Some(label),
                        ..
                    } if *label != 0 && *label != u16::MAX => {
                        // The handler and the normal path may both be visited by the preview.
                        uncertain_return = true;
                    }
                    PcodeLiftedStatement::ProcedureEnd => {
                        if uncertain_return
                            && let Some(p) = active_procedure
                            && p.kind == "function"
                            && scope.procedure(&self.module_name, p.name).is_some()
                        {
                            push_pcode_runtime_operation(
                                &mut operations,
                                &self.module_name,
                                line.index,
                                active_procedure,
                                PcodeRuntimeOperationKind::InvalidateValue {
                                    name: p.name.into(),
                                },
                            );
                        }
                        for name in std::mem::take(&mut uncertain_writes) {
                            push_pcode_runtime_operation(
                                &mut operations,
                                &self.module_name,
                                line.index,
                                active_procedure,
                                PcodeRuntimeOperationKind::InvalidateValue { name },
                            );
                        }
                        active_procedure = None;
                        state.clear_procedure();
                        proven_true_else_lines.clear();
                    }
                    PcodeLiftedStatement::VariableDefinition {
                        value,
                        dimensions,
                        initializer,
                    } => {
                        if dimensions.is_empty()
                            && initializer.is_empty()
                            && let Some(id) = self.pcode_variable_definition_id(*value, &names)
                            && let Some(object_type) =
                                self.pcode_variable_definition_object_type(*value, &names)
                        {
                            state.object_states.insert(id, object_type.to_string());
                        }
                    }
                    PcodeLiftedStatement::Assign {
                        assignment,
                        target,
                        value,
                    } => {
                        replay.prepare_write(*target, &mut state);
                        let observed = replay.observable(*target);
                        if observed && uncertain_return {
                            uncertain_writes.insert(render_identifier(*target, &names));
                        }
                        let observed_copy =
                            observed && matches!(value, crate::model::PcodeLiftedExpr::Id { .. });
                        if (observed_copy || replay.scalar_replay_read(value, &state) == Some(true))
                            && *assignment == crate::model::PcodeAssignmentKind::St
                        {
                            let expression = replay.render(value, &state);
                            state.replay_values.insert(*target);
                            state.clear_value(*target);
                            push_pcode_runtime_operation(
                                &mut operations,
                                &self.module_name,
                                line.index,
                                active_procedure,
                                PcodeRuntimeOperationKind::SetStringExpression {
                                    name: render_identifier(*target, &names),
                                    expression,
                                },
                            );
                            continue;
                        }
                        if try_pcode_object_assignment(
                            &mut PcodeAssignmentRuntimeContext {
                                operations: &mut operations,
                                module_name: &self.module_name,
                                line_index: line.index,
                                active_procedure,
                                state: &mut state,
                                string_function_summaries: &string_function_summaries,
                                names: &names,
                            },
                            *assignment,
                            *target,
                            value,
                        ) {
                            continue;
                        }
                        if *assignment == crate::model::PcodeAssignmentKind::Set
                            && replay.is_function_read(value)
                        {
                            // The value call has already been scheduled. Its unmodelled object return
                            // must not become a second call when the assignment is rendered.
                            let expression = replay.render(value, &state);
                            state.clear_value(*target);
                            push_pcode_runtime_operation(
                                &mut operations,
                                &self.module_name,
                                line.index,
                                active_procedure,
                                PcodeRuntimeOperationKind::UnresolvedValue {
                                    name: render_identifier(*target, &names),
                                    expression,
                                },
                            );
                            continue;
                        }
                        if try_pcode_assigned_native_call(
                            &mut PcodeAssignmentRuntimeContext {
                                operations: &mut operations,
                                module_name: &self.module_name,
                                line_index: line.index,
                                active_procedure,
                                state: &mut state,
                                string_function_summaries: &string_function_summaries,
                                names: &names,
                            },
                            &native_bindings,
                            *target,
                            value,
                        ) {
                            continue;
                        }
                        process_pcode_value_assignment(
                            &mut PcodeAssignmentRuntimeContext {
                                operations: &mut operations,
                                module_name: &self.module_name,
                                line_index: line.index,
                                active_procedure,
                                state: &mut state,
                                string_function_summaries: &string_function_summaries,
                                names: &names,
                            },
                            &native_bindings,
                            &known_string_function_names,
                            *target,
                            value,
                        );
                        if (observed || branch_states.in_branch())
                            && let Some(kind) = replay.publish(*target, &mut state)
                        {
                            push_pcode_runtime_operation(
                                &mut operations,
                                &self.module_name,
                                line.index,
                                active_procedure,
                                kind,
                            );
                        }
                    }
                    PcodeLiftedStatement::IndexedMemberAssign { id, args, value } => {
                        crate::runtime_indexed_object::process_indexed_value_assignment(
                            &mut state, *id, args, value, &names,
                        );
                    }
                    PcodeLiftedStatement::IndexedSet { id, args, value } => {
                        crate::runtime_indexed_object::process_indexed_object_assignment(
                            &mut PcodeAssignmentRuntimeContext {
                                operations: &mut operations,
                                module_name: &self.module_name,
                                line_index: line.index,
                                active_procedure,
                                state: &mut state,
                                string_function_summaries: &string_function_summaries,
                                names: &names,
                            },
                            *id,
                            args,
                            value,
                        );
                    }
                    PcodeLiftedStatement::StackOperands { name, operands } if *name == "With" => {
                        if let Some(target) = operands.first() {
                            state.with_targets.push(render_pcode_preview_target_expr(
                                target,
                                &state.string_states,
                                &state.scalar_states,
                                &state.array_states,
                                &state.object_states,
                                &string_function_summaries,
                                &names,
                            ));
                        }
                    }
                    PcodeLiftedStatement::Opcode { name: "EndWith" }
                    | PcodeLiftedStatement::Marker {
                        name: "EndWith", ..
                    } => {
                        state.with_targets.pop();
                    }
                    PcodeLiftedStatement::StackOperands { name, operands }
                        if *name == "EndForVariable" =>
                    {
                        pending_for_variable = pcode_for_variable_id(operands);
                    }
                    PcodeLiftedStatement::StackOperands {
                        name: "For" | "ForStep",
                        operands,
                    } => {
                        if let Some(variable_id) = pending_for_variable.take()
                            && let Some(start) = operands.first().and_then(|expr| {
                                evaluate_pcode_runtime_scalar_expr_with_arrays(
                                    expr,
                                    &state.string_states,
                                    &state.scalar_states,
                                    &state.array_states,
                                    &names,
                                )
                            })
                        {
                            let changed =
                                state.emitted_scalar_values.get(&variable_id) != Some(&start);
                            state.scalar_states.insert(variable_id, start.clone());
                            state.string_states.remove(&variable_id);
                            state.array_states.remove(&variable_id);
                            state.emitted_string_values.remove(&variable_id);
                            state.emitted_byte_values.remove(&variable_id);
                            state.emitted_unresolved_values.remove(&variable_id);
                            if changed {
                                state
                                    .emitted_scalar_values
                                    .insert(variable_id, start.clone());
                                push_pcode_runtime_operation(
                                    &mut operations,
                                    &self.module_name,
                                    line.index,
                                    active_procedure,
                                    PcodeRuntimeOperationKind::SetScalar {
                                        name: render_identifier(variable_id, &names),
                                        value: start,
                                    },
                                );
                            }
                            if let Some(loop_range) =
                                find_pcode_for_loop_range(&loop_ranges, line.index)
                            {
                                let replayed = replay_pcode_simple_for_loop(
                                    &mut operations,
                                    &self.module_name,
                                    active_procedure,
                                    &lifted_lines,
                                    loop_range,
                                    variable_id,
                                    operands,
                                    &mut state,
                                    &string_function_summaries,
                                    &if_false_targets,
                                    &else_skip_targets,
                                    &native_bindings,
                                    &names,
                                );
                                if replayed {
                                    skip_until_line =
                                        next_lifted_line_after(&lifted_lines, loop_range.end_line);
                                    break;
                                }
                            }
                        }
                    }
                    PcodeLiftedStatement::Conditional {
                        name: "While",
                        condition,
                    } => {
                        if let Some(loop_range) =
                            find_pcode_loop_range(&loop_ranges, PcodeLoopKind::While, line.index)
                        {
                            let replayed = replay_pcode_simple_while_loop(
                                &mut operations,
                                &self.module_name,
                                active_procedure,
                                &lifted_lines,
                                loop_range,
                                condition,
                                &mut state,
                                &string_function_summaries,
                                &if_false_targets,
                                &else_skip_targets,
                                &native_bindings,
                                &names,
                            );
                            if replayed {
                                skip_until_line =
                                    next_lifted_line_after(&lifted_lines, loop_range.end_line);
                                break;
                            }
                        }
                    }
                    PcodeLiftedStatement::Conditional {
                        name: name @ ("DoWhile" | "DoUntil"),
                        condition,
                    } => {
                        if let Some(loop_range) =
                            find_pcode_loop_range(&loop_ranges, PcodeLoopKind::Do, line.index)
                        {
                            let replayed = replay_pcode_simple_do_loop(
                                &mut operations,
                                &self.module_name,
                                active_procedure,
                                &lifted_lines,
                                loop_range,
                                Some((*name, condition)),
                                &mut state,
                                &string_function_summaries,
                                &if_false_targets,
                                &else_skip_targets,
                                &native_bindings,
                                &names,
                            );
                            if replayed {
                                skip_until_line =
                                    next_lifted_line_after(&lifted_lines, loop_range.end_line);
                                break;
                            }
                        }
                    }
                    PcodeLiftedStatement::Opcode { name: "Do" } => {
                        if let Some(loop_range) =
                            find_pcode_loop_range(&loop_ranges, PcodeLoopKind::Do, line.index)
                        {
                            let replayed = replay_pcode_simple_do_loop(
                                &mut operations,
                                &self.module_name,
                                active_procedure,
                                &lifted_lines,
                                loop_range,
                                None,
                                &mut state,
                                &string_function_summaries,
                                &if_false_targets,
                                &else_skip_targets,
                                &native_bindings,
                                &names,
                            );
                            if replayed {
                                skip_until_line =
                                    next_lifted_line_after(&lifted_lines, loop_range.end_line);
                                break;
                            }
                        }
                    }
                    PcodeLiftedStatement::Call { id, args, .. } => {
                        let start = operations.len();
                        try_pcode_call_host_action(
                            &mut PcodeHostCallRuntimeContext {
                                operations: &mut operations,
                                module_name: &self.module_name,
                                line_index: line.index,
                                active_procedure,
                                state: &mut state,
                                string_function_summaries: &string_function_summaries,
                                native_bindings: &native_bindings,
                                names: &names,
                            },
                            *id,
                            args,
                        );
                        replay.bind_call(*id, args, &mut operations[start..], &mut state);
                    }
                    PcodeLiftedStatement::MemberCall { flags, id, args } => {
                        try_pcode_member_call_host_action(
                            &mut PcodeHostCallRuntimeContext {
                                operations: &mut operations,
                                module_name: &self.module_name,
                                line_index: line.index,
                                active_procedure,
                                state: &mut state,
                                string_function_summaries: &string_function_summaries,
                                native_bindings: &native_bindings,
                                names: &names,
                            },
                            *flags,
                            *id,
                            args,
                        );
                    }
                    PcodeLiftedStatement::WithMemberCall { flags, id, args } => {
                        try_pcode_with_member_call_host_action(
                            &mut PcodeHostCallRuntimeContext {
                                operations: &mut operations,
                                module_name: &self.module_name,
                                line_index: line.index,
                                active_procedure,
                                state: &mut state,
                                string_function_summaries: &string_function_summaries,
                                native_bindings: &native_bindings,
                                names: &names,
                            },
                            *flags,
                            *id,
                            args,
                        );
                    }
                    PcodeLiftedStatement::TargetedMemberCall {
                        flags,
                        id,
                        target,
                        args,
                    } => {
                        try_pcode_targeted_member_call_host_action(
                            &mut PcodeHostCallRuntimeContext {
                                operations: &mut operations,
                                module_name: &self.module_name,
                                line_index: line.index,
                                active_procedure,
                                state: &mut state,
                                string_function_summaries: &string_function_summaries,
                                native_bindings: &native_bindings,
                                names: &names,
                            },
                            *flags,
                            *id,
                            target,
                            args,
                        );
                    }
                    PcodeLiftedStatement::ValueOperands {
                        name: "Close",
                        value,
                        operands,
                    } => {
                        if let Some(rendered) =
                            render_special_value_operands("Close", *value, operands, &names)
                        {
                            let arg_refs = operands.iter().collect::<Vec<_>>();
                            push_pcode_preview_argument_values(
                                &mut operations,
                                &self.module_name,
                                line.index,
                                active_procedure,
                                &arg_refs,
                                &state.string_states,
                                &state.scalar_states,
                                &state.array_states,
                                &string_function_summaries,
                                &mut state.emitted_string_values,
                                &mut state.emitted_byte_values,
                                &mut state.emitted_scalar_values,
                                &state.pending_unresolved_values,
                                &mut state.emitted_unresolved_values,
                                &names,
                            );
                            push_pcode_runtime_operation(
                                &mut operations,
                                &self.module_name,
                                line.index,
                                active_procedure,
                                PcodeRuntimeOperationKind::HostAction { text: rendered },
                            );
                        }
                    }
                    PcodeLiftedStatement::Conditional { condition, .. }
                        if is_structured_if_condition(statement) =>
                    {
                        match evaluate_pcode_runtime_bool_expr(
                            condition,
                            &state.string_states,
                            &state.scalar_states,
                            &names,
                        ) {
                            Some(false) => {
                                if let Some(target) = if_false_targets.get(&line.index).copied() {
                                    skip_until_line = Some(target);
                                    break;
                                }
                            }
                            Some(true) => {
                                if let Some(target) = if_false_targets.get(&line.index).copied() {
                                    proven_true_else_lines.insert(target);
                                }
                            }
                            // Exploring both branches is useful for evidence, but their last return is not a proven result.
                            None => {
                                if let Some(&alternate) = if_false_targets.get(&line.index)
                                    && let Some(p) = active_procedure
                                    && scope.procedure(&self.module_name, p.name).is_some()
                                    && branch_states.can_nest()
                                {
                                    let end = else_skip_targets
                                        .get(&alternate)
                                        .copied()
                                        .unwrap_or(alternate);
                                    // Non-local exits need a control-flow join beyond this structured region.
                                    let nonlocal = crate::runtime_branches::has_nonlocal_exit(
                                        &lifted_lines,
                                        line.index,
                                        end,
                                    );
                                    if !nonlocal && alternate > line.index {
                                        branch_states.enter(alternate, end, &state);
                                        push_pcode_runtime_operation(
                                            &mut operations,
                                            &self.module_name,
                                            line.index,
                                            active_procedure,
                                            PcodeRuntimeOperationKind::Branch {
                                                condition: replay.render(condition, &state),
                                                alternate,
                                                end,
                                            },
                                        );
                                    } else {
                                        uncertain_return = true;
                                    }
                                } else {
                                    uncertain_return = true;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        let call_target_contexts =
            pcode_call_target_contexts(procedure_contexts, call_target_names);
        annotate_pcode_local_procedure_calls(&self.module_name, operations, &call_target_contexts)
    }
}
