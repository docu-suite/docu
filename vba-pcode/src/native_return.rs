use crate::host_api::is_known_pcode_native_or_host_api;
use crate::runtime_model::PcodeRuntimeScalar;

#[derive(Debug, PartialEq)]
pub(crate) enum PcodeExecuteExcel4MacroReturn {
    Scalar(PcodeRuntimeScalar),
    String(String),
}

pub(crate) fn evaluate_pcode_execute_excel4_macro_return(
    formula: &str,
) -> Option<PcodeExecuteExcel4MacroReturn> {
    let formula = formula
        .trim()
        .strip_prefix('=')
        .unwrap_or_else(|| formula.trim())
        .trim();
    // Excel 4 macro ExecuteExcel4Macro runs in the caller's Excel context.
    // Standalone p-code artifacts do not have reliable workbook/UI state, so
    // context-dependent formulas such as ROW(ACTIVE.CELL()) remain symbolic.
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/excel.application.executeexcel4macro
    if let Some(value) = pcode_simple_excel4_quoted_string(formula) {
        return Some(PcodeExecuteExcel4MacroReturn::String(value));
    }
    parse_pcode_simple_number(formula)
        .map(PcodeRuntimeScalar::Number)
        .map(PcodeExecuteExcel4MacroReturn::Scalar)
}

fn pcode_simple_excel4_quoted_string(formula: &str) -> Option<String> {
    let mut chars = formula.chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut output = String::new();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            if chars.as_str().trim().is_empty() {
                return Some(output);
            }
            if chars.as_str().starts_with('"') {
                output.push('"');
                chars.next();
                continue;
            }
            return None;
        }
        output.push(ch);
    }
    None
}

fn parse_pcode_simple_number(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    if trimmed.is_empty()
        || !trimmed
            .chars()
            .all(|ch| ch.is_ascii_digit() || matches!(ch, '+' | '-' | '.'))
    {
        return None;
    }
    trimmed.parse().ok()
}

pub(crate) fn pcode_known_native_return_value(
    normalized: &str,
    arg_count: usize,
) -> Option<PcodeRuntimeScalar> {
    if !is_known_pcode_native_or_host_api(normalized, Some(arg_count)) {
        return None;
    }
    // Mirror the lightweight `docu-win-rt` return model for standalone
    // `vba-pcode/trace.txt`: enough deterministic state to follow later
    // pointer, handle, and success-flag dependent macro logic, not full OS
    // emulation.
    let value = match normalized {
        "virtualalloc" | "virtualallocex" | "getprocaddress" => 4096.0,
        "loadlibrarya" | "loadlibraryw" | "createthread" | "createremotethread" => 1.0,
        "virtualprotect" | "virtualprotectex" | "writeprocessmemory" | "createprocess"
        | "createprocessa" | "createprocessw" | "createdirectorya" | "createdirectoryw"
        | "terminateprocess" | "closehandle" => 1.0,
        _ => return None,
    };
    Some(PcodeRuntimeScalar::Number(value))
}
