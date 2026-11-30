use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use crate::array_state::PcodeRuntimeArray;
use crate::model::{PcodeLiftedExpr, PcodeUnaryOp};
use crate::name_map::PcodeNameMap;
use crate::rendering::{escape_text, render_scalar_number};
use crate::{BYTE_LITERAL_PREVIEW_LIMIT, PcodeRuntimeScalar};

impl PcodeRuntimeScalar {
    pub fn render(&self) -> String {
        match self {
            Self::Boolean(value) => value.to_string(),
            Self::Empty => "Empty".to_string(),
            Self::Null => "Null".to_string(),
            Self::Number(value) => render_scalar_number(*value),
            Self::String(value) => format!("\"{}\"", escape_text(value)),
        }
    }
}

pub(crate) fn pcode_array_bytes(array: &PcodeRuntimeArray) -> Option<Vec<u8>> {
    let values = array.known_values()?;
    values
        .iter()
        .map(|value| {
            let PcodeRuntimeScalar::Number(number) = value else {
                return None;
            };
            if *number < 0.0 || *number > u8::MAX as f64 || number.fract() != 0.0 {
                return None;
            }
            Some(*number as u8)
        })
        .collect()
}

pub(crate) fn render_pcode_bytes(bytes: &[u8]) -> String {
    if bytes.len() > BYTE_LITERAL_PREVIEW_LIMIT {
        let digest = Sha256::digest(bytes);
        let preview = bytes
            .iter()
            .take(32)
            .map(|byte| format!("{byte:02X}"))
            .collect::<Vec<_>>()
            .join(" ");
        return format!(
            "BYTES[{}](sha256={}, preview={preview})",
            bytes.len(),
            hex_lower(&digest)
        );
    }
    let hex = bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ");
    format!("BYTES[{}]({hex})", bytes.len())
}

fn hex_lower(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
}

pub(crate) fn render_vba_str_number(value: f64) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    let rendered = render_scalar_number(value);
    // VBA Str reserves one leading character for the sign of positive numbers:
    // https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/str-function
    Some(if value >= 0.0 {
        format!(" {rendered}")
    } else {
        rendered
    })
}

pub(crate) fn evaluate_pcode_literal_number(expr: &PcodeLiftedExpr) -> Option<f64> {
    match expr {
        PcodeLiftedExpr::Integer { value } => Some(*value as f64),
        PcodeLiftedExpr::Number { text } => text.parse::<f64>().ok(),
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_literal_number(expr),
        _ => None,
    }
}

pub(crate) fn pcode_identifier_token(name: &str) -> String {
    let token = name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect::<String>();
    if token.is_empty() {
        "bytes".to_string()
    } else {
        token
    }
}

pub(crate) fn pcode_runtime_call_expr_callee<'a>(
    expr: &'a PcodeLiftedExpr,
    names: &'a PcodeNameMap,
) -> Option<String> {
    match expr {
        PcodeLiftedExpr::Call { id, .. }
        | PcodeLiftedExpr::MemberCall { id, .. }
        | PcodeLiftedExpr::TargetedMemberCall { id, .. }
        | PcodeLiftedExpr::DictionaryCall { id, .. } => names
            .identifier(*id)
            .or_else(|| names.member(*id))
            .map(str::to_string),
        PcodeLiftedExpr::BuiltinCall { name, .. } => Some((*name).to_string()),
        _ => None,
    }
}

pub(crate) fn pcode_runtime_call_expr_args(expr: &PcodeLiftedExpr) -> Option<&[PcodeLiftedExpr]> {
    match expr {
        PcodeLiftedExpr::Call { args, .. }
        | PcodeLiftedExpr::MemberCall { args, .. }
        | PcodeLiftedExpr::TargetedMemberCall { args, .. }
        | PcodeLiftedExpr::DictionaryCall { args, .. }
        | PcodeLiftedExpr::BuiltinCall { args, .. } => Some(args),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub(crate) struct PcodeStringState {
    pub(crate) value: String,
    pub(crate) updates: usize,
    pub(crate) first_line: usize,
    pub(crate) last_line: usize,
}

pub(crate) fn set_pcode_string_state(
    string_states: &mut BTreeMap<u16, PcodeStringState>,
    id: u16,
    value: String,
    line: usize,
) {
    let state = string_states.entry(id).or_insert_with(|| PcodeStringState {
        value: String::new(),
        updates: 0,
        first_line: line,
        last_line: line,
    });
    if state.updates == 0 {
        state.first_line = line;
    }
    state.value = value;
    state.updates += 1;
    state.last_line = line;
}
