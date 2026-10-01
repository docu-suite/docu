use crate::ast::{FormControl, FormProperty};
use crate::diagnostic::Diagnostic;

use super::{Parser, code_without_comment, split_top_level_once, strip_keyword};

impl Parser {
    pub(super) fn parse_form_designer(&mut self) -> Option<(usize, Option<String>, FormControl)> {
        let checkpoint = self.index;
        let first = self.peek()?.clone();
        let first_code = code_without_comment(&first.text).trim().to_string();
        let (line, version) = if let Some(version) = parse_form_version(&first_code) {
            self.index += 1;
            (first.line, Some(version))
        } else {
            (first.line, None)
        };
        while self
            .peek()
            .is_some_and(|line| self.is_blank_or_comment(line))
        {
            self.index += 1;
        }
        if !self
            .peek()
            .is_some_and(|line| parse_form_begin(code_without_comment(&line.text).trim()).is_some())
        {
            self.index = checkpoint;
            return None;
        }
        let root = self.parse_form_control()?;
        Some((line, version, root))
    }

    fn parse_form_control(&mut self) -> Option<FormControl> {
        let line = self.next()?.clone();
        let code = code_without_comment(&line.text);
        let (class_name, name) = parse_form_begin(code.trim())?;
        let mut properties = Vec::new();
        let mut children = Vec::new();
        while let Some(next) = self.peek().cloned() {
            let code = code_without_comment(&next.text);
            let code = code.trim();
            if code.is_empty() {
                self.index += 1;
                continue;
            }
            if code.eq_ignore_ascii_case("End") {
                self.index += 1;
                return Some(FormControl {
                    line: line.line,
                    class_name,
                    name,
                    properties,
                    children,
                });
            }
            if parse_form_begin(code).is_some() {
                if let Some(child) = self.parse_form_control() {
                    children.push(child);
                    continue;
                }
            }
            if let Some(property) = self.parse_form_property_block() {
                properties.push(property);
                continue;
            }
            if let Some((name, value)) = parse_form_property(code) {
                properties.push(FormProperty {
                    line: next.line,
                    name,
                    value: Some(value),
                    children: Vec::new(),
                });
            }
            self.index += 1;
        }
        self.diagnostics
            .push(Diagnostic::new("form designer block is missing End", None));
        Some(FormControl {
            line: line.line,
            class_name,
            name,
            properties,
            children,
        })
    }

    fn parse_form_property_block(&mut self) -> Option<FormProperty> {
        let line = self.peek()?.clone();
        let code = code_without_comment(&line.text).trim().to_string();
        let name = parse_form_property_begin(&code)?;
        self.index += 1;
        let mut children = Vec::new();
        while let Some(next) = self.peek().cloned() {
            let code = code_without_comment(&next.text);
            let code = code.trim();
            if code.is_empty() {
                self.index += 1;
                continue;
            }
            if code.eq_ignore_ascii_case("EndProperty") {
                self.index += 1;
                return Some(FormProperty {
                    line: line.line,
                    name,
                    value: None,
                    children,
                });
            }
            if let Some(property) = self.parse_form_property_block() {
                children.push(property);
                continue;
            }
            if let Some((name, value)) = parse_form_property(code) {
                children.push(FormProperty {
                    line: next.line,
                    name,
                    value: Some(value),
                    children: Vec::new(),
                });
            }
            self.index += 1;
        }
        self.diagnostics.push(Diagnostic::new(
            "form property block is missing EndProperty",
            None,
        ));
        Some(FormProperty {
            line: line.line,
            name,
            value: None,
            children,
        })
    }
}

fn parse_form_version(code: &str) -> Option<String> {
    let version = strip_keyword(code, "VERSION")?.trim();
    (!version.is_empty()).then(|| version.to_string())
}

fn parse_form_begin(code: &str) -> Option<(String, String)> {
    let rest = strip_keyword(code, "Begin")?.trim();
    let mut parts = rest.split_whitespace();
    let class_name = parts.next()?.trim();
    let name = parts.next()?.trim();
    (!class_name.is_empty() && !name.is_empty()).then(|| (class_name.to_string(), name.to_string()))
}

fn parse_form_property_begin(code: &str) -> Option<String> {
    let name = strip_keyword(code, "BeginProperty")?.trim();
    (!name.is_empty()).then(|| name.to_string())
}

fn parse_form_property(code: &str) -> Option<(String, String)> {
    let (name, value) = split_top_level_once(code, '=')?;
    let name = name.trim();
    (!name.is_empty()).then(|| (name.to_string(), value.trim().to_string()))
}
