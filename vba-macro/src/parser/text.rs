#[derive(Clone, Debug)]
pub(crate) struct LogicalLine {
    pub(crate) line: usize,
    pub(crate) text: String,
}

pub(super) fn logical_lines(source: &str) -> Vec<LogicalLine> {
    // [MS-VBAL] physical lines ending in space+underscore continue the logical line.
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut current_line = 1usize;
    for (index, raw_line) in source.lines().enumerate() {
        let line_number = index + 1;
        let line = raw_line.trim_end_matches('\r').trim_end();
        let continued = has_line_continuation(line);
        if current.is_empty() {
            current_line = line_number;
        }
        if continued {
            current.push_str(line[..line.len() - 1].trim_end());
            current.push(' ');
        } else {
            current.push_str(line);
            lines.push(LogicalLine {
                line: current_line,
                text: current.clone(),
            });
            current.clear();
        }
    }
    if !current.is_empty() {
        lines.push(LogicalLine {
            line: current_line,
            text: current,
        });
    }
    lines
}

fn has_line_continuation(line: &str) -> bool {
    let Some(stripped) = line.strip_suffix('_') else {
        return false;
    };
    stripped.ends_with(' ') || stripped.ends_with('\t')
}

pub(super) fn code_without_comment(line: &str) -> &str {
    // [MS-VBAL] apostrophe comments are ignored inside string literals.
    let mut in_string = false;
    let mut chars = line.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '"' {
            if in_string && chars.peek().is_some_and(|(_, next)| *next == '"') {
                chars.next();
            } else {
                in_string = !in_string;
            }
        } else if ch == '\'' && !in_string {
            return &line[..index];
        }
    }
    line
}

pub(super) fn split_statements(line: &str) -> Vec<&str> {
    // [MS-VBAL] colon separates statements, except labels, `:=`, strings, and
    // single-line If bodies where colons belong to the Then/Else statement list.
    if let Some((label, rest)) = split_leading_line_number(line) {
        let mut parts = vec![label];
        parts.extend(split_statements(rest));
        return parts;
    }

    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut chars = line.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '"' {
            if in_string && chars.peek().is_some_and(|(_, next)| *next == '"') {
                chars.next();
            } else {
                in_string = !in_string;
            }
        } else if !in_string {
            match ch {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                '\'' => break,
                ':' if depth == 0 && chars.peek().is_some_and(|(_, next)| *next == '=') => {}
                ':' if depth == 0 => {
                    if starts_with_keyword(line[start..].trim_start(), "Rem") {
                        break;
                    }
                    if is_single_line_if_statement(&line[start..]) {
                        continue;
                    }
                    let before = line[start..index].trim();
                    if is_identifier(before) || is_line_number(before) {
                        parts.push(&line[start..index + 1]);
                    } else {
                        parts.push(&line[start..index]);
                    }
                    start = index + 1;
                }
                _ => {}
            }
        }
    }
    parts.push(&line[start..]);
    parts
}

fn split_leading_line_number(line: &str) -> Option<(&str, &str)> {
    let trimmed_start = line.len() - line.trim_start().len();
    let rest = &line[trimmed_start..];
    let digit_len = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digit_len == 0 {
        return None;
    }
    let after_digits = &rest[digit_len..];
    let whitespace_len = after_digits
        .bytes()
        .take_while(u8::is_ascii_whitespace)
        .count();
    if whitespace_len == 0 {
        return None;
    }
    let statement_start = trimmed_start + digit_len + whitespace_len;
    if line[statement_start..].trim().is_empty() {
        return None;
    }
    Some((&line[..trimmed_start + digit_len], &line[statement_start..]))
}

fn is_single_line_if_statement(text: &str) -> bool {
    let code = code_without_comment(text).trim_start();
    let Some(rest) = strip_keyword(code, "If") else {
        return false;
    };
    split_keyword_top_level(rest.trim(), "Then")
        .is_some_and(|(_, then_part)| !then_part.trim().is_empty())
}

pub(super) fn split_top_level(text: &str, delimiter: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut chars = text.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '"' {
            if in_string && chars.peek().is_some_and(|(_, next)| *next == '"') {
                chars.next();
            } else {
                in_string = !in_string;
            }
        } else if !in_string {
            match ch {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                ch if ch == delimiter && depth == 0 => {
                    parts.push(&text[start..index]);
                    start = index + ch.len_utf8();
                }
                _ => {}
            }
        }
    }
    parts.push(&text[start..]);
    parts
}

pub(super) fn split_top_level_once(text: &str, delimiter: char) -> Option<(&str, &str)> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut chars = text.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '"' {
            if in_string && chars.peek().is_some_and(|(_, next)| *next == '"') {
                chars.next();
            } else {
                in_string = !in_string;
            }
        } else if !in_string {
            match ch {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                ch if ch == delimiter && depth == 0 => {
                    return Some((&text[..index], &text[index + ch.len_utf8()..]));
                }
                _ => {}
            }
        }
    }
    None
}

pub(super) fn split_keyword_top_level<'a>(
    text: &'a str,
    keyword: &str,
) -> Option<(&'a str, &'a str)> {
    find_keyword_top_level(text, keyword).map(|index| {
        let end = index + keyword.len();
        (&text[..index], &text[end..])
    })
}

pub(super) fn find_keyword_top_level(text: &str, keyword: &str) -> Option<usize> {
    let upper = text.to_ascii_uppercase();
    let keyword = keyword.to_ascii_uppercase();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut chars = text.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '"' {
            if in_string && chars.peek().is_some_and(|(_, next)| *next == '"') {
                chars.next();
            } else {
                in_string = !in_string;
            }
        } else if !in_string {
            match ch {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                _ if depth == 0 && upper[index..].starts_with(&keyword) => {
                    let before = text[..index].chars().next_back();
                    let after = text[index + keyword.len()..].chars().next();
                    if before.is_none_or(|ch| !is_ident_continue(ch))
                        && after.is_none_or(|ch| !is_ident_continue(ch))
                    {
                        return Some(index);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

pub(super) fn take_parenthesized(text: &str) -> Option<(&str, &str)> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut chars = text.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '"' {
            if in_string && chars.peek().is_some_and(|(_, next)| *next == '"') {
                chars.next();
            } else {
                in_string = !in_string;
            }
        } else if !in_string {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some((&text[1..index], &text[index + 1..]));
                    }
                }
                _ => {}
            }
        }
    }
    None
}

pub(super) fn take_string_literal(text: &str) -> Option<(String, &str)> {
    let text = text.trim_start();
    if !text.starts_with('"') {
        return None;
    }
    let mut value = String::new();
    let mut chars = text.char_indices().peekable();
    chars.next();
    while let Some((index, ch)) = chars.next() {
        if ch == '"' {
            if chars.peek().is_some_and(|(_, next)| *next == '"') {
                chars.next();
                value.push('"');
            } else {
                return Some((value, &text[index + 1..]));
            }
        } else {
            value.push(ch);
        }
    }
    None
}

pub(super) fn matching_open_paren(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut chars = text.char_indices().rev().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '"' {
            if in_string && chars.peek().is_some_and(|(_, prev)| *prev == '"') {
                chars.next();
            } else {
                in_string = !in_string;
            }
        } else if !in_string {
            match ch {
                ')' => depth += 1,
                '(' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some(index);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

pub(super) fn strip_keyword<'a>(text: &'a str, keyword: &str) -> Option<&'a str> {
    let text = text.trim_start();
    if !text
        .to_ascii_uppercase()
        .starts_with(&keyword.to_ascii_uppercase())
    {
        return None;
    }
    let rest = &text[keyword.len()..];
    if rest.chars().next().is_some_and(is_ident_continue) {
        return None;
    }
    Some(rest)
}

pub(super) fn starts_with_keyword(text: &str, keyword: &str) -> bool {
    strip_keyword(text, keyword).is_some()
}

pub(super) fn strip_first_word(text: &str) -> &str {
    text.trim_start()
        .split_once(char::is_whitespace)
        .map(|(_, rest)| rest)
        .unwrap_or("")
}

pub(super) fn is_identifier(text: &str) -> bool {
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_') && chars.all(is_ident_continue)
}

pub(super) fn is_line_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_ident_continue(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

pub(super) fn looks_like_callee(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '!'))
        && text
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_' || ch == '.')
}
