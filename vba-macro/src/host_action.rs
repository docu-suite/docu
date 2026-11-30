use std::collections::BTreeMap;

mod slots;
use docu_win_rt::{WindowsCall, WindowsRuntime, WindowsValue};
use sha2::{Digest, Sha256};
pub use slots::{HostActionCheckpoint, HostActionLocals, HostActionValue};
use slots::{HostActionValue as SlotValue, SlotAddress, slot_key};

const BYTE_LITERAL_PREVIEW_LIMIT: usize = 4096;

#[derive(Debug, Default)]
pub struct HostActionBridge {
    windows_runtime: WindowsRuntime,
    locals: HostActionLocals,
    cells: BTreeMap<SlotAddress, SlotValue>,
}

#[derive(Clone, Debug, Default)]
pub struct HostActionOutcome {
    pub rendered_text: String,
    pub winrt_calls: Vec<WindowsCall>,
    pub string_updates: Vec<(String, String)>,
    pub scalar_updates: Vec<(String, f64)>,
}

impl HostActionBridge {
    pub fn numeric_expr(&self, expr: &str) -> Option<f64> {
        evaluate_rendered_numeric_expr(expr, &self.locals.scalars)
    }

    pub fn evaluate_string_expr(&self, text: &str) -> Option<String> {
        evaluate_rendered_string_expr(text, &self.locals.strings, &self.locals.scalars)
    }

    pub fn render_host_action(&self, text: &str) -> String {
        render_host_action_with_values(
            text,
            &self.locals.scalars,
            &self.locals.strings,
            &self.locals.bytes,
        )
    }

    pub fn call_host_action(&mut self, text: &str) -> HostActionOutcome {
        let rendered_text = self.render_host_action(text);
        let Some((module, procedure, args)) = parse_winrt_call(text) else {
            return HostActionOutcome {
                rendered_text,
                ..HostActionOutcome::default()
            };
        };
        let values = args
            .iter()
            .map(|arg| {
                windows_value_from_rendered_arg(
                    arg,
                    &self.locals.scalars,
                    &self.locals.strings,
                    &self.locals.bytes,
                )
            })
            .collect::<Vec<_>>();
        self.windows_runtime.call(module, procedure, &values);
        HostActionOutcome {
            rendered_text,
            winrt_calls: self.windows_runtime.drain_calls(),
            string_updates: winrt_string_updates(
                procedure,
                &args,
                &self.locals.scalars,
                &self.locals.strings,
            ),
            scalar_updates: winrt_scalar_updates(procedure, &args),
        }
    }

    pub fn can_resolve_call_evaluation(&self, text: &str) -> bool {
        if text.len() > 512 {
            return false;
        }
        evaluate_rendered_string_expr(text, &self.locals.strings, &self.locals.scalars).is_some()
            || (text.chars().all(|ch| {
                ch.is_ascii_alphanumeric()
                    || matches!(ch, '_' | ' ' | '(' | ')' | '+' | '-' | '.' | '&')
            }) && evaluate_rendered_numeric_expr(text, &self.locals.scalars).is_some())
    }
}

pub fn render_host_bytes_literal(bytes: &[u8]) -> String {
    if bytes.len() > BYTE_LITERAL_PREVIEW_LIMIT {
        let digest = Sha256::digest(bytes);
        let preview = bytes
            .iter()
            .take(32)
            .map(|byte| format!("{byte:02X}"))
            .collect::<Vec<_>>()
            .join(" ");
        return format!(
            "BYTES[{}](sha256={}, preview={preview})",
            bytes.len(),
            hex_lower(&digest)
        );
    }
    let hex = bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ");
    format!("BYTES[{}]({hex})", bytes.len())
}

pub fn parse_host_number(text: &str) -> Option<f64> {
    parse_rendered_number(text)
}

fn parse_winrt_call(text: &str) -> Option<(&str, &str, Vec<String>)> {
    parse_declared_call(text).or_else(|| parse_bare_winrt_call(text))
}

fn parse_declared_call(text: &str) -> Option<(&str, &str, Vec<String>)> {
    let (module, rest) = text.split_once('!')?;
    let (procedure, args) = rest.split_once('(')?;
    let args = args.strip_suffix(')')?;
    let module = module.trim();
    let procedure = procedure.trim();
    if module.is_empty() || procedure.is_empty() {
        return None;
    }
    Some((module, procedure, split_rendered_args(args)?))
}

fn parse_bare_winrt_call(text: &str) -> Option<(&'static str, &str, Vec<String>)> {
    let (procedure, args) = text.split_once('(')?;
    let args = args.strip_suffix(')')?;
    let procedure = procedure.trim();
    let module = default_windows_module_for_procedure(procedure)?;
    Some((module, procedure, split_rendered_args(args)?))
}

fn default_windows_module_for_procedure(procedure: &str) -> Option<&'static str> {
    if matches_ignore_ascii_case(
        procedure,
        &[
            "VirtualAlloc",
            "VirtualAllocEx",
            "VirtualProtect",
            "VirtualProtectEx",
            "WriteProcessMemory",
            "CreateThread",
            "CreateRemoteThread",
            "CreateProcess",
            "CreateProcessA",
            "CreateProcessW",
            "CreateDirectoryA",
            "CreateDirectoryW",
            "GetTempPath",
            "GetTempPathA",
            "GetTempPathW",
            "GetTempFileName",
            "GetTempFileNameA",
            "GetTempFileNameW",
            "CreateFile",
            "CreateFileA",
            "CreateFileW",
            "WriteFile",
            "OpenProcess",
            "TerminateProcess",
            "CloseHandle",
            "LoadLibraryA",
            "LoadLibraryW",
            "GetProcAddress",
            "RtlCopyMemory",
            "RtlMoveMemory",
            "RtlFillMemory",
        ],
    ) {
        Some("kernel32")
    } else if matches_ignore_ascii_case(procedure, &["memcpy", "memmove"]) {
        Some("msvcrt")
    } else if procedure.eq_ignore_ascii_case("memset") {
        Some("ntdll")
    } else {
        None
    }
}

fn windows_value_from_rendered_arg(
    arg: &str,
    native_scalars: &BTreeMap<String, f64>,
    native_strings: &BTreeMap<String, String>,
    native_bytes: &BTreeMap<String, Vec<u8>>,
) -> WindowsValue {
    let trimmed = arg.trim();
    if let Some(bytes) = parse_bytes_literal(trimmed) {
        return WindowsValue::new(trimmed, "", None, bytes);
    }
    if let Some(bytes) = native_bytes.get(&slot_key(trimmed)) {
        return WindowsValue::new(trimmed, "", None, bytes.clone());
    }
    if let Some(value) = evaluate_rendered_string_expr(trimmed, native_strings, native_scalars) {
        let rendered = quote_vba_string(&value);
        return WindowsValue::new(
            rendered,
            value,
            evaluate_rendered_numeric_expr(trimmed, native_scalars),
            Vec::new(),
        );
    }
    if let Some(value) = native_scalars.get(&slot_key(trimmed)) {
        return WindowsValue::new(
            trimmed,
            render_adapter_number(*value),
            Some(*value),
            Vec::new(),
        );
    }
    if !trimmed.starts_with('"')
        && let Some(value) = evaluate_rendered_numeric_expr(trimmed, native_scalars)
    {
        return WindowsValue::new(
            trimmed,
            render_adapter_number(value),
            Some(value),
            Vec::new(),
        );
    }
    let unwrapped = unquote_trace_string(trimmed).unwrap_or_else(|| trimmed.to_string());
    let number = if trimmed.starts_with('"') {
        None
    } else {
        parse_rendered_number(trimmed)
    };
    WindowsValue::new(trimmed, unwrapped, number, Vec::new())
}

fn winrt_string_updates(
    procedure: &str,
    args: &[String],
    native_scalars: &BTreeMap<String, f64>,
    native_strings: &BTreeMap<String, String>,
) -> Vec<(String, String)> {
    if matches_ignore_ascii_case(procedure, &["GetTempPath", "GetTempPathA", "GetTempPathW"])
        && let Some(buffer) = args.get(1).and_then(|arg| symbolic_identifier(arg))
    {
        return vec![(buffer.to_string(), deterministic_temp_path())];
    }
    if matches_ignore_ascii_case(
        procedure,
        &["GetTempFileName", "GetTempFileNameA", "GetTempFileNameW"],
    ) && let Some(output) = args.get(3).and_then(|arg| symbolic_identifier(arg))
    {
        let path = args
            .first()
            .and_then(|arg| evaluate_rendered_string_expr(arg, native_strings, native_scalars))
            .unwrap_or_else(deterministic_temp_path);
        let prefix = args
            .get(1)
            .and_then(|arg| evaluate_rendered_string_expr(arg, native_strings, native_scalars))
            .unwrap_or_else(|| "tmp".to_string());
        return vec![(
            output.to_string(),
            format!("{}{}0000.tmp", ensure_trailing_backslash(&path), prefix),
        )];
    }
    Vec::new()
}

fn winrt_scalar_updates(procedure: &str, args: &[String]) -> Vec<(String, f64)> {
    if matches_ignore_ascii_case(
        procedure,
        &["CreateProcess", "CreateProcessA", "CreateProcessW"],
    ) && let Some(process_information) = args.get(9).and_then(|arg| symbolic_identifier(arg))
    {
        // Win32 `CreateProcess*` writes a PROCESS_INFORMATION structure through
        // the final lpProcessInformation argument. The runtime keeps stable
        // synthetic handles/ids so later `pInfo.hProcess` style arguments can
        // resolve without implementing a real process table.
        // Reference: https://learn.microsoft.com/windows/win32/api/processthreadsapi/ns-processthreadsapi-process_information
        return vec![
            (format!("{process_information}.hProcess"), 1.0),
            (format!("{process_information}.hThread"), 1.0),
            (format!("{process_information}.dwProcessId"), 1.0),
            (format!("{process_information}.dwThreadId"), 1.0),
        ];
    }
    Vec::new()
}

fn render_host_action_with_values(
    text: &str,
    native_scalars: &BTreeMap<String, f64>,
    native_strings: &BTreeMap<String, String>,
    native_bytes: &BTreeMap<String, Vec<u8>>,
) -> String {
    let Some((callee, args)) = parse_rendered_call(text) else {
        return text.to_string();
    };
    let Some(args) = split_rendered_args(args) else {
        return text.to_string();
    };
    let rendered_args = args
        .iter()
        .map(|arg| {
            let trimmed = arg.trim();
            if trimmed.starts_with('"') {
                unquote_trace_string(trimmed)
                    .map(|value| {
                        quote_vba_string(&expand_rendered_environment_percent_vars(&value))
                    })
                    .unwrap_or_else(|| trimmed.to_string())
            } else if let Some(bytes) = native_bytes.get(&slot_key(trimmed)) {
                render_host_bytes_literal(bytes)
            } else if let Some(value) =
                evaluate_rendered_string_expr(arg, native_strings, native_scalars)
            {
                quote_vba_string(&expand_rendered_environment_percent_vars(&value))
            } else if let Some(value) = evaluate_rendered_numeric_expr(arg, native_scalars) {
                render_adapter_number(value)
            } else {
                arg.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("{callee}({rendered_args})")
}

fn parse_rendered_call(text: &str) -> Option<(&str, &str)> {
    let open = text.find('(')?;
    let close = matching_rendered_call_close(text, open)?;
    if close + 1 != text.len() {
        return None;
    }
    Some((text[..open].trim(), &text[open + 1..close]))
}

fn matching_rendered_call_close(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in text.char_indices().skip_while(|(index, _)| *index < open) {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '(' => depth += 1,
            ')' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

fn evaluate_rendered_string_expr(
    text: &str,
    native_strings: &BTreeMap<String, String>,
    native_scalars: &BTreeMap<String, f64>,
) -> Option<String> {
    let text = strip_wrapping_parentheses(text.trim());
    if let Some(value) = native_strings.get(&slot_key(text)) {
        return Some(value.clone());
    }
    if let Some(value) = unquote_trace_string(text) {
        return Some(value);
    }
    if let Some((left, right)) = split_rendered_binary_string_expr(text, '&')
        .or_else(|| split_rendered_binary_string_expr(text, '+'))
    {
        let mut value = evaluate_rendered_string_expr(left, native_strings, native_scalars)?;
        value.push_str(&evaluate_rendered_string_expr(
            right,
            native_strings,
            native_scalars,
        )?);
        return Some(value);
    }
    let (callee, args) = parse_rendered_call(text)?;
    if callee.eq_ignore_ascii_case("Left") {
        let args = split_rendered_args(args)?;
        let value = args
            .first()
            .and_then(|arg| evaluate_rendered_string_expr(arg, native_strings, native_scalars))?;
        let len = args
            .get(1)
            .and_then(|arg| evaluate_rendered_numeric_expr(arg, native_scalars))?;
        if len < 0.0 || len.fract() != 0.0 {
            return None;
        }
        return Some(value.chars().take(len as usize).collect());
    }
    None
}

fn split_rendered_binary_string_expr(text: &str, operator: char) -> Option<(&str, &str)> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut last = None;
    for (index, ch) in text.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if ch == operator && depth == 0 => {
                let left = text[..index].trim();
                let right = text[index + ch.len_utf8()..].trim();
                if !left.is_empty() && !right.is_empty() {
                    last = Some((left, right));
                }
            }
            _ => {}
        }
    }
    last
}

fn evaluate_rendered_numeric_expr(
    text: &str,
    native_scalars: &BTreeMap<String, f64>,
) -> Option<f64> {
    let text = strip_wrapping_parentheses(text.trim());
    if let Some(value) = native_scalars.get(&slot_key(text)) {
        return Some(*value);
    }
    if let Some(value) = parse_rendered_number(text) {
        return Some(value);
    }

    let (op, (left, right)) = ['+', '-']
        .into_iter()
        .filter_map(|op| split_rendered_binary_string_expr(text, op).map(|parts| (op, parts)))
        .max_by_key(|(_, (left, _))| left.len())?;
    let left = evaluate_rendered_numeric_expr(left, native_scalars)?;
    let right = evaluate_rendered_numeric_expr(right, native_scalars)?;
    Some(if op == '+' {
        left + right
    } else {
        left - right
    })
}

fn split_rendered_args(args: &str) -> Option<Vec<String>> {
    if args.trim().is_empty() {
        return Some(Vec::new());
    }
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut chars = args.chars().peekable();
    let mut in_string = false;
    let mut depth = 0usize;
    while let Some(ch) = chars.next() {
        match ch {
            '\\' if in_string => {
                current.push(ch);
                current.push(chars.next()?);
            }
            '"' => {
                current.push(ch);
                if in_string && chars.peek() == Some(&'"') {
                    current.push(chars.next()?);
                } else {
                    in_string = !in_string;
                }
            }
            '(' if !in_string => {
                depth += 1;
                current.push(ch);
            }
            ')' if !in_string => {
                depth = depth.saturating_sub(1);
                current.push(ch);
            }
            ',' if !in_string && depth == 0 => {
                parts.push(current.trim().to_string());
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    if in_string {
        return None;
    }
    parts.push(current.trim().to_string());
    Some(parts)
}

fn parse_bytes_literal(text: &str) -> Option<Vec<u8>> {
    let rest = text.strip_prefix("BYTES[")?;
    let (len_text, rest) = rest.split_once("](")?;
    let expected_len = len_text.parse::<usize>().ok()?;
    let hex = rest.strip_suffix(')')?;
    let mut bytes = Vec::new();
    if !hex.trim().is_empty() {
        for token in hex.split_whitespace() {
            if token.len() != 2 {
                return None;
            }
            bytes.push(u8::from_str_radix(token, 16).ok()?);
        }
    }
    if bytes.len() == expected_len {
        Some(bytes)
    } else {
        None
    }
}

fn symbolic_identifier(text: &str) -> Option<&str> {
    let trimmed = text.trim();
    let mut chars = trimmed.chars();
    let first = chars.next()?;
    if !(first == '_' || first.is_ascii_alphabetic()) {
        return None;
    }
    if chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric()) {
        Some(trimmed)
    } else {
        None
    }
}

fn deterministic_temp_path() -> String {
    "C:\\Windows\\Temp\\".to_string()
}

fn expand_rendered_environment_percent_vars(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(start) = rest.find('%') {
        output.push_str(&rest[..start]);
        let after_start = &rest[start + 1..];
        let Some(end) = after_start.find('%') else {
            output.push('%');
            output.push_str(after_start);
            return output;
        };
        let key = &after_start[..end];
        if let Some(env_value) = rendered_environment_value(key) {
            output.push_str(env_value);
        } else {
            output.push('%');
            output.push_str(key);
            output.push('%');
        }
        rest = &after_start[end + 1..];
    }
    output.push_str(rest);
    output
}

fn rendered_environment_value(key: &str) -> Option<&'static str> {
    if key.eq_ignore_ascii_case("USERPROFILE") {
        Some("C:\\Users\\Public")
    } else if key.eq_ignore_ascii_case("TEMP") || key.eq_ignore_ascii_case("TMP") {
        Some("C:\\Users\\Public\\Temp")
    } else if key.eq_ignore_ascii_case("LOCALAPPDATA") {
        Some("C:\\Users\\Public\\AppData\\Local")
    } else if key.eq_ignore_ascii_case("ALLUSERSPROFILE") {
        Some("C:\\ProgramData")
    } else if key.eq_ignore_ascii_case("COMSPEC") {
        Some("C:\\Windows\\System32\\cmd.exe")
    } else if key.eq_ignore_ascii_case("WINDIR") || key.eq_ignore_ascii_case("SYSTEMROOT") {
        Some("C:\\Windows")
    } else if key.eq_ignore_ascii_case("PROGRAMW6432") {
        Some("C:\\Program Files")
    } else {
        None
    }
}

fn ensure_trailing_backslash(path: &str) -> String {
    if path.ends_with('\\') || path.ends_with('/') {
        path.to_string()
    } else {
        format!("{path}\\")
    }
}

fn quote_vba_string(value: &str) -> String {
    format!("\"{}\"", trace_escape(value))
}

fn unquote_trace_string(text: &str) -> Option<String> {
    let inner = text.strip_prefix('"')?.strip_suffix('"')?;
    let mut output = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                output.push(ch);
                output.push(chars.next()?);
            }
            '"' if chars.next() == Some('"') => output.push('"'),
            '"' => return None,
            _ => output.push(ch),
        }
    }
    unescape_trace_string(&output)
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
            'u' if chars.clone().next() == Some('{') => {
                chars.next();
                let mut value = 0u32;
                let mut digits = 0;
                loop {
                    let digit = chars.next()?;
                    if digit == '}' {
                        break;
                    }
                    if digits == 6 {
                        return None;
                    }
                    value = value * 16 + digit.to_digit(16)?;
                    digits += 1;
                }
                if digits == 0 {
                    return None;
                }
                output.push(char::from_u32(value)?);
            }
            _ => {
                output.push('\\');
                output.push(escaped);
            }
        }
    }
    Some(output)
}

fn parse_rendered_number(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    if trimmed.eq_ignore_ascii_case("true") {
        Some(-1.0)
    } else if trimmed.eq_ignore_ascii_case("false") {
        Some(0.0)
    } else {
        trimmed.parse::<f64>().ok()
    }
}

fn render_adapter_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

fn strip_wrapping_parentheses(mut text: &str) -> &str {
    loop {
        let Some(inner) = text
            .strip_prefix('(')
            .and_then(|value| value.strip_suffix(')'))
        else {
            return text;
        };
        if parentheses_are_balanced(inner) {
            text = inner.trim();
        } else {
            return text;
        }
    }
}

fn parentheses_are_balanced(text: &str) -> bool {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if in_string && chars.peek() == Some(&'"') {
                    chars.next();
                } else {
                    in_string = !in_string;
                }
            }
            '(' if !in_string => depth += 1,
            ')' if !in_string => {
                let Some(next_depth) = depth.checked_sub(1) else {
                    return false;
                };
                depth = next_depth;
            }
            _ => {}
        }
    }
    !in_string && depth == 0
}

fn matches_ignore_ascii_case(value: &str, variants: &[&str]) -> bool {
    variants
        .iter()
        .any(|variant| value.eq_ignore_ascii_case(variant))
}

fn trace_escape(value: &str) -> String {
    value.chars().flat_map(|ch| ch.escape_default()).collect()
}

fn hex_lower(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forgetting_a_binding_removes_all_cached_representations() {
        let mut bridge = HostActionBridge::default();
        bridge.set_string("slot", "old");
        bridge.set_bytes("slot", vec![1]);
        bridge.set_scalar("slot", 7.);
        bridge.forget_value("slot");
        assert_eq!(bridge.render_host_action("MsgBox(slot)"), "MsgBox(slot)");
        assert!(!bridge.can_resolve_call_evaluation("slot"));
    }

    #[test]
    fn render_host_action_unescapes_trace_apostrophe_before_substitution() {
        let bridge = HostActionBridge::default();

        assert_eq!(
            bridge.render_host_action("MsgBox(\"can\\'t\")"),
            "MsgBox(\"can\\'t\")"
        );
    }

    #[test]
    fn host_action_strings_round_trip_unicode_and_literal_escapes() {
        let bridge = HostActionBridge::default();
        for value in [
            "Objedn\u{e1}vka",
            "\u{4e2d}\u{1f642}",
            "line\n\t\0",
            r"literal\u{e1}",
            r#"a",b + (c)"#,
        ] {
            let rendered = quote_vba_string(value);
            assert_eq!(
                bridge.evaluate_string_expr(&rendered).as_deref(),
                Some(value)
            );
            let call = format!("MsgBox({rendered})");
            assert_eq!(bridge.render_host_action(&call), call);
        }
    }

    #[test]
    fn nested_numeric_operands_preserve_parentheses_and_associativity() {
        let bridge = HostActionBridge::default();
        for (expr, n) in [
            ("7 - (2 + 1)", 4.0),
            ("(7 - 2) + 1", 6.0),
            ("7 - 2 - 1", 4.0),
        ] {
            assert_eq!(bridge.numeric_expr(expr), Some(n));
        }
    }

    #[test]
    fn evaluates_concatenated_literals_as_operands_not_one_literal() {
        let bridge = HostActionBridge::default();
        for (text, value) in [
            (r#""a" + "b""#, "ab"),
            (r#""a & b" & "c""#, "a & bc"),
            (r#""a""b" + "c""#, "a\"bc"),
        ] {
            assert_eq!(bridge.evaluate_string_expr(text).as_deref(), Some(value));
        }
    }

    #[test]
    fn host_action_strings_reject_invalid_unicode_escapes() {
        for text in [
            r"\u{}",
            r"\u{d800}",
            r"\u{110000}",
            r"\u{0000001}",
            r"\u{zz}",
            r"\u{41",
        ] {
            assert_eq!(unescape_trace_string(text), None, "{text}");
        }
    }

    #[test]
    fn render_host_action_leaves_receiver_call_chains_intact() {
        let bridge = HostActionBridge::default();
        let text = "GetObject(\"winmgmts:{impersonationLevel=impersonate}\").ExecQuery(\"Select * from Win32_PingStatus Where Address = \\'location.microsoft.com\\'\")";

        assert_eq!(bridge.render_host_action(text), text);
    }
}
