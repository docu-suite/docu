use crate::control_flow::{
    is_on_error_goto_minus_one_marker, is_on_error_goto_zero_marker,
    is_on_error_resume_next_marker, is_resume_next_marker,
};
use crate::name_map::PcodeNameMap;
use crate::rendering::render_identifier;

pub(crate) fn render_lifted_marker(
    name: &str,
    id: Option<u16>,
    op_type: Option<u16>,
    value: Option<u32>,
    operands: &[u16],
    names: &PcodeNameMap,
) -> String {
    if name == "Resume" && is_resume_next_marker(id, op_type) {
        return "Resume Next".to_string();
    }
    if name == "OnError" && is_on_error_resume_next_marker(id, op_type) {
        return "On Error Resume Next".to_string();
    }
    if name == "OnError" && is_on_error_goto_zero_marker(id, op_type) {
        return "On Error GoTo 0".to_string();
    }
    if name == "OnError" && is_on_error_goto_minus_one_marker(id, op_type) {
        return "On Error GoTo -1".to_string();
    }
    if name == "OnError" {
        if let Some(id) = id {
            return format!("On Error GoTo {}", render_identifier(id, names));
        }
    }
    if name == "LineNum" {
        if let Some(id) = id {
            return format!("{}:", render_identifier(id, names));
        }
        if let Some(value) = value {
            return format!("{value}:");
        }
    }
    if name == "Label" {
        if let Some(id) = id {
            return format!("{}:", render_identifier(id, names));
        }
    }
    if name == "DefType" {
        if let Some(rendered) = render_def_type_marker(op_type, operands) {
            return rendered;
        }
    }
    if let Some(rendered) = render_source_like_marker(name) {
        return rendered.to_string();
    }
    let mut parts = vec![if name == "Resume" && is_resume_next_marker(id, op_type) {
        "Resume Next".to_string()
    } else if name == "OnError" && is_on_error_resume_next_marker(id, op_type) {
        "On Error Resume Next".to_string()
    } else if name == "OnError" && is_on_error_goto_zero_marker(id, op_type) {
        "On Error GoTo 0".to_string()
    } else if name == "OnError" && is_on_error_goto_minus_one_marker(id, op_type) {
        "On Error GoTo -1".to_string()
    } else {
        name.to_string()
    }];
    if let Some(id) = id {
        parts.push(render_identifier(id, names));
    }
    if let Some(op_type) = op_type.filter(|op_type| *op_type != 0) {
        parts.push(format!("op_type=0x{op_type:x}"));
    }
    if let Some(value) = value {
        parts.push(format!("value=0x{value:04x}"));
    }
    if !operands.is_empty() {
        let operands = operands
            .iter()
            .map(|operand| format!("0x{operand:04x}"))
            .collect::<Vec<_>>()
            .join(",");
        parts.push(format!("operands=[{operands}]"));
    }
    parts.join(" ")
}

pub(crate) fn render_source_like_marker(name: &str) -> Option<&'static str> {
    match name {
        "ElseBlock" => Some("Else"),
        "EndIf" => Some("End If"),
        "EndIfBlock" => Some("End If"),
        "EndSelect" => Some("End Select"),
        "EndWith" => Some("End With"),
        "ExitDo" => Some("Exit Do"),
        "ExitFor" => Some("Exit For"),
        "ExitFunc" => Some("Exit Function"),
        "ExitSub" => Some("Exit Sub"),
        "LbElse" => Some("#Else"),
        "LbEndIf" => Some("#End If"),
        "NextVar" => Some("Next"),
        _ => None,
    }
}

pub(crate) fn render_def_type_marker(op_type: Option<u16>, operands: &[u16]) -> Option<String> {
    let type_name = pcode_def_type_keyword(u8::try_from(op_type?).ok()?)?;
    let letters = render_def_type_letters(operands)?;
    Some(format!("{type_name} {letters}"))
}

fn render_def_type_letters(operands: &[u16]) -> Option<String> {
    // Community p-code research identifies `DefType` as carrying the default
    // VBA type in the opcode type field. Excel-generated `DefInt I-N` shows
    // the letter set encoded as 26 low-order bits spread across the fixed
    // operands, one bit per initial letter A-Z.
    let mut bits = 0u32;
    for (index, operand) in operands.iter().take(2).enumerate() {
        bits |= u32::from(*operand) << (index * 16);
    }
    if bits == 0 {
        return None;
    }
    let mut ranges = Vec::new();
    let mut letter = 0u8;
    while letter < 26 {
        if bits & (1u32 << letter) == 0 {
            letter += 1;
            continue;
        }
        let start = letter;
        while letter + 1 < 26 && bits & (1u32 << (letter + 1)) != 0 {
            letter += 1;
        }
        ranges.push(render_letter_range(start, letter));
        letter += 1;
    }
    Some(ranges.join(","))
}

fn render_letter_range(start: u8, end: u8) -> String {
    let start = char::from(b'A' + start);
    let end = char::from(b'A' + end);
    if start == end {
        start.to_string()
    } else {
        format!("{start}-{end}")
    }
}

fn pcode_def_type_keyword(type_id: u8) -> Option<&'static str> {
    match type_id {
        0 => Some("DefVar"),
        2 => Some("DefInt"),
        3 => Some("DefLng"),
        4 => Some("DefSng"),
        5 => Some("DefDbl"),
        6 => Some("DefCur"),
        7 => Some("DefDate"),
        8 => Some("DefStr"),
        9 => Some("DefObj"),
        11 => Some("DefBool"),
        12 => Some("DefVar"),
        17 => Some("DefByte"),
        _ => None,
    }
}

pub(crate) fn pcode_coercion_function(op_type: u16) -> Option<&'static str> {
    match op_type {
        // Generated Excel fixtures compile source-level scalar conversion
        // functions to `Coerce`/`CoerceVar` with these scalar type slots.
        0x2 => Some("CInt"),
        0x3 => Some("CLng"),
        0x4 => Some("CSng"),
        0x5 => Some("CDbl"),
        0x6 => Some("CCur"),
        0x7 => Some("CDate"),
        0x8 => Some("CStr"),
        0xa => Some("CVErr"),
        0xb => Some("CBool"),
        0x11 => Some("CByte"),
        _ => None,
    }
}
