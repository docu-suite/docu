use std::fmt;

use serde::{Deserialize, Serialize};

/// Format-aware DDE evidence found during document-structure analysis.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DdeIndicator {
    pub format: DdeFormat,
    pub location: String,
    pub kind: DdeKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expression: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto: Option<bool>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DdeFormat {
    Biff,
    Cfb,
    Csv,
    Ooxml,
    Rtf,
    SpreadsheetXml,
    WordXml,
    Xlsb,
}

impl DdeFormat {
    pub fn label(self) -> &'static str {
        match self {
            Self::Biff => "biff",
            Self::Cfb => "cfb",
            Self::Csv => "csv",
            Self::Ooxml => "ooxml",
            Self::Rtf => "rtf",
            Self::SpreadsheetXml => "spreadsheet-xml",
            Self::WordXml => "word-xml",
            Self::Xlsb => "xlsb",
        }
    }
}

impl fmt::Display for DdeFormat {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DdeKind {
    ByteScan,
    Relationship,
    MalformedRelationship,
    Path,
    Formula,
    Field,
    Link,
}

impl DdeKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::ByteScan => "byte-scan",
            Self::Relationship => "relationship",
            Self::MalformedRelationship => "malformed-relationship",
            Self::Path => "path",
            Self::Formula => "formula",
            Self::Field => "field",
            Self::Link => "link",
        }
    }
}

impl fmt::Display for DdeKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

impl DdeIndicator {
    pub fn new(format: DdeFormat, location: impl Into<String>, kind: DdeKind) -> Self {
        Self {
            format,
            location: location.into(),
            kind,
            target: None,
            expression: None,
            application: None,
            topic: None,
            item: None,
            auto: None,
        }
    }

    pub fn with_target(mut self, target: impl Into<String>) -> Self {
        self.target = Some(target.into());
        self
    }

    pub fn with_expression(mut self, expression: impl Into<String>) -> Self {
        self.expression = Some(expression.into());
        self
    }

    pub fn with_payload(mut self, payload: DdePayload) -> Self {
        self.application = payload.application;
        self.topic = payload.topic;
        self.item = payload.item;
        self.auto = payload.auto;
        self
    }
}

/// Parsed DDE payload components from Office field instructions or references.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DdePayload {
    pub application: Option<String>,
    pub topic: Option<String>,
    pub item: Option<String>,
    pub auto: Option<bool>,
}

impl DdePayload {
    pub fn is_empty(&self) -> bool {
        self.application.is_none()
            && self.topic.is_none()
            && self.item.is_none()
            && self.auto.is_none()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DdeFieldInstruction {
    pub payload: DdePayload,
    pub expression: String,
}
/// Parses Word/RTF/OOXML field instructions such as
/// `DDEAUTO "cmd" "/c calc.exe" "A1"`.
pub fn parse_dde_field_instruction(instruction: &str) -> Option<DdeFieldInstruction> {
    parse_dde_field_instructions(instruction).into_iter().next()
}

/// Extracts DDE/DDEAUTO instructions from recovered text. This intentionally
/// understands field-token syntax only; arbitrary `application|topic!item`
/// references are handled by [`parse_dde_reference`].
pub fn parse_dde_field_instructions(text: &str) -> Vec<DdeFieldInstruction> {
    let tokens = tokenize_field_instruction(text);
    let mut instructions = Vec::new();
    let mut index = 0usize;
    while index < tokens.len() {
        let token = &tokens[index];
        let auto = if token.text.eq_ignore_ascii_case("DDEAUTO") {
            Some(true)
        } else if token.text.eq_ignore_ascii_case("DDE") {
            Some(false)
        } else {
            index += 1;
            continue;
        };

        let Some(application) = next_field_argument(&tokens, index + 1) else {
            index += 1;
            continue;
        };
        let Some(topic) = next_field_argument(&tokens, application.index + 1) else {
            index += 1;
            continue;
        };
        let item = next_field_argument(&tokens, topic.index + 1);

        let end = item
            .as_ref()
            .map(|item| item.end)
            .unwrap_or(topic.end)
            .min(text.len());
        let expression = text
            .get(token.start..end)
            .unwrap_or_default()
            .trim()
            .to_string();
        instructions.push(DdeFieldInstruction {
            payload: DdePayload {
                application: Some(application.text),
                topic: Some(topic.text),
                item: item.as_ref().map(|item| item.text.clone()),
                auto,
            },
            expression,
        });
        index = item.map(|item| item.index + 1).unwrap_or(topic.index + 1);
    }
    instructions
}

/// Parses Excel-style DDE references such as `cmd|'/c calc.exe'!A1`.
pub fn parse_dde_reference(text: &str) -> Option<DdePayload> {
    let value = text.trim();
    let pipe = value.find('|')?;
    let application = reference_left_component(value, pipe)?;
    let after_pipe = &value[pipe + 1..];
    let (topic, item) = if let Some(bang) = find_unquoted_char(after_pipe, '!') {
        (
            clean_reference_component(&after_pipe[..bang]),
            clean_reference_component(&reference_item_component(&after_pipe[bang + 1..])),
        )
    } else {
        (clean_reference_component(after_pipe), None)
    };
    let topic = topic?;
    Some(DdePayload {
        application: Some(application),
        topic: Some(topic),
        item,
        auto: None,
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct FieldToken {
    index: usize,
    text: String,
    start: usize,
    end: usize,
}

fn tokenize_field_instruction(text: &str) -> Vec<FieldToken> {
    let mut tokens = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((start, ch)) = chars.next() {
        if ch.is_whitespace() {
            continue;
        }
        if ch == '"' {
            let mut value = String::new();
            let mut end = start + ch.len_utf8();
            while let Some((offset, current)) = chars.next() {
                end = offset + current.len_utf8();
                if current == '"' {
                    break;
                }
                if current == '\\'
                    && let Some((next_offset, next)) = chars.peek().copied()
                    && matches!(next, '"' | '\\')
                {
                    value.push(next);
                    chars.next();
                    end = next_offset + next.len_utf8();
                    continue;
                }
                value.push(current);
            }
            tokens.push(FieldToken {
                index: tokens.len(),
                text: value,
                start,
                end,
            });
            continue;
        }

        let mut value = String::from(ch);
        let mut end = start + ch.len_utf8();
        while let Some((offset, current)) = chars.peek().copied() {
            if current.is_whitespace() {
                break;
            }
            value.push(current);
            chars.next();
            end = offset + current.len_utf8();
        }
        tokens.push(FieldToken {
            index: tokens.len(),
            text: value,
            start,
            end,
        });
    }
    tokens
}

fn next_field_argument(tokens: &[FieldToken], start: usize) -> Option<FieldToken> {
    tokens
        .iter()
        .skip(start)
        .find(|token| !token.text.starts_with('\\'))
        .cloned()
}

fn reference_left_component(value: &str, pipe: usize) -> Option<String> {
    let left = &value[..pipe];
    if left.trim_end().ends_with('\'') {
        let quote = left[..left.trim_end().len().saturating_sub(1)].rfind('\'')?;
        return clean_reference_component(&left[quote..]);
    }
    let start = left
        .char_indices()
        .rev()
        .find(|(_, ch)| {
            matches!(
                ch,
                '=' | '+' | '-' | '*' | '/' | '(' | ',' | ';' | '\t' | '\n' | '\r' | ' '
            )
        })
        .map(|(index, ch)| index + ch.len_utf8())
        .unwrap_or(0);
    clean_reference_component(&left[start..])
}

fn find_unquoted_char(text: &str, needle: char) -> Option<usize> {
    let mut quoted = false;
    let mut chars = text.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '\'' {
            if quoted && chars.peek().is_some_and(|(_, next)| *next == '\'') {
                chars.next();
            } else {
                quoted = !quoted;
            }
            continue;
        }
        if ch == needle && !quoted {
            return Some(index);
        }
    }
    None
}

fn reference_item_component(text: &str) -> String {
    let trimmed = text.trim_start();
    if trimmed.starts_with('\'') {
        let mut escaped = false;
        for (index, ch) in trimmed.char_indices().skip(1) {
            if ch == '\'' {
                if escaped {
                    escaped = false;
                    continue;
                }
                return trimmed[..=index].to_string();
            }
            escaped = ch == '\'';
        }
        return trimmed.to_string();
    }
    trimmed
        .chars()
        .take_while(|ch| !ch.is_whitespace() && !matches!(ch, ')' | ',' | ';'))
        .collect()
}

fn clean_reference_component(text: &str) -> Option<String> {
    let trimmed = text.trim().trim_start_matches('=').trim();
    let unquoted = if trimmed.starts_with('\'') && trimmed.ends_with('\'') && trimmed.len() >= 2 {
        trimmed[1..trimmed.len() - 1].replace("''", "'")
    } else if trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2 {
        trimmed[1..trimmed.len() - 1].replace("\\\"", "\"")
    } else {
        trimmed.to_string()
    };
    let value = unquoted.trim().to_string();
    (!value.is_empty()).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::{parse_dde_field_instruction, parse_dde_field_instructions, parse_dde_reference};

    #[test]
    fn parses_ddeauto_field_instruction() {
        let parsed =
            parse_dde_field_instruction(r#" DDEAUTO "cmd" "/c calc.exe" "A1" \* MERGEFORMAT"#)
                .expect("expected DDEAUTO field");

        assert_eq!(parsed.payload.application.as_deref(), Some("cmd"));
        assert_eq!(parsed.payload.topic.as_deref(), Some("/c calc.exe"));
        assert_eq!(parsed.payload.item.as_deref(), Some("A1"));
        assert_eq!(parsed.payload.auto, Some(true));
        assert_eq!(parsed.expression, r#"DDEAUTO "cmd" "/c calc.exe" "A1""#);
    }

    #[test]
    fn parses_ddeauto_field_instruction_without_item() {
        let parsed = parse_dde_field_instruction(r#"DDEAUTO "cmd" "/c calc.exe""#)
            .expect("expected DDEAUTO field");

        assert_eq!(parsed.payload.application.as_deref(), Some("cmd"));
        assert_eq!(parsed.payload.topic.as_deref(), Some("/c calc.exe"));
        assert_eq!(parsed.payload.item, None);
        assert_eq!(parsed.payload.auto, Some(true));
        assert_eq!(parsed.expression, r#"DDEAUTO "cmd" "/c calc.exe""#);
    }

    #[test]
    fn extracts_multiple_dde_field_instructions_from_text() {
        let ps_app = ["power", "shell"].concat();
        let text = format!(
            r#"before DDE cmd "/c one" A1 after DDEAUTO "{}" "-nop" "R1C1""#,
            ps_app
        );
        let parsed = parse_dde_field_instructions(&text);

        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].payload.auto, Some(false));
        assert_eq!(
            parsed[1].payload.application.as_deref(),
            Some(ps_app.as_str())
        );
        assert_eq!(parsed[1].payload.auto, Some(true));
    }

    #[test]
    fn parses_excel_dde_reference() {
        let parsed =
            parse_dde_reference(r#"=cmd|'/c calc.exe'!A1"#).expect("expected DDE reference");

        assert_eq!(parsed.application.as_deref(), Some("cmd"));
        assert_eq!(parsed.topic.as_deref(), Some("/c calc.exe"));
        assert_eq!(parsed.item.as_deref(), Some("A1"));
        assert_eq!(parsed.auto, None);
    }

    #[test]
    fn parses_external_link_path_without_item() {
        let parsed = parse_dde_reference("cmd|/c calc.exe").expect("expected DDE path");

        assert_eq!(parsed.application.as_deref(), Some("cmd"));
        assert_eq!(parsed.topic.as_deref(), Some("/c calc.exe"));
        assert_eq!(parsed.item, None);
    }
}
