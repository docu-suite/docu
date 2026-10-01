use docu_core::excel::{parse_bool_like, parse_number_like};

pub(crate) fn unwrap_str_literal(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed[1..trimmed.len() - 1].replace("\"\"", "\"")
    } else {
        input.to_string()
    }
}

pub(crate) fn wrap_str_literal(input: &str, must_wrap: bool) -> String {
    if !must_wrap {
        if parse_number_like(input).is_some()
            || (input.len() >= 2 && input.starts_with('"') && input.ends_with('"'))
        {
            return input.to_string();
        }
    }
    if parse_number_like(input).is_some() || parse_bool_like(input).is_some() {
        input.to_string()
    } else {
        format!("\"{}\"", input.replace('"', "\"\""))
    }
}

pub(crate) fn format_number(number: f64) -> String {
    if number.is_finite()
        && number.fract() == 0.0
        && number >= i64::MIN as f64
        && number < i64::MAX as f64
    {
        format!("{}", number as i64)
    } else {
        let rounded = (number * 10_000_000_000.0).round() / 10_000_000_000.0;
        format!("{rounded}")
    }
}

pub(super) fn extract_strings(input: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            let mut text = String::from("\"");
            while let Some(next) = chars.next() {
                text.push(next);
                if next == '"' {
                    if matches!(chars.peek(), Some('"')) {
                        text.push(chars.next().expect("peeked"));
                    } else {
                        break;
                    }
                }
            }
            result.push(text);
        }
    }
    result
}
