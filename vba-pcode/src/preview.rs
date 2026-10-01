use std::collections::BTreeMap;

use crate::array_state::PcodeArrayStates;
use crate::environment::evaluate_pcode_environment_call;
use crate::host_api::normalize_pcode_runtime_call_name;
use crate::model::{PcodeLiftedExpr, PcodeUnaryOp};
use crate::name_map::PcodeNameMap;
use crate::rendering::{
    contextual_named_argument, escape_text, normalize_pcode_targeted_member_for_rendering,
    render_builtin_call_name, render_identifier, render_lifted_binary_op,
    render_lifted_expr_with_names, render_member,
};
use crate::runtime_model::PcodeRuntimeScalar;
use crate::value_state::PcodeStringState;
use crate::{
    PcodeStringFunctionSummary, evaluate_pcode_runtime_scalar_expr_with_arrays,
    evaluate_pcode_runtime_string_expr_with_function_summaries,
    evaluate_pcode_string_function_call,
};

pub(crate) fn render_pcode_preview_expr(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> String {
    match evaluate_pcode_runtime_string_expr_with_function_summaries(
        expr,
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        names,
        0,
    ) {
        Some(value) => format!("\"{}\"", escape_text(&value)),
        None => {
            if let Some((_, value)) = evaluate_pcode_environment_call(
                expr,
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
            ) {
                return format!("\"{}\"", escape_text(&value));
            }
            if let Some(value) = evaluate_pcode_string_function_call(
                expr,
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
            ) {
                return format!("\"{}\"", escape_text(&value));
            }
            match evaluate_pcode_runtime_scalar_expr_with_arrays(
                expr,
                string_states,
                scalar_states,
                array_states,
                names,
            ) {
                Some(value) => value.render(),
                None => match expr {
                    PcodeLiftedExpr::Call { id, args }
                    | PcodeLiftedExpr::MemberCall { id, args } => {
                        let callee = render_identifier(*id, names);
                        render_pcode_call_with_preview_args(
                            &callee,
                            args,
                            string_states,
                            scalar_states,
                            array_states,
                            string_function_summaries,
                            names,
                        )
                    }
                    PcodeLiftedExpr::BuiltinCall { name, args } => {
                        render_pcode_call_with_preview_args(
                            render_builtin_call_name(name),
                            args,
                            string_states,
                            scalar_states,
                            array_states,
                            string_function_summaries,
                            names,
                        )
                    }
                    PcodeLiftedExpr::Binary { op, left, right } => format!(
                        "({} {} {})",
                        render_pcode_preview_expr(
                            left,
                            string_states,
                            scalar_states,
                            array_states,
                            string_function_summaries,
                            names,
                        ),
                        render_lifted_binary_op(*op),
                        render_pcode_preview_expr(
                            right,
                            string_states,
                            scalar_states,
                            array_states,
                            string_function_summaries,
                            names,
                        )
                    ),
                    PcodeLiftedExpr::Unary {
                        op: PcodeUnaryOp::Paren,
                        expr,
                    } => format!(
                        "({})",
                        render_pcode_preview_expr(
                            expr,
                            string_states,
                            scalar_states,
                            array_states,
                            string_function_summaries,
                            names,
                        )
                    ),
                    _ => render_lifted_expr_with_names(expr, names),
                },
            }
        }
    }
}

pub(crate) fn render_pcode_preview_arg_for_member(
    member: &str,
    arg: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> String {
    if let PcodeLiftedExpr::NamedArg { id, value } = arg {
        if let Some(name) =
            contextual_named_argument(member, *id).or_else(|| names.named_argument(*id))
        {
            if pcode_named_argument_uses_object_value(member, name) {
                return format!("{name}: {}", render_pcode_object_context_expr(value, names));
            }
            return format!(
                "{name}: {}",
                render_pcode_preview_expr(
                    value,
                    string_states,
                    scalar_states,
                    array_states,
                    string_function_summaries,
                    names,
                )
            );
        }
    }
    if pcode_member_uses_object_arguments(member) {
        return render_pcode_object_context_expr(arg, names);
    }
    render_pcode_preview_expr(
        arg,
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        names,
    )
}

pub(crate) fn render_pcode_preview_target_expr(
    target: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    object_states: &BTreeMap<u16, String>,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> String {
    if let PcodeLiftedExpr::Id { id } = target
        && let Some(prog_id) = object_states.get(id)
    {
        return format!(
            "{}[{}]",
            render_pcode_object_context_expr(target, names),
            escape_text(prog_id)
        );
    }
    if let PcodeLiftedExpr::MemberAccess { id, target } = target {
        return format!(
            "{}.{}",
            render_pcode_preview_target_expr(
                target,
                string_states,
                scalar_states,
                array_states,
                object_states,
                string_function_summaries,
                names,
            ),
            render_member(*id, names)
        );
    }
    if let PcodeLiftedExpr::DictionaryAccess { id, target } = target {
        return format!(
            "{}.{}()",
            render_pcode_preview_target_expr(
                target,
                string_states,
                scalar_states,
                array_states,
                object_states,
                string_function_summaries,
                names,
            ),
            render_member(*id, names)
        );
    }
    if let PcodeLiftedExpr::TargetedMemberCall { id, target, args }
    | PcodeLiftedExpr::DictionaryCall { id, target, args } = target
    {
        return render_pcode_preview_targeted_member(
            &render_member(*id, names),
            target,
            args,
            string_states,
            scalar_states,
            array_states,
            object_states,
            string_function_summaries,
            names,
        );
    }
    if matches!(
        target,
        PcodeLiftedExpr::Call { .. }
            | PcodeLiftedExpr::MemberCall { .. }
            | PcodeLiftedExpr::BuiltinCall { .. }
            | PcodeLiftedExpr::Binary { .. }
            | PcodeLiftedExpr::Unary { .. }
    ) {
        return render_pcode_preview_expr(
            target,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        );
    }
    render_pcode_object_context_expr(target, names)
}

fn pcode_member_uses_object_arguments(member: &str) -> bool {
    matches!(
        normalize_pcode_runtime_call_name(member).as_str(),
        "range" | "cells" | "offset" | "resize" | "end" | "columns" | "rows"
    )
}

fn pcode_named_argument_uses_object_value(member: &str, argument: &str) -> bool {
    matches!(
        (
            normalize_pcode_runtime_call_name(member).as_str(),
            normalize_pcode_runtime_call_name(argument).as_str(),
        ),
        ("find", "after")
            | ("find", "before")
            | ("advancedfilter", "copytorange")
            | ("advancedfilter", "criteriarange")
            | ("pastespecial", "destination")
    )
}

fn render_pcode_object_context_expr(expr: &PcodeLiftedExpr, names: &PcodeNameMap) -> String {
    match expr {
        PcodeLiftedExpr::MemberAccess { id, target } => {
            format!(
                "{}.{}",
                render_pcode_object_context_expr(target, names),
                render_member(*id, names)
            )
        }
        PcodeLiftedExpr::DictionaryAccess { id, target } => {
            format!(
                "{}.{}()",
                render_pcode_object_context_expr(target, names),
                render_member(*id, names)
            )
        }
        PcodeLiftedExpr::Call { id, args } => {
            let name = render_identifier(*id, names);
            format!(
                "{name}({})",
                render_pcode_object_context_args(&name, args, names)
            )
        }
        PcodeLiftedExpr::MemberCall { id, args } => {
            let member = render_member(*id, names);
            if args.is_empty() {
                member
            } else {
                format!(
                    "{member}({})",
                    render_pcode_object_context_args(&member, args, names)
                )
            }
        }
        PcodeLiftedExpr::TargetedMemberCall { id, target, args }
        | PcodeLiftedExpr::DictionaryCall { id, target, args } => {
            let target = render_pcode_object_context_expr(target, names);
            let member = render_member(*id, names);
            if args.is_empty() {
                format!("{target}.{member}")
            } else {
                format!(
                    "{target}.{member}({})",
                    render_pcode_object_context_args(&member, args, names)
                )
            }
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => format!("({})", render_pcode_object_context_expr(expr, names)),
        PcodeLiftedExpr::NamedArg { id, value } => match names.named_argument(*id) {
            Some(name) => format!("{name}: {}", render_pcode_object_context_expr(value, names)),
            None => render_lifted_expr_with_names(expr, names),
        },
        PcodeLiftedExpr::ByVal { value } => {
            format!("byval({})", render_pcode_object_context_expr(value, names))
        }
        _ => render_lifted_expr_with_names(expr, names),
    }
}

fn render_pcode_object_context_args(
    member: &str,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> String {
    args.iter()
        .map(|arg| {
            if pcode_member_uses_object_arguments(member) {
                render_pcode_object_context_expr(arg, names)
            } else {
                render_lifted_expr_with_names(arg, names)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn render_pcode_unresolved_assignment_expr(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    object_states: &BTreeMap<u16, String>,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> String {
    match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            let callee = render_identifier(*id, names);
            render_pcode_call_with_preview_args(
                &callee,
                args,
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
            )
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => render_pcode_call_with_preview_args(
            name,
            args,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        ),
        PcodeLiftedExpr::TargetedMemberCall { id, target, args }
        | PcodeLiftedExpr::DictionaryCall { id, target, args } => {
            let member = render_identifier(*id, names);
            render_pcode_preview_targeted_member(
                &member,
                target,
                args,
                string_states,
                scalar_states,
                array_states,
                object_states,
                string_function_summaries,
                names,
            )
        }
        _ => render_pcode_preview_expr(
            expr,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        ),
    }
}

pub(crate) fn render_pcode_call_with_preview_args(
    callee: &str,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> String {
    let args = args
        .iter()
        .map(|arg| {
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
    format!("{callee}({args})")
}

pub(crate) fn render_pcode_preview_targeted_member(
    member: &str,
    target: &PcodeLiftedExpr,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    object_states: &BTreeMap<u16, String>,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> String {
    render_pcode_preview_targeted_member_with_with_target(
        member,
        0,
        target,
        None,
        args,
        string_states,
        scalar_states,
        array_states,
        object_states,
        string_function_summaries,
        names,
    )
}

pub(crate) fn render_pcode_preview_targeted_member_with_with_target(
    member: &str,
    member_id: u16,
    target: &PcodeLiftedExpr,
    with_target: Option<&str>,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    object_states: &BTreeMap<u16, String>,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> String {
    let target = render_pcode_preview_target_expr_with_with_target(
        target,
        with_target,
        string_states,
        scalar_states,
        array_states,
        object_states,
        string_function_summaries,
        names,
    );
    let member =
        normalize_pcode_targeted_member_for_rendering(&target, member_id, member, args, names);
    if args.is_empty() {
        format!("{target}.{member}")
    } else {
        let args = args
            .iter()
            .map(|arg| {
                render_pcode_preview_arg_for_member(
                    &member,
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
        format!("{target}.{member}({args})")
    }
}

fn render_pcode_preview_target_expr_with_with_target(
    target: &PcodeLiftedExpr,
    with_target: Option<&str>,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    object_states: &BTreeMap<u16, String>,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> String {
    if let (Some(with_target), PcodeLiftedExpr::WithMember { id }) = (with_target, target) {
        return format!("{with_target}.{}", render_member(*id, names));
    }
    render_pcode_preview_target_expr(
        target,
        string_states,
        scalar_states,
        array_states,
        object_states,
        string_function_summaries,
        names,
    )
}
