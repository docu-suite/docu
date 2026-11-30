use std::collections::BTreeMap;

use crate::control_flow::normalize_edge_target;
use crate::model::{PcodeLiftedLine, PcodeLiftedStatement};

pub(crate) fn collect_structured_if_false_targets(
    lines: &[PcodeLiftedLine],
) -> BTreeMap<usize, usize> {
    let active_lines = lines
        .iter()
        .filter(|line| !line.statements.is_empty())
        .map(|line| line.index)
        .collect::<Vec<_>>();
    let line_positions = active_lines
        .iter()
        .enumerate()
        .map(|(index, line)| (*line, index))
        .collect::<BTreeMap<_, _>>();
    let mut targets = BTreeMap::new();
    for (index, line) in lines.iter().enumerate() {
        if !line.statements.iter().any(is_structured_if_condition) {
            continue;
        }
        if let Some(target) =
            find_structured_if_false_target(lines, &active_lines, &line_positions, index)
        {
            targets.insert(line.index, target);
        }
    }
    targets
}

pub(crate) fn collect_structured_else_skip_targets(
    lines: &[PcodeLiftedLine],
) -> BTreeMap<usize, usize> {
    let active_lines = lines
        .iter()
        .filter(|line| !line.statements.is_empty())
        .map(|line| line.index)
        .collect::<Vec<_>>();
    let line_positions = active_lines
        .iter()
        .enumerate()
        .map(|(index, line)| (*line, index))
        .collect::<BTreeMap<_, _>>();
    let mut targets = BTreeMap::new();

    for (index, line) in lines.iter().enumerate() {
        if !line.statements.iter().any(is_structured_else_skip_marker) {
            continue;
        }
        if let Some(target) =
            find_structured_region_end_target(lines, &active_lines, &line_positions, index)
        {
            targets.insert(line.index, target);
        }
    }

    targets
}

fn find_structured_region_end_target(
    lines: &[PcodeLiftedLine],
    active_lines: &[usize],
    line_positions: &BTreeMap<usize, usize>,
    start_index: usize,
) -> Option<usize> {
    let mut depth = 0usize;
    for line in lines.iter().skip(start_index + 1) {
        for statement in &line.statements {
            if is_structured_if_start_condition(statement) {
                depth += 1;
                continue;
            }
            if is_structured_endif(statement) {
                if depth == 0 {
                    return normalize_edge_target(active_lines, line_positions, line.index);
                }
                depth -= 1;
            }
        }
    }
    None
}

fn find_structured_if_false_target(
    lines: &[PcodeLiftedLine],
    active_lines: &[usize],
    line_positions: &BTreeMap<usize, usize>,
    start_index: usize,
) -> Option<usize> {
    let mut depth = 0usize;
    for line in lines.iter().skip(start_index + 1) {
        for statement in &line.statements {
            if is_structured_else_boundary(statement) && depth == 0 {
                return Some(line.index);
            }
            if is_structured_else_boundary(statement) {
                continue;
            }
            if is_structured_if_start_condition(statement) {
                depth += 1;
                continue;
            }
            if is_structured_endif(statement) {
                if depth == 0 {
                    return normalize_edge_target(active_lines, line_positions, line.index);
                }
                depth -= 1;
            }
        }
    }
    None
}

pub(crate) fn is_structured_if_condition(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::Conditional {
            name: "IfBlock" | "ElseIfBlock" | "LbIf" | "LbElseIf",
            ..
        } | PcodeLiftedStatement::ValueOperands {
            name: "IfBlock" | "ElseIfBlock" | "If",
            ..
        }
    )
}

fn is_structured_if_start_condition(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::Conditional {
            name: "IfBlock" | "LbIf",
            ..
        } | PcodeLiftedStatement::ValueOperands {
            name: "IfBlock" | "If",
            ..
        }
    )
}

fn is_structured_else_boundary(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::Opcode {
            name: "ElseBlock" | "ElseIfBlock"
        } | PcodeLiftedStatement::Conditional {
            name: "ElseIfBlock",
            ..
        } | PcodeLiftedStatement::ValueOperands {
            name: "ElseIfBlock",
            ..
        } | PcodeLiftedStatement::Marker {
            name: "ElseBlock" | "ElseIfBlock",
            ..
        }
    )
}

fn is_structured_else_block(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::Opcode { name: "ElseBlock" }
            | PcodeLiftedStatement::Marker {
                name: "ElseBlock",
                ..
            }
    )
}

fn is_structured_else_skip_marker(statement: &PcodeLiftedStatement) -> bool {
    is_structured_else_block(statement)
        || matches!(
            statement,
            PcodeLiftedStatement::Conditional {
                name: "ElseIfBlock",
                ..
            } | PcodeLiftedStatement::ValueOperands {
                name: "ElseIfBlock",
                ..
            } | PcodeLiftedStatement::Marker {
                name: "ElseIfBlock",
                ..
            }
        )
}

fn is_structured_endif(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::Opcode {
            name: "EndIfBlock" | "LbEndIf"
        } | PcodeLiftedStatement::Marker {
            name: "LbEndIf",
            ..
        }
    )
}
