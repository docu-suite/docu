use std::collections::BTreeMap;

use crate::control_flow::{
    active_pcode_lines, line_positions, next_active_line, previous_active_line,
};
use crate::model::{PcodeLiftedLine, PcodeLiftedStatement};

#[derive(Debug, Clone, Copy)]
pub(crate) struct PcodeLoopTargets {
    pub(crate) target_line: Option<usize>,
    pub(crate) fallthrough_line: Option<usize>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PcodeCaseTargets {
    pub(crate) false_target_line: Option<usize>,
    pub(crate) fallthrough_line: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PcodeLoopKind {
    For,
    While,
    Do,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PcodeLoopRange {
    pub(crate) kind: PcodeLoopKind,
    pub(crate) start_line: usize,
    pub(crate) end_line: usize,
    pub(crate) exit_line: Option<usize>,
}

pub(crate) fn collect_loop_targets(lines: &[PcodeLiftedLine]) -> BTreeMap<usize, PcodeLoopTargets> {
    let mut targets = collect_for_loop_targets(lines);
    targets.extend(collect_while_loop_targets(lines));
    targets.extend(collect_do_loop_targets(lines));
    targets
}

pub(crate) fn collect_select_case_targets(
    lines: &[PcodeLiftedLine],
) -> (BTreeMap<usize, PcodeCaseTargets>, BTreeMap<usize, usize>) {
    let active_lines = active_pcode_lines(lines);
    let line_positions = line_positions(&active_lines);
    let mut case_targets = BTreeMap::new();
    let mut body_end_targets = BTreeMap::new();
    let mut stack = Vec::<Vec<usize>>::new();

    for line in lines {
        if line.statements.iter().any(is_procedure_boundary) {
            stack.clear();
        }
        if line.statements.iter().any(is_select_case_start) {
            stack.push(Vec::new());
        }
        if line.statements.iter().any(is_case_clause) {
            if let Some(cases) = stack.last_mut() {
                cases.push(line.index);
            }
        }
        if line.statements.iter().any(is_select_case_end) {
            let Some(cases) = stack.pop() else {
                continue;
            };
            for (case_index, case_line) in cases.iter().copied().enumerate() {
                let next_case_or_end = cases.get(case_index + 1).copied().unwrap_or(line.index);
                case_targets.insert(
                    case_line,
                    PcodeCaseTargets {
                        false_target_line: Some(next_case_or_end),
                        fallthrough_line: next_active_line(
                            &active_lines,
                            &line_positions,
                            case_line,
                        ),
                    },
                );

                if let Some(body_end_line) =
                    previous_active_line(&active_lines, &line_positions, next_case_or_end)
                {
                    if body_end_line > case_line {
                        body_end_targets.insert(body_end_line, line.index);
                    }
                }
            }
        }
    }

    (case_targets, body_end_targets)
}

pub(crate) fn collect_loop_exit_targets(lines: &[PcodeLiftedLine]) -> BTreeMap<usize, usize> {
    let ranges = collect_loop_ranges(lines);
    let mut targets = BTreeMap::new();
    for line in lines {
        let Some(kind) = line.statements.iter().find_map(exit_loop_kind) else {
            continue;
        };
        if let Some(target) = nearest_loop_exit_target(&ranges, kind, line.index) {
            targets.insert(line.index, target);
        }
    }
    targets
}

pub(crate) fn collect_loop_ranges(lines: &[PcodeLiftedLine]) -> Vec<PcodeLoopRange> {
    let active_lines = active_pcode_lines(lines);
    let line_positions = line_positions(&active_lines);
    let mut for_starts = Vec::new();
    let mut while_starts = Vec::new();
    let mut do_starts = Vec::new();
    let mut ranges = Vec::new();

    for line in lines {
        if line.statements.iter().any(is_procedure_boundary) {
            for_starts.clear();
            while_starts.clear();
            do_starts.clear();
        }
        if line.statements.iter().any(is_for_loop_start) {
            for_starts.push(line.index);
        }
        if line.statements.iter().any(is_while_loop_start) {
            while_starts.push(line.index);
        }
        if line.statements.iter().any(is_do_loop_start) {
            do_starts.push(line.index);
        }
        if line.statements.iter().any(is_for_loop_end) {
            if let Some(start_line) = for_starts.pop() {
                ranges.push(PcodeLoopRange {
                    kind: PcodeLoopKind::For,
                    start_line,
                    end_line: line.index,
                    exit_line: next_active_line(&active_lines, &line_positions, line.index),
                });
            }
        }
        if line.statements.iter().any(is_while_loop_end) {
            if let Some(start_line) = while_starts.pop() {
                ranges.push(PcodeLoopRange {
                    kind: PcodeLoopKind::While,
                    start_line,
                    end_line: line.index,
                    exit_line: next_active_line(&active_lines, &line_positions, line.index),
                });
            }
        }
        if line.statements.iter().any(is_do_loop_end) {
            if let Some(start_line) = do_starts.pop() {
                ranges.push(PcodeLoopRange {
                    kind: PcodeLoopKind::Do,
                    start_line,
                    end_line: line.index,
                    exit_line: next_active_line(&active_lines, &line_positions, line.index),
                });
            }
        }
    }

    ranges
}

fn nearest_loop_exit_target(
    ranges: &[PcodeLoopRange],
    kind: PcodeLoopKind,
    line: usize,
) -> Option<usize> {
    ranges
        .iter()
        .filter(|range| range.kind == kind && range.start_line < line && line < range.end_line)
        .max_by_key(|range| range.start_line)
        .and_then(|range| range.exit_line)
}

fn collect_for_loop_targets(lines: &[PcodeLiftedLine]) -> BTreeMap<usize, PcodeLoopTargets> {
    let active_lines = active_pcode_lines(lines);
    let line_positions = line_positions(&active_lines);
    let mut starts = Vec::new();
    let mut targets = BTreeMap::new();

    for line in lines {
        if line.statements.iter().any(is_procedure_boundary) {
            starts.clear();
        }
        if line.statements.iter().any(is_for_loop_start) {
            starts.push(line.index);
        }
        if line.statements.iter().any(is_for_loop_end) {
            let Some(start_line) = starts.pop() else {
                continue;
            };
            let after_loop = next_active_line(&active_lines, &line_positions, line.index);
            targets.insert(
                start_line,
                PcodeLoopTargets {
                    target_line: after_loop,
                    fallthrough_line: next_active_line(&active_lines, &line_positions, start_line),
                },
            );
            targets.insert(
                line.index,
                PcodeLoopTargets {
                    target_line: Some(start_line),
                    fallthrough_line: after_loop,
                },
            );
        }
    }

    targets
}

fn collect_while_loop_targets(lines: &[PcodeLiftedLine]) -> BTreeMap<usize, PcodeLoopTargets> {
    let active_lines = active_pcode_lines(lines);
    let line_positions = line_positions(&active_lines);
    let mut starts = Vec::new();
    let mut targets = BTreeMap::new();

    for line in lines {
        if line.statements.iter().any(is_procedure_boundary) {
            starts.clear();
        }
        if line.statements.iter().any(is_while_loop_start) {
            starts.push(line.index);
        }
        if line.statements.iter().any(is_while_loop_end) {
            let Some(start_line) = starts.pop() else {
                continue;
            };
            let after_loop = next_active_line(&active_lines, &line_positions, line.index);
            targets.insert(
                start_line,
                PcodeLoopTargets {
                    target_line: after_loop,
                    fallthrough_line: next_active_line(&active_lines, &line_positions, start_line),
                },
            );
            targets.insert(
                line.index,
                PcodeLoopTargets {
                    target_line: Some(start_line),
                    fallthrough_line: after_loop,
                },
            );
        }
    }

    targets
}

fn collect_do_loop_targets(lines: &[PcodeLiftedLine]) -> BTreeMap<usize, PcodeLoopTargets> {
    let active_lines = active_pcode_lines(lines);
    let line_positions = line_positions(&active_lines);
    let mut starts = Vec::new();
    let mut targets = BTreeMap::new();

    for line in lines {
        if line.statements.iter().any(is_procedure_boundary) {
            starts.clear();
        }
        if line.statements.iter().any(is_do_loop_start) {
            starts.push(line.index);
        }
        if line.statements.iter().any(is_do_loop_end) {
            let Some(start_line) = starts.pop() else {
                continue;
            };
            let after_loop = next_active_line(&active_lines, &line_positions, line.index);
            targets.insert(
                line.index,
                PcodeLoopTargets {
                    target_line: Some(start_line),
                    fallthrough_line: after_loop,
                },
            );
        }
    }

    targets
}

fn is_procedure_boundary(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::ProcedureStart { .. } | PcodeLiftedStatement::ProcedureEnd
    )
}

pub(crate) fn is_for_loop_start(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::StackOperands {
            name: "For" | "ForStep" | "ForEach",
            ..
        } | PcodeLiftedStatement::FixedAndStackOperands {
            name: "For" | "ForStep" | "ForEach",
            ..
        }
    )
}

pub(crate) fn is_for_loop_end(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::Opcode {
            name: "Next" | "NextVar"
        }
    )
}

pub(crate) fn is_while_loop_start(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::Conditional { name: "While", .. }
    )
}

pub(crate) fn is_while_loop_end(statement: &PcodeLiftedStatement) -> bool {
    matches!(statement, PcodeLiftedStatement::Opcode { name: "Wend" })
}

pub(crate) fn is_do_loop_start(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::Opcode { name: "Do" }
            | PcodeLiftedStatement::Conditional {
                name: "DoWhile" | "DoUntil",
                ..
            }
    )
}

pub(crate) fn is_do_loop_end(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::Opcode { name: "Loop" }
            | PcodeLiftedStatement::Conditional {
                name: "LoopWhile" | "LoopUntil",
                ..
            }
    )
}

fn is_select_case_start(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::StackOperands {
            name: "SelectCase",
            ..
        } | PcodeLiftedStatement::FixedAndStackOperands {
            name: "SelectCase",
            ..
        }
    )
}

fn is_case_clause(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::StackOperands {
            name: "Case"
                | "CaseTo"
                | "CaseGt"
                | "CaseLt"
                | "CaseGe"
                | "CaseLe"
                | "CaseNe"
                | "CaseEq",
            ..
        } | PcodeLiftedStatement::Opcode { name: "CaseElse" }
    )
}

fn is_select_case_end(statement: &PcodeLiftedStatement) -> bool {
    matches!(
        statement,
        PcodeLiftedStatement::Opcode { name: "EndSelect" }
    )
}

fn exit_loop_kind(statement: &PcodeLiftedStatement) -> Option<PcodeLoopKind> {
    match statement {
        PcodeLiftedStatement::Opcode { name: "ExitFor" } => Some(PcodeLoopKind::For),
        PcodeLiftedStatement::Opcode { name: "ExitDo" } => Some(PcodeLoopKind::Do),
        _ => None,
    }
}
