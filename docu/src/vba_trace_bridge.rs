use vba_macro::{TraceRecord as VbaTraceRecord, TraceStatus as VbaTraceStatus};

use crate::inline_xlm::{
    InlineXlmEvaluator, parse_execute_excel4_macro_formula, push_inline_xlm_record,
};
use crate::trace_model::{
    Trace, TraceContext, TraceRecord as DocTraceRecord, TraceStatus as DocTraceStatus,
};

pub(crate) fn push_vba_record(
    output: &mut Trace,
    record: &VbaTraceRecord,
    inline_xlm: &mut InlineXlmEvaluator,
    strict: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    push_vba_record_with_context(
        output,
        TraceContext::vba(&record.module, record.line, record.procedure.clone()),
        record,
        inline_xlm,
        strict,
    )
}

pub(crate) fn push_vba_pcode_record(
    output: &mut Trace,
    record: &VbaTraceRecord,
    inline_xlm: &mut InlineXlmEvaluator,
    strict: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    push_vba_record_with_context(
        output,
        TraceContext::vba_pcode(&record.module, record.line, record.procedure.clone()),
        record,
        inline_xlm,
        strict,
    )
}

fn push_vba_record_with_context(
    output: &mut Trace,
    context: TraceContext,
    record: &VbaTraceRecord,
    inline_xlm: &mut InlineXlmEvaluator,
    strict: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    output.push(DocTraceRecord::new(
        context,
        DocTraceStatus::from(record.status),
        record.text.clone(),
    ));
    output.push_windows_calls(record.winrt_calls.clone());
    if record.status == VbaTraceStatus::HostAction
        && let Some(formula) = parse_execute_excel4_macro_formula(&record.text)
    {
        push_inline_xlm_record(output, &formula, inline_xlm, strict)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use vba_macro::{TraceRecord as VbaTraceRecord, TraceStatus as VbaTraceStatus};

    use crate::inline_xlm::InlineXlmEvaluator;
    use crate::trace_model::{Trace, TraceContext};

    use super::{push_vba_pcode_record, push_vba_record};

    #[test]
    fn push_vba_record_bridges_execute_excel4_macro() {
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

        assert_eq!(output.records().len(), 2);
        assert!(matches!(
            output.records()[1].context(),
            TraceContext::Xlm(_)
        ));
    }

    #[test]
    fn push_vba_pcode_record_bridges_execute_excel4_macro() {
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

        push_vba_pcode_record(&mut output, &record, &mut inline_xlm, false).unwrap();

        assert_eq!(output.records().len(), 2);
        assert!(matches!(
            output.records()[0].context(),
            TraceContext::VbaPcode(_)
        ));
        assert!(matches!(
            output.records()[1].context(),
            TraceContext::Xlm(_)
        ));
    }
}
