use docu_core::vba::VbaProject;
use vba_macro::{EmulationFlowKind, EmulationOptions, emulate};

use crate::embedded_runtime::embedded_package_bytes;
use crate::emulation_flow::render_vba_emulation_flow;
use crate::inline_xlm::InlineXlmEvaluator;
use crate::pcode_bridge::{decode_module_pcode, name_map_for_pcode};
use crate::pcode_runtime::{PcodeProjectTraceOptions, push_vba_pcode_project_trace};
use crate::pcode_stomping::compare_source_with_pcode;
use crate::runtime::DocumentRuntime;
use crate::trace_model::{Trace, TraceStatus as DocTraceStatus};
use crate::vba_environment::vba_environment_config;
use crate::vba_project::{
    project_has_source_auto_entrypoint, runtime_modules_for_project, vba_project_source_text,
};
use crate::vba_trace_bridge::push_vba_record;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VbaExecutionSource {
    #[default]
    Auto,
    Source,
    Pcode,
}

pub(crate) struct VbaDocumentEmulationOptions<'a> {
    pub(crate) entrypoints: &'a [String],
    pub(crate) environment: &'a [String],
    pub(crate) trace_environment: bool,
    pub(crate) max_steps: Option<usize>,
    pub(crate) max_loop_iterations: Option<usize>,
    pub(crate) execution_source: VbaExecutionSource,
    pub(crate) strict: bool,
}

#[derive(Default)]
pub(crate) struct VbaTraceOutcome {
    emitted_trace_records: bool,
    emitted_non_entrypoint_diagnostics: bool,
    emitted_unknown_entrypoint_warning: bool,
}

impl VbaTraceOutcome {
    pub(crate) fn should_suppress_after_xlm_trace(&self, xlm_produced_trace: bool) -> bool {
        xlm_produced_trace
            && self.emitted_unknown_entrypoint_warning
            && !self.emitted_trace_records
            && !self.emitted_non_entrypoint_diagnostics
    }
}

impl VbaExecutionSource {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "source" | "text" | "vba" => Ok(Self::Source),
            "pcode" | "p-code" => Ok(Self::Pcode),
            _ => Err(format!(
                "invalid VBA execution source {value:?}; expected auto, source, or pcode"
            )),
        }
    }
}

pub(crate) fn emulate_vba_document(
    output: &mut Trace,
    runtime: &DocumentRuntime,
    options: &VbaDocumentEmulationOptions<'_>,
    doc_label: &str,
) -> Result<VbaTraceOutcome, Box<dyn std::error::Error>> {
    let mut outcome = VbaTraceOutcome::default();
    let summary = runtime.summary();
    if !summary.vba_project {
        return Ok(outcome);
    }

    let vba_options = docu_core::vba::VbaExtractionOptions {
        project_codepage_hint: summary.metadata.codepage,
    };
    let mut projects = docu_core::vba::extract_vba_projects_bytes_with_options(
        runtime.file_name(),
        runtime.raw(),
        &vba_options,
    )?;
    let embedded_package = embedded_package_bytes(runtime.raw());
    if projects.is_empty()
        && let Some(package) = embedded_package.as_deref()
    {
        projects = docu_core::vba::extract_vba_projects_bytes_with_options(
            "Package",
            package,
            &vba_options,
        )?;
    }
    if projects.is_empty() {
        if options.strict {
            return Err(
                "strict VBA extraction failed: VBA project signal found, but no project extracted"
                    .into(),
            );
        }
        output.push_document_event_at(
            doc_label,
            DocTraceStatus::RuntimeWarning,
            "VBA project signal found, but no project extracted",
        );
        outcome.emitted_non_entrypoint_diagnostics = true;
        return Ok(outcome);
    }

    let mut inline_xlm = InlineXlmEvaluator::new();
    for (project_index, project) in projects.iter().enumerate() {
        for warning in &project.warnings {
            outcome.emitted_non_entrypoint_diagnostics = true;
            output.push_document_event_at(
                doc_label,
                DocTraceStatus::RuntimeWarning,
                format!("VBA project warning: {warning}"),
            );
        }
        for module in &project.modules {
            for warning in &module.warnings {
                outcome.emitted_non_entrypoint_diagnostics = true;
                output.push_document_event_at(
                    doc_label,
                    DocTraceStatus::RuntimeWarning,
                    format!("VBA module {} warning: {warning}", module.name),
                );
            }
        }
        let execution_source = selected_vba_execution_source(
            project,
            options.execution_source,
            !options.entrypoints.is_empty(),
        );
        if execution_source == VbaExecutionSource::Pcode {
            if options.execution_source == VbaExecutionSource::Auto {
                output.push_document_event_at(doc_label,
                    DocTraceStatus::RuntimeWarning,
                    format!(
                        "VBA project {} selected P-code execution because source/P-code mismatch or protected source without a standard auto-entrypoint was detected",
                        project_index + 1
                    ),
                );
            }
            push_vba_pcode_project_trace(
                output,
                project,
                project_index,
                doc_label,
                runtime,
                PcodeProjectTraceOptions {
                    entrypoints: options.entrypoints,
                    strict: options.strict,
                },
            )?;
            outcome.emitted_trace_records = true;
            continue;
        }
        let runtime_modules = runtime_modules_for_project(project, project_index);
        let vba_options = EmulationOptions {
            entrypoints: options.entrypoints.to_vec(),
            host_data: runtime.vba_host_data(project),
            environment: vba_environment_config(options.environment, options.trace_environment)?,
            trace_assignments: false,
            trace_procedure_calls: false,
            max_steps: options.max_steps.unwrap_or(200_000),
            max_loop_iterations: options
                .max_loop_iterations
                .unwrap_or_else(|| EmulationOptions::default().max_loop_iterations),
            ..EmulationOptions::default()
        };
        let result = emulate(&runtime_modules, &vba_options);
        output.push_document_event_at(
            doc_label,
            DocTraceStatus::EmulationFlow,
            render_vba_emulation_flow("VBA source", &result.flow),
        );
        match result.flow.kind {
            EmulationFlowKind::Exact => {}
            EmulationFlowKind::CallGraph | EmulationFlowKind::Preview => {
                outcome.emitted_unknown_entrypoint_warning = true;
            }
            EmulationFlowKind::NoEntryPoint => {
                outcome.emitted_unknown_entrypoint_warning = true;
            }
        }
        let has_entrypoint_warning = result
            .warnings
            .iter()
            .any(|warning| warning.starts_with("entry point unknown"));
        if result.records.is_empty() && !has_entrypoint_warning {
            outcome.emitted_non_entrypoint_diagnostics = true;
            output.push_document_event_at(
                doc_label,
                DocTraceStatus::RuntimeWarning,
                format!("VBA project {} emitted no trace records", project_index + 1),
            );
        }
        if !result.records.is_empty() {
            outcome.emitted_trace_records = true;
        }
        for record in result.records {
            push_vba_record(output, &record, &mut inline_xlm, options.strict)?;
        }
        for warning in result.warnings {
            if warning.starts_with("entry point unknown") {
                outcome.emitted_unknown_entrypoint_warning = true;
            } else {
                outcome.emitted_non_entrypoint_diagnostics = true;
            }
            output.push_document_event_at(
                doc_label,
                DocTraceStatus::RuntimeWarning,
                format!("VBA emulation warning: {warning}"),
            );
        }
    }

    Ok(outcome)
}

fn selected_vba_execution_source(
    project: &VbaProject,
    requested: VbaExecutionSource,
    has_explicit_entrypoints: bool,
) -> VbaExecutionSource {
    match requested {
        VbaExecutionSource::Auto => {
            if project_has_possible_vba_stomping(project) {
                VbaExecutionSource::Pcode
            } else if has_explicit_entrypoints {
                VbaExecutionSource::Source
            } else if project.protection.is_some()
                && project.modules.iter().any(has_pcode_body)
                && !project_has_source_auto_entrypoint(project)
            {
                VbaExecutionSource::Pcode
            } else {
                VbaExecutionSource::Source
            }
        }
        explicit => explicit,
    }
}

fn has_pcode_body(module: &docu_core::vba::VbaModule) -> bool {
    module.pcode.as_ref().is_some_and(|cache| {
        cache.lines.iter().any(|line| {
            line.length != 0
                && line
                    .offset
                    .and_then(|at| at.checked_add(line.length))
                    .is_some_and(|end| end <= cache.compiled_size)
        })
    })
}

fn project_has_possible_vba_stomping(project: &VbaProject) -> bool {
    let project_source = vba_project_source_text(project);
    project.modules.iter().any(|module| {
        module.pcode.as_ref().is_some_and(|pcode| {
            let Ok(decoded) = decode_module_pcode(module, pcode, project.codepage) else {
                return false;
            };
            let name_map = name_map_for_pcode(pcode);
            compare_source_with_pcode(&decoded, &project_source, &name_map).possible_stomping
        })
    })
}

#[cfg(test)]
mod tests {
    use super::{VbaExecutionSource, has_pcode_body};
    use crate::pcode_bridge::tests::module_with_pcode;

    #[test]
    fn protected_source_fallback_needs_a_nonempty_compiled_line() {
        let mut module = module_with_pcode("Example", "", &[], &[&[]]);
        assert!(!has_pcode_body(&module));
        module = module_with_pcode("Example", "", &[], &[&[0x6f, 0]]);
        assert!(has_pcode_body(&module));
        module.pcode.as_mut().unwrap().lines[0].offset = Some(usize::MAX);
        assert!(!has_pcode_body(&module));
    }

    #[test]
    fn parses_vba_execution_source_aliases() {
        assert_eq!(
            VbaExecutionSource::parse("auto"),
            Ok(VbaExecutionSource::Auto)
        );
        assert_eq!(
            VbaExecutionSource::parse("text"),
            Ok(VbaExecutionSource::Source)
        );
        assert_eq!(
            VbaExecutionSource::parse("p-code"),
            Ok(VbaExecutionSource::Pcode)
        );
        assert!(VbaExecutionSource::parse("xlm").is_err());
    }
}
