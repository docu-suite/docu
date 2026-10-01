use std::collections::BTreeMap;

use crate::input::PcodeProcedureName;
use crate::model::{PcodeLiftedExpr, PcodeNativeBinding};
use crate::name_map::PcodeNameMap;
use crate::preview_host::{
    push_pcode_preview_host_action, push_pcode_preview_rendered_target_host_action,
    push_pcode_preview_targeted_host_action,
};
use crate::preview_native::pcode_declared_native_call_name_from_parts;
use crate::rendering::{render_identifier, render_statement_member_name};
use crate::runtime_model::PcodeRuntimeOperation;
use crate::runtime_state::PcodeRuntimeState;
use crate::string_functions::PcodeStringFunctionSummary;

pub(crate) struct PcodeHostCallRuntimeContext<'a> {
    pub(crate) operations: &'a mut Vec<PcodeRuntimeOperation>,
    pub(crate) module_name: &'a str,
    pub(crate) line_index: usize,
    pub(crate) active_procedure: Option<PcodeProcedureName<'a>>,
    pub(crate) state: &'a mut PcodeRuntimeState,
    pub(crate) string_function_summaries: &'a BTreeMap<String, PcodeStringFunctionSummary>,
    pub(crate) native_bindings: &'a BTreeMap<String, PcodeNativeBinding>,
    pub(crate) names: &'a PcodeNameMap,
}

pub(crate) fn try_pcode_call_host_action(
    context: &mut PcodeHostCallRuntimeContext<'_>,
    id: u16,
    args: &[PcodeLiftedExpr],
) -> bool {
    if context.names.identifier(id).is_none() {
        return false;
    }

    let callee = render_identifier(id, context.names);
    let rendered_callee =
        pcode_declared_native_call_name_from_parts(&callee, args.len(), context.native_bindings)
            .unwrap_or(callee);
    push_host_action(context, rendered_callee, args);
    true
}

pub(crate) fn try_pcode_member_call_host_action(
    context: &mut PcodeHostCallRuntimeContext<'_>,
    flags: u8,
    id: u16,
    args: &[PcodeLiftedExpr],
) -> bool {
    if !has_member_or_identifier(context.names, id) {
        return false;
    }

    push_host_action(
        context,
        render_statement_member_name(flags, id, context.names),
        args,
    );
    true
}

pub(crate) fn try_pcode_with_member_call_host_action(
    context: &mut PcodeHostCallRuntimeContext<'_>,
    flags: u8,
    id: u16,
    args: &[PcodeLiftedExpr],
) -> bool {
    if !has_member_or_identifier(context.names, id) {
        return false;
    }

    let callee = render_statement_member_name(flags, id, context.names);
    if let Some(target) = context.state.with_targets.last() {
        push_pcode_preview_rendered_target_host_action(
            context.operations,
            context.module_name,
            context.line_index,
            context.active_procedure,
            target,
            &callee,
            args,
            &context.state.string_states,
            &context.state.scalar_states,
            &context.state.array_states,
            context.string_function_summaries,
            &mut context.state.emitted_string_values,
            &mut context.state.emitted_byte_values,
            &mut context.state.emitted_scalar_values,
            &context.state.pending_unresolved_values,
            &mut context.state.emitted_unresolved_values,
            context.native_bindings,
            context.names,
        );
    } else {
        push_host_action(context, callee, args);
    }
    true
}

pub(crate) fn try_pcode_targeted_member_call_host_action(
    context: &mut PcodeHostCallRuntimeContext<'_>,
    flags: u8,
    id: u16,
    target: &PcodeLiftedExpr,
    args: &[PcodeLiftedExpr],
) -> bool {
    if !has_member_or_identifier(context.names, id) {
        return false;
    }

    push_pcode_preview_targeted_host_action(
        context.operations,
        context.module_name,
        context.line_index,
        context.active_procedure,
        render_statement_member_name(flags, id, context.names),
        id,
        target,
        context.state.with_targets.last().map(String::as_str),
        args,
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
        context.native_bindings,
        context.names,
    );
    true
}

fn push_host_action(
    context: &mut PcodeHostCallRuntimeContext<'_>,
    callee: String,
    args: &[PcodeLiftedExpr],
) {
    push_pcode_preview_host_action(
        context.operations,
        context.module_name,
        context.line_index,
        context.active_procedure,
        callee,
        args,
        &context.state.string_states,
        &context.state.scalar_states,
        &context.state.array_states,
        context.string_function_summaries,
        &mut context.state.emitted_string_values,
        &mut context.state.emitted_byte_values,
        &mut context.state.emitted_scalar_values,
        &context.state.pending_unresolved_values,
        &mut context.state.emitted_unresolved_values,
        context.native_bindings,
        context.names,
    );
}

fn has_member_or_identifier(names: &PcodeNameMap, id: u16) -> bool {
    names.member(id).is_some() || names.identifier(id).is_some()
}
