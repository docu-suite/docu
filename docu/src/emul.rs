use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::document_input::{effective_document, emulation_analysis_options};
use crate::embedded_runtime::{
    EmbeddedEmulationOptions, MAX_EMBEDDED_EMULATION_DEPTH, emulate_embedded_documents,
};
use crate::emul_model::{DocumentEmulationOptions, DocumentEmulationOutput};
use crate::file_info_render::render_analyzed_file_info;
use crate::macro_emulation::emulate_macro_engines;
use crate::passwords::password_for_bytes;
use crate::runtime::DocumentRuntime;
use crate::trace_model::{Trace, TraceStatus as DocTraceStatus};

pub fn render_document_emulation(
    path: &Path,
    options: &DocumentEmulationOptions,
) -> Result<String, Box<dyn std::error::Error>> {
    Ok(render_document_emulation_output(path, options)?.render_trace_section())
}

pub(crate) fn render_document_emulation_output(
    path: &Path,
    options: &DocumentEmulationOptions,
) -> Result<DocumentEmulationOutput, Box<dyn std::error::Error>> {
    if !path.exists() {
        return Err("input file does not exist".into());
    }
    let raw = fs::read(path)?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("document");
    let label = path.display().to_string();
    render_document_emulation_bytes_output(&label, file_name, &raw, options)
}

pub fn render_document_emulation_bytes_output(
    file_label: &str,
    file_name: &str,
    raw: &[u8],
    options: &DocumentEmulationOptions,
) -> Result<DocumentEmulationOutput, Box<dyn std::error::Error>> {
    let analysis_options = emulation_analysis_options(options.strict);
    let outer_summary =
        docu_core::analyze_document_bytes_with_options(file_name, raw, &analysis_options)?;
    let password = options
        .password
        .as_deref()
        .or_else(|| password_for_bytes(&options.passwords, raw));
    let effective =
        effective_document(file_name, raw, &outer_summary, &analysis_options, password)?;
    let runtime = DocumentRuntime::from_bytes_with_summary_and_options(
        &effective.file_name,
        &effective.raw,
        effective.summary,
        &analysis_options,
        password,
    )?;
    let summary = runtime.summary();
    let mut info = String::new();
    writeln!(info, "file: {file_label}")?;
    writeln!(info, "container: {}", summary.container)?;
    writeln!(info, "format: {}", summary.format)?;
    writeln!(info, "office family: {}", summary.office_family)?;
    writeln!(info, "encrypted: {}", yes_no(summary.encrypted))?;

    let file_info = render_analyzed_file_info(
        file_name,
        raw,
        &outer_summary,
        &analysis_options,
        password,
        options.file_info_offsets,
        std::sync::Arc::new(options.passwords.clone()),
        false,
    )?;
    let mut trace = Trace::document();
    trace.push_document_load_event(
        format!(
            "opened {}; container: {}",
            summary.format, summary.container
        ),
        summary.format,
        summary.container,
        None,
    );
    for warning in &summary.warnings {
        trace.push_document_event(
            DocTraceStatus::RuntimeWarning,
            format!("summary warning: {warning}"),
        );
    }
    emulate_macro_engines(&mut trace, &runtime, options, "DOC:document")?;
    let embedded_options = EmbeddedEmulationOptions {
        strict: options.strict,
        fallback_password: options.password.as_deref(),
        passwords: &options.passwords,
        max_depth: MAX_EMBEDDED_EMULATION_DEPTH,
    };
    let mut macro_emulator =
        |child_trace: &mut Trace, child_runtime: &DocumentRuntime, child_label: &str| {
            emulate_macro_engines(child_trace, child_runtime, options, child_label)
        };
    emulate_embedded_documents(&mut trace, raw, embedded_options, 0, &mut macro_emulator)?;

    let rendered_trace = trace.render_text();
    Ok(DocumentEmulationOutput {
        info,
        file_info,
        trace: rendered_trace,
        trace_model: trace,
    })
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

#[cfg(test)]
mod tests {
    use vba_macro::{TraceRecord as VbaTraceRecord, TraceStatus as VbaTraceStatus};

    use super::{DocumentEmulationOptions, render_document_emulation_bytes_output};
    use crate::inline_xlm::InlineXlmEvaluator;
    use crate::trace_model::{Trace, TraceContext};
    use crate::vba_trace_bridge::push_vba_record;

    #[test]
    fn document_emulation_runs_xlm_for_raw_biff_macro_workbook_stream() {
        let raw = raw_biff_macro_formula_workbook();
        let output = render_document_emulation_bytes_output(
            "raw.xls",
            "raw.xls",
            &raw,
            &DocumentEmulationOptions::default(),
        )
        .unwrap();

        assert!(output.trace_model().records().iter().any(|record| {
            matches!(
                record.context(),
                TraceContext::Xlm(context) if context.cell() == Some("A1")
            ) && record.text() == "3"
        }));
    }

    #[test]
    fn document_emulation_trace_section_omits_static_summary() {
        let raw = raw_biff_macro_formula_workbook();
        let output = render_document_emulation_bytes_output(
            "raw.xls",
            "raw.xls",
            &raw,
            &DocumentEmulationOptions::default(),
        )
        .unwrap()
        .render_trace_section();

        assert!(output.starts_with("== Unified Trace ==\n"));
        assert!(!output.contains("== Document =="));
        assert!(!output.contains("== File Info =="));
    }

    #[test]
    fn vba_execute_excel4_macro_uses_inline_xlm_evaluator() {
        let mut output = Trace::document();
        let mut inline_xlm = InlineXlmEvaluator::new();
        let record = VbaTraceRecord {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            status: VbaTraceStatus::HostAction,
            text: "ExecuteExcel4Macro(\"1+2\")".to_string(),
            winrt_calls: Vec::new(),
        };

        push_vba_record(&mut output, &record, &mut inline_xlm, false).unwrap();

        assert!(output.records().iter().any(|record| {
            matches!(
                record.context(),
                TraceContext::Xlm(context) if context.is_inline_formula()
            ) && record.text() == "3"
        }));
    }

    fn raw_biff_macro_formula_workbook() -> Vec<u8> {
        let mut global = Vec::new();
        global.extend(record(0x0809, &[0x00, 0x06, 0x10, 0x00]));
        let sheet_offset_pos = global.len() + 4;
        let mut bound_sheet = Vec::new();
        bound_sheet.extend_from_slice(&0u32.to_le_bytes());
        bound_sheet.push(0);
        bound_sheet.push(1);
        bound_sheet.push(6);
        bound_sheet.push(0);
        bound_sheet.extend_from_slice(b"Macro1");
        global.extend(record(docu_core::biff::RECORD_BOUND_SHEET8, &bound_sheet));
        global.extend(record(docu_core::biff::RECORD_EOF, &[]));

        let mut sheet = Vec::new();
        sheet.extend(record(0x0809, &[0x00, 0x06, 0x10, 0x00]));
        let mut formula = Vec::new();
        formula.extend_from_slice(&0u16.to_le_bytes());
        formula.extend_from_slice(&0u16.to_le_bytes());
        formula.extend_from_slice(&0u16.to_le_bytes());
        formula.extend_from_slice(&3.0f64.to_le_bytes());
        formula.extend_from_slice(&[0; 6]);
        formula.extend_from_slice(&7u16.to_le_bytes());
        formula.extend_from_slice(&[0x1e, 1, 0, 0x1e, 2, 0, 0x03]);
        sheet.extend(record(docu_core::biff::RECORD_FORMULA, &formula));
        sheet.extend(record(docu_core::biff::RECORD_EOF, &[]));

        let sheet_offset = global.len() as u32;
        global[sheet_offset_pos..sheet_offset_pos + 4].copy_from_slice(&sheet_offset.to_le_bytes());
        global.extend(sheet);
        global
    }

    fn record(typ: u16, data: &[u8]) -> Vec<u8> {
        let mut output = Vec::new();
        output.extend_from_slice(&typ.to_le_bytes());
        output.extend_from_slice(&(data.len() as u16).to_le_bytes());
        output.extend_from_slice(data);
        output
    }
}
