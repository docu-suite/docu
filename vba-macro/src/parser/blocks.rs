use crate::ast::{CaseClause, Statement};
use crate::diagnostic::Diagnostic;

use super::Parser;
use super::control::{parse_case_header, parse_else_if_header, parse_pp_else_if_header};
use super::text::{LogicalLine, code_without_comment, starts_with_keyword, strip_first_word};

#[derive(Clone, Debug)]
pub(super) enum BlockEnd {
    EndProcedure(usize),
    EndIf,
    ElseIf {
        line: usize,
        condition: String,
    },
    Else,
    EndFor,
    Loop(Option<String>),
    Wend,
    Case {
        line: usize,
        clauses: Vec<CaseClause>,
    },
    EndSelect,
    EndWith,
    EndType,
    EndEnum,
    PpElseIf {
        line: usize,
        condition: String,
    },
    PpElse,
    PpEndIf,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EndKind {
    Procedure,
    ElseIf,
    Else,
    EndIf,
    For,
    Loop,
    Wend,
    Case,
    EndSelect,
    With,
    Type,
    Enum,
    PpElseIf,
    PpElse,
    PpEndIf,
}

impl Parser {
    pub(super) fn parse_statements_until(
        &mut self,
        end_kinds: &[EndKind],
    ) -> (Vec<Statement>, Option<usize>) {
        let mut statements = Vec::new();
        while let Some(line) = self.peek().cloned() {
            if self.is_blank_or_comment(&line) {
                self.index += 1;
                continue;
            }
            if let Some(end) = self.block_end(&line) {
                if end_matches(end_kinds, &end) {
                    self.index += 1;
                    let line = match end {
                        BlockEnd::EndProcedure(line) => Some(line),
                        _ => Some(line.line),
                    };
                    return (statements, line);
                }
                return (statements, None);
            }
            statements.extend(self.parse_physical_line());
        }
        (statements, None)
    }

    pub(super) fn parse_until_first(
        &mut self,
        end_kinds: &[EndKind],
    ) -> (Vec<Statement>, Option<BlockEnd>) {
        let mut statements = Vec::new();
        while let Some(line) = self.peek().cloned() {
            if self.is_blank_or_comment(&line) {
                self.index += 1;
                continue;
            }
            if let Some(end) = self.block_end(&line) {
                if end_matches(end_kinds, &end) {
                    self.index += 1;
                    return (statements, Some(end));
                }
                return (statements, None);
            }
            statements.extend(self.parse_physical_line());
        }
        (statements, None)
    }

    pub(super) fn consume_until_case_or_end_select(&mut self) -> Option<BlockEnd> {
        while let Some(line) = self.peek().cloned() {
            if self.is_blank_or_comment(&line) {
                self.index += 1;
                continue;
            }
            if let Some(end @ (BlockEnd::Case { .. } | BlockEnd::EndSelect)) = self.block_end(&line)
            {
                self.index += 1;
                return Some(end);
            }
            self.diagnostics.push(Diagnostic::new(
                format!(
                    "Select Case ignored statement before first Case at line {}",
                    line.line
                ),
                None,
            ));
            self.index += 1;
        }
        None
    }

    fn block_end(&mut self, line: &LogicalLine) -> Option<BlockEnd> {
        let code = code_without_comment(&line.text).trim();
        let upper = code.to_ascii_uppercase();
        match upper.as_str() {
            "END SUB" | "END FUNCTION" | "END PROPERTY" => Some(BlockEnd::EndProcedure(line.line)),
            "ELSE" => Some(BlockEnd::Else),
            "END IF" => Some(BlockEnd::EndIf),
            "NEXT" => Some(BlockEnd::EndFor),
            "WEND" => Some(BlockEnd::Wend),
            "END SELECT" => Some(BlockEnd::EndSelect),
            "END WITH" => Some(BlockEnd::EndWith),
            "END TYPE" => Some(BlockEnd::EndType),
            "END ENUM" => Some(BlockEnd::EndEnum),
            "#ELSE" => Some(BlockEnd::PpElse),
            "#END IF" => Some(BlockEnd::PpEndIf),
            _ => {
                if let Some(condition) = parse_else_if_header(code) {
                    Some(BlockEnd::ElseIf {
                        line: line.line,
                        condition,
                    })
                } else if let Some(condition) = parse_pp_else_if_header(code) {
                    Some(BlockEnd::PpElseIf {
                        line: line.line,
                        condition,
                    })
                } else if starts_with_keyword(code, "NEXT") {
                    self.queue_extra_next_terminators(line, code);
                    Some(BlockEnd::EndFor)
                } else if starts_with_keyword(code, "LOOP") {
                    let rest = strip_first_word(code).trim();
                    Some(BlockEnd::Loop((!rest.is_empty()).then(|| rest.to_string())))
                } else {
                    parse_case_header(code).map(|clauses| BlockEnd::Case {
                        line: line.line,
                        clauses,
                    })
                }
            }
        }
    }

    fn queue_extra_next_terminators(&mut self, line: &LogicalLine, code: &str) {
        let rest = strip_first_word(code).trim();
        let extra_count = rest
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .count()
            .saturating_sub(1);
        for _ in 0..extra_count {
            self.lines.insert(
                self.index + 1,
                LogicalLine {
                    line: line.line,
                    text: "Next".to_string(),
                },
            );
        }
    }

    pub(super) fn is_blank_or_comment(&self, line: &LogicalLine) -> bool {
        let trimmed = line.text.trim();
        trimmed.is_empty() || trimmed.starts_with('\'') || starts_with_keyword(trimmed, "REM")
    }

    pub(super) fn peek(&self) -> Option<&LogicalLine> {
        self.lines.get(self.index)
    }

    pub(super) fn next(&mut self) -> Option<&LogicalLine> {
        let line = self.lines.get(self.index);
        if line.is_some() {
            self.index += 1;
        }
        line
    }
}

fn end_matches(kinds: &[EndKind], end: &BlockEnd) -> bool {
    kinds.iter().any(|kind| {
        matches!(
            (kind, end),
            (EndKind::Procedure, BlockEnd::EndProcedure(_))
                | (EndKind::ElseIf, BlockEnd::ElseIf { .. })
                | (EndKind::Else, BlockEnd::Else)
                | (EndKind::EndIf, BlockEnd::EndIf)
                | (EndKind::For, BlockEnd::EndFor)
                | (EndKind::Loop, BlockEnd::Loop(_))
                | (EndKind::Wend, BlockEnd::Wend)
                | (EndKind::Case, BlockEnd::Case { .. })
                | (EndKind::EndSelect, BlockEnd::EndSelect)
                | (EndKind::With, BlockEnd::EndWith)
                | (EndKind::Type, BlockEnd::EndType)
                | (EndKind::Enum, BlockEnd::EndEnum)
                | (EndKind::PpElseIf, BlockEnd::PpElseIf { .. })
                | (EndKind::PpElse, BlockEnd::PpElse)
                | (EndKind::PpEndIf, BlockEnd::PpEndIf)
        )
    })
}
