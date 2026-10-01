use crate::ast::{
    Module, ModuleItem, Parameter, Procedure, ProcedureAttribute, ProcedureKind, Statement,
    StatementKind, Visibility,
};
use crate::diagnostic::Diagnostic;

// [MS-VBAL] parser for VBA modules. Keep this as a tolerant source parser:
// declarations, procedure blocks, attributes, labels, and statement forms are
// represented in the AST; runtime binding/emulation lives outside this layer.
mod blocks;
mod control;
mod declarations;
mod dispatch;
mod file_io;
mod form;
mod statements;
mod text;

use blocks::EndKind;
use declarations::{
    parse_attribute, parse_option_statement, parse_procedure_start, parse_standalone_line_number,
};
use text::{
    LogicalLine, code_without_comment, find_keyword_top_level, is_identifier, is_line_number,
    logical_lines, looks_like_callee, matching_open_paren, split_keyword_top_level,
    split_statements, split_top_level, split_top_level_once, starts_with_keyword, strip_keyword,
    take_parenthesized, take_string_literal,
};

#[derive(Clone, Debug, Default)]
pub struct ParseOptions {
    pub tolerate_unclosed_procedures: bool,
}

#[derive(Clone, Debug)]
struct Parser {
    lines: Vec<LogicalLine>,
    index: usize,
    diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug)]
struct ProcedureStart {
    line: usize,
    name: String,
    kind: ProcedureKind,
    visibility: Visibility,
    is_static: bool,
    parameters: Vec<Parameter>,
    return_type: Option<String>,
}

pub fn parse_module(source: &str, options: &ParseOptions) -> Module {
    Parser::new(source).parse_module(options)
}

impl Parser {
    fn new(source: &str) -> Self {
        Self {
            lines: logical_lines(source),
            index: 0,
            diagnostics: Vec::new(),
        }
    }

    fn parse_module(mut self, options: &ParseOptions) -> Module {
        let mut module = Module::default();
        while let Some(line) = self.peek().cloned() {
            if self.is_blank_or_comment(&line) {
                self.index += 1;
                continue;
            }
            let code = code_without_comment(&line.text).trim().to_string();
            if let Some((line, version, root)) = self.parse_form_designer() {
                // [MS-OFORMS] text designer payloads may be embedded before VBA code.
                module.items.push(ModuleItem::FormDesigner {
                    line,
                    version,
                    root,
                });
            } else if let Some((name, value)) = parse_attribute(&code) {
                // [MS-OVBA] module streams expose `Attribute VB_* = ...` lines.
                module.items.push(ModuleItem::Attribute {
                    line: line.line,
                    name,
                    value,
                });
                self.index += 1;
            } else if starts_with_keyword(&code, "OPTION") {
                // [MS-VBAL] module-level Option statements affect later binding.
                module.items.push(ModuleItem::Option {
                    line: line.line,
                    kind: parse_option_statement(&code),
                });
                self.index += 1;
            } else if let Some(start) = parse_procedure_start(&code, line.line) {
                // [MS-VBAL] procedure declarations start Sub/Function/Property blocks.
                self.index += 1;
                let attributes = self.parse_procedure_attributes();
                let (body, end_line) = self.parse_statements_until(&[EndKind::Procedure]);
                if end_line.is_none() && !options.tolerate_unclosed_procedures {
                    self.diagnostics.push(Diagnostic::new(
                        format!("procedure {} is missing an End statement", start.name),
                        None,
                    ));
                }
                module.items.push(ModuleItem::Procedure {
                    procedure: Procedure {
                        line: start.line,
                        end_line,
                        name: start.name,
                        kind: start.kind,
                        visibility: start.visibility,
                        is_static: start.is_static,
                        parameters: start.parameters,
                        return_type: start.return_type,
                        attributes,
                        body,
                    },
                });
            } else {
                let statements = self.parse_physical_line();
                module
                    .items
                    .extend(statements.into_iter().map(ModuleItem::Statement));
            }
        }
        module.diagnostics.extend(self.diagnostics);
        module
    }

    fn parse_procedure_attributes(&mut self) -> Vec<ProcedureAttribute> {
        let mut attributes = Vec::new();
        while let Some(line) = self.peek().cloned() {
            let code = code_without_comment(&line.text).trim().to_string();
            let Some((name, value)) = parse_attribute(&code) else {
                break;
            };
            attributes.push(ProcedureAttribute {
                line: line.line,
                name,
                value,
            });
            self.index += 1;
        }
        attributes
    }

    fn parse_physical_line(&mut self) -> Vec<Statement> {
        let Some(line) = self.next().cloned() else {
            return Vec::new();
        };
        let parts = split_statements(&line.text);
        let mut statements = Vec::new();
        for part in parts {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(label) = parse_standalone_line_number(trimmed) {
                statements.push(Statement {
                    line: line.line,
                    kind: StatementKind::Label { name: label },
                });
                continue;
            }
            statements.push(self.parse_statement(line.line, trimmed));
        }
        statements
    }
}

#[cfg(test)]
mod tests;
