use docu_core::excel::CellRef;

use crate::parser::{Expr, ExprKind, ParsedCellRef};

use super::display_utils::unwrap_str_literal;
use super::reference_utils::format_relative_cell_ref;

pub(super) fn arg_type_accepts_reference(arg_type: Option<u32>) -> bool {
    arg_type.map(|value| value & 0x08 != 0).unwrap_or(false)
}

pub(super) fn set_name_label_from_expr(expr: &Expr) -> Option<String> {
    let ExprKind::FunctionCall { name, args } = &expr.kind else {
        return None;
    };
    let function = function_name_literal(name)?;
    if !matches!(
        function.to_ascii_uppercase().as_str(),
        "SET.NAME" | "DEFINE.NAME"
    ) {
        return None;
    }
    args.first()
        .map(|arg| unwrap_str_literal(&arg.text).to_ascii_lowercase())
        .filter(|label| !label.is_empty())
}

pub(super) fn expr_references_name(expr: &Expr, label: &str) -> bool {
    match &expr.kind {
        ExprKind::Name(name) | ExprKind::DefinedName { name, .. } => {
            name.eq_ignore_ascii_case(label)
        }
        ExprKind::FunctionCall { name, args } => {
            expr_references_name(name, label)
                || args.iter().any(|arg| expr_references_name(arg, label))
        }
        ExprKind::Array(values) => values
            .iter()
            .any(|value| expr_references_name(value, label)),
        ExprKind::Group(inner) => expr_references_name(inner, label),
        ExprKind::Unary { expr, .. } => expr_references_name(expr, label),
        ExprKind::Binary { left, right, .. } => {
            expr_references_name(left, label) || expr_references_name(right, label)
        }
        ExprKind::Range {
            start,
            end,
            selected,
        } => {
            expr_references_name_in_cell_ref(start, label)
                || expr_references_name_in_cell_ref(end, label)
                || selected
                    .as_ref()
                    .is_some_and(|cell| expr_references_name_in_cell_ref(cell, label))
        }
        ExprKind::Cell(_)
        | ExprKind::Empty
        | ExprKind::Number(_)
        | ExprKind::Text(_)
        | ExprKind::Bool(_)
        | ExprKind::Error(_) => false,
    }
}

fn expr_references_name_in_cell_ref(_cell: &ParsedCellRef, _label: &str) -> bool {
    false
}

pub(super) fn function_name_literal(expr: &Expr) -> Option<String> {
    match &expr.kind {
        ExprKind::Name(name) => Some(name.clone()),
        ExprKind::Text(text) => Some(text.clone()),
        ExprKind::DefinedName { name, .. } => Some(name.clone()),
        _ => None,
    }
}

pub(super) fn user_call_target_text(current: &CellRef, target: &CellRef, arg: &Expr) -> String {
    if matches!(&arg.kind, ExprKind::Cell(_)) {
        return format_relative_cell_ref(current, target);
    }
    arg.text.replace('$', "")
}
