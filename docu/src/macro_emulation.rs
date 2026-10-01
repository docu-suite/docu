use crate::emul_model::DocumentEmulationOptions;
use crate::runtime::DocumentRuntime;
use crate::trace_model::Trace;
use crate::vba_runtime::{VbaDocumentEmulationOptions, emulate_vba_document};
use crate::xlm_document_emulation::emulate_xlm;

pub(crate) fn emulate_macro_engines(
    output: &mut Trace,
    runtime: &DocumentRuntime,
    options: &DocumentEmulationOptions,
    doc_label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut vba_trace = Trace::document();
    let vba_outcome = emulate_vba_document(
        &mut vba_trace,
        runtime,
        &VbaDocumentEmulationOptions {
            entrypoints: &options.vba_entrypoints,
            environment: &options.environment,
            trace_environment: options.trace_environment,
            max_steps: options.max_vba_steps,
            max_loop_iterations: options.max_vba_loop_iterations,
            execution_source: options.vba_execution_source,
            strict: options.strict,
        },
        doc_label,
    )?;
    let mut xlm_trace = Trace::document();
    let xlm_produced_trace = emulate_xlm(&mut xlm_trace, runtime, options, doc_label)?;
    if !vba_outcome.should_suppress_after_xlm_trace(xlm_produced_trace) {
        output.append(vba_trace);
    }
    output.append(xlm_trace);
    Ok(())
}
