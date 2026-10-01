use crate::control_flow::{PcodeCaseTargets, PcodeLabelMap, PcodeLoopTargets};
use crate::model::{PcodeControlKind, PcodeControlRecord, PcodeLiftedStatement};
use crate::name_map::PcodeNameMap;
use crate::rendering::{render_lifted_args, render_lifted_expr, render_lifted_marker};

pub(crate) fn build_control_record(
    statement: &PcodeLiftedStatement,
    next_line: Option<usize>,
    labels: &PcodeLabelMap,
    procedure_index: Option<usize>,
    structured_false_target: Option<usize>,
    structured_else_skip_target: Option<usize>,
    loop_targets: Option<&PcodeLoopTargets>,
    loop_exit_target: Option<usize>,
    case_targets: Option<&PcodeCaseTargets>,
) -> Option<PcodeControlRecord> {
    match statement {
        PcodeLiftedStatement::ProcedureStart { operand } => Some(PcodeControlRecord {
            kind: PcodeControlKind::ProcedureStart,
            text: format!("proc_start operand=0x{operand:08x}"),
            target_id: None,
            target_line: None,
            target_lines: Vec::new(),
            fallthrough_line: next_line,
            skip_line: None,
        }),
        PcodeLiftedStatement::ProcedureEnd => Some(PcodeControlRecord {
            kind: PcodeControlKind::ProcedureEnd,
            text: "proc_end".to_string(),
            target_id: None,
            target_line: None,
            target_lines: Vec::new(),
            fallthrough_line: None,
            skip_line: None,
        }),
        PcodeLiftedStatement::Conditional {
            name: "While",
            condition,
        } => {
            let target_line = loop_targets
                .and_then(|targets| targets.target_line)
                .or(next_line);
            let fallthrough_line = loop_targets
                .and_then(|targets| targets.fallthrough_line)
                .or(next_line);
            Some(PcodeControlRecord {
                kind: PcodeControlKind::Loop,
                text: format!(
                    "While condition={} body_fallthrough={} exit_target={}",
                    render_lifted_expr(condition),
                    render_next_line(fallthrough_line),
                    render_next_line(target_line)
                ),
                target_id: None,
                target_line,
                target_lines: Vec::new(),
                fallthrough_line,
                skip_line: None,
            })
        }
        PcodeLiftedStatement::Conditional {
            name: name @ ("LoopWhile" | "LoopUntil"),
            condition,
        } => {
            let target_line = loop_targets.and_then(|targets| targets.target_line);
            let fallthrough_line = loop_targets
                .and_then(|targets| targets.fallthrough_line)
                .or(next_line);
            Some(PcodeControlRecord {
                kind: PcodeControlKind::Loop,
                text: format!(
                    "{name} condition={} back_target={} fallthrough={}",
                    render_lifted_expr(condition),
                    render_next_line(target_line),
                    render_next_line(fallthrough_line)
                ),
                target_id: None,
                target_line,
                target_lines: Vec::new(),
                fallthrough_line,
                skip_line: None,
            })
        }
        PcodeLiftedStatement::Conditional { name, condition } => {
            let next = render_next_line(next_line);
            let false_target = structured_false_target.or(next_line);
            let skip_line = (*name == "ElseIfBlock")
                .then_some(())
                .and(structured_else_skip_target);
            Some(PcodeControlRecord {
                kind: PcodeControlKind::Conditional,
                text: format!(
                    "{name} condition={} true_fallthrough={next} false_target={}",
                    render_lifted_expr(condition),
                    render_next_line(false_target)
                ),
                target_id: None,
                target_line: false_target,
                target_lines: Vec::new(),
                fallthrough_line: next_line,
                skip_line,
            })
        }
        PcodeLiftedStatement::Opcode { name } if is_loop_end(statement) => {
            let target_line = loop_targets.and_then(|targets| targets.target_line);
            let fallthrough_line = loop_targets
                .and_then(|targets| targets.fallthrough_line)
                .or(next_line);
            Some(PcodeControlRecord {
                kind: PcodeControlKind::Loop,
                text: format!(
                    "{name} back_target={} fallthrough={}",
                    render_next_line(target_line),
                    render_next_line(fallthrough_line)
                ),
                target_id: None,
                target_line,
                target_lines: Vec::new(),
                fallthrough_line,
                skip_line: None,
            })
        }
        PcodeLiftedStatement::Opcode { name: "ElseBlock" }
        | PcodeLiftedStatement::Marker {
            name: "ElseBlock", ..
        } => Some(PcodeControlRecord {
            kind: PcodeControlKind::Branch,
            text: format!(
                "ElseBlock skip_target={}",
                render_next_line(structured_else_skip_target)
            ),
            target_id: None,
            target_line: structured_else_skip_target,
            target_lines: Vec::new(),
            fallthrough_line: next_line,
            skip_line: None,
        }),
        PcodeLiftedStatement::Marker {
            name,
            id,
            op_type,
            value,
            operands,
        } => build_control_marker(
            name,
            *id,
            *op_type,
            *value,
            operands,
            next_line,
            labels,
            procedure_index,
        ),
        PcodeLiftedStatement::Opcode {
            name: name @ ("ExitFor" | "ExitDo"),
        } => Some(PcodeControlRecord {
            kind: PcodeControlKind::Branch,
            text: format!("{name} exit_target={}", render_next_line(loop_exit_target)),
            target_id: None,
            target_line: loop_exit_target,
            target_lines: Vec::new(),
            fallthrough_line: None,
            skip_line: None,
        }),
        PcodeLiftedStatement::Opcode { name: "CaseElse" } => Some(PcodeControlRecord {
            kind: PcodeControlKind::Case,
            text: format!(
                "CaseElse false_target={} fallthrough={}",
                render_next_line(case_targets.and_then(|targets| targets.false_target_line)),
                render_next_line(case_targets.and_then(|targets| targets.fallthrough_line))
            ),
            target_id: None,
            target_line: case_targets.and_then(|targets| targets.false_target_line),
            target_lines: Vec::new(),
            fallthrough_line: case_targets.and_then(|targets| targets.fallthrough_line),
            skip_line: None,
        }),
        PcodeLiftedStatement::Opcode { name } if is_structural_control_opcode(name) => {
            Some(PcodeControlRecord {
                kind: PcodeControlKind::Structural,
                text: (*name).to_string(),
                target_id: None,
                target_line: None,
                target_lines: Vec::new(),
                fallthrough_line: next_line,
                skip_line: None,
            })
        }
        PcodeLiftedStatement::StackOperands { name, operands } if is_stack_control_opcode(name) => {
            let target_line = loop_targets.and_then(|targets| targets.target_line);
            let fallthrough_line = loop_targets
                .and_then(|targets| targets.fallthrough_line)
                .or(next_line);
            let case_target_line = case_targets.and_then(|targets| targets.false_target_line);
            let case_fallthrough_line = case_targets.and_then(|targets| targets.fallthrough_line);
            Some(PcodeControlRecord {
                kind: stack_control_kind(name),
                text: if is_for_loop_name(name) {
                    format!(
                        "{name} {} body_fallthrough={} exit_target={}",
                        render_lifted_args(operands),
                        render_next_line(fallthrough_line),
                        render_next_line(target_line)
                    )
                } else if is_case_control_name(name) {
                    format!(
                        "{name} {} false_target={} fallthrough={}",
                        render_lifted_args(operands),
                        render_next_line(case_target_line),
                        render_next_line(case_fallthrough_line)
                    )
                } else {
                    format!("{name} {}", render_lifted_args(operands))
                },
                target_id: None,
                target_line: if is_case_control_name(name) {
                    case_target_line
                } else {
                    target_line
                },
                target_lines: Vec::new(),
                fallthrough_line: if is_case_control_name(name) {
                    case_fallthrough_line
                } else {
                    fallthrough_line
                },
                skip_line: None,
            })
        }
        PcodeLiftedStatement::ValueOperands {
            name,
            value,
            operands,
        } if is_value_control_opcode(name) => {
            let false_target = structured_false_target.or(next_line);
            let skip_line = (*name == "ElseIfBlock")
                .then_some(())
                .and(structured_else_skip_target);
            Some(PcodeControlRecord {
                kind: PcodeControlKind::Conditional,
                text: format!(
                    "{name} value=0x{value:04x} operands=[{}] true_fallthrough={} false_target={}",
                    render_lifted_args(operands),
                    render_next_line(next_line),
                    render_next_line(false_target)
                ),
                target_id: None,
                target_line: false_target,
                target_lines: Vec::new(),
                fallthrough_line: next_line,
                skip_line,
            })
        }
        PcodeLiftedStatement::FixedAndStackOperands {
            name,
            fixed_operands,
            stack_operands,
            ..
        } if is_on_go_branch_opcode(name) => {
            let target_lines = on_go_target_operands(fixed_operands)
                .iter()
                .filter_map(|operand| resolve_label(labels, procedure_index, *operand))
                .collect::<Vec<_>>();
            let selector = render_lifted_args(stack_operands);
            let targets = on_go_target_operands(fixed_operands)
                .iter()
                .map(|operand| format!("0x{operand:04x}"))
                .collect::<Vec<_>>()
                .join(",");
            Some(PcodeControlRecord {
                kind: PcodeControlKind::Branch,
                text: format!(
                    "{name} selector=[{selector}] targets=[{targets}] fallthrough={}",
                    render_next_line(next_line)
                ),
                target_id: None,
                target_line: None,
                target_lines,
                fallthrough_line: next_line,
                skip_line: None,
            })
        }
        PcodeLiftedStatement::FixedAndStackOperands {
            name,
            fixed_operands,
            stack_operands,
            ..
        } if is_fixed_stack_control_opcode(name) => {
            let fixed_operands = fixed_operands
                .iter()
                .map(|operand| format!("0x{operand:04x}"))
                .collect::<Vec<_>>()
                .join(",");
            let target_line = loop_targets.and_then(|targets| targets.target_line);
            let fallthrough_line = loop_targets
                .and_then(|targets| targets.fallthrough_line)
                .or(next_line);
            let is_select_case = *name == "SelectCase";
            Some(PcodeControlRecord {
                kind: if is_select_case {
                    PcodeControlKind::Case
                } else {
                    PcodeControlKind::Loop
                },
                text: if is_select_case {
                    format!(
                        "{name} operands=[{fixed_operands}] stack=[{}]",
                        render_lifted_args(stack_operands)
                    )
                } else {
                    format!(
                        "{name} operands=[{fixed_operands}] stack=[{}] body_fallthrough={} exit_target={}",
                        render_lifted_args(stack_operands),
                        render_next_line(fallthrough_line),
                        render_next_line(target_line)
                    )
                },
                target_id: None,
                target_line: if is_select_case { None } else { target_line },
                target_lines: Vec::new(),
                fallthrough_line: if is_select_case {
                    next_line
                } else {
                    fallthrough_line
                },
                skip_line: None,
            })
        }
        _ => None,
    }
}

fn build_control_marker(
    name: &str,
    id: Option<u16>,
    op_type: Option<u16>,
    value: Option<u32>,
    operands: &[u16],
    next_line: Option<usize>,
    labels: &PcodeLabelMap,
    procedure_index: Option<usize>,
) -> Option<PcodeControlRecord> {
    let target_line = id.and_then(|id| resolve_label(labels, procedure_index, id));
    match name {
        "Label" | "LbIf" | "LbElseIf" | "LbMark" => Some(PcodeControlRecord {
            kind: PcodeControlKind::Label,
            text: format!("{name} {}", render_optional_id(id)),
            target_id: id,
            target_line,
            target_lines: Vec::new(),
            fallthrough_line: next_line,
            skip_line: None,
        }),
        "Resume" if is_resume_next_marker(id, op_type) => Some(PcodeControlRecord {
            kind: PcodeControlKind::Branch,
            text: format!("ResumeNext fallthrough={}", render_next_line(next_line)),
            target_id: id,
            target_line: None,
            target_lines: Vec::new(),
            fallthrough_line: next_line,
            skip_line: None,
        }),
        "OnError" if is_on_error_resume_next_marker(id, op_type) => Some(PcodeControlRecord {
            kind: PcodeControlKind::Branch,
            text: format!(
                "OnErrorResumeNext fallthrough={}",
                render_next_line(next_line)
            ),
            target_id: id,
            target_line: None,
            target_lines: Vec::new(),
            fallthrough_line: next_line,
            skip_line: None,
        }),
        "OnError" if is_on_error_goto_zero_marker(id, op_type) => Some(PcodeControlRecord {
            kind: PcodeControlKind::Branch,
            text: format!("OnErrorGoTo0 fallthrough={}", render_next_line(next_line)),
            target_id: id,
            target_line: None,
            target_lines: Vec::new(),
            fallthrough_line: next_line,
            skip_line: None,
        }),
        "OnError" if is_on_error_goto_minus_one_marker(id, op_type) => Some(PcodeControlRecord {
            kind: PcodeControlKind::Branch,
            text: format!(
                "OnErrorGoToMinus1 fallthrough={}",
                render_next_line(next_line)
            ),
            target_id: id,
            target_line: None,
            target_lines: Vec::new(),
            fallthrough_line: next_line,
            skip_line: None,
        }),
        "GoTo" | "GoSub" | "Resume" | "OnError" => Some(PcodeControlRecord {
            kind: PcodeControlKind::Branch,
            text: format!(
                "{name} target={} fallthrough={}",
                render_optional_id(id),
                render_next_line(next_line)
            ),
            target_id: id,
            target_line,
            target_lines: Vec::new(),
            fallthrough_line: next_line,
            skip_line: None,
        }),
        "OnGoto" | "OnGosub" => Some(PcodeControlRecord {
            kind: PcodeControlKind::Branch,
            text: format!(
                "{name} value={} targets=[{}] fallthrough={}",
                render_optional_value(value),
                render_u16_operands(operands),
                render_next_line(next_line)
            ),
            target_id: id,
            target_line,
            target_lines: operands
                .iter()
                .filter_map(|operand| resolve_label(labels, procedure_index, *operand))
                .collect(),
            fallthrough_line: next_line,
            skip_line: None,
        }),
        _ if name.starts_with("Case") => Some(PcodeControlRecord {
            kind: PcodeControlKind::Case,
            text: render_lifted_marker(
                name,
                id,
                op_type,
                value,
                operands,
                &PcodeNameMap::default(),
            ),
            target_id: id,
            target_line,
            target_lines: Vec::new(),
            fallthrough_line: next_line,
            skip_line: None,
        }),
        _ => None,
    }
}

pub(crate) fn is_resume_next_marker(id: Option<u16>, op_type: Option<u16>) -> bool {
    id == Some(0) && op_type == Some(1)
}

pub(crate) fn is_on_error_resume_next_marker(id: Option<u16>, op_type: Option<u16>) -> bool {
    id == Some(0) && op_type == Some(1)
}

pub(crate) fn is_on_error_goto_zero_marker(id: Option<u16>, op_type: Option<u16>) -> bool {
    id == Some(0) && op_type == Some(2)
}

pub(crate) fn is_on_error_goto_minus_one_marker(id: Option<u16>, op_type: Option<u16>) -> bool {
    id == Some(0) && op_type == Some(0x10)
}

fn is_on_go_branch_opcode(name: &str) -> bool {
    matches!(name, "OnGosub" | "OnGoto")
}

pub(crate) fn on_go_target_operands(operands: &[u16]) -> &[u16] {
    // Generated Excel fixture evidence shows `On <expr> GoSub/GoTo <labels>`
    // stores a byte count before the label ids.
    if let Some((byte_count, labels)) = operands.split_first() {
        if usize::from(*byte_count) == labels.len() * 2 {
            return labels;
        }
    }
    operands
}

fn resolve_label(labels: &PcodeLabelMap, procedure_index: Option<usize>, id: u16) -> Option<usize> {
    labels
        .get(&(procedure_index, id))
        .copied()
        .or_else(|| labels.get(&(None, id)).copied())
}

fn stack_control_kind(name: &str) -> PcodeControlKind {
    if is_for_loop_name(name) || name == "While" {
        PcodeControlKind::Loop
    } else if is_case_control_name(name) || name == "SelectCase" {
        PcodeControlKind::Case
    } else {
        PcodeControlKind::Structural
    }
}

fn is_for_loop_name(name: &str) -> bool {
    matches!(name, "For" | "ForStep" | "ForEach")
}

fn is_case_control_name(name: &str) -> bool {
    matches!(
        name,
        "Case" | "CaseTo" | "CaseGt" | "CaseLt" | "CaseGe" | "CaseLe" | "CaseNe" | "CaseEq"
    )
}

fn render_optional_id(id: Option<u16>) -> String {
    id.map(|id| format!("id(0x{id:04x})"))
        .unwrap_or_else(|| "<none>".to_string())
}

fn render_optional_value(value: Option<u32>) -> String {
    value
        .map(|value| format!("0x{value:04x}"))
        .unwrap_or_else(|| "<none>".to_string())
}

fn render_u16_operands(operands: &[u16]) -> String {
    operands
        .iter()
        .map(|operand| format!("0x{operand:04x}"))
        .collect::<Vec<_>>()
        .join(",")
}

pub(crate) fn render_next_line(next_line: Option<usize>) -> String {
    next_line
        .map(|line| format!("Line #{line}"))
        .unwrap_or_else(|| "<end>".to_string())
}

fn is_loop_end(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::Opcode {
            name: "Next" | "Wend" | "Loop"
        } | PcodeLiftedStatement::Conditional {
            name: "LoopWhile" | "LoopUntil",
            ..
        }
    )
}

fn is_structural_control_opcode(name: &str) -> bool {
    matches!(
        name,
        "EndIfBlock"
            | "ElseBlock"
            | "ElseIfBlock"
            | "EndSelect"
            | "EndCase"
            | "EndFor"
            | "EndForVariable"
            | "Next"
            | "ExitDo"
            | "ExitFor"
            | "ExitFunc"
            | "ExitSub"
            | "Stop"
            | "End"
    )
}

fn is_stack_control_opcode(name: &str) -> bool {
    matches!(
        name,
        "SelectCase"
            | "Case"
            | "CaseTo"
            | "CaseGt"
            | "CaseLt"
            | "CaseGe"
            | "CaseLe"
            | "CaseNe"
            | "CaseEq"
            | "For"
            | "ForStep"
            | "ForEach"
            | "While"
            | "With"
    )
}

fn is_value_control_opcode(name: &str) -> bool {
    matches!(
        name,
        "If" | "IfBlock" | "ElseIfBlock" | "DoWhile" | "DoUntil"
    )
}

fn is_fixed_stack_control_opcode(name: &str) -> bool {
    matches!(name, "Stack" | "For" | "ForStep" | "ForEach" | "SelectCase")
}
