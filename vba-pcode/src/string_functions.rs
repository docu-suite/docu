use std::collections::{BTreeMap, BTreeSet};

use crate::host_api::normalize_pcode_runtime_call_name;
use crate::input::{PcodeProcedureContext, PcodeProcedureName};
use crate::model::{
    PcodeBinaryOp, PcodeLiftedExpr, PcodeLiftedLine, PcodeLiftedStatement, PcodeUnaryOp,
};
use crate::name_map::PcodeNameMap;
use crate::rendering::{is_hidden_decompiled_marker, render_identifier};
pub(crate) use crate::string_base64::pcode_base64_decode_function_parameter_id;
pub(crate) use crate::string_model::{
    PcodeStringFunctionSource, PcodeStringFunctionStep, PcodeStringFunctionSummary,
    PcodeStringFunctionSummaryKind,
};

pub(crate) fn collect_pcode_string_function_summaries(
    lifted_lines: &[PcodeLiftedLine],
    procedure_contexts: &[PcodeProcedureContext<'_>],
    procedure_names: &[PcodeProcedureName<'_>],
    names: &PcodeNameMap,
) -> BTreeMap<String, PcodeStringFunctionSummary> {
    let mut summaries = BTreeMap::new();
    let mut procedure_index = 0usize;
    let mut active_function_name = None::<&str>;
    let mut active_function_id = None::<u16>;
    let mut active_parameter_ids = Vec::<u16>::new();
    let mut active_summary = None::<PcodeStringFunctionSummary>;
    let mut active_replace_summary_blocked = false;
    let mut active_simple_return = None::<PcodeLiftedExpr>;
    let mut active_simple_return_blocked = false;
    let mut inferred_simple_return_target = None::<u16>;
    let mut inferred_simple_return_parameter_ids = Vec::<u16>::new();
    let mut inferred_simple_return = None::<PcodeLiftedExpr>;
    let mut inferred_simple_return_blocked = false;

    for line in lifted_lines {
        for statement in &line.statements {
            match statement {
                PcodeLiftedStatement::ProcedureStart { .. } => {
                    let procedure = procedure_names.get(procedure_index).copied();
                    active_parameter_ids = procedure_contexts
                        .get(procedure_index)
                        .map(|context| {
                            context
                                .parameters
                                .iter()
                                .filter_map(|parameter| names.identifier_id(parameter.name))
                                .collect()
                        })
                        .unwrap_or_default();
                    procedure_index += 1;
                    active_function_name = procedure
                        .filter(|procedure| procedure.kind.eq_ignore_ascii_case("function"))
                        .map(|procedure| procedure.name);
                    active_function_id =
                        active_function_name.and_then(|name| names.identifier_id(name));
                    active_summary = None;
                    active_replace_summary_blocked = false;
                    active_simple_return = None;
                    active_simple_return_blocked = false;
                    inferred_simple_return_target = None;
                    inferred_simple_return_parameter_ids.clear();
                    inferred_simple_return = None;
                    inferred_simple_return_blocked = false;
                }
                PcodeLiftedStatement::ProcedureEnd => {
                    if let Some(name) = active_function_name {
                        if let Some(summary) = active_summary.take()
                            && !matches!(
                                &summary.kind,
                                PcodeStringFunctionSummaryKind::ReplaceChain(steps)
                                    if steps.is_empty()
                            )
                        {
                            summaries.insert(name.to_ascii_lowercase(), summary);
                        } else if let (Some(function_id), Some(parameter_id)) = (
                            active_function_id,
                            pcode_base64_decode_function_parameter_id(
                                &lifted_lines,
                                name,
                                procedure_names,
                                names,
                            ),
                        ) && function_id != parameter_id
                        {
                            summaries.insert(
                                name.to_ascii_lowercase(),
                                PcodeStringFunctionSummary {
                                    parameter_id,
                                    kind: PcodeStringFunctionSummaryKind::Base64Decode,
                                },
                            );
                        } else if !active_simple_return_blocked
                            && let Some(expr) = active_simple_return.take()
                        {
                            summaries.insert(
                                name.to_ascii_lowercase(),
                                PcodeStringFunctionSummary {
                                    parameter_id: active_parameter_ids
                                        .first()
                                        .copied()
                                        .unwrap_or(active_function_id.unwrap_or(0)),
                                    kind: PcodeStringFunctionSummaryKind::SimpleReturn {
                                        parameter_ids: active_parameter_ids.clone(),
                                        expr,
                                    },
                                },
                            );
                        }
                    } else if !inferred_simple_return_blocked
                        && let (Some(target), Some(expr)) =
                            (inferred_simple_return_target, inferred_simple_return.take())
                    {
                        let name = render_identifier(target, names);
                        if !name.starts_with("id(") {
                            summaries.insert(
                                name.to_ascii_lowercase(),
                                PcodeStringFunctionSummary {
                                    parameter_id: inferred_simple_return_parameter_ids
                                        .first()
                                        .copied()
                                        .unwrap_or(target),
                                    kind: PcodeStringFunctionSummaryKind::SimpleReturn {
                                        parameter_ids: inferred_simple_return_parameter_ids.clone(),
                                        expr,
                                    },
                                },
                            );
                        }
                    }
                    active_function_name = None;
                    active_function_id = None;
                    active_parameter_ids.clear();
                    active_replace_summary_blocked = false;
                    active_simple_return = None;
                    active_simple_return_blocked = false;
                    inferred_simple_return_target = None;
                    inferred_simple_return_parameter_ids.clear();
                    inferred_simple_return = None;
                    inferred_simple_return_blocked = false;
                }
                PcodeLiftedStatement::Assign { target, value, .. }
                    if active_function_name.is_none() && !inferred_simple_return_blocked =>
                {
                    match inferred_simple_return_candidate(value, *target, names) {
                        Some(parameter_ids) => {
                            match (&inferred_simple_return_target, &inferred_simple_return) {
                                (Some(existing_target), Some(existing))
                                    if *existing_target == *target && existing == value => {}
                                (None, None) => {
                                    inferred_simple_return_target = Some(*target);
                                    inferred_simple_return_parameter_ids = parameter_ids;
                                    inferred_simple_return = Some(value.clone());
                                }
                                _ => {
                                    inferred_simple_return_target = None;
                                    inferred_simple_return_parameter_ids.clear();
                                    inferred_simple_return = None;
                                    inferred_simple_return_blocked = true;
                                }
                            }
                        }
                        None => {
                            inferred_simple_return_target = None;
                            inferred_simple_return_parameter_ids.clear();
                            inferred_simple_return = None;
                            inferred_simple_return_blocked = true;
                        }
                    }
                }
                PcodeLiftedStatement::Assign { target, value, .. }
                    if Some(*target) == active_function_id =>
                {
                    if !active_simple_return_blocked {
                        let Some(function_id) = active_function_id else {
                            continue;
                        };
                        if pcode_simple_return_expr_allowed(
                            value,
                            function_id,
                            &active_parameter_ids,
                            names,
                        ) {
                            match &active_simple_return {
                                Some(existing) if existing != value => {
                                    active_simple_return = None;
                                    active_simple_return_blocked = true;
                                }
                                None => active_simple_return = Some(value.clone()),
                                _ => {}
                            }
                        } else {
                            active_simple_return = None;
                            active_simple_return_blocked = true;
                        }
                    }
                    if active_replace_summary_blocked {
                        continue;
                    }
                    let Some(function_id) = active_function_id else {
                        continue;
                    };
                    let Some((source_id, from, to)) =
                        pcode_replace_string_step(value, function_id, names)
                    else {
                        active_summary = None;
                        active_replace_summary_blocked = true;
                        continue;
                    };
                    let source = if source_id == function_id {
                        PcodeStringFunctionSource::ReturnValue
                    } else {
                        PcodeStringFunctionSource::Parameter
                    };
                    let summary =
                        active_summary.get_or_insert_with(|| PcodeStringFunctionSummary {
                            parameter_id: source_id,
                            kind: PcodeStringFunctionSummaryKind::ReplaceChain(Vec::new()),
                        });
                    if source == PcodeStringFunctionSource::Parameter {
                        summary.parameter_id = source_id;
                    }
                    let PcodeStringFunctionSummaryKind::ReplaceChain(steps) = &mut summary.kind
                    else {
                        continue;
                    };
                    steps.push(PcodeStringFunctionStep { source, from, to });
                }
                statement
                    if active_function_name.is_some()
                        && !pcode_statement_allows_simple_return_summary(
                            statement,
                            active_function_id,
                        ) =>
                {
                    active_simple_return = None;
                    active_simple_return_blocked = true;
                }
                _ => {}
            }
        }
    }
    summaries
}

pub(crate) fn pcode_statement_allows_simple_return_summary(
    statement: &PcodeLiftedStatement,
    active_function_id: Option<u16>,
) -> bool {
    match statement {
        PcodeLiftedStatement::ProcedureStart { .. }
        | PcodeLiftedStatement::ProcedureEnd
        | PcodeLiftedStatement::Comment { .. } => true,
        PcodeLiftedStatement::Opcode { name } | PcodeLiftedStatement::Marker { name, .. } => {
            is_hidden_decompiled_marker(name)
        }
        PcodeLiftedStatement::Assign { target, .. } => Some(*target) == active_function_id,
        _ => false,
    }
}

pub(crate) fn inferred_simple_return_candidate(
    expr: &PcodeLiftedExpr,
    function_id: u16,
    names: &PcodeNameMap,
) -> Option<Vec<u16>> {
    let mut parameter_ids = BTreeSet::new();
    collect_pcode_expr_value_ids(expr, &mut parameter_ids);
    if parameter_ids.contains(&function_id) {
        return None;
    }
    let parameter_ids = parameter_ids.into_iter().collect::<Vec<_>>();
    pcode_simple_return_expr_allowed(expr, function_id, &parameter_ids, names)
        .then_some(parameter_ids)
}

pub(crate) fn pcode_current_function_return_assignment(
    procedure: Option<PcodeProcedureName<'_>>,
    target: u16,
    names: &PcodeNameMap,
) -> bool {
    let Some(procedure) = procedure else {
        return false;
    };
    procedure.kind.eq_ignore_ascii_case("function")
        && normalize_pcode_runtime_call_name(procedure.name)
            == normalize_pcode_runtime_call_name(render_identifier(target, names).as_str())
}

pub(crate) fn pcode_simple_string_function_return_assignment(
    procedure: Option<PcodeProcedureName<'_>>,
    target: u16,
    names: &PcodeNameMap,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
) -> bool {
    let Some(procedure) = procedure else {
        return false;
    };
    if !pcode_current_function_return_assignment(Some(procedure), target, names) {
        return false;
    }
    string_function_summaries
        .get(&procedure.name.to_ascii_lowercase())
        .is_some_and(|summary| {
            matches!(
                summary.kind,
                PcodeStringFunctionSummaryKind::SimpleReturn { .. }
            )
        })
}

pub(crate) fn pcode_string_function_return_assignment(
    procedure: Option<PcodeProcedureName<'_>>,
    target: u16,
    names: &PcodeNameMap,
    expr: &PcodeLiftedExpr,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    known_string_function_names: &BTreeSet<String>,
) -> bool {
    pcode_simple_string_function_return_assignment(
        procedure,
        target,
        names,
        string_function_summaries,
    ) || pcode_deferred_string_function_return_assignment(
        procedure,
        target,
        names,
        expr,
        string_function_summaries,
        known_string_function_names,
    )
}

pub(crate) fn pcode_deferred_string_function_return_assignment(
    procedure: Option<PcodeProcedureName<'_>>,
    target: u16,
    names: &PcodeNameMap,
    expr: &PcodeLiftedExpr,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    known_string_function_names: &BTreeSet<String>,
) -> bool {
    let Some(procedure) = procedure else {
        return false;
    };
    if !procedure.kind.eq_ignore_ascii_case("function") {
        return false;
    }
    if matches!(
        expr,
        PcodeLiftedExpr::String { .. }
            | PcodeLiftedExpr::Integer { .. }
            | PcodeLiftedExpr::Number { .. }
            | PcodeLiftedExpr::Boolean { .. }
            | PcodeLiftedExpr::Null
            | PcodeLiftedExpr::Empty
    ) {
        return false;
    }
    pcode_deferred_lifted_return_expr_allowed(
        expr,
        procedure.name,
        names,
        string_function_summaries,
        known_string_function_names,
    ) && (pcode_current_function_return_assignment(Some(procedure), target, names)
        || !string_function_summaries
            .contains_key(&render_identifier(target, names).to_ascii_lowercase()))
}

pub(crate) fn pcode_deferred_lifted_return_expr_allowed(
    expr: &PcodeLiftedExpr,
    current_function: &str,
    names: &PcodeNameMap,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    known_string_function_names: &BTreeSet<String>,
) -> bool {
    match expr {
        PcodeLiftedExpr::String { .. } => true,
        PcodeLiftedExpr::Id { id } => {
            let normalized =
                normalize_pcode_runtime_call_name(render_identifier(*id, names).as_str());
            normalized != normalize_pcode_runtime_call_name(current_function)
                && known_string_function_names.contains(&normalized)
        }
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            let normalized =
                normalize_pcode_runtime_call_name(render_identifier(*id, names).as_str());
            normalized != normalize_pcode_runtime_call_name(current_function)
                && (string_function_summaries.contains_key(&normalized)
                    || known_string_function_names.contains(&normalized)
                    || matches!(
                        normalized.as_str(),
                        "chr" | "chrw" | "left" | "right" | "mid" | "trim"
                    ))
                && args.iter().all(|arg| {
                    pcode_deferred_lifted_return_expr_allowed(
                        arg,
                        current_function,
                        names,
                        string_function_summaries,
                        known_string_function_names,
                    )
                })
        }
        PcodeLiftedExpr::Binary { op, left, right } => {
            matches!(op, PcodeBinaryOp::Add | PcodeBinaryOp::Concat)
                && pcode_deferred_lifted_return_expr_allowed(
                    left,
                    current_function,
                    names,
                    string_function_summaries,
                    known_string_function_names,
                )
                && pcode_deferred_lifted_return_expr_allowed(
                    right,
                    current_function,
                    names,
                    string_function_summaries,
                    known_string_function_names,
                )
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        }
        | PcodeLiftedExpr::NamedArg { value: expr, .. }
        | PcodeLiftedExpr::ByVal { value: expr } => pcode_deferred_lifted_return_expr_allowed(
            expr,
            current_function,
            names,
            string_function_summaries,
            known_string_function_names,
        ),
        _ => false,
    }
}

pub(crate) fn pcode_known_string_function_names(
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    call_target_names: &[PcodeProcedureName<'_>],
) -> BTreeSet<String> {
    let mut names = string_function_summaries
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>();
    names.extend(
        call_target_names
            .iter()
            .filter(|target| target.kind.eq_ignore_ascii_case("function"))
            .map(|target| normalize_pcode_runtime_call_name(target.name)),
    );
    names
}

pub(crate) fn pcode_assignment_runtime_name(
    procedure: Option<PcodeProcedureName<'_>>,
    target: u16,
    names: &PcodeNameMap,
    is_return_assignment: bool,
) -> String {
    if is_return_assignment {
        if let Some(procedure) =
            procedure.filter(|procedure| procedure.kind.eq_ignore_ascii_case("function"))
        {
            return procedure.name.to_string();
        }
    }
    render_identifier(target, names)
}

pub(crate) fn collect_pcode_expr_value_ids(expr: &PcodeLiftedExpr, ids: &mut BTreeSet<u16>) {
    match expr {
        PcodeLiftedExpr::Id { id } => {
            ids.insert(*id);
        }
        PcodeLiftedExpr::NamedArg { value, .. }
        | PcodeLiftedExpr::ByVal { value }
        | PcodeLiftedExpr::Unary { expr: value, .. } => {
            collect_pcode_expr_value_ids(value, ids);
        }
        PcodeLiftedExpr::Binary { left, right, .. } => {
            collect_pcode_expr_value_ids(left, ids);
            collect_pcode_expr_value_ids(right, ids);
        }
        PcodeLiftedExpr::Call { args, .. }
        | PcodeLiftedExpr::MemberCall { args, .. }
        | PcodeLiftedExpr::BuiltinCall { args, .. } => {
            for arg in args {
                collect_pcode_expr_value_ids(arg, ids);
            }
        }
        PcodeLiftedExpr::MemberAccess { target, .. } => {
            collect_pcode_expr_value_ids(target, ids);
        }
        PcodeLiftedExpr::DictionaryAccess { target, .. } => {
            collect_pcode_expr_value_ids(target, ids);
        }
        PcodeLiftedExpr::TargetedMemberCall { target, args, .. } => {
            collect_pcode_expr_value_ids(target, ids);
            for arg in args {
                collect_pcode_expr_value_ids(arg, ids);
            }
        }
        PcodeLiftedExpr::DictionaryCall { target, args, .. } => {
            collect_pcode_expr_value_ids(target, ids);
            for arg in args {
                collect_pcode_expr_value_ids(arg, ids);
            }
        }
        PcodeLiftedExpr::Array { args } => {
            for arg in args {
                collect_pcode_expr_value_ids(arg, ids);
            }
        }
        PcodeLiftedExpr::FileChannel { value } => {
            collect_pcode_expr_value_ids(value, ids);
        }
        PcodeLiftedExpr::TypeOf { target, .. } => {
            collect_pcode_expr_value_ids(target, ids);
        }
        PcodeLiftedExpr::String { .. }
        | PcodeLiftedExpr::Integer { .. }
        | PcodeLiftedExpr::Number { .. }
        | PcodeLiftedExpr::Boolean { .. }
        | PcodeLiftedExpr::Member { .. }
        | PcodeLiftedExpr::WithMember { .. }
        | PcodeLiftedExpr::New { .. }
        | PcodeLiftedExpr::Null
        | PcodeLiftedExpr::Empty
        | PcodeLiftedExpr::Nothing
        | PcodeLiftedExpr::DefaultArg
        | PcodeLiftedExpr::OmittedArg
        | PcodeLiftedExpr::Unknown => {}
    }
}

pub(crate) fn pcode_replace_string_step(
    value: &PcodeLiftedExpr,
    function_id: u16,
    names: &PcodeNameMap,
) -> Option<(u16, String, String)> {
    let (callee, args) = match value {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            (names.identifier(*id).or_else(|| names.member(*id))?, args)
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => (*name, args),
        _ => return None,
    };
    if !normalize_pcode_runtime_call_name(callee).eq("replace") || args.len() < 3 {
        return None;
    }
    let PcodeLiftedExpr::Id { id: source_id } = args.first()? else {
        return None;
    };
    if *source_id == function_id {
        // Chained return-value replacements are accepted after the parameter
        // source has established the function shape.
    }
    let PcodeLiftedExpr::String { text: from } = args.get(1)? else {
        return None;
    };
    let PcodeLiftedExpr::String { text: to } = args.get(2)? else {
        return None;
    };
    Some((*source_id, from.clone(), to.clone()))
}

pub(crate) fn pcode_simple_return_expr_allowed(
    expr: &PcodeLiftedExpr,
    function_id: u16,
    parameter_ids: &[u16],
    names: &PcodeNameMap,
) -> bool {
    match expr {
        PcodeLiftedExpr::String { .. }
        | PcodeLiftedExpr::Integer { .. }
        | PcodeLiftedExpr::Number { .. }
        | PcodeLiftedExpr::Boolean { .. }
        | PcodeLiftedExpr::Null
        | PcodeLiftedExpr::Empty => true,
        PcodeLiftedExpr::Id { id } => *id != function_id && parameter_ids.contains(id),
        PcodeLiftedExpr::NamedArg { value, .. } | PcodeLiftedExpr::ByVal { value } => {
            pcode_simple_return_expr_allowed(value, function_id, parameter_ids, names)
        }
        PcodeLiftedExpr::Unary { op, expr } => {
            matches!(
                op,
                PcodeUnaryOp::Paren
                    | PcodeUnaryOp::Neg
                    | PcodeUnaryOp::FnLen
                    | PcodeUnaryOp::FnLenB
            ) && pcode_simple_return_expr_allowed(expr, function_id, parameter_ids, names)
        }
        PcodeLiftedExpr::Binary { op, left, right } => {
            matches!(
                op,
                PcodeBinaryOp::Add
                    | PcodeBinaryOp::Sub
                    | PcodeBinaryOp::Mul
                    | PcodeBinaryOp::Div
                    | PcodeBinaryOp::IDiv
                    | PcodeBinaryOp::Mod
                    | PcodeBinaryOp::Concat
                    | PcodeBinaryOp::And
                    | PcodeBinaryOp::Or
                    | PcodeBinaryOp::Xor
                    | PcodeBinaryOp::Eqv
                    | PcodeBinaryOp::Imp
            ) && pcode_simple_return_expr_allowed(left, function_id, parameter_ids, names)
                && pcode_simple_return_expr_allowed(right, function_id, parameter_ids, names)
        }
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            let Some(callee) = names.identifier(*id).or_else(|| names.member(*id)) else {
                return false;
            };
            pcode_simple_return_call_allowed(callee, args, function_id, parameter_ids, names)
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => {
            pcode_simple_return_call_allowed(name, args, function_id, parameter_ids, names)
        }
        _ => false,
    }
}

pub(crate) fn pcode_simple_return_call_allowed(
    callee: &str,
    args: &[PcodeLiftedExpr],
    function_id: u16,
    parameter_ids: &[u16],
    names: &PcodeNameMap,
) -> bool {
    let normalized = normalize_pcode_runtime_call_name(callee);
    let current_function =
        normalize_pcode_runtime_call_name(render_identifier(function_id, names).as_str());
    let deterministic_intrinsic = matches!(
        normalized.as_str(),
        "len"
            | "left"
            | "right"
            | "mid"
            | "chr"
            | "chrw"
            | "asc"
            | "ascw"
            | "val"
            | "cstr"
            | "cint"
            | "clng"
            | "cdbl"
            | "csng"
            | "ccur"
            | "cbool"
            | "trim"
            | "ltrim"
            | "rtrim"
            | "ucase"
            | "lcase"
            | "strreverse"
            | "replace"
            | "instr"
            | "instrrev"
            | "isnumeric"
    );
    (deterministic_intrinsic || normalized != current_function)
        && args
            .iter()
            .all(|arg| pcode_simple_return_expr_allowed(arg, function_id, parameter_ids, names))
}
