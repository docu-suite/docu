use crate::model::{PcodeLiftedExpr, PcodeLiftedStatement, redim_preserves_values};
use crate::name_map::PcodeNameMap;
use crate::rendering::{
    render_identifier, render_lifted_args_with_names, render_lifted_expr_with_names,
    render_special_stack_operands,
};

pub(crate) fn render_source_like_lifted_statement_with_names(
    statement: &PcodeLiftedStatement,
    names: &PcodeNameMap,
    for_variable: Option<&str>,
) -> Option<String> {
    match statement {
        PcodeLiftedStatement::Conditional { name, condition } => {
            Some(render_conditional_statement(name, condition, names))
        }
        PcodeLiftedStatement::StackOperands { name, operands } => {
            render_for_control_statement(name, operands, names, for_variable)
                .or_else(|| render_special_stack_operands(name, operands, names))
        }
        _ => None,
    }
}

pub(crate) fn render_for_control_statement(
    name: &str,
    operands: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
    for_variable: Option<&str>,
) -> Option<String> {
    match (name, operands) {
        ("For", [start, end]) => {
            let start = render_lifted_expr_with_names(start, names);
            let end = render_lifted_expr_with_names(end, names);
            Some(match for_variable {
                Some(variable) => format!("For {variable} = {start} To {end}"),
                None => format!("For {start} To {end}"),
            })
        }
        ("ForStep", [start, end, step]) => {
            let start = render_lifted_expr_with_names(start, names);
            let end = render_lifted_expr_with_names(end, names);
            let step = render_lifted_expr_with_names(step, names);
            Some(match for_variable {
                Some(variable) => format!("For {variable} = {start} To {end} Step {step}"),
                None => format!("For {start} To {end} Step {step}"),
            })
        }
        ("ForEach", [collection]) => {
            let collection = render_lifted_expr_with_names(collection, names);
            Some(match for_variable {
                Some(variable) => format!("For Each {variable} In {collection}"),
                None => format!("For Each {collection}"),
            })
        }
        _ => None,
    }
}

pub(crate) fn render_conditional_statement(
    name: &str,
    condition: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> String {
    let condition = render_lifted_expr_with_names(condition, names);
    match name {
        "If" | "IfBlock" => format!("If {condition} Then"),
        "ElseIfBlock" => format!("ElseIf {condition} Then"),
        "LbIf" => format!("#If {condition} Then"),
        "LbElseIf" => format!("#ElseIf {condition} Then"),
        "DoWhile" => format!("Do While {condition}"),
        "DoUntil" => format!("Do Until {condition}"),
        "LoopWhile" => format!("Loop While {condition}"),
        "LoopUntil" => format!("Loop Until {condition}"),
        _ => format!("{name} {condition}"),
    }
}

pub(crate) fn should_render_structured_conditional_source_like(name: &str) -> bool {
    matches!(
        name,
        "If" | "IfBlock"
            | "ElseIfBlock"
            | "LbIf"
            | "LbElseIf"
            | "DoWhile"
            | "DoUntil"
            | "LoopWhile"
            | "LoopUntil"
    )
}

pub(crate) fn render_redim_statement(
    name: &str,
    op_type: u16,
    fixed_operands: &[u16],
    stack_operands: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
    type_name: Option<&str>,
) -> String {
    let target = render_identifier(fixed_operands[0], names);
    let dimensions = (fixed_operands[1] as usize).max(1);
    let bounds = render_array_bounds(stack_operands, dimensions, names);
    let preserve = if redim_preserves_values(op_type) {
        " Preserve"
    } else {
        ""
    };
    let mut rendered = format!("ReDim{preserve} {target}({bounds})");
    if name == "RedimAs" {
        if let Some(type_name) = type_name {
            rendered.push_str(&format!(" As {type_name}"));
        } else if let Some(type_ref) = fixed_operands.get(2) {
            rendered.push_str(&format!(" As type_ref=0x{type_ref:04x}"));
        }
    }
    rendered
}

pub(crate) fn render_array_bounds(
    stack_operands: &[PcodeLiftedExpr],
    dimensions: usize,
    names: &PcodeNameMap,
) -> String {
    if stack_operands.len() == dimensions * 2 {
        stack_operands
            .chunks_exact(2)
            .map(|chunk| {
                if matches!(chunk[0], PcodeLiftedExpr::DefaultArg) {
                    return render_lifted_expr_with_names(&chunk[1], names);
                }
                format!(
                    "{} To {}",
                    render_lifted_expr_with_names(&chunk[0], names),
                    render_lifted_expr_with_names(&chunk[1], names)
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        render_lifted_args_with_names(stack_operands, names)
    }
}

pub(crate) fn render_procedure_kind(kind: &str) -> &str {
    match kind {
        "sub" => "Sub",
        "function" => "Function",
        "property" => "Property",
        _ => kind,
    }
}

pub(crate) fn render_procedure_end_kind(kind: &str) -> &str {
    match kind {
        "sub" => "End Sub",
        "function" => "End Function",
        "property" => "End Property",
        _ => "proc_end",
    }
}

pub(crate) fn is_hidden_decompiled_marker(name: &str) -> bool {
    matches!(
        name,
        "BoS"
            | "BoSImplicit"
            | "BoL"
            | "LbMark"
            | "LineCont"
            | "LineSentinel"
            | "Dim"
            | "DimImplicit"
            | "Option"
            | "OptionBase"
            | "Imp"
            | "ConstFuncExpr"
            | "CaseDone"
            | "FuncDefnAttributes"
            | "SetStmt"
            | "StartForVariable"
            | "EndForVariable"
            | "StartWithExpr"
    )
}

pub(crate) fn is_hidden_lifted_ir_marker(statement: &PcodeLiftedStatement) -> bool {
    match statement {
        PcodeLiftedStatement::Opcode {
            name:
                "BoSImplicit" | "CaseDone" | "ConstFuncExpr" | "Dim" | "DimImplicit" | "EndForVariable"
                | "FuncDefnAttributes" | "LbMark" | "LineCont" | "LineSentinel" | "Option"
                | "OptionBase" | "SetStmt" | "StartForVariable" | "StartWithExpr",
        } => true,
        PcodeLiftedStatement::Marker {
            name:
                "CaseDone" | "ConstFuncExpr" | "Dim" | "DimImplicit" | "EndForVariable"
                | "FuncDefnAttributes" | "LbMark" | "LineSentinel" | "Option" | "SetStmt"
                | "StartForVariable",
            ..
        } => true,
        PcodeLiftedStatement::ValueOperands {
            name: "FuncDefnAttributes",
            ..
        } => true,
        PcodeLiftedStatement::StackOperands {
            name: "EndForVariable" | "FuncDefnAttributes",
            ..
        } => true,
        PcodeLiftedStatement::Marker {
            name: "BoS",
            id: None,
            op_type: None | Some(0),
            value: None | Some(0),
            operands,
        } => operands.is_empty(),
        _ => false,
    }
}

pub(crate) fn is_redim_implicit_marker_tail(
    statements: &[PcodeLiftedStatement],
    index: usize,
) -> bool {
    matches!(
        statements.get(index),
        Some(PcodeLiftedStatement::Opcode { name: "Imp" })
            | Some(PcodeLiftedStatement::Marker { name: "Imp", .. })
    ) && matches!(
        index
            .checked_sub(1)
            .and_then(|previous| statements.get(previous)),
        Some(PcodeLiftedStatement::FixedAndStackOperands {
            name: "Redim" | "RedimAs",
            ..
        })
    )
}
