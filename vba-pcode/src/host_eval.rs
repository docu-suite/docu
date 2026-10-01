use std::collections::BTreeMap;

use crate::host::document_property_key;
use crate::host_api::normalize_pcode_runtime_call_name;
use crate::model::{PcodeLiftedExpr, PcodeUnaryOp};
use crate::name_map::PcodeNameMap;
use crate::rendering::{render_identifier, render_member};
use crate::value_state::PcodeStringState;
use crate::{
    PcodeRuntimeScalar, evaluate_pcode_runtime_scalar_expr, evaluate_pcode_runtime_string_expr,
};

pub(crate) fn evaluate_pcode_host_property(
    expr: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> Option<String> {
    let PcodeLiftedExpr::MemberAccess { id, target } = expr else {
        return None;
    };
    if let Some(value) = evaluate_pcode_document_property_member(*id, target, names) {
        return Some(value);
    }
    let target = normalize_pcode_host_object_path(target, names)?;
    let member = normalize_pcode_runtime_call_name(render_member(*id, names).as_str());
    match (target.as_str(), member.as_str()) {
        ("application", "startuppath") => Some(names.host_data.application_startup_path.clone()),
        ("thisworkbook", "path")
        | ("activeworkbook", "path")
        | ("thisdocument", "path")
        | ("activedocument", "path") => Some(names.host_data.document_path.clone()),
        ("thisworkbook", "name") | ("activeworkbook", "name") => {
            Some(names.host_data.document_name.clone())
        }
        ("thisdocument", "name") | ("activedocument", "name") | ("me", "name") => {
            Some("Document".to_string())
        }
        ("me.content", "text")
        | ("thisdocument.content", "text")
        | ("activedocument.content", "text")
        | ("activepresentation.slides.shapes.textframe.textrange", "text") => {
            names.host_data.document_text.clone()
        }
        _ => names
            .host_data
            .form_property(&target, &member)
            .map(str::to_string)
            .or_else(|| {
                names
                    .host_data
                    .named_form_control_default_value(&target, &member)
                    .map(str::to_string)
            })
            .or_else(|| {
                let (form, control) = target.rsplit_once('.')?;
                names
                    .host_data
                    .named_form_control_property(form, control, &member)
                    .map(str::to_string)
            }),
    }
}

fn evaluate_pcode_document_property_member(
    member_id: u16,
    target: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> Option<String> {
    let member = normalize_pcode_runtime_call_name(render_member(member_id, names).as_str());
    if member != "value" {
        return None;
    }
    let PcodeLiftedExpr::TargetedMemberCall { id, target, args } = target else {
        return None;
    };
    let collection = normalize_pcode_runtime_call_name(render_member(*id, names).as_str());
    if !matches!(
        collection.as_str(),
        "builtindocumentproperties" | "customdocumentproperties"
    ) {
        return None;
    }
    let object = normalize_pcode_host_object_path(target, names)?;
    if !matches!(
        object.as_str(),
        "thisworkbook" | "activeworkbook" | "thisdocument" | "activedocument"
    ) {
        return None;
    }
    let property = pcode_document_property_argument(args.first())?;
    names
        .host_data
        .document_property(&property)
        .map(str::to_string)
}

fn pcode_document_property_argument(value: Option<&PcodeLiftedExpr>) -> Option<String> {
    match value? {
        PcodeLiftedExpr::String { text } => Some(text.clone()),
        PcodeLiftedExpr::Integer { value } => builtin_document_property_name(*value),
        PcodeLiftedExpr::Number { text } => {
            let value = text.trim().parse::<f64>().ok()?;
            if value.fract() != 0.0 {
                None
            } else {
                builtin_document_property_name(value as i64)
            }
        }
        _ => None,
    }
}

fn builtin_document_property_name(index: i64) -> Option<String> {
    // Office built-in document property collections expose 1-based indexes.
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/office.documentproperties
    let name = match index {
        1 => "Title",
        2 => "Subject",
        3 => "Author",
        4 => "Keywords",
        5 => "Comments",
        6 => "Template",
        7 => "Last Author",
        8 => "Revision Number",
        9 => "Application Name",
        10 => "Last Print Date",
        11 => "Creation Date",
        12 => "Last Save Time",
        13 => "Total Editing Time",
        14 => "Number of Pages",
        15 => "Number of Words",
        16 => "Number of Characters",
        17 => "Security",
        18 => "Category",
        19 => "Format",
        20 => "Manager",
        21 => "Company",
        22 => "Number of Bytes",
        23 => "Number of Lines",
        24 => "Number of Paragraphs",
        25 => "Number of Slides",
        26 => "Number of Notes",
        27 => "Number of Hidden Slides",
        28 => "Number of Multimedia Clips",
        29 => "Hyperlink Base",
        30 => "Number of Characters (with spaces)",
        _ => return None,
    };
    Some(document_property_key(name))
}

pub(crate) fn normalize_pcode_host_object_path(
    expr: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> Option<String> {
    match expr {
        PcodeLiftedExpr::Id { id } => Some(normalize_pcode_runtime_call_name(
            render_identifier(*id, names).as_str(),
        )),
        PcodeLiftedExpr::Member { id } => Some(normalize_pcode_runtime_call_name(
            render_member(*id, names).as_str(),
        )),
        PcodeLiftedExpr::MemberAccess { id, target } => {
            let mut object = normalize_pcode_host_object_path(target, names)?;
            object.push('.');
            object.push_str(&normalize_pcode_runtime_call_name(
                render_member(*id, names).as_str(),
            ));
            Some(object)
        }
        PcodeLiftedExpr::TargetedMemberCall { id, target, .. } => {
            let mut object = normalize_pcode_host_object_path(target, names)?;
            object.push('.');
            object.push_str(&normalize_pcode_runtime_call_name(
                render_member(*id, names).as_str(),
            ));
            Some(object)
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => normalize_pcode_host_object_path(expr, names),
        _ => None,
    }
}

pub(crate) fn evaluate_pcode_form_control_property_expr(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<String> {
    match expr {
        PcodeLiftedExpr::MemberAccess { id, target } => {
            let property = render_member(*id, names);
            let property_key = normalize_pcode_runtime_call_name(&property);
            if !matches!(property_key.as_str(), "text" | "value" | "tag" | "caption") {
                return None;
            }
            if let Some(target_path) = normalize_pcode_host_object_path(target, names)
                && let Some((form, control)) = target_path.rsplit_once('.')
                && let Some(value) = names
                    .host_data
                    .named_form_control_property(form, control, &property)
            {
                return Some(value.to_string());
            }
            let (form, index) =
                pcode_form_control_from_expr(target, string_states, scalar_states, names)?;
            names
                .host_data
                .form_control_property(&form, index, &property)
                .map(str::to_string)
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_form_control_property_expr(expr, string_states, scalar_states, names),
        _ => None,
    }
}

pub(crate) fn pcode_form_control_from_expr(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<(String, usize)> {
    match expr {
        PcodeLiftedExpr::TargetedMemberCall { id, target, args } => {
            let member = render_member(*id, names);
            if normalize_pcode_runtime_call_name(&member) != "controls" {
                return None;
            }
            let form = normalize_pcode_host_object_path(target, names)?;
            let index = pcode_runtime_zero_based_usize_arg(
                args.first()?,
                string_states,
                scalar_states,
                names,
            )?;
            Some((form, index))
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => pcode_form_control_from_expr(expr, string_states, scalar_states, names),
        _ => None,
    }
}

pub(crate) fn evaluate_pcode_workbook_cell_expr(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<String> {
    match expr {
        PcodeLiftedExpr::MemberAccess { id, target } => {
            let member = normalize_pcode_runtime_call_name(render_member(*id, names).as_str());
            if matches!(member.as_str(), "text" | "value" | "value2" | "formula") {
                return evaluate_pcode_workbook_cell_expr(
                    target,
                    string_states,
                    scalar_states,
                    names,
                );
            }
            None
        }
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            let callee = names.identifier(*id).or_else(|| names.member(*id))?;
            evaluate_pcode_workbook_cell_call(
                callee,
                None,
                args,
                string_states,
                scalar_states,
                names,
            )
        }
        PcodeLiftedExpr::TargetedMemberCall { id, target, args } => {
            let callee = render_member(*id, names);
            evaluate_pcode_workbook_cell_call(
                &callee,
                Some(target),
                args,
                string_states,
                scalar_states,
                names,
            )
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => evaluate_pcode_workbook_cell_expr(expr, string_states, scalar_states, names),
        _ => None,
    }
}

pub(crate) fn evaluate_pcode_workbook_cell_call(
    callee: &str,
    target: Option<&PcodeLiftedExpr>,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<String> {
    match normalize_pcode_runtime_call_name(callee).as_str() {
        "range" => {
            let addr = evaluate_pcode_runtime_string_expr(
                args.first()?,
                string_states,
                scalar_states,
                names,
            )?;
            if !pcode_is_single_cell_addr(&addr) {
                return None;
            }
            let sheet = target.and_then(|target| {
                pcode_workbook_sheet_name_from_expr(target, string_states, scalar_states, names)
            });
            let (sheet_from_addr, addr) = split_pcode_sheet_addr(&addr);
            match sheet.or(sheet_from_addr.map(str::to_string)) {
                Some(sheet) => names
                    .host_data
                    .sheet_cell_by_addr(&sheet, addr)
                    .map(str::to_string),
                None => names.host_data.cell_by_addr(addr).map(str::to_string),
            }
        }
        "cells" => {
            let row = pcode_runtime_usize_arg(args.first()?, string_states, scalar_states, names)?;
            let col = pcode_runtime_usize_arg(args.get(1)?, string_states, scalar_states, names)?;
            let sheet = target.and_then(|target| {
                pcode_workbook_sheet_name_from_expr(target, string_states, scalar_states, names)
            });
            match sheet {
                Some(sheet) => names
                    .host_data
                    .sheet_cell_by_row_col(&sheet, row, col)
                    .map(str::to_string),
                None => names
                    .host_data
                    .cell_by_row_col(row, col)
                    .map(str::to_string),
            }
        }
        _ => None,
    }
}

pub(crate) fn pcode_workbook_sheet_name_from_expr(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<String> {
    match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            let callee = names.identifier(*id).or_else(|| names.member(*id))?;
            if matches!(
                normalize_pcode_runtime_call_name(callee).as_str(),
                "sheets" | "worksheets"
            ) {
                evaluate_pcode_runtime_string_expr(
                    args.first()?,
                    string_states,
                    scalar_states,
                    names,
                )
            } else {
                None
            }
        }
        PcodeLiftedExpr::TargetedMemberCall { id, args, .. } => {
            let callee = render_member(*id, names);
            if matches!(
                normalize_pcode_runtime_call_name(&callee).as_str(),
                "sheets" | "worksheets"
            ) {
                evaluate_pcode_runtime_string_expr(
                    args.first()?,
                    string_states,
                    scalar_states,
                    names,
                )
            } else {
                None
            }
        }
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr,
        } => pcode_workbook_sheet_name_from_expr(expr, string_states, scalar_states, names),
        _ => None,
    }
}

pub(crate) fn pcode_runtime_usize_arg(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<usize> {
    match evaluate_pcode_runtime_scalar_expr(expr, string_states, scalar_states, names)? {
        PcodeRuntimeScalar::Number(value) if value.is_finite() && value >= 1.0 => {
            Some(value.round() as usize)
        }
        PcodeRuntimeScalar::String(value) => value.trim().parse::<usize>().ok(),
        _ => None,
    }
}

pub(crate) fn pcode_runtime_zero_based_usize_arg(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<usize> {
    match evaluate_pcode_runtime_scalar_expr(expr, string_states, scalar_states, names)? {
        PcodeRuntimeScalar::Number(value) if value.is_finite() && value >= 0.0 => {
            Some(value.round() as usize)
        }
        PcodeRuntimeScalar::String(value) => value.trim().parse::<usize>().ok(),
        _ => None,
    }
}

pub(crate) fn pcode_column_name(mut index: usize) -> Option<String> {
    if index == 0 {
        return None;
    }
    let mut chars = Vec::new();
    while index > 0 {
        index -= 1;
        chars.push((b'A' + (index % 26) as u8) as char);
        index /= 26;
    }
    chars.reverse();
    Some(chars.into_iter().collect())
}

pub(crate) fn split_pcode_sheet_addr(addr: &str) -> (Option<&str>, &str) {
    let trimmed = addr.trim().trim_matches('"');
    if let Some((sheet, cell)) = trimmed.rsplit_once('!') {
        (
            Some(sheet.trim_matches('\'').trim()),
            cell.trim().trim_start_matches('$'),
        )
    } else {
        (None, trimmed.trim_start_matches('$'))
    }
}

pub(crate) fn pcode_is_single_cell_addr(addr: &str) -> bool {
    let (_, addr) = split_pcode_sheet_addr(addr);
    let addr = addr.trim().trim_start_matches('$');
    if addr.contains(':') || addr.is_empty() {
        return false;
    }
    let mut seen_letter = false;
    let mut seen_digit = false;
    let mut in_digits = false;
    for ch in addr.chars() {
        if ch == '$' {
            continue;
        }
        if ch.is_ascii_alphabetic() && !in_digits {
            seen_letter = true;
        } else if ch.is_ascii_digit() {
            in_digits = true;
            seen_digit = true;
        } else {
            return false;
        }
    }
    seen_letter && seen_digit
}

pub(crate) fn normalize_pcode_cell_addr(addr: &str) -> String {
    let (_, addr) = split_pcode_sheet_addr(addr);
    addr.trim().trim_start_matches('$').to_ascii_uppercase()
}

pub(crate) fn normalize_pcode_host_name(name: &str) -> String {
    name.trim_matches('\'').trim().to_ascii_lowercase()
}
