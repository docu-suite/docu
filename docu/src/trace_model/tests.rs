use docu_core::{ContainerKind, DocumentFormat};
use docu_win_rt::{WindowsCall, WindowsStatus};

use super::{Trace, TraceContext, TraceDetail, TraceRecord, TraceStatus};

#[test]
fn trace_record_rendering_keeps_legacy_columns() {
    let record = TraceRecord::new(
        TraceContext::xlm_cell("A1"),
        TraceStatus::FullEvaluation,
        "SET.NAME(x,1)",
    );

    assert_eq!(
        record.render_text(),
        "XLM:A1                                           , FullEvaluation    , SET.NAME(x,1)"
    );
}

#[test]
fn trace_pushes_windows_calls_as_typed_records() {
    let mut trace = Trace::document();
    trace.push_windows_calls(vec![WindowsCall {
        module: "kernel32".to_string(),
        procedure: "VirtualAlloc".to_string(),
        args: vec!["dwSize=4096".to_string()],
        return_value: 4096.0,
        rendered_return_value: "0x1000".to_string(),
        status: WindowsStatus::FullEvaluation,
    }]);

    assert_eq!(trace.records().len(), 1);
    assert_eq!(
        trace.records()[0].context(),
        &TraceContext::windows_runtime()
    );
    assert_eq!(trace.records()[0].status(), TraceStatus::CallDll);
    assert!(matches!(
        trace.records()[0].detail(),
        Some(TraceDetail::WindowsRuntimeCall(_))
    ));
}

#[test]
fn trace_pushes_document_load_and_warning_details() {
    let mut trace = Trace::document();
    trace.push_document_load_event(
        "opened workbook",
        DocumentFormat::Xls,
        ContainerKind::Cfb,
        Some("Macro1!A1".to_string()),
    );
    trace.push_document_event(TraceStatus::RuntimeWarning, "summary warning: test");

    assert!(matches!(
        trace.records()[0].detail(),
        Some(TraceDetail::DocumentLoad(_))
    ));
    assert!(matches!(
        trace.records()[1].detail(),
        Some(TraceDetail::RuntimeWarning(_))
    ));
}
