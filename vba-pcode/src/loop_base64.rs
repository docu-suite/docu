use std::collections::{BTreeMap, BTreeSet};

use base64::Engine;

use crate::array_state::PcodeArrayStates;
use crate::control_flow::PcodeLoopRange;
use crate::host_api::normalize_pcode_runtime_call_name;
use crate::input::PcodeProcedureName;
use crate::model::{
    PcodeBinaryOp, PcodeLiftedExpr, PcodeLiftedLine, PcodeLiftedStatement, PcodeUnaryOp,
};
use crate::name_map::PcodeNameMap;
use crate::rendering::{render_identifier, render_lifted_expr_with_names};
use crate::runtime::push_pcode_runtime_operation;
use crate::runtime_model::{PcodeRuntimeOperation, PcodeRuntimeOperationKind, PcodeRuntimeScalar};
use crate::value_state::{
    PcodeStringState, evaluate_pcode_literal_number, pcode_identifier_token,
    pcode_runtime_call_expr_args, pcode_runtime_call_expr_callee, set_pcode_string_state,
};
use crate::{
    PCODE_SIMPLE_FOR_REPLAY_MAX_ITERATIONS, evaluate_pcode_string_expr, pcode_expr_identifier_id,
    render_pcode_preview_arg_for_member,
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn replay_pcode_aggregate_base64_write_loop(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    procedure: Option<PcodeProcedureName<'_>>,
    all_lines: &[PcodeLiftedLine],
    loop_range: &PcodeLoopRange,
    loop_variable_id: u16,
    operands: &[PcodeLiftedExpr],
    body_lines: &[&PcodeLiftedLine],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &mut PcodeArrayStates,
    emitted_byte_values: &mut BTreeMap<u16, Vec<u8>>,
    emitted_scalar_values: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> bool {
    let Some(source_id) = pcode_for_loop_len_source_id(operands, names) else {
        return false;
    };
    let Some(source) = string_states
        .get(&source_id)
        .map(|state| state.value.clone())
        .or_else(|| {
            pcode_static_string_value_by_identifier_before_line(
                all_lines,
                source_id,
                loop_range.start_line,
                names,
            )
        })
    else {
        return false;
    };
    if source.len() / 4 <= PCODE_SIMPLE_FOR_REPLAY_MAX_ITERATIONS {
        return false;
    }
    if !source
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'='))
    {
        return false;
    }
    let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(source.as_bytes()) else {
        return false;
    };
    let Some(write_file) = first_pcode_write_file_call(body_lines, names) else {
        return false;
    };
    let Some(buffer_arg) = write_file.args.get(1) else {
        return false;
    };
    let Some(buffer_id) = pcode_expr_identifier_id(buffer_arg) else {
        return false;
    };
    if !pcode_loop_body_proves_base64_write_buffer(
        body_lines,
        source_id,
        loop_variable_id,
        buffer_id,
        all_lines,
        loop_range.start_line,
        string_states,
        names,
    ) {
        return false;
    }

    let source_name = render_identifier(source_id, names);
    let bytes_name = format!("decoded_{}", pcode_identifier_token(&source_name));
    // special case: p-code byte loaders sometimes decode a proven base64 string
    // in a huge `For ... Step 4` loop and write each byte through `WriteFile`.
    // Replaying every iteration would obscure the payload; aggregate the proven
    // loop into one byte-sink operation while preserving exact bytes.
    // sha256: 0078fae36152dda270609a143aa492798288c232c43f9331dfea29251569cdfe
    push_pcode_runtime_operation(
        operations,
        module_name,
        loop_range.start_line,
        procedure,
        PcodeRuntimeOperationKind::SetBytes {
            name: bytes_name.clone(),
            bytes: decoded.clone(),
        },
    );
    let rendered_args = write_file
        .args
        .iter()
        .enumerate()
        .map(|(index, arg)| {
            if index == 1 {
                bytes_name.clone()
            } else if index == 2 {
                decoded.len().to_string()
            } else {
                render_pcode_preview_arg_for_member(
                    "WriteFile",
                    arg,
                    string_states,
                    scalar_states,
                    array_states,
                    &BTreeMap::new(),
                    names,
                )
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    push_pcode_runtime_operation(
        operations,
        module_name,
        write_file.line_index,
        procedure,
        PcodeRuntimeOperationKind::HostAction {
            text: format!("WriteFile({rendered_args})"),
        },
    );
    if let Some(target) = write_file.return_target {
        let value = PcodeRuntimeScalar::Number(1.0);
        scalar_states.insert(target, value.clone());
        array_states.remove(&target);
        if emitted_scalar_values.get(&target) != Some(&value) {
            emitted_scalar_values.insert(target, value.clone());
            push_pcode_runtime_operation(
                operations,
                module_name,
                write_file.line_index,
                procedure,
                PcodeRuntimeOperationKind::SetScalar {
                    name: render_identifier(target, names),
                    value,
                },
            );
        }
    }
    emitted_byte_values.insert(buffer_id, vec![0]);
    true
}

pub(crate) fn pcode_loop_body_proves_base64_write_buffer(
    body_lines: &[&PcodeLiftedLine],
    source_id: u16,
    loop_variable_id: u16,
    buffer_id: u16,
    all_lines: &[PcodeLiftedLine],
    loop_start_line: usize,
    string_states: &BTreeMap<u16, PcodeStringState>,
    names: &PcodeNameMap,
) -> bool {
    let mut quartet_slots = [None; 4];
    let mut buffer_byte_assignments = 0usize;
    let mut matching_byte_writes = 0usize;

    for line in body_lines {
        for statement in &line.statements {
            match statement {
                PcodeLiftedStatement::Assign { target, value, .. } => {
                    if pcode_runtime_call_expr_callee(value, names).is_some_and(|callee| {
                        normalize_pcode_runtime_call_name(&callee) == "writefile"
                    }) && pcode_runtime_call_expr_args(value)
                        .is_some_and(|args| pcode_write_file_uses_byte_buffer(args, buffer_id))
                    {
                        matching_byte_writes += 1;
                    }
                    if let Some(offset) = pcode_base64_quartet_assignment_offset(
                        value,
                        source_id,
                        loop_variable_id,
                        all_lines,
                        loop_start_line,
                        string_states,
                        names,
                    ) {
                        quartet_slots[offset] = Some(*target);
                    }
                    if *target == buffer_id {
                        let quartet_ids = quartet_slots
                            .iter()
                            .flatten()
                            .copied()
                            .collect::<BTreeSet<_>>();
                        if quartet_ids.len() == 4
                            && pcode_expr_is_base64_decoded_byte(value, &quartet_ids)
                        {
                            buffer_byte_assignments += 1;
                        }
                    }
                }
                PcodeLiftedStatement::Call { id, args, .. }
                | PcodeLiftedStatement::MemberCall { id, args, .. } => {
                    if names
                        .identifier(*id)
                        .or_else(|| names.member(*id))
                        .is_some_and(|name| normalize_pcode_runtime_call_name(name) == "writefile")
                        && pcode_write_file_uses_byte_buffer(args, buffer_id)
                    {
                        matching_byte_writes += 1;
                    }
                }
                _ => {}
            }
        }
    }

    quartet_slots.iter().all(Option::is_some)
        && buffer_byte_assignments >= 3
        && matching_byte_writes >= 3
}

pub(crate) fn pcode_base64_quartet_assignment_offset(
    value: &PcodeLiftedExpr,
    source_id: u16,
    loop_variable_id: u16,
    all_lines: &[PcodeLiftedLine],
    loop_start_line: usize,
    string_states: &BTreeMap<u16, PcodeStringState>,
    names: &PcodeNameMap,
) -> Option<usize> {
    let PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Sub,
        left,
        right,
    } = pcode_unwrap_paren_expr(value)
    else {
        return None;
    };
    if evaluate_pcode_literal_number(right)? != 1.0 {
        return None;
    }
    let left = pcode_unwrap_paren_expr(left);
    let callee = pcode_runtime_call_expr_callee(left, names)?;
    if !matches!(
        normalize_pcode_runtime_call_name(&callee).as_str(),
        "instr" | "fninstr"
    ) {
        return None;
    }
    let args = pcode_runtime_call_expr_args(left)?;
    let [alphabet_arg, char_arg] = args else {
        return None;
    };
    let alphabet_id = pcode_expr_identifier_id(alphabet_arg)?;
    let alphabet = string_states
        .get(&alphabet_id)
        .map(|state| state.value.clone())
        .or_else(|| {
            pcode_static_string_value_by_identifier_before_line(
                all_lines,
                alphabet_id,
                loop_start_line,
                names,
            )
        });
    let has_base64_alphabet = alphabet.as_deref()
        == Some("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/")
        || names
            .identifier(alphabet_id)
            .is_some_and(|name| name.eq_ignore_ascii_case("base64"));
    if !has_base64_alphabet {
        return None;
    }
    pcode_mid_source_char_offset(char_arg, source_id, loop_variable_id, names)
}

pub(crate) fn pcode_mid_source_char_offset(
    value: &PcodeLiftedExpr,
    source_id: u16,
    loop_variable_id: u16,
    names: &PcodeNameMap,
) -> Option<usize> {
    let value = pcode_unwrap_paren_expr(value);
    let callee = pcode_runtime_call_expr_callee(value, names)?;
    if !matches!(
        normalize_pcode_runtime_call_name(&callee).as_str(),
        "mid" | "fnmid"
    ) {
        return None;
    }
    let args = pcode_runtime_call_expr_args(value)?;
    let [source_arg, position_arg, length_arg] = args else {
        return None;
    };
    if pcode_expr_identifier_id(source_arg)? != source_id {
        return None;
    }
    if evaluate_pcode_literal_number(length_arg)? != 1.0 {
        return None;
    }
    pcode_loop_position_offset(position_arg, loop_variable_id)
}

pub(crate) fn pcode_loop_position_offset(
    value: &PcodeLiftedExpr,
    loop_variable_id: u16,
) -> Option<usize> {
    match pcode_unwrap_paren_expr(value) {
        PcodeLiftedExpr::Id { id } if *id == loop_variable_id => Some(0),
        PcodeLiftedExpr::Binary {
            op: PcodeBinaryOp::Add,
            left,
            right,
        } => {
            if pcode_expr_identifier_id(left) == Some(loop_variable_id) {
                return pcode_small_positive_offset(right);
            }
            if pcode_expr_identifier_id(right) == Some(loop_variable_id) {
                return pcode_small_positive_offset(left);
            }
            None
        }
        _ => None,
    }
}

pub(crate) fn pcode_small_positive_offset(value: &PcodeLiftedExpr) -> Option<usize> {
    let offset = evaluate_pcode_literal_number(value)?;
    if (1.0..=3.0).contains(&offset) && offset.fract() == 0.0 {
        Some(offset as usize)
    } else {
        None
    }
}

pub(crate) fn pcode_expr_is_base64_decoded_byte(
    value: &PcodeLiftedExpr,
    quartet_ids: &BTreeSet<u16>,
) -> bool {
    let PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::And,
        left,
        right,
    } = pcode_unwrap_paren_expr(value)
    else {
        return false;
    };
    if evaluate_pcode_literal_number(right) == Some(255.0) {
        return pcode_expr_uses_only_quartet_ids(left, quartet_ids);
    }
    if evaluate_pcode_literal_number(left) == Some(255.0) {
        return pcode_expr_uses_only_quartet_ids(right, quartet_ids);
    }
    false
}

pub(crate) fn pcode_expr_uses_only_quartet_ids(
    value: &PcodeLiftedExpr,
    quartet_ids: &BTreeSet<u16>,
) -> bool {
    let mut referenced_ids = BTreeSet::new();
    collect_pcode_expr_identifier_ids(value, &mut referenced_ids);
    !referenced_ids.is_empty() && referenced_ids.iter().all(|id| quartet_ids.contains(id))
}

pub(crate) fn collect_pcode_expr_identifier_ids(
    value: &PcodeLiftedExpr,
    output: &mut BTreeSet<u16>,
) {
    match value {
        PcodeLiftedExpr::Id { id } => {
            output.insert(*id);
        }
        PcodeLiftedExpr::MemberAccess { target, .. }
        | PcodeLiftedExpr::DictionaryAccess { target, .. }
        | PcodeLiftedExpr::FileChannel { value: target }
        | PcodeLiftedExpr::ByVal { value: target }
        | PcodeLiftedExpr::TypeOf { target, .. }
        | PcodeLiftedExpr::Unary { expr: target, .. }
        | PcodeLiftedExpr::NamedArg { value: target, .. } => {
            collect_pcode_expr_identifier_ids(target, output);
        }
        PcodeLiftedExpr::Binary { left, right, .. } => {
            collect_pcode_expr_identifier_ids(left, output);
            collect_pcode_expr_identifier_ids(right, output);
        }
        PcodeLiftedExpr::Call { args, .. }
        | PcodeLiftedExpr::Array { args }
        | PcodeLiftedExpr::MemberCall { args, .. }
        | PcodeLiftedExpr::BuiltinCall { args, .. } => {
            for arg in args {
                collect_pcode_expr_identifier_ids(arg, output);
            }
        }
        PcodeLiftedExpr::TargetedMemberCall { target, args, .. }
        | PcodeLiftedExpr::DictionaryCall { target, args, .. } => {
            collect_pcode_expr_identifier_ids(target, output);
            for arg in args {
                collect_pcode_expr_identifier_ids(arg, output);
            }
        }
        PcodeLiftedExpr::Member { .. }
        | PcodeLiftedExpr::WithMember { .. }
        | PcodeLiftedExpr::String { .. }
        | PcodeLiftedExpr::Integer { .. }
        | PcodeLiftedExpr::Number { .. }
        | PcodeLiftedExpr::Boolean { .. }
        | PcodeLiftedExpr::Null
        | PcodeLiftedExpr::Empty
        | PcodeLiftedExpr::Nothing
        | PcodeLiftedExpr::DefaultArg
        | PcodeLiftedExpr::New { .. }
        | PcodeLiftedExpr::OmittedArg
        | PcodeLiftedExpr::Unknown => {}
    }
}

pub(crate) fn pcode_write_file_uses_byte_buffer(args: &[PcodeLiftedExpr], buffer_id: u16) -> bool {
    args.len() >= 3
        && pcode_expr_identifier_id(&args[1]) == Some(buffer_id)
        && evaluate_pcode_literal_number(&args[2]) == Some(1.0)
}

pub(crate) fn pcode_unwrap_paren_expr(value: &PcodeLiftedExpr) -> &PcodeLiftedExpr {
    match value {
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => pcode_unwrap_paren_expr(expr),
        _ => value,
    }
}

struct PcodeWriteFileCall<'a> {
    line_index: usize,
    return_target: Option<u16>,
    args: &'a [PcodeLiftedExpr],
}

fn first_pcode_write_file_call<'a>(
    body_lines: &'a [&'a PcodeLiftedLine],
    names: &PcodeNameMap,
) -> Option<PcodeWriteFileCall<'a>> {
    for line in body_lines {
        for statement in &line.statements {
            match statement {
                PcodeLiftedStatement::Assign { target, value, .. } => {
                    if pcode_runtime_call_expr_callee(value, names).is_some_and(|callee| {
                        normalize_pcode_runtime_call_name(&callee) == "writefile"
                    }) {
                        return Some(PcodeWriteFileCall {
                            line_index: line.index,
                            return_target: Some(*target),
                            args: pcode_runtime_call_expr_args(value)?,
                        });
                    }
                }
                PcodeLiftedStatement::Call { id, args, .. }
                | PcodeLiftedStatement::MemberCall { id, args, .. } => {
                    if names
                        .identifier(*id)
                        .or_else(|| names.member(*id))
                        .is_some_and(|name| normalize_pcode_runtime_call_name(name) == "writefile")
                    {
                        return Some(PcodeWriteFileCall {
                            line_index: line.index,
                            return_target: None,
                            args,
                        });
                    }
                }
                _ => {}
            }
        }
    }
    None
}

pub(crate) fn pcode_for_loop_len_source_id(
    operands: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> Option<u16> {
    let start = operands.first()?;
    if evaluate_pcode_literal_number(start)? != 1.0 {
        return None;
    }
    match operands.get(2) {
        Some(step) if evaluate_pcode_literal_number(step)? == 4.0 => {}
        None => return None,
        _ => return None,
    }
    pcode_len_source_identifier_id(operands.get(1)?, names).or_else(|| {
        let rendered_end = render_lifted_expr_with_names(operands.get(1)?, names);
        rendered_end
            .trim()
            .strip_prefix("(len ")
            .and_then(|value| value.strip_suffix(')'))
            .and_then(|name| names.identifier_id(name.trim()))
    })
}

pub(crate) fn pcode_len_source_identifier_id(
    expr: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> Option<u16> {
    let expr = pcode_unwrap_paren_expr(expr);
    let callee = pcode_runtime_call_expr_callee(expr, names)?;
    if !matches!(
        normalize_pcode_runtime_call_name(&callee).as_str(),
        "len" | "fnlen"
    ) {
        return None;
    }
    let args = pcode_runtime_call_expr_args(expr)?;
    let [source] = args else {
        return None;
    };
    pcode_expr_identifier_id(source)
}

pub(crate) fn pcode_static_string_value_before_line(
    lines: &[PcodeLiftedLine],
    target_id: u16,
    before_line: usize,
) -> Option<String> {
    let mut states = BTreeMap::<u16, PcodeStringState>::new();
    for line in lines {
        if line.index >= before_line {
            break;
        }
        for statement in &line.statements {
            let PcodeLiftedStatement::Assign { target, value, .. } = statement else {
                continue;
            };
            match evaluate_pcode_string_expr(value, &states) {
                Some(value) => set_pcode_string_state(&mut states, *target, value, line.index),
                None => {
                    states.remove(target);
                }
            }
        }
    }
    states.get(&target_id).map(|state| state.value.clone())
}

pub(crate) fn pcode_static_string_value_by_identifier_before_line(
    lines: &[PcodeLiftedLine],
    target_id: u16,
    before_line: usize,
    names: &PcodeNameMap,
) -> Option<String> {
    pcode_static_string_value_before_line(lines, target_id, before_line).or_else(|| {
        let name = names.identifier(target_id)?;
        names
            .identifier_ids(name)
            .into_iter()
            .find_map(|id| pcode_static_string_value_before_line(lines, id, before_line))
    })
}
