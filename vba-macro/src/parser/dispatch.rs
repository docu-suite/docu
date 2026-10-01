use crate::ast::{CaseBlock, ElseIfBranch, Statement, StatementKind};
use crate::diagnostic::Diagnostic;
use crate::expr::parse_expression;

use super::Parser;
use super::blocks::{BlockEnd, EndKind};
use super::control::{
    parse_block_if_header, parse_for_control, parse_loop_condition, parse_pp_if_header,
    parse_select_header, parse_single_line_if,
};
use super::declarations::{
    parse_declaration_statement, parse_declare_statement, parse_def_type_statement,
    parse_enum_header, parse_event_statement, parse_implements_statement, parse_label,
    parse_pp_const_statement, parse_standalone_line_number, parse_type_header,
    statements_to_enum_members, statements_to_type_fields,
};
use super::file_io::{parse_file_statement, parse_file_system_statement, parse_settings_statement};
use super::statements::{
    parse_assignment, parse_call, parse_erase_statement, parse_gosub, parse_goto,
    parse_mid_assignment, parse_named_argument_call, parse_object_lifecycle_statement,
    parse_on_branch_statement, parse_on_error_statement, parse_raise_event_statement,
    parse_redim_statement, parse_resume_statement, parse_simple_statement, parse_string_assignment,
};
use super::text::{code_without_comment, split_statements, starts_with_keyword, strip_first_word};

impl Parser {
    pub(super) fn parse_statement(&mut self, line: usize, text: &str) -> Statement {
        let code = code_without_comment(text).trim();
        if code.is_empty() || starts_with_keyword(code, "Rem") {
            return Statement {
                line,
                kind: StatementKind::Comment {
                    text: text.trim().to_string(),
                },
            };
        }
        if let Some(name) = parse_standalone_line_number(code) {
            return Statement {
                line,
                kind: StatementKind::Label { name },
            };
        }
        if let Some(name) = parse_label(code) {
            return Statement {
                line,
                kind: StatementKind::Label { name },
            };
        }
        if let Some(declare) = parse_declare_statement(code) {
            return Statement {
                line,
                kind: declare,
            };
        }
        if let Some((visibility, name)) = parse_type_header(code) {
            let (body, end_line) = self.parse_statements_until(&[EndKind::Type]);
            if end_line.is_none() {
                self.diagnostics
                    .push(Diagnostic::new("Type block is missing End Type", None));
            }
            return Statement {
                line,
                kind: StatementKind::TypeBlock {
                    visibility,
                    name,
                    fields: statements_to_type_fields(&body),
                },
            };
        }
        if let Some((visibility, name)) = parse_enum_header(code) {
            let (body, end_line) = self.parse_statements_until(&[EndKind::Enum]);
            if end_line.is_none() {
                self.diagnostics
                    .push(Diagnostic::new("Enum block is missing End Enum", None));
            }
            return Statement {
                line,
                kind: StatementKind::EnumBlock {
                    visibility,
                    name,
                    members: statements_to_enum_members(&body),
                },
            };
        }
        if let Some((name, value)) = parse_pp_const_statement(code) {
            return Statement {
                line,
                kind: StatementKind::ConditionalConst {
                    name,
                    value: parse_expression(&value),
                },
            };
        }
        if let Some(condition) = parse_pp_if_header(code) {
            let (then_branch, next) =
                self.parse_until_first(&[EndKind::PpElseIf, EndKind::PpElse, EndKind::PpEndIf]);
            let mut else_if_branches = Vec::new();
            let mut else_branch = Vec::new();
            let mut current = next;
            while let Some(BlockEnd::PpElseIf {
                line: else_line,
                condition,
            }) = current
            {
                let (body, next) =
                    self.parse_until_first(&[EndKind::PpElseIf, EndKind::PpElse, EndKind::PpEndIf]);
                else_if_branches.push(ElseIfBranch {
                    line: else_line,
                    condition: parse_expression(&condition),
                    body,
                });
                current = next;
            }
            if matches!(current, Some(BlockEnd::PpElse)) {
                let (body, next) = self.parse_until_first(&[EndKind::PpEndIf]);
                else_branch = body;
                current = next;
            }
            if !matches!(current, Some(BlockEnd::PpEndIf)) {
                self.diagnostics
                    .push(Diagnostic::new("#If block is missing #End If", None));
            }
            return Statement {
                line,
                kind: StatementKind::ConditionalCompilationBlock {
                    condition: parse_expression(&condition),
                    then_branch,
                    else_if_branches,
                    else_branch,
                },
            };
        }
        if let Some((visibility, name, parameters)) = parse_event_statement(code) {
            return Statement {
                line,
                kind: StatementKind::Event {
                    visibility,
                    name,
                    parameters,
                },
            };
        }
        if let Some(interface) = parse_implements_statement(code) {
            return Statement {
                line,
                kind: StatementKind::Implements { interface },
            };
        }
        if let Some((keyword, ranges)) = parse_def_type_statement(code) {
            return Statement {
                line,
                kind: StatementKind::DefType { keyword, ranges },
            };
        }
        if let Some((visibility, kind, declarators)) = parse_declaration_statement(code) {
            return Statement {
                line,
                kind: StatementKind::Declaration {
                    visibility,
                    keyword: kind,
                    declarators,
                },
            };
        }
        if let Some(condition) = parse_block_if_header(code) {
            let (then_branch, next) =
                self.parse_until_first(&[EndKind::ElseIf, EndKind::Else, EndKind::EndIf]);
            let mut else_if_branches = Vec::new();
            let mut else_branch = Vec::new();
            let mut current = next;
            while let Some(BlockEnd::ElseIf {
                line: else_line,
                condition,
            }) = current
            {
                let (body, next) =
                    self.parse_until_first(&[EndKind::ElseIf, EndKind::Else, EndKind::EndIf]);
                else_if_branches.push(ElseIfBranch {
                    line: else_line,
                    condition: parse_expression(&condition),
                    body,
                });
                current = next;
            }
            if matches!(current, Some(BlockEnd::Else)) {
                let (body, next) = self.parse_until_first(&[EndKind::EndIf]);
                else_branch = body;
                current = next;
            }
            if !matches!(current, Some(BlockEnd::EndIf)) {
                self.diagnostics
                    .push(Diagnostic::new("If block is missing End If", None));
            }
            return Statement {
                line,
                kind: StatementKind::IfBlock {
                    condition: parse_expression(&condition),
                    then_branch,
                    else_if_branches,
                    else_branch,
                },
            };
        }
        if let Some((condition, then_branch, else_branch)) = parse_single_line_if(code) {
            return Statement {
                line,
                kind: StatementKind::IfSingleLine {
                    condition: parse_expression(&condition),
                    then_branch: self.parse_inline_statements(line, &then_branch),
                    else_branch: self.parse_inline_statements(line, &else_branch),
                },
            };
        }
        if starts_with_keyword(code, "FOR") {
            let (body, end_line) = self.parse_statements_until(&[EndKind::For]);
            if end_line.is_none() {
                self.diagnostics
                    .push(Diagnostic::new("For block is missing Next", None));
            }
            return Statement {
                line,
                kind: StatementKind::ForBlock {
                    control: parse_for_control(strip_first_word(code).trim()),
                    body,
                },
            };
        }
        if starts_with_keyword(code, "DO") {
            let (body, end) = self.parse_until_first(&[EndKind::Loop]);
            let loop_end = match end {
                Some(BlockEnd::Loop(condition)) => condition,
                _ => {
                    self.diagnostics
                        .push(Diagnostic::new("Do block is missing Loop", None));
                    None
                }
            };
            return Statement {
                line,
                kind: StatementKind::DoLoopBlock {
                    start: parse_loop_condition(strip_first_word(code).trim()),
                    end: loop_end.as_deref().and_then(parse_loop_condition),
                    body,
                },
            };
        }
        if starts_with_keyword(code, "WHILE") {
            let (body, end_line) = self.parse_statements_until(&[EndKind::Wend]);
            if end_line.is_none() {
                self.diagnostics
                    .push(Diagnostic::new("While block is missing Wend", None));
            }
            return Statement {
                line,
                kind: StatementKind::WhileBlock {
                    condition: parse_expression(strip_first_word(code).trim()),
                    body,
                },
            };
        }
        if let Some(expression) = parse_select_header(code) {
            let mut cases = Vec::new();
            let mut current = self.consume_until_case_or_end_select();
            while let Some(BlockEnd::Case {
                line: case_line,
                clauses,
            }) = current
            {
                let (body, next) = self.parse_until_first(&[EndKind::Case, EndKind::EndSelect]);
                cases.push(CaseBlock {
                    line: case_line,
                    clauses,
                    body,
                });
                current = next;
            }
            if !matches!(current, Some(BlockEnd::EndSelect)) {
                self.diagnostics.push(Diagnostic::new(
                    "Select Case block is missing End Select",
                    None,
                ));
            }
            return Statement {
                line,
                kind: StatementKind::SelectCaseBlock {
                    expression: parse_expression(&expression),
                    cases,
                },
            };
        }
        if starts_with_keyword(code, "WITH") {
            let (body, end_line) = self.parse_statements_until(&[EndKind::With]);
            if end_line.is_none() {
                self.diagnostics
                    .push(Diagnostic::new("With block is missing End With", None));
            }
            return Statement {
                line,
                kind: StatementKind::WithBlock {
                    expression: parse_expression(strip_first_word(code).trim()),
                    body,
                },
            };
        }
        if let Some(mode) = parse_on_error_statement(code) {
            return Statement {
                line,
                kind: StatementKind::OnError { mode },
            };
        }
        if let Some((selector, branch_kind, targets)) = parse_on_branch_statement(code) {
            return Statement {
                line,
                kind: StatementKind::OnBranch {
                    selector,
                    branch_kind,
                    targets,
                },
            };
        }
        if let Some((target, next)) = parse_resume_statement(code) {
            return Statement {
                line,
                kind: StatementKind::Resume { target, next },
            };
        }
        if let Some(target) = parse_goto(code) {
            return Statement {
                line,
                kind: StatementKind::GoTo { target },
            };
        }
        if let Some(target) = parse_gosub(code) {
            return Statement {
                line,
                kind: StatementKind::GoSub { target },
            };
        }
        if starts_with_keyword(code, "EXIT") {
            return Statement {
                line,
                kind: StatementKind::Exit {
                    target: strip_first_word(code).trim().to_string(),
                },
            };
        }
        if let Some(kind) = parse_simple_statement(code) {
            return Statement {
                line,
                kind: StatementKind::Simple { kind },
            };
        }
        if let Some(statement) = parse_file_statement(line, code) {
            return statement;
        }
        if let Some(operation) = parse_file_system_statement(code) {
            return Statement {
                line,
                kind: StatementKind::FileSystem { operation },
            };
        }
        if let Some(operation) = parse_settings_statement(code) {
            return Statement {
                line,
                kind: StatementKind::Settings { operation },
            };
        }
        if let Some((operation, target)) = parse_object_lifecycle_statement(code) {
            return Statement {
                line,
                kind: StatementKind::ObjectLifecycle {
                    operation,
                    target: parse_expression(&target),
                },
            };
        }
        if let Some((preserve, declarators)) = parse_redim_statement(code) {
            return Statement {
                line,
                kind: StatementKind::ReDim {
                    preserve,
                    declarators,
                },
            };
        }
        if let Some((name, args)) = parse_raise_event_statement(code) {
            return Statement {
                line,
                kind: StatementKind::RaiseEvent {
                    name,
                    args: args.into_iter().map(|arg| parse_expression(&arg)).collect(),
                },
            };
        }
        if let Some(targets) = parse_erase_statement(code) {
            return Statement {
                line,
                kind: StatementKind::Erase { targets },
            };
        }
        if let Some((direction, target, value)) = parse_string_assignment(code) {
            return Statement {
                line,
                kind: StatementKind::StringAssignment {
                    direction,
                    target: parse_expression(&target),
                    value: parse_expression(&value),
                },
            };
        }
        if let Some((variant, target, start, length, value)) = parse_mid_assignment(code) {
            return Statement {
                line,
                kind: StatementKind::MidAssignment {
                    variant,
                    target: parse_expression(&target),
                    start: parse_expression(&start),
                    length: length.map(|length| parse_expression(&length)),
                    value: parse_expression(&value),
                },
            };
        }
        if let Some((callee, args, explicit_call)) = parse_named_argument_call(code) {
            return Statement {
                line,
                kind: StatementKind::Call {
                    callee: parse_expression(&callee),
                    args: args.into_iter().map(|arg| parse_expression(&arg)).collect(),
                    explicit_call,
                },
            };
        }
        if let Some((target, value, set, explicit_let)) = parse_assignment(code) {
            return Statement {
                line,
                kind: StatementKind::Assignment {
                    target: parse_expression(&target),
                    value: parse_expression(&value),
                    set,
                    explicit_let,
                },
            };
        }
        if let Some((callee, args, explicit_call)) = parse_call(code) {
            return Statement {
                line,
                kind: StatementKind::Call {
                    callee: parse_expression(&callee),
                    args: args.into_iter().map(|arg| parse_expression(&arg)).collect(),
                    explicit_call,
                },
            };
        }
        Statement {
            line,
            kind: StatementKind::Raw {
                text: code.to_string(),
            },
        }
    }

    fn parse_inline_statements(&mut self, line: usize, text: &str) -> Vec<Statement> {
        split_statements(text)
            .into_iter()
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(|part| self.parse_statement(line, part))
            .collect()
    }
}
