use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::control_render::{render_scheduled_procedure_shape, render_scheduled_transition_role};
use crate::model::{
    PcodeBasicBlock, PcodeBlockEdgeKind, PcodeExecutionPlan, PcodeProcedureExecutionPlan,
    PcodeProcedureRange, PcodeScheduleDiagnostic, PcodeScheduleDiagnosticKind,
    PcodeScheduledBlockDecision, PcodeScheduledBlockEdge, PcodeScheduledBlockStep,
    PcodeScheduledBlockStepKind, PcodeScheduledProcedureMetrics, PcodeScheduledProcedureShape,
    PcodeScheduledSuccessor, PcodeScheduledTransition, PcodeScheduledTransitionRole,
    PcodeUnresolvedBlockEdge,
};

pub(crate) fn build_execution_plan(
    procedures: &[PcodeProcedureRange],
    blocks: &[PcodeBasicBlock],
) -> PcodeExecutionPlan {
    let block_by_id = blocks
        .iter()
        .map(|block| (block.id, block))
        .collect::<BTreeMap<_, _>>();
    let mut globally_reachable = BTreeSet::new();
    let procedures = procedures
        .iter()
        .enumerate()
        .map(|(procedure_index, procedure)| {
            let (scheduled_blocks, scheduled_edges) =
                schedule_procedure_blocks(procedure.entry_block, procedure_index, &block_by_id);
            let scheduled_steps = build_scheduled_steps(&scheduled_blocks, &block_by_id);
            let metrics = build_scheduled_metrics(&scheduled_steps);
            let shape = classify_scheduled_procedure_shape(&scheduled_steps, &metrics);
            let diagnostics =
                validate_scheduled_procedure(&scheduled_blocks, &scheduled_steps, shape, &metrics);
            let reachable = scheduled_blocks.iter().copied().collect::<BTreeSet<_>>();

            let reachable_blocks = reachable.iter().copied().collect::<Vec<_>>();
            globally_reachable.extend(reachable_blocks.iter().copied());
            let exit_blocks = scheduled_steps
                .iter()
                .filter(|step| step.exits > 0)
                .map(|step| step.block)
                .collect::<Vec<_>>();
            let unresolved_edges = reachable_blocks
                .iter()
                .filter_map(|block_id| block_by_id.get(block_id))
                .flat_map(|block| {
                    block.edges.iter().filter_map(|edge| {
                        if edge.kind != PcodeBlockEdgeKind::Exit && edge.target_block.is_none() {
                            Some(PcodeUnresolvedBlockEdge {
                                source_block: block.id,
                                kind: edge.kind,
                                target_line: edge.target_line,
                            })
                        } else {
                            None
                        }
                    })
                })
                .collect::<Vec<_>>();

            PcodeProcedureExecutionPlan {
                procedure_index,
                entry_block: procedure.entry_block,
                scheduled_blocks,
                scheduled_edges,
                scheduled_steps,
                shape,
                metrics,
                diagnostics,
                reachable_blocks,
                exit_blocks,
                unresolved_edges,
            }
        })
        .collect::<Vec<_>>();

    let non_procedure_blocks = collect_non_procedure_blocks(procedures.as_slice(), blocks);
    let raw_unreachable_blocks = blocks
        .iter()
        .filter(|block| block.procedure_index.is_some() && !globally_reachable.contains(&block.id))
        .map(|block| block.id)
        .collect::<Vec<_>>();
    let terminal_tail_blocks =
        collect_terminal_tail_blocks(blocks, &globally_reachable, &raw_unreachable_blocks);
    let terminal_tail_set = terminal_tail_blocks
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    let unreachable_blocks = raw_unreachable_blocks
        .into_iter()
        .filter(|block| !terminal_tail_set.contains(block))
        .collect::<Vec<_>>();

    PcodeExecutionPlan {
        procedures,
        preamble_blocks: non_procedure_blocks.preamble_blocks,
        module_body_blocks: non_procedure_blocks.module_body_blocks,
        interstitial_blocks: non_procedure_blocks.interstitial_blocks,
        orphan_blocks: non_procedure_blocks.orphan_blocks,
        terminal_tail_blocks,
        unreachable_blocks,
    }
}

fn schedule_procedure_blocks(
    entry_block: Option<usize>,
    procedure_index: usize,
    block_by_id: &BTreeMap<usize, &PcodeBasicBlock>,
) -> (Vec<usize>, Vec<PcodeScheduledBlockEdge>) {
    let mut scheduled = Vec::new();
    let mut scheduled_edges = Vec::new();
    let mut seen = BTreeSet::new();
    let mut pending = VecDeque::new();
    if let Some(entry_block) = entry_block {
        pending.push_back((entry_block, None::<PcodeScheduledBlockEdge>));
    }

    while let Some((block_id, incoming_edge)) = pending.pop_front() {
        if !seen.insert(block_id) {
            continue;
        }
        scheduled.push(block_id);
        if let Some(edge) = incoming_edge {
            scheduled_edges.push(edge);
        }
        let Some(block) = block_by_id.get(&block_id) else {
            continue;
        };
        for edge in &block.edges {
            if let Some(target_block) = edge.target_block
                && block_by_id
                    .get(&target_block)
                    .and_then(|block| block.procedure_index)
                    == Some(procedure_index)
            {
                pending.push_back((
                    target_block,
                    Some(PcodeScheduledBlockEdge {
                        source_block: block.id,
                        target_block,
                        kind: edge.kind,
                    }),
                ));
            }
        }
    }

    (scheduled, scheduled_edges)
}

fn build_scheduled_steps(
    scheduled_blocks: &[usize],
    block_by_id: &BTreeMap<usize, &PcodeBasicBlock>,
) -> Vec<PcodeScheduledBlockStep> {
    let scheduled_block_set = scheduled_blocks.iter().copied().collect::<BTreeSet<_>>();
    scheduled_blocks
        .iter()
        .filter_map(|block_id| {
            let block = block_by_id.get(block_id)?;
            let successors = block
                .edges
                .iter()
                .filter_map(|edge| {
                    edge.target_block.and_then(|target_block| {
                        scheduled_block_set.contains(&target_block).then_some(
                            PcodeScheduledSuccessor {
                                target_block,
                                kind: edge.kind,
                            },
                        )
                    })
                })
                .collect::<Vec<_>>();
            let exits = block
                .edges
                .iter()
                .filter(|edge| {
                    edge.kind == PcodeBlockEdgeKind::Exit
                        || edge.target_block.is_some_and(|target_block| {
                            !scheduled_block_set.contains(&target_block)
                        })
                })
                .count();
            let unresolved_edges = block
                .edges
                .iter()
                .filter_map(|edge| {
                    if edge.kind != PcodeBlockEdgeKind::Exit && edge.target_block.is_none() {
                        Some(PcodeUnresolvedBlockEdge {
                            source_block: block.id,
                            kind: edge.kind,
                            target_line: edge.target_line,
                        })
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            let decision = build_scheduled_decision(block.id, &successors);
            let kind = classify_scheduled_step(&successors, exits, &unresolved_edges);
            let transitions =
                build_scheduled_transitions(kind, &decision, &successors, exits, &unresolved_edges);
            Some(PcodeScheduledBlockStep {
                block: block.id,
                kind,
                decision,
                transitions,
                successors,
                exits,
                unresolved_edges,
            })
        })
        .collect()
}

fn build_scheduled_metrics(
    scheduled_steps: &[PcodeScheduledBlockStep],
) -> PcodeScheduledProcedureMetrics {
    let mut metrics = PcodeScheduledProcedureMetrics::default();
    let mut backedge_targets = BTreeSet::new();
    for step in scheduled_steps {
        match step.kind {
            PcodeScheduledBlockStepKind::Empty => metrics.empty_steps += 1,
            PcodeScheduledBlockStepKind::Linear => metrics.linear_steps += 1,
            PcodeScheduledBlockStepKind::Branch => metrics.branch_steps += 1,
            PcodeScheduledBlockStepKind::Conditional => metrics.conditional_steps += 1,
            PcodeScheduledBlockStepKind::Multiway => metrics.multiway_steps += 1,
            PcodeScheduledBlockStepKind::Exit => metrics.exit_steps += 1,
            PcodeScheduledBlockStepKind::Unresolved => metrics.unresolved_steps += 1,
        }
        if !step.decision.backedges.is_empty() {
            metrics.backedge_steps += 1;
            backedge_targets.extend(step.decision.backedges.iter().copied());
        }
        if step.decision.degenerate_conditional {
            metrics.degenerate_conditionals += 1;
        } else if matches!(step.kind, PcodeScheduledBlockStepKind::Conditional) {
            metrics.real_conditional_steps += 1;
        }
    }
    metrics.backedge_targets = backedge_targets.len();
    metrics
}

fn classify_scheduled_procedure_shape(
    scheduled_steps: &[PcodeScheduledBlockStep],
    metrics: &PcodeScheduledProcedureMetrics,
) -> PcodeScheduledProcedureShape {
    if scheduled_steps.is_empty() {
        return PcodeScheduledProcedureShape::Empty;
    }
    if metrics.unresolved_steps > 0 {
        return PcodeScheduledProcedureShape::Unresolved;
    }
    if metrics.backedge_targets > 0 {
        return PcodeScheduledProcedureShape::Looped;
    }
    if metrics.real_conditional_steps > 0 || metrics.branch_steps > 0 || metrics.multiway_steps > 0
    {
        return PcodeScheduledProcedureShape::Branching;
    }
    PcodeScheduledProcedureShape::StraightLine
}

fn validate_scheduled_procedure(
    scheduled_blocks: &[usize],
    scheduled_steps: &[PcodeScheduledBlockStep],
    shape: PcodeScheduledProcedureShape,
    metrics: &PcodeScheduledProcedureMetrics,
) -> Vec<PcodeScheduleDiagnostic> {
    let block_set = scheduled_blocks.iter().copied().collect::<BTreeSet<_>>();
    let mut diagnostics = Vec::new();
    for step in scheduled_steps {
        if step.transitions.is_empty()
            && (!step.successors.is_empty() || step.exits > 0 || !step.unresolved_edges.is_empty())
        {
            diagnostics.push(schedule_diagnostic(
                Some(step.block),
                PcodeScheduleDiagnosticKind::MissingTransition,
                "scheduled step has CFG choices but no normalized runtime transition",
            ));
        }
        let mut roles = BTreeSet::new();
        for transition in &step.transitions {
            if let Some(target) = transition.target_block {
                if !block_set.contains(&target) {
                    diagnostics.push(schedule_diagnostic(
                        Some(step.block),
                        PcodeScheduleDiagnosticKind::InvalidTransitionTarget,
                        format!("transition target block {target} is outside scheduled procedure"),
                    ));
                }
            }
            if matches!(
                transition.role,
                PcodeScheduledTransitionRole::IfTrue | PcodeScheduledTransitionRole::IfFalse
            ) && !roles.insert(transition.role)
            {
                diagnostics.push(schedule_diagnostic(
                    Some(step.block),
                    PcodeScheduleDiagnosticKind::DuplicateTransitionRole,
                    format!(
                        "duplicate {} runtime transition",
                        render_scheduled_transition_role(transition.role)
                    ),
                ));
            }
        }
    }
    let expected_shape = classify_scheduled_procedure_shape(scheduled_steps, metrics);
    if shape != expected_shape {
        diagnostics.push(schedule_diagnostic(
            None,
            PcodeScheduleDiagnosticKind::InvalidShape,
            format!(
                "procedure shape {} does not match metrics-derived shape {}",
                render_scheduled_procedure_shape(shape),
                render_scheduled_procedure_shape(expected_shape)
            ),
        ));
    }
    diagnostics
}

fn schedule_diagnostic(
    block: Option<usize>,
    kind: PcodeScheduleDiagnosticKind,
    message: impl Into<String>,
) -> PcodeScheduleDiagnostic {
    PcodeScheduleDiagnostic {
        block,
        kind,
        message: message.into(),
    }
}

fn build_scheduled_decision(
    current_block: usize,
    successors: &[PcodeScheduledSuccessor],
) -> PcodeScheduledBlockDecision {
    let mut decision = PcodeScheduledBlockDecision::default();
    for successor in successors {
        if successor.target_block < current_block
            && !decision.backedges.contains(&successor.target_block)
        {
            decision.backedges.push(successor.target_block);
        }
        match successor.kind {
            PcodeBlockEdgeKind::Fallthrough => {
                if decision.fallthrough.is_none() {
                    decision.fallthrough = Some(successor.target_block);
                }
            }
            PcodeBlockEdgeKind::Branch => decision.branches.push(successor.target_block),
            PcodeBlockEdgeKind::ConditionalTrue => {
                if decision.conditional_true.is_none() {
                    decision.conditional_true = Some(successor.target_block);
                }
            }
            PcodeBlockEdgeKind::ConditionalFalse => {
                if decision.conditional_false.is_none() {
                    decision.conditional_false = Some(successor.target_block);
                }
            }
            PcodeBlockEdgeKind::Exit => {}
        }
    }
    decision.if_true = decision.conditional_true.or_else(|| {
        if decision.conditional_false.is_some() {
            decision.fallthrough
        } else {
            None
        }
    });
    decision.if_false = decision.conditional_false.or_else(|| {
        if decision.conditional_true.is_some() {
            decision.fallthrough
        } else {
            None
        }
    });
    decision.degenerate_conditional = decision.if_true.is_some()
        && decision.if_false.is_some()
        && decision.if_true == decision.if_false;
    decision
}

fn build_scheduled_transitions(
    kind: PcodeScheduledBlockStepKind,
    decision: &PcodeScheduledBlockDecision,
    successors: &[PcodeScheduledSuccessor],
    exits: usize,
    unresolved_edges: &[PcodeUnresolvedBlockEdge],
) -> Vec<PcodeScheduledTransition> {
    let mut transitions = Vec::new();
    match kind {
        PcodeScheduledBlockStepKind::Linear => {
            if let Some(block) = decision.fallthrough.or_else(|| first_successor(successors)) {
                transitions.push(scheduled_transition(
                    PcodeScheduledTransitionRole::Next,
                    Some(block),
                    None,
                ));
            }
        }
        PcodeScheduledBlockStepKind::Branch => {
            for block in &decision.branches {
                transitions.push(scheduled_transition(
                    PcodeScheduledTransitionRole::Jump,
                    Some(*block),
                    None,
                ));
            }
        }
        PcodeScheduledBlockStepKind::Conditional => {
            if let Some(block) = decision.if_true {
                transitions.push(scheduled_transition(
                    PcodeScheduledTransitionRole::IfTrue,
                    Some(block),
                    None,
                ));
            }
            if let Some(block) = decision.if_false {
                transitions.push(scheduled_transition(
                    PcodeScheduledTransitionRole::IfFalse,
                    Some(block),
                    None,
                ));
            }
        }
        PcodeScheduledBlockStepKind::Multiway => {
            if let Some(block) = decision.fallthrough {
                transitions.push(scheduled_transition(
                    PcodeScheduledTransitionRole::Next,
                    Some(block),
                    None,
                ));
            }
            for block in &decision.branches {
                transitions.push(scheduled_transition(
                    PcodeScheduledTransitionRole::Branch,
                    Some(*block),
                    None,
                ));
            }
        }
        PcodeScheduledBlockStepKind::Exit => {}
        PcodeScheduledBlockStepKind::Unresolved => {
            for successor in successors {
                transitions.push(scheduled_transition(
                    transition_role_for_edge(successor.kind),
                    Some(successor.target_block),
                    None,
                ));
            }
            for edge in unresolved_edges {
                transitions.push(scheduled_transition(
                    PcodeScheduledTransitionRole::Unresolved,
                    None,
                    edge.target_line,
                ));
            }
        }
        PcodeScheduledBlockStepKind::Empty => {}
    }
    for _ in 0..exits {
        transitions.push(scheduled_transition(
            PcodeScheduledTransitionRole::Exit,
            None,
            None,
        ));
    }
    transitions
}

fn first_successor(successors: &[PcodeScheduledSuccessor]) -> Option<usize> {
    successors.first().map(|successor| successor.target_block)
}

fn scheduled_transition(
    role: PcodeScheduledTransitionRole,
    target_block: Option<usize>,
    target_line: Option<usize>,
) -> PcodeScheduledTransition {
    PcodeScheduledTransition {
        role,
        target_block,
        target_line,
    }
}

fn transition_role_for_edge(kind: PcodeBlockEdgeKind) -> PcodeScheduledTransitionRole {
    match kind {
        PcodeBlockEdgeKind::Fallthrough => PcodeScheduledTransitionRole::Next,
        PcodeBlockEdgeKind::Branch => PcodeScheduledTransitionRole::Jump,
        PcodeBlockEdgeKind::ConditionalTrue => PcodeScheduledTransitionRole::IfTrue,
        PcodeBlockEdgeKind::ConditionalFalse => PcodeScheduledTransitionRole::IfFalse,
        PcodeBlockEdgeKind::Exit => PcodeScheduledTransitionRole::Exit,
    }
}

fn classify_scheduled_step(
    successors: &[PcodeScheduledSuccessor],
    exits: usize,
    unresolved_edges: &[PcodeUnresolvedBlockEdge],
) -> PcodeScheduledBlockStepKind {
    if !unresolved_edges.is_empty() {
        return PcodeScheduledBlockStepKind::Unresolved;
    }
    if successors.is_empty() {
        return if exits > 0 {
            PcodeScheduledBlockStepKind::Exit
        } else {
            PcodeScheduledBlockStepKind::Empty
        };
    }
    if successors.iter().any(|successor| {
        matches!(
            successor.kind,
            PcodeBlockEdgeKind::ConditionalTrue | PcodeBlockEdgeKind::ConditionalFalse
        )
    }) {
        return PcodeScheduledBlockStepKind::Conditional;
    }
    if successors.len() > 1 || exits > 0 {
        return PcodeScheduledBlockStepKind::Multiway;
    }
    match successors[0].kind {
        PcodeBlockEdgeKind::Fallthrough => PcodeScheduledBlockStepKind::Linear,
        PcodeBlockEdgeKind::Branch => PcodeScheduledBlockStepKind::Branch,
        PcodeBlockEdgeKind::ConditionalTrue | PcodeBlockEdgeKind::ConditionalFalse => {
            PcodeScheduledBlockStepKind::Conditional
        }
        PcodeBlockEdgeKind::Exit => PcodeScheduledBlockStepKind::Exit,
    }
}

#[derive(Default)]
struct NonProcedureBlockBuckets {
    preamble_blocks: Vec<usize>,
    module_body_blocks: Vec<usize>,
    interstitial_blocks: Vec<usize>,
    orphan_blocks: Vec<usize>,
}

fn collect_non_procedure_blocks(
    procedures: &[PcodeProcedureExecutionPlan],
    blocks: &[PcodeBasicBlock],
) -> NonProcedureBlockBuckets {
    let non_procedure_blocks = blocks
        .iter()
        .filter(|block| block.procedure_index.is_none())
        .collect::<Vec<_>>();
    let Some(first_entry) = procedures
        .iter()
        .filter_map(|procedure| procedure.entry_block)
        .min()
    else {
        return NonProcedureBlockBuckets {
            module_body_blocks: non_procedure_blocks
                .into_iter()
                .map(|block| block.id)
                .collect(),
            ..NonProcedureBlockBuckets::default()
        };
    };
    let mut buckets = NonProcedureBlockBuckets::default();
    for block in non_procedure_blocks {
        if block.id < first_entry {
            buckets.preamble_blocks.push(block.id);
        } else {
            buckets.interstitial_blocks.push(block.id);
        }
    }
    buckets
}

fn collect_terminal_tail_blocks(
    blocks: &[PcodeBasicBlock],
    globally_reachable: &BTreeSet<usize>,
    raw_unreachable_blocks: &[usize],
) -> Vec<usize> {
    let raw_unreachable = raw_unreachable_blocks
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    let mut tails = BTreeSet::new();
    for (index, block) in blocks.iter().enumerate() {
        if !globally_reachable.contains(&block.id) || !block_has_exit_edge(block) {
            continue;
        }
        let Some(procedure_index) = block.procedure_index else {
            continue;
        };
        for tail in blocks.iter().skip(index + 1) {
            if tail.procedure_index != Some(procedure_index) {
                break;
            }
            if globally_reachable.contains(&tail.id) {
                break;
            }
            if raw_unreachable.contains(&tail.id) {
                tails.insert(tail.id);
            }
        }
    }
    tails.into_iter().collect()
}

fn block_has_exit_edge(block: &PcodeBasicBlock) -> bool {
    block
        .edges
        .iter()
        .any(|edge| edge.kind == PcodeBlockEdgeKind::Exit)
}
