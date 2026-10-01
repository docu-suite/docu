use crate::input::PcodeProcedureName;
use crate::model::PcodeLiftedStatement;

pub(crate) fn push_trace_record(
    output: &mut String,
    label: &str,
    status: &str,
    text: impl AsRef<str>,
) {
    output.push_str(&push_rendered_trace_record(label, status, text.as_ref()));
    output.push('\n');
}

pub(crate) fn push_rendered_trace_record(label: &str, status: &str, text: &str) -> String {
    format!("{label:<48}, {status:<16}, {text}")
}

pub(crate) fn pcode_trace_context(
    module_name: &str,
    line_index: usize,
    procedure: Option<PcodeProcedureName<'_>>,
) -> String {
    match procedure {
        Some(procedure) => format!("PCODE:{module_name}:{}:{line_index}", procedure.name),
        None => format!("PCODE:{module_name}:{line_index}"),
    }
}

pub(crate) fn pcode_trace_context_name(
    module_name: &str,
    line_index: usize,
    procedure: Option<&str>,
) -> String {
    match procedure {
        Some(procedure) => format!("PCODE:{module_name}:{procedure}:{line_index}"),
        None => format!("PCODE:{module_name}:{line_index}"),
    }
}

pub(crate) fn pcode_trace_statement_status(statement: &PcodeLiftedStatement) -> &'static str {
    match statement {
        PcodeLiftedStatement::VariableDefinition { .. } => "Declaration",
        _ => "Decompiled",
    }
}
