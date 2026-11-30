use std::collections::{BTreeMap, BTreeSet};

pub(crate) use crate::control_loop::{
    PcodeCaseTargets, PcodeLoopKind, PcodeLoopRange, PcodeLoopTargets, collect_loop_exit_targets,
    collect_loop_ranges, collect_loop_targets, collect_select_case_targets, is_do_loop_end,
    is_do_loop_start, is_for_loop_end, is_for_loop_start, is_while_loop_end, is_while_loop_start,
};
pub(crate) use crate::control_record::{
    build_control_record, is_on_error_goto_minus_one_marker, is_on_error_goto_zero_marker,
    is_on_error_resume_next_marker, is_resume_next_marker, on_go_target_operands, render_next_line,
};
pub(crate) use crate::control_render::{
    render_basic_blocks, render_control_lines, render_execution_plan, render_procedure_ranges,
};
pub(crate) use crate::control_schedule::build_execution_plan;
pub(crate) use crate::control_structured::{
    collect_structured_else_skip_targets, collect_structured_if_false_targets,
    is_structured_if_condition,
};
use crate::model::{
    PcodeBasicBlock, PcodeBlockEdge, PcodeBlockEdgeKind, PcodeControlKind, PcodeControlLine,
    PcodeControlRecord, PcodeLiftedLine, PcodeLiftedStatement, PcodeProcedureRange,
};

pub(crate) fn collect_procedure_ranges(lines: &[PcodeLiftedLine]) -> Vec<PcodeProcedureRange> {
    let mut current = None::<(usize, u32)>;
    let mut ranges = Vec::new();
    for line in lines {
        for statement in &line.statements {
            match statement {
                PcodeLiftedStatement::ProcedureStart { operand } => {
                    if let Some((start, previous_operand)) = current.replace((line.index, *operand))
                    {
                        ranges.push(PcodeProcedureRange {
                            start_line: start,
                            end_line: None,
                            end_reason: "next_proc_start",
                            operand: previous_operand,
                            entry_block: None,
                        });
                    }
                }
                PcodeLiftedStatement::ProcedureEnd => {
                    if let Some((start, operand)) = current.take() {
                        ranges.push(PcodeProcedureRange {
                            start_line: start,
                            end_line: Some(line.index),
                            end_reason: "proc_end",
                            operand,
                            entry_block: None,
                        });
                    } else {
                        ranges.push(PcodeProcedureRange {
                            start_line: line.index,
                            end_line: Some(line.index),
                            end_reason: "orphan_proc_end",
                            operand: 0,
                            entry_block: None,
                        });
                    }
                }
                _ => {}
            }
        }
    }
    if let Some((start, operand)) = current {
        ranges.push(PcodeProcedureRange {
            start_line: start,
            end_line: None,
            end_reason: "open",
            operand,
            entry_block: None,
        });
    }
    ranges
}

pub(crate) fn assign_procedure_entry_blocks(
    procedures: &mut [PcodeProcedureRange],
    blocks: &[PcodeBasicBlock],
) {
    for (procedure_index, procedure) in procedures.iter_mut().enumerate() {
        procedure.entry_block = blocks
            .iter()
            .find(|block| {
                block.procedure_index == Some(procedure_index)
                    && block.start_line >= procedure.start_line
            })
            .map(|block| block.id);
    }
}

pub(crate) type PcodeLabelMap = BTreeMap<(Option<usize>, u16), usize>;

pub(crate) fn collect_control_labels(
    lines: &[PcodeLiftedLine],
    procedures: &[PcodeProcedureRange],
) -> PcodeLabelMap {
    let mut labels = BTreeMap::new();
    for line in lines {
        let procedure_index = procedure_index_for_line(line.index, procedures);
        for statement in &line.statements {
            if let PcodeLiftedStatement::Marker {
                name:
                    "Label" | "LbIf" | "LbElseIf" | "LbMark" | "LbEndIf" | "StartForVariable"
                    | "EndForVariable",
                id: Some(id),
                ..
            } = statement
            {
                labels.entry((procedure_index, *id)).or_insert(line.index);
            }
        }
    }
    labels
}

pub(crate) fn collect_control_lines(
    lines: &[PcodeLiftedLine],
    labels: &PcodeLabelMap,
    procedures: &[PcodeProcedureRange],
) -> Vec<PcodeControlLine> {
    let mut control_lines = Vec::new();
    let structured_false_targets = collect_structured_if_false_targets(lines);
    let structured_else_skip_targets = collect_structured_else_skip_targets(lines);
    let loop_targets = collect_loop_targets(lines);
    let loop_exit_targets = collect_loop_exit_targets(lines);
    let (case_targets, case_body_end_targets) = collect_select_case_targets(lines);
    for (index, line) in lines.iter().enumerate() {
        let next_line = lines.get(index + 1).map(|line| line.index);
        let procedure_index = procedure_index_for_line(line.index, procedures);
        let mut controls = line
            .statements
            .iter()
            .filter_map(|statement| {
                build_control_record(
                    statement,
                    next_line,
                    labels,
                    procedure_index,
                    structured_false_targets.get(&line.index).copied(),
                    structured_else_skip_targets.get(&line.index).copied(),
                    loop_targets.get(&line.index),
                    loop_exit_targets.get(&line.index).copied(),
                    case_targets.get(&line.index),
                )
            })
            .collect::<Vec<_>>();
        if let Some(skip_line) = case_body_end_targets.get(&line.index).copied() {
            controls.push(PcodeControlRecord {
                kind: PcodeControlKind::Branch,
                text: format!(
                    "CaseBodyDone skip_target={}",
                    render_next_line(Some(skip_line))
                ),
                target_id: None,
                target_line: Some(skip_line),
                target_lines: Vec::new(),
                fallthrough_line: None,
                skip_line: None,
            });
        }
        if !controls.is_empty() {
            control_lines.push(PcodeControlLine {
                line: line.index,
                controls,
            });
        }
    }
    control_lines
}

pub(crate) fn active_pcode_lines(lines: &[PcodeLiftedLine]) -> Vec<usize> {
    lines
        .iter()
        .filter(|line| !line.statements.is_empty())
        .map(|line| line.index)
        .collect()
}

pub(crate) fn line_positions(active_lines: &[usize]) -> BTreeMap<usize, usize> {
    active_lines
        .iter()
        .enumerate()
        .map(|(index, line)| (*line, index))
        .collect()
}

pub(crate) fn collect_basic_blocks(
    lines: &[PcodeLiftedLine],
    control_lines: &[PcodeControlLine],
    procedures: &[PcodeProcedureRange],
) -> Vec<PcodeBasicBlock> {
    let active_lines = lines
        .iter()
        .filter(|line| !line.statements.is_empty())
        .map(|line| line.index)
        .collect::<Vec<_>>();
    if active_lines.is_empty() {
        return Vec::new();
    }

    let active_set = active_lines.iter().copied().collect::<BTreeSet<_>>();
    let line_positions = active_lines
        .iter()
        .enumerate()
        .map(|(index, line)| (*line, index))
        .collect::<BTreeMap<_, _>>();
    let statement_counts = lines
        .iter()
        .map(|line| (line.index, line.statements.len()))
        .collect::<BTreeMap<_, _>>();

    let mut starts = BTreeSet::from([active_lines[0]]);
    for control_line in control_lines {
        starts.insert(control_line.line);
        for control in &control_line.controls {
            if let Some(target_line) = control.target_line {
                if active_set.contains(&target_line) {
                    starts.insert(target_line);
                }
            }
            if let Some(fallthrough_line) = control.fallthrough_line {
                if active_set.contains(&fallthrough_line) {
                    starts.insert(fallthrough_line);
                }
            }
            if let Some(skip_line) = control.skip_line {
                if active_set.contains(&skip_line) {
                    starts.insert(skip_line);
                }
            }
        }
        if is_block_terminating_control_line(control_line) {
            if let Some(next_line) =
                next_active_line(&active_lines, &line_positions, control_line.line)
            {
                starts.insert(next_line);
            }
        }
    }

    let start_lines = starts.into_iter().collect::<Vec<_>>();
    let mut blocks = Vec::new();
    for (id, start_line) in start_lines.iter().copied().enumerate() {
        let Some(start_position) = line_positions.get(&start_line).copied() else {
            continue;
        };
        let end_position = start_lines
            .get(id + 1)
            .and_then(|next_start| line_positions.get(next_start).copied())
            .and_then(|position| position.checked_sub(1))
            .unwrap_or_else(|| active_lines.len() - 1);
        let end_line = active_lines[end_position];
        let statement_count = active_lines[start_position..=end_position]
            .iter()
            .map(|line| statement_counts.get(line).copied().unwrap_or(0))
            .sum();
        blocks.push(PcodeBasicBlock {
            id,
            procedure_index: procedure_index_for_line(start_line, procedures),
            start_line,
            end_line,
            statement_count,
            edges: Vec::new(),
        });
    }

    let block_by_line = blocks
        .iter()
        .flat_map(|block| {
            active_lines
                .iter()
                .copied()
                .filter(move |line| *line >= block.start_line && *line <= block.end_line)
                .map(move |line| (line, block.id))
        })
        .collect::<BTreeMap<_, _>>();
    let controls_by_line = control_lines
        .iter()
        .map(|line| (line.line, line))
        .collect::<BTreeMap<_, _>>();

    for block in &mut blocks {
        block.edges = collect_block_edges(
            block,
            &active_lines,
            &line_positions,
            &block_by_line,
            controls_by_line.get(&block.end_line).copied(),
        );
    }

    blocks
}

fn procedure_index_for_line(line: usize, procedures: &[PcodeProcedureRange]) -> Option<usize> {
    procedures
        .iter()
        .enumerate()
        .find(|(index, procedure)| {
            if line < procedure.start_line {
                return false;
            }
            let next_start = procedures.get(index + 1).map(|next| next.start_line);
            if let Some(end_line) = procedure.end_line {
                return line <= end_line;
            }
            next_start.map_or(true, |next_start| line < next_start)
        })
        .map(|(index, _)| index)
}

fn is_block_terminating_control_line(line: &PcodeControlLine) -> bool {
    line.controls.iter().any(|control| {
        matches!(
            control.kind,
            PcodeControlKind::ProcedureStart
                | PcodeControlKind::ProcedureEnd
                | PcodeControlKind::Branch
                | PcodeControlKind::Conditional
                | PcodeControlKind::Loop
                | PcodeControlKind::Structural
        )
    })
}

fn collect_block_edges(
    block: &PcodeBasicBlock,
    active_lines: &[usize],
    line_positions: &BTreeMap<usize, usize>,
    block_by_line: &BTreeMap<usize, usize>,
    controls: Option<&PcodeControlLine>,
) -> Vec<PcodeBlockEdge> {
    let mut edges = Vec::new();
    let mut has_exit = false;
    let mut has_unconditional_branch = false;
    let mut has_conditional = false;

    if let Some(controls) = controls {
        for control in &controls.controls {
            match control.kind {
                PcodeControlKind::ProcedureEnd => {
                    has_exit = true;
                    push_block_edge(&mut edges, PcodeBlockEdgeKind::Exit, None, block_by_line);
                }
                PcodeControlKind::Branch => {
                    for target_line in &control.target_lines {
                        let edge_kind = if has_conditional {
                            PcodeBlockEdgeKind::ConditionalTrue
                        } else {
                            PcodeBlockEdgeKind::Branch
                        };
                        push_block_edge(
                            &mut edges,
                            edge_kind,
                            normalize_edge_target(active_lines, line_positions, *target_line),
                            block_by_line,
                        );
                    }
                    if is_unconditional_branch_control_text(&control.text) {
                        has_unconditional_branch = true;
                        let edge_kind = if has_conditional {
                            PcodeBlockEdgeKind::ConditionalTrue
                        } else {
                            PcodeBlockEdgeKind::Branch
                        };
                        push_block_edge(
                            &mut edges,
                            edge_kind,
                            control.target_line.and_then(|target_line| {
                                normalize_edge_target(active_lines, line_positions, target_line)
                            }),
                            block_by_line,
                        );
                    } else if let Some(fallthrough_line) = control.fallthrough_line {
                        if let Some(target_line) = control.target_line {
                            let edge_kind = if has_conditional {
                                PcodeBlockEdgeKind::ConditionalTrue
                            } else {
                                PcodeBlockEdgeKind::Branch
                            };
                            push_block_edge(
                                &mut edges,
                                edge_kind,
                                normalize_edge_target(active_lines, line_positions, target_line),
                                block_by_line,
                            );
                        }
                        push_block_edge(
                            &mut edges,
                            PcodeBlockEdgeKind::Fallthrough,
                            normalize_edge_target(active_lines, line_positions, fallthrough_line),
                            block_by_line,
                        );
                    }
                }
                PcodeControlKind::Conditional => {
                    has_conditional = true;
                    if let Some(target_line) = control.target_line {
                        push_block_edge(
                            &mut edges,
                            PcodeBlockEdgeKind::ConditionalFalse,
                            normalize_edge_target(active_lines, line_positions, target_line),
                            block_by_line,
                        );
                    }
                    if let Some(fallthrough_line) = control.fallthrough_line {
                        push_block_edge(
                            &mut edges,
                            PcodeBlockEdgeKind::Fallthrough,
                            normalize_edge_target(active_lines, line_positions, fallthrough_line),
                            block_by_line,
                        );
                    }
                }
                PcodeControlKind::Loop => {
                    has_conditional = true;
                    if is_loop_end_control_text(&control.text) {
                        if let Some(target_line) = control.target_line {
                            push_block_edge(
                                &mut edges,
                                PcodeBlockEdgeKind::Branch,
                                normalize_edge_target(active_lines, line_positions, target_line),
                                block_by_line,
                            );
                        }
                        if let Some(fallthrough_line) = control.fallthrough_line {
                            push_block_edge(
                                &mut edges,
                                PcodeBlockEdgeKind::Fallthrough,
                                normalize_edge_target(
                                    active_lines,
                                    line_positions,
                                    fallthrough_line,
                                ),
                                block_by_line,
                            );
                        }
                    } else {
                        if let Some(target_line) = control.target_line {
                            push_block_edge(
                                &mut edges,
                                PcodeBlockEdgeKind::ConditionalFalse,
                                normalize_edge_target(active_lines, line_positions, target_line),
                                block_by_line,
                            );
                        }
                        if let Some(fallthrough_line) = control.fallthrough_line {
                            push_block_edge(
                                &mut edges,
                                PcodeBlockEdgeKind::Fallthrough,
                                normalize_edge_target(
                                    active_lines,
                                    line_positions,
                                    fallthrough_line,
                                ),
                                block_by_line,
                            );
                        }
                    }
                }
                PcodeControlKind::Case => {
                    has_conditional = true;
                    if let Some(target_line) = control.target_line {
                        push_block_edge(
                            &mut edges,
                            PcodeBlockEdgeKind::ConditionalFalse,
                            normalize_edge_target(active_lines, line_positions, target_line),
                            block_by_line,
                        );
                    }
                    if let Some(fallthrough_line) = control.fallthrough_line {
                        push_block_edge(
                            &mut edges,
                            PcodeBlockEdgeKind::Fallthrough,
                            normalize_edge_target(active_lines, line_positions, fallthrough_line),
                            block_by_line,
                        );
                    }
                }
                PcodeControlKind::Structural if is_exit_control_text(&control.text) => {
                    has_exit = true;
                    push_block_edge(&mut edges, PcodeBlockEdgeKind::Exit, None, block_by_line);
                }
                _ => {}
            }
            if let Some(skip_line) = control.skip_line {
                push_block_edge(
                    &mut edges,
                    PcodeBlockEdgeKind::Branch,
                    normalize_edge_target(active_lines, line_positions, skip_line),
                    block_by_line,
                );
            }
        }
    }

    if !has_exit && !has_unconditional_branch && !has_conditional {
        if let Some(next_line) = next_active_line(active_lines, line_positions, block.end_line) {
            push_block_edge(
                &mut edges,
                PcodeBlockEdgeKind::Fallthrough,
                Some(next_line),
                block_by_line,
            );
        } else {
            push_block_edge(&mut edges, PcodeBlockEdgeKind::Exit, None, block_by_line);
        }
    }

    edges
}

pub(crate) fn normalize_edge_target(
    active_lines: &[usize],
    line_positions: &BTreeMap<usize, usize>,
    line: usize,
) -> Option<usize> {
    if line_positions.contains_key(&line) {
        return Some(line);
    }
    active_lines.iter().copied().find(|active| *active > line)
}

fn push_block_edge(
    edges: &mut Vec<PcodeBlockEdge>,
    kind: PcodeBlockEdgeKind,
    target_line: Option<usize>,
    block_by_line: &BTreeMap<usize, usize>,
) {
    let target_block = target_line.and_then(|line| block_by_line.get(&line).copied());
    let edge = PcodeBlockEdge {
        kind,
        target_line,
        target_block,
    };
    if !edges.iter().any(|existing| {
        existing.kind == edge.kind
            && existing.target_line == edge.target_line
            && existing.target_block == edge.target_block
    }) {
        edges.push(edge);
    }
}

pub(crate) fn next_active_line(
    active_lines: &[usize],
    line_positions: &BTreeMap<usize, usize>,
    line: usize,
) -> Option<usize> {
    line_positions
        .get(&line)
        .and_then(|position| active_lines.get(position + 1).copied())
}

pub(crate) fn previous_active_line(
    active_lines: &[usize],
    line_positions: &BTreeMap<usize, usize>,
    line: usize,
) -> Option<usize> {
    line_positions
        .get(&line)
        .and_then(|position| position.checked_sub(1))
        .and_then(|position| active_lines.get(position).copied())
}

fn is_exit_control_text(text: &str) -> bool {
    matches!(text, "ExitSub" | "ExitFunc" | "Stop" | "End")
}

fn is_unconditional_branch_control_text(text: &str) -> bool {
    text.starts_with("GoTo ")
        || text.starts_with("Resume ")
        || text.starts_with("ExitFor ")
        || text.starts_with("ExitDo ")
        || text.starts_with("CaseBodyDone ")
}

fn is_loop_end_control_text(text: &str) -> bool {
    text.starts_with("Next") || text.starts_with("Wend") || text.starts_with("Loop")
}
