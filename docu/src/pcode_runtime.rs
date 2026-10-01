use docu_core::vba::VbaProject;
use vba_macro::TraceRecord;
use vba_pcode::{
    PcodeEmulationFlow, PcodeEmulationFlowKind, PcodeRuntimeOperation,
    select_pcode_runtime_operations_for_flow,
};

use crate::emulation_flow::{render_pcode_emulation_flow, render_pcode_flow_warning};
use crate::inline_xlm::InlineXlmEvaluator;
use crate::pcode_project::collect_pcode_project_operations;
use crate::pcode_trace_adapter;
use crate::runtime::DocumentRuntime;
use crate::trace_model::{Trace, TraceStatus as DocTraceStatus};
use crate::vba_trace_bridge::push_vba_pcode_record;

pub(crate) struct PcodeProjectTraceOptions<'a> {
    pub(crate) entrypoints: &'a [String],
    pub(crate) strict: bool,
}

pub(crate) fn pcode_operations_to_vba_trace_records(
    operations: &[PcodeRuntimeOperation],
) -> Vec<TraceRecord> {
    pcode_trace_adapter::pcode_operations_to_vba_trace_records(operations)
}

pub(crate) fn pcode_operations_to_standalone_trace_text(
    operations: &[PcodeRuntimeOperation],
) -> String {
    pcode_operations_to_vba_trace_records(operations)
        .into_iter()
        .map(|record| render_standalone_pcode_record(&record))
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_standalone_pcode_record(record: &TraceRecord) -> String {
    let location = match &record.procedure {
        Some(procedure) => format!("PCODE:{}:{}:{}", record.module, procedure, record.line),
        None => format!("PCODE:{}:{}", record.module, record.line),
    };
    format!(
        "{location:<48} , {:<17} , {}",
        record.status.label(),
        record.text
    )
}

#[cfg(test)]
pub(crate) fn pcode_operation_to_vba_trace_record(
    operation: &PcodeRuntimeOperation,
) -> TraceRecord {
    pcode_trace_adapter::pcode_operation_to_vba_trace_record(operation)
}

pub(crate) fn push_vba_pcode_project_trace(
    output: &mut Trace,
    project: &VbaProject,
    project_index: usize,
    doc_label: &str,
    runtime: &DocumentRuntime,
    inline_xlm: &mut InlineXlmEvaluator,
    options: PcodeProjectTraceOptions<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    let project_operations = collect_pcode_project_operations(project, runtime, options.strict)?;
    if !project_operations.saw_pcode_module {
        return Ok(());
    }

    // Decode diagnostics describe input coverage, even when entrypoint selection
    // excludes the affected procedure or no executable operations were lifted.
    for warning in &project_operations.warnings {
        output.push_document_event_at(doc_label, DocTraceStatus::RuntimeWarning, warning);
    }

    let selection = select_pcode_runtime_operations_for_flow(
        &project_operations.operations,
        options.entrypoints,
    );
    if !selection.operations.is_empty()
        || matches!(selection.flow.kind, PcodeEmulationFlowKind::NoEntryPoint)
    {
        output.push_document_event_at(
            doc_label,
            DocTraceStatus::EmulationFlow,
            render_pcode_emulation_flow("VBA P-code", &selection.flow),
        );
        if matches!(
            selection.flow.kind,
            PcodeEmulationFlowKind::CallGraph
                | PcodeEmulationFlowKind::Preview
                | PcodeEmulationFlowKind::NoEntryPoint
        ) {
            output.push_document_event_at(
                doc_label,
                DocTraceStatus::RuntimeWarning,
                render_pcode_flow_warning(project_index, &selection.flow),
            );
        }
    }

    let records = pcode_operations_to_vba_trace_records(&selection.operations);
    if records.is_empty() && !matches!(selection.flow.kind, PcodeEmulationFlowKind::NoEntryPoint) {
        output.push_document_event_at(
            doc_label,
            DocTraceStatus::EmulationFlow,
            render_pcode_emulation_flow("VBA P-code", &PcodeEmulationFlow::default()),
        );
        output.push_document_event_at(
            doc_label,
            DocTraceStatus::RuntimeWarning,
            render_pcode_flow_warning(project_index, &PcodeEmulationFlow::default()),
        );
    }
    for record in records {
        push_vba_pcode_record(output, &record, inline_xlm, options.strict)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
