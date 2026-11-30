use std::collections::{BTreeSet, VecDeque};

use docu_core::excel::format_cell_ref;
use docu_core::report::escape_report_text;
use docu_core::vba::{VbaExtractionOptions, extract_vba_projects_bytes_with_options};
use vba_macro::{EmulationOptions, emulate};
use xlm_macro::{DiagnosticFlag, EvalStatus};

use crate::embedded_runtime::embedded_package_bytes;
use crate::emul_model::DocumentEmulationOptions;
use crate::emulation_flow::render_xlm_emulation_flow;
use crate::inline_xlm::InlineXlmEvaluator;
use crate::runtime::DocumentRuntime;
use crate::trace_model::{
    Trace, TraceContext, TraceRecord as DocTraceRecord, TraceStatus as DocTraceStatus,
};
use crate::vba_environment::vba_environment_config;
use crate::vba_project::runtime_modules_for_project;
use crate::vba_trace_bridge::push_vba_record;
use crate::xlm_bridge::{
    next_xlm_record_is_same_vba_bridge, xlm_record_matches_windows_call, xlm_run_vba_target,
};
use crate::xlm_runtime::{XlmRuntimeOptions, analyze_xlm_sources, supports_xlm_runtime};
use crate::{DocuError, DocuResult};

pub(crate) fn emulate_xlm(
    output: &mut Trace,
    runtime: &DocumentRuntime,
    options: &DocumentEmulationOptions,
    doc_label: &str,
) -> DocuResult<bool> {
    let summary = runtime.summary();
    if !supports_xlm_runtime(summary) {
        return Ok(false);
    }

    let xlm_options = XlmRuntimeOptions {
        password: runtime.password().map(str::to_owned),
        start_point: options.xlm_start_point.clone(),
        trace_environment: options.trace_environment,
        environment: options.environment.clone(),
        timeout: options.timeout,
        max_emulation_steps: options.max_emulation_steps,
        strict_semantics: options.strict_semantics,
    };

    let embedded_package = embedded_package_bytes(runtime.raw());
    let analysis = match analyze_xlm_sources(
        runtime.file_name(),
        runtime.raw(),
        embedded_package.as_deref(),
        summary.container,
        &xlm_options,
    ) {
        Ok(analysis) => analysis,
        Err(error) => {
            if options.strict {
                return Err(DocuError::strict_failure(
                    "strict XLM workbook load failed",
                    error,
                ));
            }
            output.push_document_event_at(
                doc_label,
                DocTraceStatus::RuntimeWarning,
                format!("XLM workbook load failed: {error}"),
            );
            return Ok(false);
        }
    };

    if options.strict_semantics
        && analysis
            .diagnostics()
            .has_flag(DiagnosticFlag::SemanticViolation)
    {
        return Err(DocuError::Strict(
            "XLM strict semantics stopped on a semantic violation".into(),
        ));
    }
    let entry = analysis
        .entry_point()
        .map(format_cell_ref)
        .unwrap_or_else(|| "unknown".to_string());
    output.push_document_load_event_at(
        doc_label,
        format!("XLM workbook loaded; entry point: {entry}"),
        summary.format,
        summary.container,
        Some(entry),
    );
    output.push_document_event_at(
        doc_label,
        DocTraceStatus::EmulationFlow,
        render_xlm_emulation_flow(analysis.entry_point()),
    );
    for warning in analysis.diagnostics().warnings() {
        output.push_document_event_at(
            doc_label,
            DocTraceStatus::RuntimeWarning,
            format!("XLM warning: {warning}"),
        );
    }
    let mut windows_calls = analysis
        .windows_calls()
        .iter()
        .cloned()
        .collect::<VecDeque<_>>();
    let mut bridged_vba_entrypoints = BTreeSet::new();
    let produced_trace = analysis.has_records();
    for (index, record) in analysis.records().iter().enumerate() {
        let bridged_target = xlm_run_vba_target(record.formula());
        if record.status() == EvalStatus::UnresolvedValue
            && next_xlm_record_is_same_vba_bridge(analysis.records(), index, runtime)
        {
            continue;
        }
        let formula = escape_report_text(record.formula());
        let status = if bridged_target.is_some() {
            DocTraceStatus::HostAction
        } else {
            DocTraceStatus::from(record.status())
        };
        output.push(
            DocTraceRecord::new(
                TraceContext::xlm_cell(record.cell().local_addr()),
                status,
                formula,
            )
            .with_indent(record.indent()),
        );
        if windows_calls
            .front()
            .is_some_and(|call| xlm_record_matches_windows_call(record.formula(), call))
        {
            let call = windows_calls.pop_front().expect("front checked before pop");
            output.push_windows_calls(vec![call]);
        }
        if let Some((module, procedure)) = bridged_target {
            let key = format!(
                "{}.{}",
                module.to_ascii_lowercase(),
                procedure.to_ascii_lowercase()
            );
            if bridged_vba_entrypoints.insert(key) {
                emulate_vba_entrypoint(output, runtime, options, doc_label, &module, &procedure)?;
            }
        }
    }
    while let Some(call) = windows_calls.pop_front() {
        output.push_windows_calls(vec![call]);
    }

    Ok(produced_trace)
}

fn emulate_vba_entrypoint(
    output: &mut Trace,
    runtime: &DocumentRuntime,
    options: &DocumentEmulationOptions,
    doc_label: &str,
    module_name: &str,
    procedure: &str,
) -> DocuResult<()> {
    let projects = extract_vba_projects_bytes_with_options(
        runtime.file_name(),
        runtime.raw(),
        &VbaExtractionOptions {
            project_codepage_hint: runtime.summary().metadata.codepage,
        },
    )?;
    for (project_index, project) in projects.iter().enumerate() {
        let module_matches = project.modules.iter().any(|module| {
            module.name.eq_ignore_ascii_case(module_name)
                && module
                    .source
                    .to_ascii_lowercase()
                    .contains(&procedure.to_ascii_lowercase())
        });
        if !module_matches {
            continue;
        }
        output.push_document_event_at(
            doc_label,
            DocTraceStatus::Load,
            format!("XLM RUN resolved VBA entrypoint {module_name}.{procedure}"),
        );
        let runtime_modules = runtime_modules_for_project(project, project_index);
        let vba_options = EmulationOptions {
            entrypoints: vec![procedure.to_string()],
            host_data: runtime.vba_host_data(project),
            environment: vba_environment_config(&options.environment, options.trace_environment)?,
            trace_assignments: false,
            trace_procedure_calls: true,
            max_steps: options.max_vba_steps.unwrap_or(200_000),
            max_loop_iterations: options
                .max_vba_loop_iterations
                .unwrap_or_else(|| EmulationOptions::default().max_loop_iterations),
            ..EmulationOptions::default()
        };
        let mut inline_xlm = InlineXlmEvaluator::new();
        let result = emulate(&runtime_modules, &vba_options);
        for record in result.records {
            push_vba_record(output, &record, &mut inline_xlm, options.strict)?;
        }
        for warning in result.warnings {
            output.push_document_event_at(
                doc_label,
                DocTraceStatus::RuntimeWarning,
                format!("VBA emulation warning: {warning}"),
            );
        }
        return Ok(());
    }
    Ok(())
}
