use std::borrow::Cow;

use crate::model::{PcodeBinaryOp, PcodeLiftedExpr, PcodeSpecialLiteral, PcodeUnaryOp};
use crate::name_map::{CURRENT_OBJECT_IDENTIFIER_ID, PcodeNameMap};
use crate::rendering::escape_text;

pub(crate) fn render_lifted_expr(expr: &PcodeLiftedExpr) -> String {
    render_lifted_expr_with_names(expr, &PcodeNameMap::default())
}

pub(crate) fn render_statement_call(flags: u8, rendered: String) -> String {
    match flags {
        0x00 | 0x40 => rendered,
        _ => format!("call flags=0x{flags:02x} {rendered}"),
    }
}

pub(crate) fn render_statement_member_call(flags: u8, rendered: String) -> String {
    match flags {
        // Flag 0x50 denotes a bang member call, such as `object.Run! arg`.
        0x50 => rendered,
        _ => render_statement_call(flags, rendered),
    }
}

pub(crate) fn render_lifted_expr_with_names(
    expr: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> String {
    match expr {
        PcodeLiftedExpr::Id { id } => render_identifier(*id, names),
        PcodeLiftedExpr::Member { id } => render_member(*id, names),
        PcodeLiftedExpr::WithMember { id } if names.vba_version == Some(5) => {
            format!(".{}", render_member(*id, names))
        }
        PcodeLiftedExpr::WithMember { id } => render_member(*id, names),
        PcodeLiftedExpr::MemberAccess { id, target } => {
            render_targeted_member_with_names(*id, target, &[], names)
        }
        PcodeLiftedExpr::DictionaryAccess { id, target } => {
            render_dictionary_access_with_names(*id, target, &[], names)
        }
        PcodeLiftedExpr::String { text } => format!("\"{}\"", escape_text(text)),
        PcodeLiftedExpr::Integer { value } => value.to_string(),
        PcodeLiftedExpr::Number { text } => text.clone(),
        PcodeLiftedExpr::Boolean { value } => value.to_string(),
        PcodeLiftedExpr::Null => "null".to_string(),
        PcodeLiftedExpr::Empty => "empty".to_string(),
        PcodeLiftedExpr::Nothing => "nothing".to_string(),
        PcodeLiftedExpr::DefaultArg => "<default>".to_string(),
        PcodeLiftedExpr::New { id } => format!("new {}", render_new_type(*id, names)),
        PcodeLiftedExpr::FileChannel { value } => {
            format!("#{}", render_lifted_expr_with_names(value, names))
        }
        PcodeLiftedExpr::ByVal { value } => {
            format!("byval({})", render_lifted_expr_with_names(value, names))
        }
        PcodeLiftedExpr::TypeOf { value, target } => format!(
            "TypeOf {} Is {}",
            render_lifted_expr_with_names(target, names),
            typeof_type_name(*value)
        ),
        PcodeLiftedExpr::Unary { op, expr } => {
            format!(
                "({}{})",
                render_lifted_unary_op(*op),
                render_lifted_expr_with_names(expr, names)
            )
        }
        PcodeLiftedExpr::Binary { op, left, right } => {
            format!(
                "({} {} {})",
                render_lifted_expr_with_names(left, names),
                render_lifted_binary_op(*op),
                render_lifted_expr_with_names(right, names)
            )
        }
        PcodeLiftedExpr::Call { id, args } => {
            let name = render_identifier(*id, names);
            format!(
                "{name}({})",
                render_lifted_args_for_member_with_names(&name, args, names)
            )
        }
        PcodeLiftedExpr::Array { args } => {
            format!("array({})", render_lifted_args_with_names(args, names))
        }
        PcodeLiftedExpr::MemberCall { id, args } if names.vba_version == Some(5) => {
            format!(".{}", render_member_call_with_names(*id, args, names))
        }
        PcodeLiftedExpr::MemberCall { id, args } => render_member_call_with_names(*id, args, names),
        PcodeLiftedExpr::TargetedMemberCall { id, target, args } => {
            render_targeted_member_with_names(*id, target, args, names)
        }
        PcodeLiftedExpr::DictionaryCall { id, target, args } => {
            render_dictionary_access_with_names(*id, target, args, names)
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => {
            let rendered_name = render_builtin_call_name(name);
            format!(
                "{rendered_name}({})",
                render_lifted_args_for_member_with_names(rendered_name, args, names)
            )
        }
        PcodeLiftedExpr::NamedArg { id, value } => match names.named_argument(*id) {
            Some(name) => format!("{name}: {}", render_lifted_expr_with_names(value, names)),
            None => format!(
                "named_arg(0x{id:04x}: {})",
                render_lifted_expr_with_names(value, names)
            ),
        },
        PcodeLiftedExpr::OmittedArg => "<omitted>".to_string(),
        PcodeLiftedExpr::Unknown => "<unknown>".to_string(),
    }
}

pub(crate) fn render_lifted_args(args: &[PcodeLiftedExpr]) -> String {
    render_lifted_args_with_names(args, &PcodeNameMap::default())
}

pub(crate) fn render_lifted_args_with_names(
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> String {
    args.iter()
        .map(|arg| render_lifted_expr_with_names(arg, names))
        .collect::<Vec<_>>()
        .join(", ")
}

fn render_member_call_with_names(
    id: u16,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> String {
    render_member_call_with_name(render_member(id, names), args, names)
}

pub(crate) fn render_statement_member_name(flags: u8, id: u16, names: &PcodeNameMap) -> String {
    let member = render_member(id, names);
    match flags {
        0x50 => format!("{member}!"),
        _ => member,
    }
}

pub(crate) fn render_statement_member_call_with_names(
    flags: u8,
    id: u16,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> String {
    render_member_call_with_name(render_statement_member_name(flags, id, names), args, names)
}

fn render_member_call_with_name(
    member: String,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> String {
    if args.is_empty() {
        member
    } else {
        format!(
            "{member}({})",
            render_lifted_args_for_member_with_names(&member, args, names)
        )
    }
}

pub(crate) fn render_targeted_member_with_names(
    id: u16,
    target: &PcodeLiftedExpr,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> String {
    render_targeted_member_with_member(id, render_member(id, names), target, args, names)
}

pub(crate) fn render_statement_targeted_member_with_names(
    flags: u8,
    id: u16,
    target: &PcodeLiftedExpr,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> String {
    render_targeted_member_with_member(
        id,
        render_statement_member_name(flags, id, names),
        target,
        args,
        names,
    )
}

pub(crate) fn render_dictionary_access_with_names(
    id: u16,
    target: &PcodeLiftedExpr,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> String {
    let target = render_lifted_expr_with_names(target, names);
    let member = render_dictionary_member(id, names);
    if args.is_empty() {
        format!("{target}!{member}")
    } else {
        format!(
            "{target}!{member}({})",
            render_lifted_args_for_member_with_names(&member, args, names)
        )
    }
}

fn render_targeted_member_with_member(
    member_id: u16,
    member: String,
    target: &PcodeLiftedExpr,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> String {
    let target = render_lifted_expr_with_names(target, names);
    let member =
        normalize_pcode_targeted_member_for_rendering(&target, member_id, &member, args, names);
    if args.is_empty() {
        format!("{target}.{member}")
    } else {
        format!(
            "{target}.{member}({})",
            render_lifted_args_for_member_with_names(&member, args, names)
        )
    }
}

pub(crate) fn normalize_pcode_targeted_member_for_rendering<'a>(
    target: &str,
    member_id: u16,
    member: &'a str,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> Cow<'a, str> {
    // special case: compiled Excel p-code can encode
    // `Application.GetSaveAsFilename(...)` as member `FileNm` while the named
    // argument table carries the real dialog method name. Keep this tied to the
    // exact Application receiver and named-argument shape.
    // sha256: 63bacd873beeca6692142df432520614a1641ea395adaabc705152c55ab8c1d7
    if target == "Application"
        && member == "FileNm"
        && args.iter().any(|arg| {
            matches!(
                arg,
                PcodeLiftedExpr::NamedArg { id, .. }
                    if names.named_argument(*id) == Some("GetSaveAsFilename")
            )
        })
    {
        return Cow::Borrowed("GetSaveAsFilename");
    }
    // special case: some VBA7 p-code projects need an alternate `_VBA_PROJECT`
    // identifier bias to recover `Win32_Process.Create(...)` from a misleading
    // primary member name. Normalize only when object-state tracking proves the
    // receiver is the WMI Win32_Process class, the alternate exact method name
    // is present, and the call has the documented Create argument shape.
    // sha256: 2d731e41f45a339c98ade66b22f3412ba5c02b52a190b71f3347bcd12ca1e4e2
    //
    // Reference: https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/create-method-in-class-win32-process
    if target.contains("[WMI.Win32_Process]")
        && names.id_matches_primary_or_project_bias_name(member_id, member, "Create")
        && args.len() == 4
    {
        return Cow::Borrowed("Create");
    }
    Cow::Borrowed(member)
}

fn render_dictionary_member(id: u16, names: &PcodeNameMap) -> String {
    names
        .member(id)
        .or_else(|| names.identifier(id))
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| format!("dict_member(0x{id:04x})"))
}

fn render_lifted_args_for_member_with_names(
    member: &str,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> String {
    args.iter()
        .map(|arg| render_lifted_arg_for_member_with_names(member, arg, names))
        .collect::<Vec<_>>()
        .join(", ")
}

fn render_lifted_arg_for_member_with_names(
    member: &str,
    arg: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> String {
    if let PcodeLiftedExpr::NamedArg { id, value } = arg {
        if let Some(name) =
            contextual_named_argument(member, *id).or_else(|| names.named_argument(*id))
        {
            return format!("{name}: {}", render_lifted_expr_with_names(value, names));
        }
    }
    render_lifted_expr_with_names(arg, names)
}

pub(crate) fn contextual_named_argument(member: &str, id: u16) -> Option<&'static str> {
    let member = member
        .trim_end_matches('!')
        .trim_end_matches(['$', '%', '&', '!', '#', '@']);
    // special case: when the argument ID alone is ambiguous, recover the label
    // only for these observed member/ID pairs.
    // sha256: b6841194305eaa993aa2c540f9c4cf13f23358bb7e00fd960d881b0c11ca85ce
    // sha256: 63bacd873beeca6692142df432520614a1641ea395adaabc705152c55ab8c1d7
    // sha256: 254a6bb528a75351ff897f626f95aa1f2e10427c586422525622fe2406e4da61
    // sha256: 1ddb43a2ab56b141082d1ed346f9703ec6ef9d15702017e7b1dd000915ed8261
    match (member, id) {
        ("Add", 0x0106) => Some("Name"),
        ("Add", 0x016c) | ("Protect", 0x016c) => Some("Type"),
        ("GetSaveAsFilename", 0x03ee) => Some("FileFilter"),
        ("GetSaveAsFilename", 0x03f0) => Some("Title"),
        ("Replace", 0x0044) => Some("compare"),
        _ => None,
    }
}

pub(crate) fn render_builtin_call_name(name: &str) -> &str {
    match name {
        "FnCurDir" => "CurDir",
        "FnDir" => "Dir",
        "FnError" => "Error",
        "FnFormat" => "Format",
        "FnFreeFile" => "FreeFile",
        "FnInStr" | "FnInStr3" | "FnInStr4" => "InStr",
        "FnInStrB" | "FnInStrB3" | "FnInStrB4" => "InStrB",
        "FnLBound" => "LBound",
        "FnMid" => "Mid",
        "FnMidB" => "MidB",
        "FnStrComp" | "FnStrComp3" => "StrComp",
        "FnStringVar" | "FnStringStr" => "String",
        "FnUBound" => "UBound",
        _ => name,
    }
}

pub(crate) fn typeof_type_name(value: u32) -> String {
    // Generated Excel fixture evidence maps these compiled TypeOf high words
    // to source-level class names. The low word can vary when multiple class
    // references are present in the same module, so keep the mapping narrow and
    // leave unproven values as raw type refs.
    match value >> 16 {
        0x0015 => "Collection".to_string(),
        0x0065 => "Worksheet".to_string(),
        _ => format!("type_ref=0x{value:08x}"),
    }
}

pub(crate) fn render_identifier(id: u16, names: &PcodeNameMap) -> String {
    if id == CURRENT_OBJECT_IDENTIFIER_ID {
        return "Me".to_string();
    }
    names.render_identifier_name(id)
}

pub(crate) fn render_new_type(id: u16, names: &PcodeNameMap) -> String {
    names
        .constructor_type(id)
        .or_else(|| names.explicit_identifier(id))
        .map(str::to_string)
        .unwrap_or_else(|| format!("unresolved_type(0x{id:04x})"))
}

pub(crate) fn has_resolved_new_type(id: u16, names: &PcodeNameMap) -> bool {
    names
        .constructor_type(id)
        .or_else(|| names.explicit_identifier(id))
        .is_some()
}

pub(crate) fn render_member(id: u16, names: &PcodeNameMap) -> String {
    names
        .member(id)
        .map(str::to_string)
        .unwrap_or_else(|| format!("member(0x{id:04x})"))
}

pub(crate) fn render_lifted_binary_op(op: PcodeBinaryOp) -> &'static str {
    match op {
        PcodeBinaryOp::Imp => "imp",
        PcodeBinaryOp::Eqv => "eqv",
        PcodeBinaryOp::Xor => "xor",
        PcodeBinaryOp::Or => "or",
        PcodeBinaryOp::And => "and",
        PcodeBinaryOp::Eq => "=",
        PcodeBinaryOp::Ne => "<>",
        PcodeBinaryOp::Le => "<=",
        PcodeBinaryOp::Ge => ">=",
        PcodeBinaryOp::Lt => "<",
        PcodeBinaryOp::Gt => ">",
        PcodeBinaryOp::Add => "+",
        PcodeBinaryOp::Sub => "-",
        PcodeBinaryOp::Mod => "mod",
        PcodeBinaryOp::IDiv => "\\",
        PcodeBinaryOp::Mul => "*",
        PcodeBinaryOp::Div => "/",
        PcodeBinaryOp::Concat => "&",
        PcodeBinaryOp::Like => "like",
        PcodeBinaryOp::Pwr => "^",
        PcodeBinaryOp::Is => "is",
    }
}

pub(crate) fn render_lifted_unary_op(op: PcodeUnaryOp) -> &'static str {
    match op {
        PcodeUnaryOp::Not => "not ",
        PcodeUnaryOp::Neg => "-",
        PcodeUnaryOp::FnAbs => "abs ",
        PcodeUnaryOp::FnFix => "fix ",
        PcodeUnaryOp::FnInt => "int ",
        PcodeUnaryOp::FnSgn => "sgn ",
        PcodeUnaryOp::FnLen => "len ",
        PcodeUnaryOp::FnLenB => "lenb ",
        PcodeUnaryOp::Paren => "",
    }
}

pub(crate) fn render_binary_opcode(op: PcodeBinaryOp) -> &'static str {
    match op {
        PcodeBinaryOp::Imp => "Imp",
        PcodeBinaryOp::Eqv => "Eqv",
        PcodeBinaryOp::Xor => "Xor",
        PcodeBinaryOp::Or => "Or",
        PcodeBinaryOp::And => "And",
        PcodeBinaryOp::Eq => "Eq",
        PcodeBinaryOp::Ne => "Ne",
        PcodeBinaryOp::Le => "Le",
        PcodeBinaryOp::Ge => "Ge",
        PcodeBinaryOp::Lt => "Lt",
        PcodeBinaryOp::Gt => "Gt",
        PcodeBinaryOp::Add => "Add",
        PcodeBinaryOp::Sub => "Sub",
        PcodeBinaryOp::Mod => "Mod",
        PcodeBinaryOp::IDiv => "IDiv",
        PcodeBinaryOp::Mul => "Mul",
        PcodeBinaryOp::Div => "Div",
        PcodeBinaryOp::Concat => "Concat",
        PcodeBinaryOp::Like => "Like",
        PcodeBinaryOp::Pwr => "Pwr",
        PcodeBinaryOp::Is => "Is",
    }
}

pub(crate) fn render_unary_opcode(op: PcodeUnaryOp) -> &'static str {
    match op {
        PcodeUnaryOp::Not => "Not",
        PcodeUnaryOp::Neg => "UMi",
        PcodeUnaryOp::FnAbs => "FnAbs",
        PcodeUnaryOp::FnFix => "FnFix",
        PcodeUnaryOp::FnInt => "FnInt",
        PcodeUnaryOp::FnSgn => "FnSgn",
        PcodeUnaryOp::FnLen => "FnLen",
        PcodeUnaryOp::FnLenB => "FnLenB",
        PcodeUnaryOp::Paren => "Paren",
    }
}

pub(crate) fn render_special_literal(value: PcodeSpecialLiteral) -> String {
    match value {
        PcodeSpecialLiteral::False => "false".to_string(),
        PcodeSpecialLiteral::True => "true".to_string(),
        PcodeSpecialLiteral::Null => "null".to_string(),
        PcodeSpecialLiteral::Empty => "empty".to_string(),
        PcodeSpecialLiteral::Unknown(value) => format!("unknown(0x{value:02x})"),
    }
}
