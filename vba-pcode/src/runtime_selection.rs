use std::collections::{BTreeMap, BTreeSet};

use crate::host_api::{normalize_pcode_runtime_call_name, rendered_pcode_call_callee};
use crate::input::PcodeProcedureContext;
use crate::runtime_model::{
    PcodeEmulationFlow, PcodeRuntimeOperation, PcodeRuntimeOperationKind, PcodeRuntimeScalar,
    PcodeRuntimeSelection,
};
pub fn select_pcode_runtime_operations_for_entrypoints(
    operations: &[PcodeRuntimeOperation],
    entrypoints: &[String],
) -> Vec<PcodeRuntimeOperation> {
    if entrypoints.is_empty() {
        return operations.to_vec();
    }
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

    let mut selected = Vec::new();
    let entrypoint_keys = pcode_runtime_entrypoint_keys(entrypoints, &operations_by_procedure);
    let mut active_stack = Vec::<(String, String)>::new();
    let initial_state = BTreeMap::new();
    for key in entrypoint_keys {
        append_pcode_runtime_procedure_operations(
            &key,
            &operations_by_procedure,
            &mut selected,
            &mut active_stack,
            &initial_state,
            0,
        );
    }
    selected
}

pub fn select_pcode_runtime_operations_for_flow(
    operations: &[PcodeRuntimeOperation],
    entrypoints: &[String],
) -> PcodeRuntimeSelection {
    let operations_by_procedure = pcode_operations_by_procedure(operations);
    if !entrypoints.is_empty() {
        let entrypoint_keys = pcode_runtime_entrypoint_keys(entrypoints, &operations_by_procedure);
        if entrypoint_keys.is_empty() {
            return PcodeRuntimeSelection {
                operations: Vec::new(),
                flow: PcodeEmulationFlow::no_entrypoint(),
            };
        }
        return PcodeRuntimeSelection {
            operations: select_pcode_runtime_operations_from_keys(
                &entrypoint_keys,
                &operations_by_procedure,
            ),
            flow: PcodeEmulationFlow::exact(render_pcode_entrypoint_keys(
                &entrypoint_keys,
                &operations_by_procedure,
            )),
        };
    }

    let auto_entrypoint_keys = pcode_standard_auto_entrypoint_keys(&operations_by_procedure);
    if !auto_entrypoint_keys.is_empty() {
        return PcodeRuntimeSelection {
            operations: select_pcode_runtime_operations_from_keys(
                &auto_entrypoint_keys,
                &operations_by_procedure,
            ),
            flow: PcodeEmulationFlow::exact(render_pcode_entrypoint_keys(
                &auto_entrypoint_keys,
                &operations_by_procedure,
            )),
        };
    }

    let inferred_keys = pcode_call_graph_entrypoint_keys(&operations_by_procedure);
    if !inferred_keys.is_empty() {
        return PcodeRuntimeSelection {
            operations: select_pcode_runtime_operations_from_keys(
                &inferred_keys,
                &operations_by_procedure,
            ),
            flow: PcodeEmulationFlow::call_graph(render_pcode_entrypoint_keys(
                &inferred_keys,
                &operations_by_procedure,
            )),
        };
    }

    if operations.is_empty() {
        PcodeRuntimeSelection {
            operations: Vec::new(),
            flow: PcodeEmulationFlow::no_entrypoint(),
        }
    } else {
        PcodeRuntimeSelection {
            operations: operations.to_vec(),
            flow: PcodeEmulationFlow::preview(render_pcode_entrypoint_keys(
                &operations_by_procedure.keys().cloned().collect::<Vec<_>>(),
                &operations_by_procedure,
            )),
        }
    }
}

pub(crate) fn annotate_pcode_local_procedure_calls(
    module_name: &str,
    operations: Vec<PcodeRuntimeOperation>,
    procedure_contexts: &[PcodeProcedureContext<'_>],
) -> Vec<PcodeRuntimeOperation> {
    let mut local_procedures = BTreeMap::new();
    for procedure in procedure_contexts {
        for key in pcode_local_procedure_lookup_keys(procedure.name) {
            local_procedures.insert(key, procedure);
        }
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
) -> Vec<PcodeRuntimeOperation> {
    arguments
        .iter()
        .zip(target_parameters)
        .filter_map(|(argument, parameter)| {
            let kind = pcode_runtime_literal_binding(parameter, argument)
                .or_else(|| pcode_runtime_state_binding(parameter, argument, caller_state))?;
            Some(PcodeRuntimeOperation {
                module: target_module.to_string(),
                line: call.line,
                procedure: Some(target_procedure.to_string()),
                kind,
            })
        })
        .collect()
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
        if ch == '"' && chars.peek() == Some(&'"') {
            output.push(chars.next()?);
        } else {
            output.push(ch);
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

pub(crate) fn select_pcode_runtime_operations_from_keys(
    keys: &[(String, String)],
    operations_by_procedure: &BTreeMap<(String, String), Vec<PcodeRuntimeOperation>>,
) -> Vec<PcodeRuntimeOperation> {
    let mut selected = Vec::new();
    let mut active_stack = Vec::<(String, String)>::new();
    let initial_state = BTreeMap::new();
    for key in keys {
        append_pcode_runtime_procedure_operations(
            key,
            operations_by_procedure,
            &mut selected,
            &mut active_stack,
            &initial_state,
            0,
        );
    }
    selected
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
                PcodeRuntimeOperationKind::LocalProcedureCall {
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
                    for target_key in
                        pcode_runtime_operation_value_targets(operation, operations_by_procedure)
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

fn append_pcode_runtime_procedure_operations(
    key: &(String, String),
    operations_by_procedure: &BTreeMap<(String, String), Vec<PcodeRuntimeOperation>>,
    selected: &mut Vec<PcodeRuntimeOperation>,
    active_stack: &mut Vec<(String, String)>,
    inherited_state: &BTreeMap<String, PcodeRuntimeKnownValue>,
    depth: usize,
) {
    const MAX_PCODE_LOCAL_CALL_DEPTH: usize = 16;
    let Some(operations) = operations_by_procedure.get(key) else {
        return;
    };
    if depth >= MAX_PCODE_LOCAL_CALL_DEPTH || active_stack.contains(key) {
        return;
    }
    active_stack.push(key.clone());
    let mut local_state = inherited_state.clone();
    for operation in operations {
        for target_key in pcode_runtime_operation_value_targets(operation, operations_by_procedure)
        {
            append_pcode_runtime_procedure_operations(
                &target_key,
                operations_by_procedure,
                selected,
                active_stack,
                &BTreeMap::new(),
                depth + 1,
            );
        }
        selected.push(operation.clone());
        pcode_update_runtime_known_values(&mut local_state, operation);
        match &operation.kind {
            PcodeRuntimeOperationKind::LocalProcedureCall {
                target_module,
                target_procedure,
                arguments,
                target_parameters,
                ..
            } => {
                let bindings = pcode_local_call_parameter_binding_operations(
                    operation,
                    target_module,
                    target_procedure,
                    arguments,
                    target_parameters,
                    &local_state,
                );
                let mut child_state = BTreeMap::new();
                for binding in &bindings {
                    pcode_update_runtime_known_values(&mut child_state, binding);
                }
                selected.extend(bindings);
                let target_key = (
                    normalize_pcode_runtime_call_name(target_module),
                    normalize_pcode_runtime_call_name(target_procedure),
                );
                append_pcode_runtime_procedure_operations(
                    &target_key,
                    operations_by_procedure,
                    selected,
                    active_stack,
                    &child_state,
                    depth + 1,
                );
            }
            PcodeRuntimeOperationKind::CallEvaluation { text } => {
                for target_key in
                    pcode_runtime_rendered_zero_arg_call_targets(text, operations_by_procedure)
                {
                    append_pcode_runtime_procedure_operations(
                        &target_key,
                        operations_by_procedure,
                        selected,
                        active_stack,
                        &BTreeMap::new(),
                        depth + 1,
                    );
                }
            }
            _ => {}
        }
    }
    active_stack.pop();
}

pub(crate) fn pcode_runtime_operation_value_targets(
    operation: &PcodeRuntimeOperation,
    operations_by_procedure: &BTreeMap<(String, String), Vec<PcodeRuntimeOperation>>,
) -> Vec<(String, String)> {
    let text = match &operation.kind {
        PcodeRuntimeOperationKind::HostAction { text } => text,
        PcodeRuntimeOperationKind::SetStringExpression {
            name: _,
            expression: text,
        } => text,
        _ => return Vec::new(),
    };
    let direct_callee = rendered_pcode_call_callee(text)
        .map(normalize_pcode_runtime_call_name)
        .unwrap_or_default();
    pcode_rendered_identifier_tokens(text)
        .into_iter()
        .filter_map(|token| {
            let normalized = normalize_pcode_runtime_call_name(&token);
            if normalized == direct_callee {
                return None;
            }
            operations_by_procedure
                .keys()
                .find(|(_, procedure)| procedure == &normalized)
                .cloned()
        })
        .collect()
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

pub(crate) fn pcode_rendered_identifier_tokens(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    let mut in_string = false;
    while let Some(ch) = chars.next() {
        if ch == '"' {
            if in_string && chars.peek() == Some(&'"') {
                chars.next();
            } else {
                in_string = !in_string;
            }
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            continue;
        }
        if in_string {
            continue;
        }
        if ch == '_' || ch.is_ascii_alphabetic() || (!current.is_empty() && ch.is_ascii_digit()) {
            current.push(ch);
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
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
        PcodeRuntimeOperationKind::UnresolvedValue { name, .. } => {
            state.remove(&normalize_pcode_runtime_call_name(name));
        }
        _ => {}
    }
}
