use std::collections::{BTreeMap, BTreeSet};

use crate::array_state::PcodeArrayStates;
use crate::control_flow::{
    PcodeLoopKind, PcodeLoopRange, is_do_loop_end, is_do_loop_start, is_for_loop_end,
    is_for_loop_start, is_structured_if_condition, is_while_loop_end, is_while_loop_start,
};
use crate::host_api::normalize_pcode_runtime_call_name;
use crate::input::PcodeProcedureName;
use crate::loop_base64::replay_pcode_aggregate_base64_write_loop;
use crate::model::{
    PcodeAssignmentKind, PcodeLiftedExpr, PcodeLiftedLine, PcodeLiftedStatement, PcodeNativeBinding,
};
use crate::name_map::PcodeNameMap;
use crate::rendering::render_identifier;
use crate::runtime::push_pcode_runtime_operation;
use crate::runtime_assignment::{
    PcodeAssignmentRuntimeContext, try_pcode_array_assignment, try_pcode_object_assignment,
};
use crate::runtime_indexed_object::{
    process_indexed_object_assignment, process_indexed_value_assignment,
};
use crate::runtime_state::{PcodeRuntimeState, pcode_array_reset_targets};
use crate::string_functions::PcodeStringFunctionSummary;
use crate::value_state::PcodeStringState;
use crate::{
    PCODE_SIMPLE_FOR_REPLAY_MAX_ITERATIONS, PcodeRuntimeOperation, PcodeRuntimeOperationKind,
    PcodeRuntimeScalar, evaluate_pcode_runtime_bool_expr,
    evaluate_pcode_runtime_scalar_expr_with_arrays, push_pcode_preview_host_action,
    replay_pcode_runtime_assignment,
};

pub(crate) fn find_pcode_for_loop_range(
    ranges: &[PcodeLoopRange],
    start_line: usize,
) -> Option<&PcodeLoopRange> {
    find_pcode_loop_range(ranges, PcodeLoopKind::For, start_line)
}

pub(crate) fn find_pcode_loop_range(
    ranges: &[PcodeLoopRange],
    kind: PcodeLoopKind,
    start_line: usize,
) -> Option<&PcodeLoopRange> {
    ranges
        .iter()
        .find(|range| range.kind == kind && range.start_line == start_line)
}

pub(crate) fn next_lifted_line_after(
    lines: &[PcodeLiftedLine],
    line_index: usize,
) -> Option<usize> {
    lines
        .iter()
        .map(|line| line.index)
        .filter(|index| *index > line_index)
        .min()
}

pub(crate) fn pcode_replayable_loop_body_lines<'a>(
    lines: &'a [PcodeLiftedLine],
    loop_range: &PcodeLoopRange,
) -> Vec<&'a PcodeLiftedLine> {
    let mut body_lines = lines
        .iter()
        .filter(|line| line.index > loop_range.start_line && line.index < loop_range.end_line)
        .collect::<Vec<_>>();

    while body_lines.last().is_some_and(|line| {
        !line.statements.is_empty() && line.statements.iter().all(is_pcode_loop_control_statement)
    }) {
        body_lines.pop();
    }

    body_lines
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn replay_pcode_simple_for_loop(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    procedure: Option<PcodeProcedureName<'_>>,
    lines: &[PcodeLiftedLine],
    loop_range: &PcodeLoopRange,
    variable_id: u16,
    operands: &[PcodeLiftedExpr],
    state: &mut PcodeRuntimeState,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    if_false_targets: &BTreeMap<usize, usize>,
    else_skip_targets: &BTreeMap<usize, usize>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    names: &PcodeNameMap,
) -> bool {
    let Some((start, end, step)) = pcode_simple_for_loop_bounds(
        operands,
        &state.string_states,
        &state.scalar_states,
        &state.array_states,
        names,
    ) else {
        return false;
    };
    if step == 0.0 || !start.is_finite() || !end.is_finite() || !step.is_finite() {
        return false;
    }
    let Some(iteration_count) = pcode_for_loop_iteration_count(start, end, step) else {
        return false;
    };
    // A proven empty loop must not fall back to previewing its body, where an
    // Erase/ReDim would otherwise invalidate values despite never executing.
    if iteration_count == 0 {
        return true;
    }
    let body_lines = pcode_replayable_loop_body_lines(lines, loop_range);
    if body_lines.is_empty() {
        return false;
    }
    if body_lines.iter().any(|line| {
        line.statements
            .iter()
            .any(prevents_pcode_scalar_loop_replay)
    }) {
        return false;
    }
    if !pcode_loop_body_contains_native_sink(&body_lines, native_bindings, names) {
        return false;
    }
    // Aggregation emits the decoded buffer once and cannot replay object writes.
    let has_array_or_object_writes = body_lines.iter().any(|line| {
        line.statements.iter().any(|statement| match statement {
            PcodeLiftedStatement::IndexedSet { .. }
            | PcodeLiftedStatement::IndexedMemberAssign { .. }
            | PcodeLiftedStatement::Assign { assignment: PcodeAssignmentKind::Set, .. } => true,
            PcodeLiftedStatement::Assign { target, value, .. } => {
                state.indexed_object_states.contains_key(target)
                    || matches!(value, PcodeLiftedExpr::Id { id } if state.indexed_object_states.contains_key(id))
            }
            _ => false,
        })
    });
    if !has_array_or_object_writes
        && replay_pcode_aggregate_base64_write_loop(
            operations,
            module_name,
            procedure,
            lines,
            loop_range,
            variable_id,
            operands,
            &body_lines,
            &state.string_states,
            &mut state.scalar_states,
            &mut state.array_states,
            &mut state.emitted_byte_values,
            &mut state.emitted_scalar_values,
            names,
        )
    {
        return true;
    }
    if iteration_count > PCODE_SIMPLE_FOR_REPLAY_MAX_ITERATIONS {
        return false;
    }

    let mut iteration = 0usize;
    let mut current = start;
    while pcode_for_loop_value_in_range(current, end, step) {
        if iteration > 0 {
            let value = PcodeRuntimeScalar::Number(current);
            state.scalar_states.insert(variable_id, value.clone());
            state.string_states.remove(&variable_id);
            state.array_states.remove(&variable_id);
            state.emitted_string_values.remove(&variable_id);
            state.emitted_byte_values.remove(&variable_id);
            state.emitted_unresolved_values.remove(&variable_id);
            if state.emitted_scalar_values.get(&variable_id) != Some(&value) {
                state
                    .emitted_scalar_values
                    .insert(variable_id, value.clone());
                push_pcode_runtime_operation(
                    operations,
                    module_name,
                    loop_range.start_line,
                    procedure,
                    PcodeRuntimeOperationKind::SetScalar {
                        name: render_identifier(variable_id, names),
                        value,
                    },
                );
            }
        }

        replay_pcode_loop_body_once(
            operations,
            module_name,
            procedure,
            &body_lines,
            state,
            string_function_summaries,
            if_false_targets,
            else_skip_targets,
            native_bindings,
            names,
        );

        iteration += 1;
        current += step;
    }
    true
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn replay_pcode_simple_while_loop(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    procedure: Option<PcodeProcedureName<'_>>,
    lines: &[PcodeLiftedLine],
    loop_range: &PcodeLoopRange,
    condition: &PcodeLiftedExpr,
    state: &mut PcodeRuntimeState,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    if_false_targets: &BTreeMap<usize, usize>,
    else_skip_targets: &BTreeMap<usize, usize>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    names: &PcodeNameMap,
) -> bool {
    if evaluate_pcode_runtime_bool_expr(
        condition,
        &state.string_states,
        &state.scalar_states,
        names,
    ) == Some(false)
    {
        return true;
    }
    let body_lines = pcode_replayable_loop_body_lines(lines, loop_range);
    if body_lines.is_empty() {
        return false;
    }
    if body_lines.iter().any(|line| {
        line.statements
            .iter()
            .any(prevents_pcode_scalar_loop_replay)
    }) {
        return false;
    }
    if !pcode_loop_body_contains_native_sink(&body_lines, native_bindings, names) {
        return false;
    }

    let mut trial_operations = operations.clone();
    let mut trial_state = state.clone();

    let mut iteration_count = 0usize;
    loop {
        match evaluate_pcode_runtime_bool_expr(
            condition,
            &trial_state.string_states,
            &trial_state.scalar_states,
            names,
        ) {
            Some(false) => break,
            Some(true) => {}
            None => return false,
        }
        if iteration_count >= PCODE_SIMPLE_FOR_REPLAY_MAX_ITERATIONS {
            return false;
        }
        replay_pcode_loop_body_once(
            &mut trial_operations,
            module_name,
            procedure,
            &body_lines,
            &mut trial_state,
            string_function_summaries,
            if_false_targets,
            else_skip_targets,
            native_bindings,
            names,
        );
        iteration_count += 1;
    }

    if iteration_count == 0 {
        return false;
    }

    *operations = trial_operations;
    *state = trial_state;
    true
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn replay_pcode_simple_do_loop(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    procedure: Option<PcodeProcedureName<'_>>,
    lines: &[PcodeLiftedLine],
    loop_range: &PcodeLoopRange,
    start_condition: Option<(&str, &PcodeLiftedExpr)>,
    state: &mut PcodeRuntimeState,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    if_false_targets: &BTreeMap<usize, usize>,
    else_skip_targets: &BTreeMap<usize, usize>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    names: &PcodeNameMap,
) -> bool {
    if start_condition.is_some_and(|(name, condition)| {
        pcode_do_loop_condition_allows_iteration(
            name,
            condition,
            &state.string_states,
            &state.scalar_states,
            names,
        ) == Some(false)
    }) {
        return true;
    }
    let end_condition = start_condition.is_none().then(|| {
        lines
            .iter()
            .find(|line| line.index == loop_range.end_line)
            .and_then(pcode_do_loop_end_condition)
    });
    let end_condition = match end_condition {
        Some(Some(condition)) => Some(condition),
        Some(None) => return false,
        None => None,
    };
    let body_lines = pcode_replayable_loop_body_lines(lines, loop_range);
    if body_lines.is_empty() {
        return false;
    }
    if body_lines.iter().any(|line| {
        line.statements
            .iter()
            .any(prevents_pcode_scalar_loop_replay)
    }) {
        return false;
    }
    if !pcode_loop_body_contains_native_sink(&body_lines, native_bindings, names) {
        return false;
    }

    let mut trial_operations = operations.clone();
    let mut trial_state = state.clone();

    let mut iteration_count = 0usize;
    loop {
        if let Some((name, condition)) = start_condition {
            match pcode_do_loop_condition_allows_iteration(
                name,
                condition,
                &trial_state.string_states,
                &trial_state.scalar_states,
                names,
            ) {
                Some(false) => break,
                Some(true) => {}
                None => return false,
            }
        }
        if iteration_count >= PCODE_SIMPLE_FOR_REPLAY_MAX_ITERATIONS {
            return false;
        }
        replay_pcode_loop_body_once(
            &mut trial_operations,
            module_name,
            procedure,
            &body_lines,
            &mut trial_state,
            string_function_summaries,
            if_false_targets,
            else_skip_targets,
            native_bindings,
            names,
        );
        iteration_count += 1;

        if let Some((name, condition)) = end_condition {
            match pcode_do_loop_condition_allows_iteration(
                name,
                condition,
                &trial_state.string_states,
                &trial_state.scalar_states,
                names,
            ) {
                Some(false) => break,
                Some(true) => {}
                None => return false,
            }
        }
    }

    if iteration_count == 0 {
        return false;
    }

    *operations = trial_operations;
    *state = trial_state;
    true
}

pub(crate) fn pcode_do_loop_end_condition(
    line: &PcodeLiftedLine,
) -> Option<(&'static str, &PcodeLiftedExpr)> {
    line.statements
        .iter()
        .find_map(|statement| match statement {
            PcodeLiftedStatement::Conditional {
                name: name @ ("LoopWhile" | "LoopUntil"),
                condition,
            } => Some((*name, condition)),
            _ => None,
        })
}

pub(crate) fn pcode_do_loop_condition_allows_iteration(
    name: &str,
    condition: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<bool> {
    let value = evaluate_pcode_runtime_bool_expr(condition, string_states, scalar_states, names)?;
    match name {
        "DoWhile" | "LoopWhile" => Some(value),
        "DoUntil" | "LoopUntil" => Some(!value),
        _ => None,
    }
}

pub(crate) fn is_pcode_loop_control_statement(statement: &PcodeLiftedStatement) -> bool {
    is_for_loop_start(statement)
        || is_for_loop_end(statement)
        || is_while_loop_start(statement)
        || is_while_loop_end(statement)
        || is_do_loop_start(statement)
        || is_do_loop_end(statement)
}

fn prevents_pcode_scalar_loop_replay(statement: &PcodeLiftedStatement) -> bool {
    // ReDim needs module declaration metadata. Leave array resets and nested
    // loops to the main runtime traversal until replay can interpret them fully.
    is_pcode_loop_control_statement(statement) || pcode_array_reset_targets(statement).is_some()
}

pub(crate) fn pcode_loop_body_contains_native_sink(
    body_lines: &[&PcodeLiftedLine],
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    names: &PcodeNameMap,
) -> bool {
    body_lines.iter().any(|line| {
        line.statements
            .iter()
            .any(|statement| pcode_statement_calls_native_sink(statement, native_bindings, names))
    })
}

pub(crate) fn pcode_statement_calls_native_sink(
    statement: &PcodeLiftedStatement,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    names: &PcodeNameMap,
) -> bool {
    match statement {
        PcodeLiftedStatement::Assign { value, .. } => {
            pcode_expr_calls_native_sink(value, native_bindings, names)
        }
        PcodeLiftedStatement::Call { id, .. }
        | PcodeLiftedStatement::MemberCall { id, .. }
        | PcodeLiftedStatement::WithMemberCall { id, .. }
        | PcodeLiftedStatement::TargetedMemberCall { id, .. } => names
            .identifier(*id)
            .or_else(|| names.member(*id))
            .is_some_and(|name| pcode_call_name_is_native_sink(name, native_bindings)),
        _ => false,
    }
}

pub(crate) fn pcode_expr_calls_native_sink(
    expr: &PcodeLiftedExpr,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    names: &PcodeNameMap,
) -> bool {
    match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            names
                .identifier(*id)
                .or_else(|| names.member(*id))
                .is_some_and(|name| pcode_call_name_is_native_sink(name, native_bindings))
                || args
                    .iter()
                    .any(|arg| pcode_expr_calls_native_sink(arg, native_bindings, names))
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => {
            pcode_call_name_is_native_sink(name, native_bindings)
                || args
                    .iter()
                    .any(|arg| pcode_expr_calls_native_sink(arg, native_bindings, names))
        }
        PcodeLiftedExpr::Unary { expr, .. }
        | PcodeLiftedExpr::NamedArg { value: expr, .. }
        | PcodeLiftedExpr::ByVal { value: expr } => {
            pcode_expr_calls_native_sink(expr, native_bindings, names)
        }
        PcodeLiftedExpr::Binary { left, right, .. } => {
            pcode_expr_calls_native_sink(left, native_bindings, names)
                || pcode_expr_calls_native_sink(right, native_bindings, names)
        }
        PcodeLiftedExpr::Array { args } => args
            .iter()
            .any(|arg| pcode_expr_calls_native_sink(arg, native_bindings, names)),
        _ => false,
    }
}

pub(crate) fn pcode_call_name_is_native_sink(
    name: &str,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
) -> bool {
    if is_pcode_native_sink_name(name) {
        return true;
    }
    native_bindings
        .get(&normalize_pcode_runtime_call_name(name))
        .is_some_and(|binding| is_pcode_native_sink_name(&binding.procedure))
}

pub(crate) fn is_pcode_native_sink_name(name: &str) -> bool {
    matches!(
        normalize_pcode_runtime_call_name(name).as_str(),
        "rtlmovememory"
            | "rtlcopymemory"
            | "memcpy"
            | "memmove"
            | "memset"
            | "writefile"
            | "createfile"
            | "createfilea"
            | "createfilew"
            | "writeprocessmemory"
            | "createprocess"
            | "createprocessa"
            | "createprocessw"
            | "createthread"
            | "createremotethread"
            | "shellexecute"
            | "shellexecutea"
            | "shellexecutew"
    )
}

pub(crate) fn pcode_for_loop_iteration_count(start: f64, end: f64, step: f64) -> Option<usize> {
    if step == 0.0 || !start.is_finite() || !end.is_finite() || !step.is_finite() {
        return None;
    }
    if !pcode_for_loop_value_in_range(start, end, step) {
        return Some(0);
    }
    let distance = if step > 0.0 { end - start } else { start - end };
    let step = step.abs();
    if distance < 0.0 {
        return Some(0);
    }
    let count = (distance / step).floor() + 1.0;
    (count <= usize::MAX as f64).then_some(count as usize)
}

pub(crate) fn pcode_simple_for_loop_bounds(
    operands: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<(f64, f64, f64)> {
    let start = pcode_runtime_number_from_scalar(evaluate_pcode_runtime_scalar_expr_with_arrays(
        operands.first()?,
        string_states,
        scalar_states,
        array_states,
        names,
    )?)?;
    let end = pcode_runtime_number_from_scalar(evaluate_pcode_runtime_scalar_expr_with_arrays(
        operands.get(1)?,
        string_states,
        scalar_states,
        array_states,
        names,
    )?)?;
    let step = match operands.get(2) {
        Some(step) => {
            pcode_runtime_number_from_scalar(evaluate_pcode_runtime_scalar_expr_with_arrays(
                step,
                string_states,
                scalar_states,
                array_states,
                names,
            )?)?
        }
        None => 1.0,
    };
    Some((start, end, step))
}

pub(crate) fn pcode_runtime_number_from_scalar(value: PcodeRuntimeScalar) -> Option<f64> {
    match value {
        PcodeRuntimeScalar::Number(value) => Some(value),
        PcodeRuntimeScalar::Boolean(value) => Some(if value { -1.0 } else { 0.0 }),
        PcodeRuntimeScalar::String(value) => value.parse::<f64>().ok(),
        PcodeRuntimeScalar::Empty => Some(0.0),
        PcodeRuntimeScalar::Null => None,
    }
}

pub(crate) fn pcode_for_loop_value_in_range(current: f64, end: f64, step: f64) -> bool {
    if step > 0.0 {
        current <= end
    } else {
        current >= end
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn replay_pcode_loop_body_once(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    procedure: Option<PcodeProcedureName<'_>>,
    body_lines: &[&PcodeLiftedLine],
    state: &mut PcodeRuntimeState,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    if_false_targets: &BTreeMap<usize, usize>,
    else_skip_targets: &BTreeMap<usize, usize>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    names: &PcodeNameMap,
) {
    let mut skip_until_line = None::<usize>;
    let mut proven_true_else_lines = BTreeSet::<usize>::new();

    for line in body_lines {
        let arrived_from_skip = skip_until_line == Some(line.index);
        if let Some(target) = skip_until_line {
            if line.index < target {
                continue;
            }
            skip_until_line = None;
        }
        for statement in &line.statements {
            match statement {
                PcodeLiftedStatement::Assign {
                    assignment,
                    target,
                    value,
                } => {
                    if try_pcode_object_assignment(
                        &mut PcodeAssignmentRuntimeContext {
                            operations,
                            module_name,
                            line_index: line.index,
                            active_procedure: procedure,
                            state,
                            string_function_summaries,
                            names,
                        },
                        *assignment,
                        *target,
                        value,
                    ) || try_pcode_array_assignment(state, *target, value, names)
                    {
                        continue;
                    }
                    state.object_states.remove(target);
                    state.indexed_object_states.remove(target);
                    replay_pcode_runtime_assignment(
                        operations,
                        module_name,
                        line.index,
                        procedure,
                        *target,
                        value,
                        &mut state.string_states,
                        &mut state.scalar_states,
                        &mut state.array_states,
                        string_function_summaries,
                        &mut state.emitted_string_values,
                        &mut state.emitted_byte_values,
                        &mut state.emitted_scalar_values,
                        &mut state.emitted_unresolved_values,
                        &mut state.pending_unresolved_values,
                        native_bindings,
                        names,
                    );
                }
                PcodeLiftedStatement::IndexedSet { id, args, value } => {
                    process_indexed_object_assignment(
                        &mut PcodeAssignmentRuntimeContext {
                            operations,
                            module_name,
                            line_index: line.index,
                            active_procedure: procedure,
                            state,
                            string_function_summaries,
                            names,
                        },
                        *id,
                        args,
                        value,
                    );
                }
                PcodeLiftedStatement::IndexedMemberAssign { id, args, value } => {
                    process_indexed_value_assignment(state, *id, args, value, names);
                }
                PcodeLiftedStatement::Call { id, args, .. } => {
                    if names.identifier(*id).is_some() {
                        push_pcode_preview_host_action(
                            operations,
                            module_name,
                            line.index,
                            procedure,
                            render_identifier(*id, names),
                            args,
                            &state.string_states,
                            &state.scalar_states,
                            &state.array_states,
                            string_function_summaries,
                            &mut state.emitted_string_values,
                            &mut state.emitted_byte_values,
                            &mut state.emitted_scalar_values,
                            &state.pending_unresolved_values,
                            &mut state.emitted_unresolved_values,
                            native_bindings,
                            names,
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
                        names,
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
                        None => {}
                    }
                }
                PcodeLiftedStatement::Opcode { name: "ElseBlock" }
                | PcodeLiftedStatement::Marker {
                    name: "ElseBlock", ..
                } => {
                    if !arrived_from_skip
                        && proven_true_else_lines.remove(&line.index)
                        && let Some(target) = else_skip_targets.get(&line.index).copied()
                    {
                        skip_until_line = Some(target);
                        break;
                    }
                }
                _ => {}
            }
        }
    }
}
