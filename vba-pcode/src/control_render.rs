use crate::model::{
    PcodeBasicBlock, PcodeBlockEdge, PcodeBlockEdgeKind, PcodeControlLine, PcodeExecutionPlan,
    PcodeProcedureRange, PcodeScheduleDiagnostic, PcodeScheduleDiagnosticKind,
    PcodeScheduledBlockEdge, PcodeScheduledBlockStep, PcodeScheduledBlockStepKind,
    PcodeScheduledProcedureMetrics, PcodeScheduledProcedureShape, PcodeScheduledTransition,
    PcodeScheduledTransitionRole,
};

pub(crate) fn render_procedure_ranges(output: &mut String, ranges: &[PcodeProcedureRange]) {
    if ranges.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    for range in ranges {
        match (range.end_line, range.end_reason) {
            (Some(end), "proc_end") => {
                output.push_str(&format!(
                    "  - Line #{}..#{end} operand=0x{:08x}",
                    range.start_line, range.operand
                ));
                render_procedure_entry_block(output, range.entry_block);
                output.push('\n');
            }
            (Some(end), "orphan_proc_end") => {
                output.push_str(&format!("  - <orphan end> Line #{end}\n"))
            }
            (None, "next_proc_start") => {
                output.push_str(&format!(
                    "  - Line #{}..<next proc_start> operand=0x{:08x}",
                    range.start_line, range.operand
                ));
                render_procedure_entry_block(output, range.entry_block);
                output.push('\n');
            }
            (None, _) => {
                output.push_str(&format!(
                    "  - Line #{}..<open> operand=0x{:08x}",
                    range.start_line, range.operand
                ));
                render_procedure_entry_block(output, range.entry_block);
                output.push('\n');
            }
            (Some(end), _) => {
                output.push_str(&format!(
                    "  - Line #{}..#{end} reason={} operand=0x{:08x}",
                    range.start_line, range.end_reason, range.operand
                ));
                render_procedure_entry_block(output, range.entry_block);
                output.push('\n');
            }
        }
    }
}

pub(crate) fn render_procedure_entry_block(output: &mut String, entry_block: Option<usize>) {
    match entry_block {
        Some(block) => output.push_str(&format!(" entry=block {block}")),
        None => output.push_str(" entry=<unknown>"),
    }
}

pub(crate) fn render_control_lines(output: &mut String, lines: &[PcodeControlLine]) {
    if lines.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    for line in lines {
        output.push_str(&format!("  Line #{}:\n", line.line));
        for control in &line.controls {
            output.push_str(&format!("    - {}", control.text));
            if let Some(target_line) = control.target_line {
                output.push_str(&format!(" target_line=Line #{target_line}"));
            }
            if let Some(skip_line) = control.skip_line {
                output.push_str(&format!(" skip_line=Line #{skip_line}"));
            }
            output.push('\n');
        }
    }
}

pub(crate) fn render_basic_blocks(output: &mut String, blocks: &[PcodeBasicBlock]) {
    if blocks.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    for block in blocks {
        let procedure = block
            .procedure_index
            .map(|index| format!("proc={index}"))
            .unwrap_or_else(|| "proc=<none>".to_string());
        output.push_str(&format!(
            "  - block {}: Line #{}..#{} {} statements={}\n",
            block.id, block.start_line, block.end_line, procedure, block.statement_count
        ));
        if block.edges.is_empty() {
            output.push_str("      edges: <none>\n");
            continue;
        }
        output.push_str("      edges:\n");
        for edge in &block.edges {
            output.push_str(&format!("        - {}", render_block_edge(edge)));
        }
    }
}

pub(crate) fn render_execution_plan(output: &mut String, plan: &PcodeExecutionPlan) {
    if plan.procedures.is_empty() {
        output.push_str("  procedures: <none>\n");
    } else {
        output.push_str("  procedures:\n");
        for procedure in &plan.procedures {
            let entry = procedure
                .entry_block
                .map(|block| format!("block {block}"))
                .unwrap_or_else(|| "<unknown>".to_string());
            output.push_str(&format!(
                "    - proc {}: entry={} shape={} scheduled={} reachable={} exits={} unresolved_edges={} {}\n",
                procedure.procedure_index,
                entry,
                render_scheduled_procedure_shape(procedure.shape),
                procedure.scheduled_blocks.len(),
                procedure.reachable_blocks.len(),
                procedure.exit_blocks.len(),
                procedure.unresolved_edges.len(),
                render_scheduled_metrics(&procedure.metrics)
            ));
            if !procedure.scheduled_blocks.is_empty() {
                output.push_str(&format!(
                    "        schedule: {}\n",
                    render_usize_list(&procedure.scheduled_blocks)
                ));
            }
            if !procedure.scheduled_edges.is_empty() {
                output.push_str(&format!(
                    "        schedule_edges: {}\n",
                    render_scheduled_edges(&procedure.scheduled_edges)
                ));
            }
            if !procedure.scheduled_steps.is_empty() {
                output.push_str("        schedule_steps:\n");
                for step in &procedure.scheduled_steps {
                    output.push_str(&format!(
                        "          - block {} [{}]: {}\n",
                        step.block,
                        render_scheduled_step_kind(step.kind),
                        render_scheduled_step(step)
                    ));
                }
            }
            if !procedure.diagnostics.is_empty() {
                output.push_str("        schedule_diagnostics:\n");
                for diagnostic in &procedure.diagnostics {
                    output.push_str(&format!(
                        "          - {}\n",
                        render_schedule_diagnostic(diagnostic)
                    ));
                }
            }
        }
    }
    render_block_id_list(output, "preamble_blocks", &plan.preamble_blocks);
    render_block_id_list(output, "module_body_blocks", &plan.module_body_blocks);
    render_block_id_list(output, "interstitial_blocks", &plan.interstitial_blocks);
    render_block_id_list(output, "orphan_blocks", &plan.orphan_blocks);
    render_block_id_list(output, "terminal_tail_blocks", &plan.terminal_tail_blocks);
    render_block_id_list(output, "unreachable_blocks", &plan.unreachable_blocks);
}

fn render_block_id_list(output: &mut String, label: &str, blocks: &[usize]) {
    if blocks.is_empty() {
        output.push_str(&format!("  {label}: <none>\n"));
    } else {
        output.push_str(&format!("  {label}: {}\n", render_usize_list(blocks)));
    }
}

fn render_usize_list(values: &[usize]) -> String {
    values
        .iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn render_scheduled_edges(edges: &[PcodeScheduledBlockEdge]) -> String {
    edges
        .iter()
        .map(|edge| {
            format!(
                "{}-{}->{}",
                edge.source_block,
                render_block_edge_kind(edge.kind),
                edge.target_block
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn render_scheduled_metrics(metrics: &PcodeScheduledProcedureMetrics) -> String {
    format!(
        "metrics(linear={}, branch={}, conditional={}, real_conditional={}, multiway={}, exit={}, unresolved={}, empty={}, backedge_steps={}, backedge_targets={}, degenerate_conditional={})",
        metrics.linear_steps,
        metrics.branch_steps,
        metrics.conditional_steps,
        metrics.real_conditional_steps,
        metrics.multiway_steps,
        metrics.exit_steps,
        metrics.unresolved_steps,
        metrics.empty_steps,
        metrics.backedge_steps,
        metrics.backedge_targets,
        metrics.degenerate_conditionals
    )
}

fn render_schedule_diagnostic(diagnostic: &PcodeScheduleDiagnostic) -> String {
    let block = diagnostic
        .block
        .map(|block| format!("block {block}: "))
        .unwrap_or_default();
    format!(
        "{}{}: {}",
        block,
        render_schedule_diagnostic_kind(diagnostic.kind),
        diagnostic.message
    )
}

fn render_schedule_diagnostic_kind(kind: PcodeScheduleDiagnosticKind) -> &'static str {
    match kind {
        PcodeScheduleDiagnosticKind::MissingTransition => "missing_transition",
        PcodeScheduleDiagnosticKind::InvalidTransitionTarget => "invalid_transition_target",
        PcodeScheduleDiagnosticKind::DuplicateTransitionRole => "duplicate_transition_role",
        PcodeScheduleDiagnosticKind::InvalidShape => "invalid_shape",
    }
}

pub(crate) fn render_scheduled_procedure_shape(
    shape: PcodeScheduledProcedureShape,
) -> &'static str {
    match shape {
        PcodeScheduledProcedureShape::Empty => "empty",
        PcodeScheduledProcedureShape::StraightLine => "straight_line",
        PcodeScheduledProcedureShape::Branching => "branching",
        PcodeScheduledProcedureShape::Looped => "looped",
        PcodeScheduledProcedureShape::Unresolved => "unresolved",
    }
}

fn render_scheduled_step(step: &PcodeScheduledBlockStep) -> String {
    let mut parts = step
        .successors
        .iter()
        .map(|successor| {
            format!(
                "{}->{}",
                render_block_edge_kind(successor.kind),
                successor.target_block
            )
        })
        .collect::<Vec<_>>();
    for _ in 0..step.exits {
        parts.push("exit".to_string());
    }
    parts.extend(step.unresolved_edges.iter().map(|edge| {
        let target = edge
            .target_line
            .map(|line| format!("line {line}"))
            .unwrap_or_else(|| "unresolved".to_string());
        format!("{}->{}", render_block_edge_kind(edge.kind), target)
    }));
    if parts.is_empty() {
        "<none>".to_string()
    } else {
        let mut rendered = parts.join(", ");
        let decision = render_scheduled_decision(step);
        if !decision.is_empty() {
            rendered.push_str(" | ");
            rendered.push_str(&decision);
        }
        let transitions = render_scheduled_transitions(&step.transitions);
        if !transitions.is_empty() {
            rendered.push_str(" | runtime=");
            rendered.push_str(&transitions);
        }
        rendered
    }
}

fn render_scheduled_decision(step: &PcodeScheduledBlockStep) -> String {
    if !matches!(
        step.kind,
        PcodeScheduledBlockStepKind::Conditional
            | PcodeScheduledBlockStepKind::Multiway
            | PcodeScheduledBlockStepKind::Unresolved
    ) {
        return String::new();
    }
    let decision = &step.decision;
    let mut parts = Vec::new();
    if matches!(step.kind, PcodeScheduledBlockStepKind::Conditional) {
        if let Some(block) = decision.if_true {
            parts.push(format!("if_true={block}"));
        }
        if let Some(block) = decision.if_false {
            parts.push(format!("if_false={block}"));
        }
        if !decision.backedges.is_empty() {
            parts.push(format!(
                "backedges={}",
                render_usize_list(&decision.backedges)
            ));
        }
        if decision.degenerate_conditional {
            parts.push("degenerate=true".to_string());
        }
        return parts.join(", ");
    }
    if let Some(block) = decision.fallthrough {
        parts.push(format!("fallthrough={block}"));
    }
    if !decision.branches.is_empty() {
        parts.push(format!(
            "branches={}",
            render_usize_list(&decision.branches)
        ));
    }
    if !decision.backedges.is_empty() {
        parts.push(format!(
            "backedges={}",
            render_usize_list(&decision.backedges)
        ));
    }
    parts.join(", ")
}

fn render_scheduled_transitions(transitions: &[PcodeScheduledTransition]) -> String {
    transitions
        .iter()
        .map(
            |transition| match (transition.target_block, transition.target_line) {
                (Some(block), _) => format!(
                    "{}->{}",
                    render_scheduled_transition_role(transition.role),
                    block
                ),
                (None, Some(line)) => format!(
                    "{}->line {}",
                    render_scheduled_transition_role(transition.role),
                    line
                ),
                (None, None) => render_scheduled_transition_role(transition.role).to_string(),
            },
        )
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn render_scheduled_transition_role(role: PcodeScheduledTransitionRole) -> &'static str {
    match role {
        PcodeScheduledTransitionRole::Next => "next",
        PcodeScheduledTransitionRole::Jump => "jump",
        PcodeScheduledTransitionRole::IfTrue => "if_true",
        PcodeScheduledTransitionRole::IfFalse => "if_false",
        PcodeScheduledTransitionRole::Branch => "branch",
        PcodeScheduledTransitionRole::Exit => "exit",
        PcodeScheduledTransitionRole::Unresolved => "unresolved",
    }
}

fn render_scheduled_step_kind(kind: PcodeScheduledBlockStepKind) -> &'static str {
    match kind {
        PcodeScheduledBlockStepKind::Empty => "empty",
        PcodeScheduledBlockStepKind::Linear => "linear",
        PcodeScheduledBlockStepKind::Branch => "branch",
        PcodeScheduledBlockStepKind::Conditional => "conditional",
        PcodeScheduledBlockStepKind::Multiway => "multiway",
        PcodeScheduledBlockStepKind::Exit => "exit",
        PcodeScheduledBlockStepKind::Unresolved => "unresolved",
    }
}

fn render_block_edge_kind(kind: PcodeBlockEdgeKind) -> &'static str {
    match kind {
        PcodeBlockEdgeKind::Fallthrough => "fallthrough",
        PcodeBlockEdgeKind::Branch => "branch",
        PcodeBlockEdgeKind::ConditionalTrue => "conditional_true",
        PcodeBlockEdgeKind::ConditionalFalse => "conditional_false",
        PcodeBlockEdgeKind::Exit => "exit",
    }
}

fn render_block_edge(edge: &PcodeBlockEdge) -> String {
    let kind = render_block_edge_kind(edge.kind);
    match (edge.target_line, edge.target_block) {
        (Some(line), Some(block)) => format!("{kind} -> block {block} (Line #{line})\n"),
        (Some(line), None) => format!("{kind} -> Line #{line}\n"),
        (None, _) if edge.kind == PcodeBlockEdgeKind::Exit => format!("{kind}\n"),
        (None, _) => format!("{kind} -> unresolved\n"),
    }
}
