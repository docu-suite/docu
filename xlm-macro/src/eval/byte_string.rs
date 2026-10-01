use docu_core::excel::Value;

use super::EvalResult;
use super::display_utils::{unwrap_str_literal, wrap_str_literal};

pub(super) fn unicode_to_latin1(ch: char) -> u32 {
    match ch as u32 {
        8364 => 128,
        8218 => 130,
        402 => 131,
        8222 => 132,
        8230 => 133,
        8224 => 134,
        8225 => 135,
        710 => 136,
        8240 => 137,
        352 => 138,
        8249 => 139,
        338 => 140,
        381 => 142,
        8216 => 145,
        8217 => 146,
        8220 => 147,
        8221 => 148,
        8226 => 149,
        8211 => 150,
        8212 => 151,
        732 => 152,
        8482 => 153,
        353 => 154,
        8250 => 155,
        339 => 156,
        382 => 158,
        376 => 159,
        value => value,
    }
}

pub(super) fn append_text_bytes(
    text: &mut String,
    bytes: &mut Vec<u8>,
    has_binary: &mut bool,
    value: &Value,
) {
    match value {
        Value::BinaryString {
            text: value_text,
            bytes: value_bytes,
        } => {
            text.push_str(value_text);
            bytes.extend(value_bytes);
            *has_binary = true;
        }
        other => {
            let value_text = other.display_text();
            bytes.extend(excel_bytes_from_text(&value_text));
            text.push_str(&value_text);
        }
    }
}

pub(super) fn excel_bytes_from_result(result: &EvalResult) -> Vec<u8> {
    match &result.value {
        Value::BinaryString { bytes, .. } => bytes.clone(),
        value => excel_bytes_from_text(&unwrap_str_literal(&value.display_text())),
    }
}

pub(super) fn excel_bytes_from_text(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for ch in text.chars() {
        let code = unicode_to_latin1(ch);
        if code <= u8::MAX as u32 {
            bytes.push(code as u8);
        } else {
            let mut buf = [0; 4];
            bytes.extend(ch.encode_utf8(&mut buf).as_bytes());
        }
    }
    bytes
}

pub(super) fn display_text_or_bytes(text: &str, bytes: Option<&[u8]>) -> String {
    if let Some(bytes) = bytes
        && should_display_as_bytes(bytes)
    {
        return format_bytes_literal(bytes);
    }
    wrap_str_literal(text, false)
}

pub(super) fn display_memory_arg(result: &EvalResult) -> String {
    match &result.value {
        Value::BinaryString { bytes, .. } if should_display_as_bytes(bytes) => {
            format_bytes_literal(bytes)
        }
        _ => result.text.clone(),
    }
}

pub(super) fn display_call_arg(result: &EvalResult) -> String {
    match &result.value {
        Value::Text(text) => wrap_str_literal(text, false),
        Value::BinaryString { text, bytes } => display_text_or_bytes(text, Some(bytes)),
        _ => result.text.clone(),
    }
}

pub(super) fn format_call_text(
    name: &str,
    args: &[EvalResult],
    data_index: Option<usize>,
) -> String {
    let rendered = args
        .iter()
        .enumerate()
        .map(|(index, arg)| {
            if Some(index) == data_index {
                display_memory_arg(arg)
            } else {
                display_call_arg(arg)
            }
        })
        .collect::<Vec<_>>();
    format!("{name}({})", rendered.join(","))
}

pub(super) fn should_display_as_bytes(bytes: &[u8]) -> bool {
    bytes.iter().any(|byte| {
        *byte >= 0x80 || matches!(*byte, 0x00..=0x08 | 0x0B | 0x0C | 0x0E..=0x1F | 0x7F)
    })
}

pub(super) fn format_bytes_literal(bytes: &[u8]) -> String {
    let hex = bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ");
    format!("BYTES[{}]({hex})", bytes.len())
}

pub(super) fn char_code_from_number(value: f64) -> u32 {
    let rounded = value.round();
    if (value - rounded).abs() < 1e-9 {
        rounded as u32
    } else {
        value.trunc() as u32
    }
}
