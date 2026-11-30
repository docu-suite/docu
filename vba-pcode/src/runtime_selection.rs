use std::collections::{BTreeMap, BTreeSet};

use crate::PcodeProjectScope;
use crate::host_api::{normalize_pcode_runtime_call_name, rendered_pcode_call_callee};
use crate::input::{PcodeOwnedProcedureContext, PcodeProcedureContext};
use crate::runtime_branches::BranchStates;
use crate::runtime_model::{
    PcodeEmulationFlow, PcodeReplayPlan, PcodeReplayStep, PcodeRuntimeOperation,
    PcodeRuntimeOperationKind, PcodeRuntimeScalar, PcodeRuntimeSelection,
};

pub fn select_pcode_runtime_operations_for_entrypoints(
    operations: &[PcodeRuntimeOperation],
    entrypoints: &[String],
) -> Vec<PcodeRuntimeOperation> {
    if entrypoints.is_empty() {
        return operations.to_vec();
    }
    select_pcode_runtime_operations_for_flow(operations, entrypoints).operations
}

pub fn select_pcode_runtime_operations_for_flow(
    operations: &[PcodeRuntimeOperation],
    entrypoints: &[String],
) -> PcodeRuntimeSelection {
    plan_pcode_runtime_for_flow(operations, entrypoints).into_selection()
}

pub fn plan_pcode_runtime_for_flow(
    operations: &[PcodeRuntimeOperation],
    entrypoints: &[String],
) -> PcodeReplayPlan {
    plan_pcode_runtime_in_scope(operations, entrypoints, &PcodeProjectScope::default())
}

pub fn plan_pcode_runtime_in_scope(
    operations: &[PcodeRuntimeOperation],
    entrypoints: &[String],
    scope: &PcodeProjectScope,
) -> PcodeReplayPlan {
    let operations_by_procedure = pcode_operations_by_procedure(operations);
    if !entrypoints.is_empty() {
        let entrypoint_keys = pcode_runtime_entrypoint_keys(entrypoints, &operations_by_procedure);
        if entrypoint_keys.is_empty() {
            return PcodeReplayPlan {
                paths: Vec::new(),
                flow: PcodeEmulationFlow::no_entrypoint(),
            };
        }
        return PcodeReplayPlan {
            paths: paths_from_keys(&entrypoint_keys, &operations_by_procedure, scope),
            flow: PcodeEmulationFlow::exact(render_pcode_entrypoint_keys(
                &entrypoint_keys,
                &operations_by_procedure,
            )),
        };
    }

    let auto_entrypoint_keys = match &scope.auto_entrypoints {
        Some(names) => pcode_runtime_entrypoint_keys(names, &operations_by_procedure),
        None => pcode_standard_auto_entrypoint_keys(&operations_by_procedure),
    };
    if !auto_entrypoint_keys.is_empty() {
        return PcodeReplayPlan {
            paths: paths_from_keys(&auto_entrypoint_keys, &operations_by_procedure, scope),
            flow: PcodeEmulationFlow::exact(render_pcode_entrypoint_keys(
                &auto_entrypoint_keys,
                &operations_by_procedure,
            )),
        };
    }

    let inferred_keys = pcode_call_graph_entrypoint_keys(&operations_by_procedure);
    if !inferred_keys.is_empty() {
        return PcodeReplayPlan {
            paths: paths_from_keys(&inferred_keys, &operations_by_procedure, scope),
            flow: PcodeEmulationFlow::call_graph(render_pcode_entrypoint_keys(
                &inferred_keys,
                &operations_by_procedure,
            )),
        };
    }

    if operations.is_empty() {
        PcodeReplayPlan {
            paths: Vec::new(),
            flow: PcodeEmulationFlow::no_entrypoint(),
        }
    } else {
        PcodeReplayPlan {
            paths: operations
                .chunk_by(|a, b| a.module == b.module && a.procedure == b.procedure)
                .map(|group| {
                    group
                        .iter()
                        .cloned()
                        .map(PcodeReplayStep::Operation)
                        .collect()
                })
                .collect(),
            flow: PcodeEmulationFlow::preview(render_pcode_entrypoint_keys(
                &operations_by_procedure.keys().cloned().collect::<Vec<_>>(),
                &operations_by_procedure,
            )),
        }
    }
}

/// Bind remaining unqualified calls to unique, visible procedures in the same project.
pub fn bind_pcode_project_calls(
    operations: &mut [PcodeRuntimeOperation],
    exports: &[(&str, PcodeOwnedProcedureContext)],
) {
    let mut targets = BTreeMap::<_, Vec<_>>::new();
    for operation in operations.iter() {
        if let Some(name) = &operation.procedure {
            targets
                .entry(normalize_pcode_runtime_call_name(name))
                .or_default();
        }
    }
    for (module, procedure) in exports {
        targets
            .entry(normalize_pcode_runtime_call_name(&procedure.name))
            .or_default()
            .push((*module, procedure));
    }
    for operation in operations {
        let (text, local_target) = match &operation.kind {
            PcodeRuntimeOperationKind::CallEvaluation { text } => (text, None),
            PcodeRuntimeOperationKind::LocalProcedureCall {
                text,
                target_procedure,
                ..
            } => (text, Some(target_procedure)),
            _ => continue,
        };
        let Some(callee) = rendered_pcode_call_callee(text) else {
            continue;
        };
        let name = normalize_pcode_runtime_call_name(callee);
        let Some(candidates) = targets.get(&name) else {
            continue;
        };
        // Exact local names win. A local auto-macro alias is only a fallback
        // when the project has no visible declaration with the actual spelling.
        if local_target.is_some_and(|local| {
            normalize_pcode_runtime_call_name(local) == name || candidates.is_empty()
        }) {
            continue;
        }
        let [(module, procedure)] = candidates.as_slice() else {
            operation.kind =
                PcodeRuntimeOperationKind::UnresolvedProcedureCall { text: text.clone() };
            continue;
        };
        let Some(arguments) = rendered_pcode_call_args(text) else {
            continue;
        };
        operation.kind = PcodeRuntimeOperationKind::LocalProcedureCall {
            text: text.clone(),
            target_module: (*module).to_string(),
            target_procedure: procedure.name.clone(),
            arguments,
            references: Vec::new(),
            target_parameters: procedure
                .parameters
                .iter()
                .map(|p| p.name.clone())
                .collect(),
        };
    }
}

pub(crate) fn annotate_pcode_local_procedure_calls(
    module_name: &str,
    operations: Vec<PcodeRuntimeOperation>,
    procedure_contexts: &[PcodeProcedureContext<'_>],
) -> Vec<PcodeRuntimeOperation> {
    let mut local_procedures = BTreeMap::new();
    for procedure in procedure_contexts {
        local_procedures.insert(normalize_pcode_runtime_call_name(procedure.name), procedure);
    }
    if local_procedures.is_empty() {
        return operations;
    }
    operations
        .into_iter()
        .map(|mut operation| {
            let PcodeRuntimeOperationKind::CallEvaluation { text } = &operation.kind else {
                return operation;
            };
            let Some(callee) = rendered_pcode_call_callee(text) else {
                return operation;
            };
            let Some(target_context) = pcode_local_procedure_lookup_keys(callee)
                .iter()
                .find_map(|key| local_procedures.get(key))
            else {
                return operation;
            };
            operation.kind = PcodeRuntimeOperationKind::LocalProcedureCall {
                text: text.clone(),
                target_module: module_name.to_string(),
                target_procedure: target_context.name.to_string(),
                arguments: rendered_pcode_call_args(text).unwrap_or_default(),
                references: Vec::new(),
                target_parameters: target_context
                    .parameters
                    .iter()
                    .map(|parameter| parameter.name.to_string())
                    .collect(),
            };
            operation
        })
        .collect()
}

pub(crate) fn rendered_pcode_call_args(text: &str) -> Option<Vec<String>> {
    let (_callee, args) = text.split_once('(')?;
    let args = args.strip_suffix(')')?;
    split_rendered_pcode_args(args)
}

pub(crate) fn split_rendered_pcode_args(args: &str) -> Option<Vec<String>> {
    if args.trim().is_empty() {
        return Some(Vec::new());
    }
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut chars = args.chars().peekable();
    let mut in_string = false;
    let mut depth = 0usize;
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                current.push(ch);
                if in_string && chars.peek() == Some(&'"') {
                    current.push(chars.next()?);
                } else {
                    in_string = !in_string;
                }
            }
            '(' if !in_string => {
                depth += 1;
                current.push(ch);
            }
            ')' if !in_string => {
                if depth == 0 {
                    return None;
                }
                depth -= 1;
                current.push(ch);
            }
            ',' if !in_string && depth == 0 => {
                parts.push(current.trim().to_string());
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    if in_string || depth != 0 {
        return None;
    }
    parts.push(current.trim().to_string());
    Some(parts)
}

fn pcode_local_call_parameter_binding_operations(
    call: &PcodeRuntimeOperation,
    target_module: &str,
    target_procedure: &str,
    arguments: &[String],
    target_parameters: &[String],
    caller_state: &BTreeMap<String, PcodeRuntimeKnownValue>,
) -> (Vec<PcodeRuntimeOperation>, Vec<(String, String)>) {
    let mut bindings = Vec::new();
    let mut inputs = Vec::new();
    for (argument, parameter) in arguments.iter().zip(target_parameters) {
        if let Some(kind) = pcode_runtime_literal_binding(parameter, argument)
            .or_else(|| pcode_runtime_state_binding(parameter, argument, caller_state))
        {
            bindings.push(PcodeRuntimeOperation {
                module: target_module.to_string(),
                line: call.line,
                procedure: Some(target_procedure.to_string()),
                kind,
            });
        } else {
            inputs.push((argument.trim().to_owned(), parameter.clone()));
        }
    }
    (bindings, inputs)
}

#[derive(Clone, Debug, PartialEq)]
enum PcodeRuntimeKnownValue {
    String(String),
    Bytes(Vec<u8>),
    Scalar(PcodeRuntimeScalar),
    Object(String),
    ObjectFromCall { object_type: String, source: String },
}

impl PcodeRuntimeKnownValue {
    fn bind_to_parameter(&self, name: &str) -> PcodeRuntimeOperationKind {
        match self {
            Self::String(value) => PcodeRuntimeOperationKind::SetString {
                name: name.to_string(),
                value: value.clone(),
            },
            Self::Bytes(bytes) => PcodeRuntimeOperationKind::SetBytes {
                name: name.to_string(),
                bytes: bytes.clone(),
            },
            Self::Scalar(value) => PcodeRuntimeOperationKind::SetScalar {
                name: name.to_string(),
                value: value.clone(),
            },
            Self::Object(prog_id) => PcodeRuntimeOperationKind::SetObject {
                name: name.to_string(),
                prog_id: prog_id.clone(),
            },
            Self::ObjectFromCall {
                object_type,
                source,
            } => PcodeRuntimeOperationKind::SetObjectFromCall {
                name: name.to_string(),
                object_type: object_type.clone(),
                source: source.clone(),
            },
        }
    }
}

fn pcode_runtime_state_binding(
    parameter: &str,
    argument: &str,
    caller_state: &BTreeMap<String, PcodeRuntimeKnownValue>,
) -> Option<PcodeRuntimeOperationKind> {
    let key = pcode_runtime_argument_lookup_key(argument)?;
    caller_state
        .get(&key)
        .map(|value| value.bind_to_parameter(parameter))
}

pub(crate) fn pcode_runtime_argument_lookup_key(argument: &str) -> Option<String> {
    let mut text = argument.trim();
    loop {
        let Some(inner) = pcode_strip_balanced_outer_parentheses(text) else {
            break;
        };
        text = inner.trim();
    }
    if text.is_empty() || text.starts_with('"') || text.contains(',') {
        return None;
    }
    Some(normalize_pcode_runtime_call_name(text))
}

pub(crate) fn pcode_strip_balanced_outer_parentheses(text: &str) -> Option<&str> {
    let inner = text.strip_prefix('(')?.strip_suffix(')')?;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut chars = text.chars().peekable();
    let mut index = 0usize;
    while let Some(ch) = chars.next() {
        let len = ch.len_utf8();
        match ch {
            '"' => {
                if in_string && chars.peek() == Some(&'"') {
                    let escaped = chars.next()?;
                    index += len + escaped.len_utf8();
                    continue;
                }
                in_string = !in_string;
            }
            '(' if !in_string => depth += 1,
            ')' if !in_string => {
                depth = depth.checked_sub(1)?;
                if depth == 0 && index + len < text.len() {
                    return None;
                }
            }
            _ => {}
        }
        index += len;
    }
    (!in_string && depth == 0).then_some(inner)
}

pub(crate) fn pcode_runtime_literal_binding(
    name: &str,
    argument: &str,
) -> Option<PcodeRuntimeOperationKind> {
    if let Some(value) = unquote_pcode_rendered_string(argument) {
        return Some(PcodeRuntimeOperationKind::SetString {
            name: name.to_string(),
            value,
        });
    }
    if argument.eq_ignore_ascii_case("true") {
        return Some(PcodeRuntimeOperationKind::SetScalar {
            name: name.to_string(),
            value: PcodeRuntimeScalar::Boolean(true),
        });
    }
    if argument.eq_ignore_ascii_case("false") {
        return Some(PcodeRuntimeOperationKind::SetScalar {
            name: name.to_string(),
            value: PcodeRuntimeScalar::Boolean(false),
        });
    }
    let value = argument.parse::<f64>().ok()?;
    Some(PcodeRuntimeOperationKind::SetScalar {
        name: name.to_string(),
        value: PcodeRuntimeScalar::Number(value),
    })
}

pub(crate) fn unquote_pcode_rendered_string(argument: &str) -> Option<String> {
    let text = argument.trim();
    let inner = text.strip_prefix('"')?.strip_suffix('"')?;
    let mut output = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if chars.next() == Some('"') => output.push('"'),
            '"' => return None,
            '\\' => match chars.next()? {
                c @ ('\\' | '"' | '\'') => output.push(c),
                'n' => output.push('\n'),
                't' => output.push('\t'),
                'r' => output.push('\r'),
                '0' => output.push('\0'),
                'u' if chars.next() == Some('{') => {
                    let mut digits = String::new();
                    loop {
                        let c = chars.next()?;
                        if c == '}' {
                            break;
                        }
                        if !c.is_ascii_hexdigit() || digits.len() == 6 {
                            return None;
                        }
                        digits.push(c);
                    }
                    output.push(char::from_u32(u32::from_str_radix(&digits, 16).ok()?)?);
                }
                _ => return None,
            },
            c => output.push(c),
        }
    }
    Some(output)
}

pub(crate) fn pcode_local_procedure_lookup_keys(name: &str) -> Vec<String> {
    let normalized = normalize_pcode_runtime_call_name(name);
    let mut keys = vec![normalized.clone()];
    // Microsoft Office supports legacy auto macros such as Word/Excel
    // `AutoOpen` and add-in-style `Auto_Open`; p-code samples can compile a
    // call through the sibling spelling even when source recovery only exposes
    // one spelling. Keep this as an explicit auto-macro alias list rather than
    // making all underscores insignificant.
    // Reference: https://learn.microsoft.com/en-us/office/vba/powerpoint/concepts/auto-macros
    let aliases = match normalized.as_str() {
        "autoopen" => &["auto_open"][..],
        "auto_open" => &["autoopen"][..],
        "autoclose" => &["auto_close"][..],
        "auto_close" => &["autoclose"][..],
        _ => &[][..],
    };
    for alias in aliases {
        keys.push((*alias).to_string());
    }
    keys
}

pub(crate) fn pcode_runtime_entrypoint_keys(
    entrypoints: &[String],
    operations_by_procedure: &BTreeMap<(String, String), Vec<PcodeRuntimeOperation>>,
) -> Vec<(String, String)> {
    let mut selected = Vec::new();
    let mut seen = BTreeSet::new();
    for entrypoint in entrypoints {
        let normalized = pcode_runtime_entrypoint_name(entrypoint);
        let parts = normalized
            .split(['.', ':', '!'])
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>();
        let matches = operations_by_procedure
            .keys()
            .filter(|(module, procedure)| match parts.as_slice() {
                [procedure_name] => procedure == procedure_name,
                [module_name, procedure_name] => {
                    module == module_name && procedure == procedure_name
                }
                _ => procedure == &normalized,
            })
            .cloned()
            .collect::<Vec<_>>();
        for key in matches {
            if seen.insert(key.clone()) {
                selected.push(key);
            }
        }
    }
    selected
}

pub(crate) fn pcode_standard_auto_entrypoint_keys(
    operations_by_procedure: &BTreeMap<(String, String), Vec<PcodeRuntimeOperation>>,
) -> Vec<(String, String)> {
    pcode_runtime_entrypoint_keys(
        &[
            "AutoOpen".to_string(),
            "Auto_Open".to_string(),
            "Document_Open".to_string(),
            "Workbook_Open".to_string(),
            "AutoExec".to_string(),
        ],
        operations_by_procedure,
    )
}

pub(crate) fn pcode_operations_by_procedure(
    operations: &[PcodeRuntimeOperation],
) -> BTreeMap<(String, String), Vec<PcodeRuntimeOperation>> {
    let mut operations_by_procedure =
        BTreeMap::<(String, String), Vec<PcodeRuntimeOperation>>::new();
    for operation in operations {
        let Some(procedure) = operation.procedure.as_deref() else {
            continue;
        };
        operations_by_procedure
            .entry((
                normalize_pcode_runtime_call_name(&operation.module),
                normalize_pcode_runtime_call_name(procedure),
            ))
            .or_default()
            .push(operation.clone());
    }
    operations_by_procedure
}

type ProcedureKey = (String, String);
type ProcedureOperations = BTreeMap<ProcedureKey, Vec<PcodeRuntimeOperation>>;

fn paths_from_keys(
    keys: &[ProcedureKey],
    procedures: &ProcedureOperations,
    scope: &PcodeProjectScope,
) -> Vec<Vec<PcodeReplayStep>> {
    keys.iter()
        .filter_map(|key| procedure_body(key, procedures, &mut Vec::new(), Vec::new(), scope))
        .collect()
}

pub(crate) fn pcode_call_graph_entrypoint_keys(
    operations_by_procedure: &BTreeMap<(String, String), Vec<PcodeRuntimeOperation>>,
) -> Vec<(String, String)> {
    let mut edges = BTreeMap::<(String, String), BTreeSet<(String, String)>>::new();
    let mut incoming = BTreeMap::<(String, String), usize>::new();
    let mut host_surface = BTreeSet::<(String, String)>::new();

    for (key, operations) in operations_by_procedure {
        for operation in operations {
            match &operation.kind {
                PcodeRuntimeOperationKind::FunctionValue {
                    target_module,
                    target_procedure,
                    ..
                }
                | PcodeRuntimeOperationKind::LocalProcedureCall {
                    target_module,
                    target_procedure,
                    ..
                } => {
                    let target_key = (
                        normalize_pcode_runtime_call_name(target_module),
                        normalize_pcode_runtime_call_name(target_procedure),
                    );
                    if operations_by_procedure.contains_key(&target_key)
                        && edges
                            .entry(key.clone())
                            .or_default()
                            .insert(target_key.clone())
                    {
                        *incoming.entry(target_key).or_default() += 1;
                    }
                }
                PcodeRuntimeOperationKind::HostAction { .. } => {
                    host_surface.insert(key.clone());
                }
                PcodeRuntimeOperationKind::CallEvaluation { text } => {
                    for target_key in
                        pcode_runtime_rendered_zero_arg_call_targets(text, operations_by_procedure)
                    {
                        if operations_by_procedure.contains_key(&target_key)
                            && edges
                                .entry(key.clone())
                                .or_default()
                                .insert(target_key.clone())
                        {
                            *incoming.entry(target_key).or_default() += 1;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    operations_by_procedure
        .keys()
        .filter(|key| {
            incoming.get(*key).copied().unwrap_or_default() == 0
                && pcode_key_reaches_host_surface(key, &edges, &host_surface)
        })
        .cloned()
        .collect()
}

pub(crate) fn pcode_key_reaches_host_surface(
    key: &(String, String),
    edges: &BTreeMap<(String, String), BTreeSet<(String, String)>>,
    host_surface: &BTreeSet<(String, String)>,
) -> bool {
    let mut stack = vec![key.clone()];
    let mut seen = BTreeSet::new();
    while let Some(current) = stack.pop() {
        if !seen.insert(current.clone()) {
            continue;
        }
        if host_surface.contains(&current) {
            return true;
        }
        if let Some(callees) = edges.get(&current) {
            stack.extend(callees.iter().cloned());
        }
    }
    false
}

pub(crate) fn render_pcode_entrypoint_keys(
    keys: &[(String, String)],
    operations_by_procedure: &BTreeMap<(String, String), Vec<PcodeRuntimeOperation>>,
) -> Vec<String> {
    keys.iter()
        .map(|key @ (module, procedure)| {
            operations_by_procedure
                .get(key)
                .and_then(|operations| operations.first())
                .and_then(|operation| {
                    operation
                        .procedure
                        .as_ref()
                        .map(|procedure| format!("{}::{procedure}", operation.module))
                })
                .unwrap_or_else(|| format!("{module}::{procedure}"))
        })
        .collect()
}

pub(crate) fn pcode_runtime_entrypoint_name(entrypoint: &str) -> String {
    normalize_pcode_runtime_call_name(
        entrypoint
            .trim()
            .trim_matches('"')
            .trim_matches('\'')
            .trim_end_matches("()"),
    )
}

fn procedure_body(
    key: &ProcedureKey,
    procedures: &ProcedureOperations,
    active_stack: &mut Vec<ProcedureKey>,
    bindings: Vec<PcodeRuntimeOperation>,
    scope: &PcodeProjectScope,
) -> Option<Vec<PcodeReplayStep>> {
    const MAX_PCODE_LOCAL_CALL_DEPTH: usize = 16;
    let operations = procedures.get(key)?;
    if active_stack.len() >= MAX_PCODE_LOCAL_CALL_DEPTH || active_stack.contains(key) {
        return None;
    }
    active_stack.push(key.clone());
    let mut local_state = BTreeMap::new();
    let mut body = Vec::new();
    let globals = scope.globals(&key.0, &key.1);
    if !globals.is_empty() {
        body.push(PcodeReplayStep::Globals(globals));
    }
    for binding in bindings {
        pcode_update_runtime_known_values(&mut local_state, &binding);
        body.push(PcodeReplayStep::Operation(binding));
    }
    let mut branch_states = BranchStates::default();
    for operation in operations {
        branch_states.advance(operation.line, &mut local_state, |state, other| {
            state.retain(|k, v| other.get(k) == Some(v))
        });
        if let PcodeRuntimeOperationKind::Branch { alternate, end, .. } = operation.kind {
            branch_states.enter(alternate, end, &local_state);
        }
        let function = matches!(
            operation.kind,
            PcodeRuntimeOperationKind::FunctionValue { .. }
        );
        if !function {
            body.push(PcodeReplayStep::Operation(operation.clone()));
        }
        let written = match &operation.kind {
            PcodeRuntimeOperationKind::SetString { name, .. }
            | PcodeRuntimeOperationKind::SetScalar { name, .. }
            | PcodeRuntimeOperationKind::SetBytes { name, .. }
            | PcodeRuntimeOperationKind::SetStringExpression { name, .. }
            | PcodeRuntimeOperationKind::UnresolvedValue { name, .. }
            | PcodeRuntimeOperationKind::InvalidateValue { name }
            | PcodeRuntimeOperationKind::SetObject { name, .. }
            | PcodeRuntimeOperationKind::SetObjectFromCall { name, .. } => Some(name),
            _ => None,
        };
        if let Some(name) = written {
            for (peer, _) in scope.alias_peers(&key.0, &key.1, name) {
                local_state.remove(&peer.to_ascii_lowercase());
            }
        }
        pcode_update_runtime_known_values(&mut local_state, operation);
        match &operation.kind {
            PcodeRuntimeOperationKind::LocalProcedureCall {
                target_module,
                target_procedure,
                arguments,
                target_parameters,
                references,
                ..
            }
            | PcodeRuntimeOperationKind::FunctionValue {
                target_module,
                target_procedure,
                arguments,
                target_parameters,
                references,
                ..
            } => {
                let (mut bindings, mut inputs) = pcode_local_call_parameter_binding_operations(
                    operation,
                    target_module,
                    target_procedure,
                    arguments,
                    target_parameters,
                    &local_state,
                );
                let target = (
                    normalize_pcode_runtime_call_name(target_module),
                    normalize_pcode_runtime_call_name(target_procedure),
                );
                let globals = scope.globals(&key.0, &key.1);
                if !references.is_empty() || !globals.is_empty() {
                    // Values in writable slots come from this invocation, never a preview of the caller.
                    for (source, param) in references {
                        local_state.remove(&source.to_ascii_lowercase());
                        for (peer, _) in scope.alias_peers(&key.0, &key.1, source) {
                            local_state.remove(&peer.to_ascii_lowercase());
                        }
                        bindings.retain(|op| match &op.kind {
                            PcodeRuntimeOperationKind::SetScalar { name, .. }
                            | PcodeRuntimeOperationKind::SetBytes { name, .. }
                            | PcodeRuntimeOperationKind::SetString { name, .. }
                            | PcodeRuntimeOperationKind::SetObject { name, .. }
                            | PcodeRuntimeOperationKind::SetObjectFromCall { name, .. } => {
                                !name.eq_ignore_ascii_case(param)
                            }
                            _ => true,
                        });
                        inputs.retain(|(_, p)| !p.eq_ignore_ascii_case(param));
                        bindings.push(PcodeRuntimeOperation {
                            module: target_module.clone(),
                            procedure: Some(target_procedure.clone()),
                            line: operation.line,
                            kind: PcodeRuntimeOperationKind::BindObjectReference {
                                name: param.clone(),
                            },
                        });
                    }
                    for (global, _) in globals {
                        for (peer, _) in scope.alias_peers(&key.0, &key.1, &global) {
                            local_state.remove(&peer.to_ascii_lowercase());
                        }
                        local_state.remove(&global);
                    }
                }
                if let Some(steps) =
                    procedure_body(&target, procedures, active_stack, bindings, scope)
                {
                    body.push(PcodeReplayStep::Call {
                        line: operation.line,
                        steps,
                        inputs,
                        references: references.clone(),
                        result: match &operation.kind {
                            PcodeRuntimeOperationKind::FunctionValue { text, .. }
                                if text.eq_ignore_ascii_case(target_procedure)
                                    || rendered_pcode_call_callee(text).is_some_and(|n| {
                                        n.eq_ignore_ascii_case(target_procedure)
                                    }) =>
                            {
                                Some((target_procedure.clone(), text.clone()))
                            }
                            _ => None,
                        },
                    });
                }
            }
            PcodeRuntimeOperationKind::CallEvaluation { text } => {
                for target in pcode_runtime_rendered_zero_arg_call_targets(text, procedures) {
                    if let Some(steps) =
                        procedure_body(&target, procedures, active_stack, Vec::new(), scope)
                    {
                        body.push(PcodeReplayStep::Call {
                            line: operation.line,
                            steps,
                            inputs: Vec::new(),
                            references: Vec::new(),
                            result: None,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    active_stack.pop();
    Some(body)
}

pub(crate) fn pcode_runtime_rendered_zero_arg_call_targets(
    text: &str,
    operations_by_procedure: &BTreeMap<(String, String), Vec<PcodeRuntimeOperation>>,
) -> Vec<(String, String)> {
    let Some(callee) = rendered_pcode_call_callee(text) else {
        return Vec::new();
    };
    if rendered_pcode_call_args(text).is_none_or(|args| !args.is_empty()) {
        return Vec::new();
    }
    let normalized = normalize_pcode_runtime_call_name(callee);
    operations_by_procedure
        .keys()
        .filter(|(_, procedure)| procedure == &normalized)
        .cloned()
        .collect()
}

fn pcode_update_runtime_known_values(
    state: &mut BTreeMap<String, PcodeRuntimeKnownValue>,
    operation: &PcodeRuntimeOperation,
) {
    match &operation.kind {
        PcodeRuntimeOperationKind::SetString { name, value } => {
            state.insert(
                normalize_pcode_runtime_call_name(name),
                PcodeRuntimeKnownValue::String(value.clone()),
            );
        }
        PcodeRuntimeOperationKind::SetStringExpression { name, .. } => {
            state.remove(&normalize_pcode_runtime_call_name(name));
        }
        PcodeRuntimeOperationKind::SetBytes { name, bytes } => {
            state.insert(
                normalize_pcode_runtime_call_name(name),
                PcodeRuntimeKnownValue::Bytes(bytes.clone()),
            );
        }
        PcodeRuntimeOperationKind::SetScalar { name, value } => {
            state.insert(
                normalize_pcode_runtime_call_name(name),
                PcodeRuntimeKnownValue::Scalar(value.clone()),
            );
        }
        PcodeRuntimeOperationKind::SetObject { name, prog_id } => {
            state.insert(
                normalize_pcode_runtime_call_name(name),
                PcodeRuntimeKnownValue::Object(prog_id.clone()),
            );
        }
        PcodeRuntimeOperationKind::SetObjectFromCall {
            name,
            object_type,
            source,
        } => {
            state.insert(
                normalize_pcode_runtime_call_name(name),
                PcodeRuntimeKnownValue::ObjectFromCall {
                    object_type: object_type.clone(),
                    source: source.clone(),
                },
            );
        }
        PcodeRuntimeOperationKind::InvalidateValue { name }
        | PcodeRuntimeOperationKind::UnresolvedValue { name, .. } => {
            state.remove(&normalize_pcode_runtime_call_name(name));
        }
        _ => {}
    }
}
