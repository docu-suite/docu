use docu_core::excel::CellRef;
use docu_core::report::escape_report_text;
use docu_win_rt::WindowsCall;
use vba_macro::parse_host_number;
use xlm_macro::{EvalStatus, Interpreter, Workbook, parse_formula};

use crate::trace_model::{
    InlineXlmBridge, Trace, TraceContext, TraceDetail, TraceRecord, TraceStatus,
};
use crate::{DocuError, DocuResult};

pub(crate) struct InlineXlmEvaluation {
    pub(crate) status: EvalStatus,
    pub(crate) text: String,
}

pub(crate) struct InlineXlmReturn {
    pub(crate) number: Option<f64>,
    pub(crate) string: Option<String>,
}

pub(crate) struct InlineXlmEvaluator {
    interpreter: Interpreter,
    next_row: u32,
}

impl Default for InlineXlmEvaluator {
    fn default() -> Self {
        Self::new()
    }
}

impl InlineXlmEvaluator {
    pub(crate) fn new() -> Self {
        Self {
            interpreter: Interpreter::new(Workbook::new("inline-xlm"), 0),
            next_row: 1,
        }
    }

    pub(crate) fn evaluate_formula(&mut self, formula: &str) -> Option<InlineXlmEvaluation> {
        let formula_text = if formula.trim_start().starts_with('=') {
            formula.to_string()
        } else {
            format!("={formula}")
        };
        let expr = parse_formula(&formula_text).ok()?;
        let current = CellRef::new(Some("inline-xlm".to_string()), "A", self.next_row);
        self.next_row = self.next_row.saturating_add(1);
        let result = self.interpreter.evaluate(&current, &expr, false);
        Some(InlineXlmEvaluation {
            status: result.status(),
            text: result.text().to_string(),
        })
    }

    pub(crate) fn evaluate_formula_return(&mut self, formula: &str) -> Option<InlineXlmReturn> {
        self.evaluate_formula(formula)
            .map(|evaluation| inline_xlm_return_from_text(&evaluation.text))
    }

    pub(crate) fn drain_windows_calls(&mut self) -> Vec<WindowsCall> {
        self.interpreter.drain_windows_calls()
    }
}

pub(crate) fn push_inline_xlm_record(
    output: &mut Trace,
    formula: &str,
    inline_xlm: &mut InlineXlmEvaluator,
    strict: bool,
) -> DocuResult<()> {
    let formula = formula.trim_start_matches('=');
    let (status, text, fallback) = match inline_xlm.evaluate_formula(formula) {
        Some(evaluation) => (TraceStatus::from(evaluation.status), evaluation.text, false),
        None => (
            TraceStatus::from(likely_inline_xlm_status(formula)),
            formula.to_string(),
            true,
        ),
    };
    let status = inline_xlm_report_status(formula, status);
    output.push(
        TraceRecord::new(
            TraceContext::xlm_inline(),
            status,
            escape_report_text(&text),
        )
        .with_detail(TraceDetail::InlineXlmBridge(InlineXlmBridge::new(
            formula.to_string(),
            fallback,
        ))),
    );
    if fallback {
        if strict {
            return Err(DocuError::Strict(
                "strict inline XLM fallback rendering used for ExecuteExcel4Macro formula".into(),
            ));
        }
        output.push(TraceRecord::new(
            TraceContext::xlm_inline(),
            TraceStatus::RuntimeWarning,
            "fallback rendering used for inline ExecuteExcel4Macro formula",
        ));
    }
    output.push_windows_calls(inline_xlm.drain_windows_calls());
    Ok(())
}

fn inline_xlm_report_status(formula: &str, evaluated_status: TraceStatus) -> TraceStatus {
    if TraceStatus::from(likely_inline_xlm_status(formula)) == TraceStatus::HostAction {
        TraceStatus::HostAction
    } else {
        evaluated_status
    }
}

fn inline_xlm_return_from_text(text: &str) -> InlineXlmReturn {
    InlineXlmReturn {
        number: parse_inline_xlm_number(text),
        string: normalize_inline_xlm_string_return(text),
    }
}

fn normalize_inline_xlm_string_return(text: &str) -> Option<String> {
    unquote_trace_string(text).or_else(|| Some(text.to_string()))
}

fn parse_inline_xlm_number(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    if let Some(hex) = trimmed
        .strip_prefix("&H")
        .or_else(|| trimmed.strip_prefix("&h"))
    {
        return i64::from_str_radix(hex, 16).ok().map(|value| value as f64);
    }
    parse_host_number(trimmed)
}

pub(crate) fn likely_inline_xlm_status(formula: &str) -> EvalStatus {
    let upper = formula.trim_start().to_ascii_uppercase();
    if ["CALL(", "EXEC(", "RUN(", "REGISTER(", "SEND.KEYS(", "OPEN("]
        .iter()
        .any(|prefix| upper.starts_with(prefix))
    {
        EvalStatus::HostAction
    } else {
        EvalStatus::FullEvaluation
    }
}

pub(crate) fn parse_execute_excel4_macro_formula(text: &str) -> Option<String> {
    let rest = text.strip_prefix("ExecuteExcel4Macro(")?.trim_start();
    let (formula, rest) = parse_trace_quoted_string(rest)?;
    (rest.trim() == ")").then_some(formula)
}

fn parse_trace_quoted_string(input: &str) -> Option<(String, &str)> {
    let mut chars = input.char_indices();
    if chars.next()? != (0, '"') {
        return None;
    }
    let mut output = String::new();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '"' => return Some((output, &input[index + ch.len_utf8()..])),
            '\\' => {
                let (_, escaped) = chars.next()?;
                match escaped {
                    '"' => output.push('"'),
                    '\\' => output.push('\\'),
                    'n' => output.push('\n'),
                    'r' => output.push('\r'),
                    't' => output.push('\t'),
                    '0' => output.push('\0'),
                    'x' => {
                        let (_, high) = chars.next()?;
                        let (_, low) = chars.next()?;
                        let value = hex_value(high)? * 16 + hex_value(low)?;
                        output.push(value as char);
                    }
                    'u' => {
                        let (_, open) = chars.next()?;
                        if open != '{' {
                            return None;
                        }
                        let mut hex = String::new();
                        for (_, next) in chars.by_ref() {
                            if next == '}' {
                                break;
                            }
                            hex.push(next);
                        }
                        let value = u32::from_str_radix(&hex, 16).ok()?;
                        output.push(char::from_u32(value)?);
                    }
                    other => output.push(other),
                }
            }
            _ => output.push(ch),
        }
    }
    None
}

fn unquote_vba_string(text: &str) -> Option<String> {
    let inner = text.strip_prefix('"')?.strip_suffix('"')?;
    let mut output = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '"' && chars.peek() == Some(&'"') {
            output.push('"');
            chars.next();
        } else {
            output.push(ch);
        }
    }
    Some(output)
}

fn unquote_trace_string(text: &str) -> Option<String> {
    unescape_trace_string(&unquote_vba_string(text)?)
}

fn unescape_trace_string(text: &str) -> Option<String> {
    let mut output = String::new();
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            output.push(ch);
            continue;
        }
        let escaped = chars.next()?;
        match escaped {
            '\\' => output.push('\\'),
            '"' => output.push('"'),
            '\'' => output.push('\''),
            'n' => output.push('\n'),
            'r' => output.push('\r'),
            't' => output.push('\t'),
            '0' => output.push('\0'),
            _ => {
                output.push('\\');
                output.push(escaped);
            }
        }
    }
    Some(output)
}

fn hex_value(ch: char) -> Option<u8> {
    ch.to_digit(16).map(|value| value as u8)
}

#[cfg(test)]
mod tests {
    use super::{inline_xlm_return_from_text, parse_execute_excel4_macro_formula};

    #[test]
    fn extracts_execute_excel4_macro_formula() {
        assert_eq!(
            parse_execute_excel4_macro_formula(r#"ExecuteExcel4Macro("1+2")"#),
            Some("1+2".to_string())
        );
        assert_eq!(
            parse_execute_excel4_macro_formula(r#"ExecuteExcel4Macro("CHAR(65)\x26CHAR(66)")"#),
            Some("CHAR(65)&CHAR(66)".to_string())
        );
        assert_eq!(
            parse_execute_excel4_macro_formula(r#"ExecuteExcel4Macro("CHAR(65)") trailing"#,),
            None
        );
    }

    #[test]
    fn normalizes_inline_xlm_return_text() {
        let number = inline_xlm_return_from_text("&H10");
        assert_eq!(number.number, Some(16.0));
        assert_eq!(number.string.as_deref(), Some("&H10"));

        let string = inline_xlm_return_from_text(r#""A\nB""#);
        assert_eq!(string.number, None);
        assert_eq!(string.string.as_deref(), Some("A\nB"));
    }
}
