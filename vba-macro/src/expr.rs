use serde::{Deserialize, Serialize};

const MAX_EXPR_DEPTH: usize = 64;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Expression {
    pub source: String,
    pub kind: ExpressionKind,
    #[serde(skip)]
    pub span: Option<SourceSpan>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceSpan {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ExpressionKind {
    Literal {
        literal: LiteralKind,
        value: String,
    },
    Identifier {
        name: String,
    },
    Bracketed {
        text: String,
    },
    Member {
        target: Box<Expression>,
        member: String,
    },
    WithMember {
        member: String,
    },
    Call {
        callee: Box<Expression>,
        args: Vec<ExpressionArgument>,
    },
    NamedArgument {
        name: String,
        value: Box<Expression>,
    },
    Unary {
        operator: String,
        expression: Box<Expression>,
    },
    ByVal {
        expression: Box<Expression>,
    },
    New {
        class_name: String,
    },
    Binary {
        operator: String,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    TypeOfIs {
        expression: Box<Expression>,
        type_name: String,
    },
    AddressOf {
        target: Box<Expression>,
    },
    Parenthesized {
        expression: Box<Expression>,
    },
    Missing,
    Raw {
        text: String,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiteralKind {
    String,
    Date,
    Number,
    Boolean,
    Nothing,
    Empty,
    Null,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExpressionArgument {
    pub name: Option<String>,
    pub value: Expression,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SpannedToken {
    kind: TokenKind,
    span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum TokenKind {
    Identifier(String),
    Bracketed(String),
    String(String),
    Date(String),
    Number(String),
    Operator(String),
    Dot,
    Bang,
    Comma,
    LParen,
    RParen,
    Eof,
}

pub fn parse_expression(source: &str) -> Expression {
    let mut parser = ExprParser::new(source);
    let expression = parser.parse_expression_bp(0);
    if parser.peek() != &TokenKind::Eof {
        return raw_expression(source);
    }
    expression
}

fn raw_expression(source: &str) -> Expression {
    Expression {
        source: source.trim().to_string(),
        kind: ExpressionKind::Raw {
            text: source.trim().to_string(),
        },
        span: Some(SourceSpan {
            start: source.len() - source.trim_start().len(),
            end: source.trim_end().len(),
        }),
    }
}

struct ExprParser<'a> {
    source: &'a str,
    tokens: Vec<SpannedToken>,
    index: usize,
    expr_depth: usize,
}

impl<'a> ExprParser<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            tokens: tokenize(source),
            index: 0,
            expr_depth: 0,
        }
    }

    fn parse_expression_bp(&mut self, min_bp: u8) -> Expression {
        if self.expr_depth >= MAX_EXPR_DEPTH {
            return raw_expression(self.source);
        }
        self.expr_depth += 1;
        let expression = self.parse_expression_bp_inner(min_bp);
        self.expr_depth -= 1;
        expression
    }

    fn parse_expression_bp_inner(&mut self, min_bp: u8) -> Expression {
        let mut left = self.parse_prefix();
        loop {
            left = match self.peek() {
                TokenKind::Dot | TokenKind::Bang => {
                    self.next();
                    let member_token = self.next();
                    let member = match member_token.kind {
                        TokenKind::Identifier(name) => name,
                        _ => return raw_expression(self.source),
                    };
                    wrap_span(
                        self.source,
                        left.span_start(),
                        member_token.span.end,
                        ExpressionKind::Member {
                            target: Box::new(left),
                            member,
                        },
                    )
                }
                TokenKind::Operator(operator) if operator == ":=" => {
                    self.next();
                    let value = self.parse_expression_bp(1);
                    let start = left.span_start();
                    let end = value.span_end();
                    if let ExpressionKind::Identifier { name } = left.kind {
                        wrap_span(
                            self.source,
                            start,
                            end,
                            ExpressionKind::NamedArgument {
                                name,
                                value: Box::new(value),
                            },
                        )
                    } else {
                        wrap_span(
                            self.source,
                            start,
                            end,
                            ExpressionKind::Binary {
                                operator: ":=".to_string(),
                                left: Box::new(left),
                                right: Box::new(value),
                            },
                        )
                    }
                }
                TokenKind::LParen => {
                    let (args, end) = self.parse_parenthesized_args();
                    wrap_span(
                        self.source,
                        left.span_start(),
                        end,
                        ExpressionKind::Call {
                            callee: Box::new(left),
                            args,
                        },
                    )
                }
                TokenKind::Operator(operator) if infix_binding_power(operator).is_some() => {
                    let operator = operator.clone();
                    let (left_bp, right_bp) = infix_binding_power(&operator).unwrap();
                    if left_bp < min_bp {
                        break;
                    }
                    self.next();
                    let right = self.parse_expression_bp(right_bp);
                    let start = left.span_start();
                    let end = right.span_end();
                    wrap_span(
                        self.source,
                        start,
                        end,
                        ExpressionKind::Binary {
                            operator,
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                    )
                }
                _ => break,
            };
        }
        left
    }

    fn parse_prefix(&mut self) -> Expression {
        let token = self.next();
        match token.kind {
            TokenKind::Identifier(value) if value.eq_ignore_ascii_case("AddressOf") => {
                let target = self.parse_expression_bp(12);
                wrap_span(
                    self.source,
                    token.span.start,
                    target.span_end(),
                    ExpressionKind::AddressOf {
                        target: Box::new(target),
                    },
                )
            }
            TokenKind::Identifier(value) if value.eq_ignore_ascii_case("ByVal") => {
                let expression = self.parse_expression_bp(12);
                wrap_span(
                    self.source,
                    token.span.start,
                    expression.span_end(),
                    ExpressionKind::ByVal {
                        expression: Box::new(expression),
                    },
                )
            }
            TokenKind::Identifier(value) if value.eq_ignore_ascii_case("New") => {
                let Some((class_name, end)) = self.parse_type_name() else {
                    return raw_expression(self.source);
                };
                wrap_span(
                    self.source,
                    token.span.start,
                    end,
                    ExpressionKind::New { class_name },
                )
            }
            TokenKind::Identifier(value) if value.eq_ignore_ascii_case("TypeOf") => {
                let expression = self.parse_expression_bp(7);
                if !matches!(self.peek(), TokenKind::Operator(value) if value.eq_ignore_ascii_case("Is"))
                {
                    return raw_expression(self.source);
                }
                self.next();
                let Some((type_name, end)) = self.parse_type_name() else {
                    return raw_expression(self.source);
                };
                wrap_span(
                    self.source,
                    token.span.start,
                    end,
                    ExpressionKind::TypeOfIs {
                        expression: Box::new(expression),
                        type_name,
                    },
                )
            }
            TokenKind::Operator(operator)
                if operator.eq_ignore_ascii_case("Not") || operator == "-" || operator == "+" =>
            {
                let expression = self.parse_expression_bp(10);
                wrap_span(
                    self.source,
                    token.span.start,
                    expression.span_end(),
                    ExpressionKind::Unary {
                        operator,
                        expression: Box::new(expression),
                    },
                )
            }
            TokenKind::Identifier(value) => {
                if let Some(literal) = keyword_literal(&value) {
                    wrap_span(
                        self.source,
                        token.span.start,
                        token.span.end,
                        ExpressionKind::Literal { literal, value },
                    )
                } else {
                    wrap_span(
                        self.source,
                        token.span.start,
                        token.span.end,
                        ExpressionKind::Identifier { name: value },
                    )
                }
            }
            TokenKind::Bracketed(text) => wrap_span(
                self.source,
                token.span.start,
                token.span.end,
                ExpressionKind::Bracketed { text },
            ),
            TokenKind::String(value) => wrap_span(
                self.source,
                token.span.start,
                token.span.end,
                ExpressionKind::Literal {
                    literal: LiteralKind::String,
                    value,
                },
            ),
            TokenKind::Date(value) => wrap_span(
                self.source,
                token.span.start,
                token.span.end,
                ExpressionKind::Literal {
                    literal: LiteralKind::Date,
                    value,
                },
            ),
            TokenKind::Number(value) => wrap_span(
                self.source,
                token.span.start,
                token.span.end,
                ExpressionKind::Literal {
                    literal: LiteralKind::Number,
                    value,
                },
            ),
            TokenKind::LParen => {
                let expression = self.parse_expression_bp(0);
                let close = self.next();
                if !matches!(close.kind, TokenKind::RParen) {
                    return raw_expression(self.source);
                }
                wrap_span(
                    self.source,
                    token.span.start,
                    close.span.end,
                    ExpressionKind::Parenthesized {
                        expression: Box::new(expression),
                    },
                )
            }
            TokenKind::Dot => {
                let member_token = self.next();
                let member = match member_token.kind {
                    TokenKind::Identifier(member) => member,
                    _ => return raw_expression(self.source),
                };
                wrap_span(
                    self.source,
                    token.span.start,
                    member_token.span.end,
                    ExpressionKind::WithMember { member },
                )
            }
            TokenKind::Comma | TokenKind::RParen | TokenKind::Eof => wrap_span(
                self.source,
                token.span.start,
                token.span.end,
                ExpressionKind::Missing,
            ),
            _ => raw_expression(self.source),
        }
    }

    fn parse_type_name(&mut self) -> Option<(String, usize)> {
        let mut parts = Vec::new();
        let first = self.next();
        let mut end = first.span.end;
        match first.kind {
            TokenKind::Identifier(name) => parts.push(name),
            _ => return None,
        }
        while matches!(self.peek(), TokenKind::Dot) {
            self.next();
            let token = self.next();
            end = token.span.end;
            match token.kind {
                TokenKind::Identifier(name) => parts.push(name),
                _ => return None,
            }
        }
        Some((parts.join("."), end))
    }

    fn parse_parenthesized_args(&mut self) -> (Vec<ExpressionArgument>, usize) {
        let open = self.next();
        if !matches!(open.kind, TokenKind::LParen) {
            return (Vec::new(), open.span.end);
        }
        let mut args = Vec::new();
        if matches!(self.peek(), TokenKind::RParen) {
            let close = self.next();
            return (args, close.span.end);
        }
        loop {
            args.push(self.parse_argument());
            match self.peek() {
                TokenKind::Comma => {
                    self.next();
                }
                TokenKind::RParen => {
                    let close = self.next();
                    return (args, close.span.end);
                }
                TokenKind::Eof => return (args, self.source.len()),
                _ => {
                    let end = args
                        .last()
                        .map_or(open.span.end, |arg| arg.value.span_end());
                    return (args, end);
                }
            }
        }
    }

    fn parse_argument(&mut self) -> ExpressionArgument {
        let checkpoint = self.index;
        let name = match self.next() {
            SpannedToken {
                kind: TokenKind::Identifier(name),
                ..
            } if matches!(self.peek(), TokenKind::Operator(op) if op == ":=") => {
                self.next();
                Some(name)
            }
            _ => {
                self.index = checkpoint;
                None
            }
        };
        let value = self.parse_expression_bp(0);
        ExpressionArgument { name, value }
    }

    fn peek(&self) -> &TokenKind {
        self.tokens
            .get(self.index)
            .map(|token| &token.kind)
            .unwrap_or(&TokenKind::Eof)
    }

    fn next(&mut self) -> SpannedToken {
        let token = self
            .tokens
            .get(self.index)
            .cloned()
            .unwrap_or(SpannedToken {
                kind: TokenKind::Eof,
                span: SourceSpan {
                    start: self.source.len(),
                    end: self.source.len(),
                },
            });
        if !matches!(token.kind, TokenKind::Eof) {
            self.index += 1;
        }
        token
    }
}

impl Expression {
    fn span_start(&self) -> usize {
        self.span
            .map(|span| span.start)
            .unwrap_or_else(|| leading_trim_len(&self.source))
    }

    fn span_end(&self) -> usize {
        self.span
            .map(|span| span.end)
            .unwrap_or_else(|| self.source.len())
    }
}

fn wrap_span(source: &str, start: usize, end: usize, kind: ExpressionKind) -> Expression {
    let start = start.min(source.len());
    let end = end.min(source.len()).max(start);
    Expression {
        source: source[start..end].trim().to_string(),
        kind,
        span: Some(SourceSpan { start, end }),
    }
}

fn leading_trim_len(source: &str) -> usize {
    source.len() - source.trim_start().len()
}

fn keyword_literal(value: &str) -> Option<LiteralKind> {
    match value.to_ascii_uppercase().as_str() {
        "TRUE" | "FALSE" => Some(LiteralKind::Boolean),
        "NOTHING" => Some(LiteralKind::Nothing),
        "EMPTY" => Some(LiteralKind::Empty),
        "NULL" => Some(LiteralKind::Null),
        _ => None,
    }
}

fn infix_binding_power(operator: &str) -> Option<(u8, u8)> {
    let power = match operator.to_ascii_uppercase().as_str() {
        "IMP" => (1, 2),
        "EQV" => (2, 3),
        "XOR" => (3, 4),
        "OR" => (4, 5),
        "AND" => (5, 6),
        "=" | "<>" | "<" | ">" | "<=" | ">=" | "LIKE" | "IS" => (6, 7),
        "&" => (7, 8),
        "+" | "-" => (8, 9),
        "*" | "/" | "\\" | "MOD" => (9, 10),
        "^" => (12, 11),
        _ => return None,
    };
    Some(power)
}

fn tokenize(source: &str) -> Vec<SpannedToken> {
    let mut lexer = ExprLexer { source, offset: 0 };
    let mut tokens = Vec::new();
    loop {
        let token = lexer.next_token();
        if matches!(token.kind, TokenKind::Eof) {
            tokens.push(token);
            break;
        }
        tokens.push(token);
    }
    tokens
}

struct ExprLexer<'a> {
    source: &'a str,
    offset: usize,
}

impl ExprLexer<'_> {
    fn next_token(&mut self) -> SpannedToken {
        self.skip_space();
        let start = self.offset;
        let Some(ch) = self.peek() else {
            return self.token(TokenKind::Eof, start);
        };
        let kind = match ch {
            '"' => self.string(),
            '#' => self.date(),
            '[' => self.bracketed(),
            '(' => {
                self.bump();
                TokenKind::LParen
            }
            ')' => {
                self.bump();
                TokenKind::RParen
            }
            ',' => {
                self.bump();
                TokenKind::Comma
            }
            '.' => {
                self.bump();
                TokenKind::Dot
            }
            '!' => {
                self.bump();
                TokenKind::Bang
            }
            ':' if self.peek_next() == Some('=') => {
                self.bump();
                self.bump();
                TokenKind::Operator(":=".to_string())
            }
            '<' | '>' | '=' => self.comparison_operator(),
            '&' if matches!(self.peek_next(), Some('H' | 'h' | 'O' | 'o')) => self.number(),
            '+' | '-' | '*' | '/' | '\\' | '^' | '&' => {
                self.bump();
                TokenKind::Operator(ch.to_string())
            }
            _ if ch.is_ascii_digit() => self.number(),
            _ if is_expr_ident_start(ch) => self.identifier_or_operator(),
            _ => {
                self.bump();
                TokenKind::Operator(ch.to_string())
            }
        };
        self.token(kind, start)
    }

    fn token(&self, kind: TokenKind, start: usize) -> SpannedToken {
        SpannedToken {
            kind,
            span: SourceSpan {
                start,
                end: self.offset,
            },
        }
    }

    fn identifier_or_operator(&mut self) -> TokenKind {
        let start = self.offset;
        while self.peek().is_some_and(is_expr_ident_continue) {
            self.bump();
        }
        if self.peek().is_some_and(|ch| {
            is_type_declaration_suffix(ch) && self.peek_next().is_none_or(is_token_delimiter)
        }) {
            self.bump();
        }
        let value = self.source[start..self.offset].to_string();
        if matches!(
            value.to_ascii_uppercase().as_str(),
            "AND" | "OR" | "XOR" | "EQV" | "IMP" | "MOD" | "LIKE" | "IS" | "NOT"
        ) {
            TokenKind::Operator(value)
        } else {
            TokenKind::Identifier(value)
        }
    }

    fn string(&mut self) -> TokenKind {
        self.bump();
        let mut value = String::new();
        while let Some(ch) = self.peek() {
            self.bump();
            if ch == '"' {
                if self.peek() == Some('"') {
                    self.bump();
                    value.push('"');
                } else {
                    break;
                }
            } else {
                value.push(ch);
            }
        }
        TokenKind::String(value)
    }

    fn date(&mut self) -> TokenKind {
        self.bump();
        let start = self.offset;
        while self.peek().is_some_and(|ch| ch != '#') {
            self.bump();
        }
        let value = self.source[start..self.offset].to_string();
        if self.peek() == Some('#') {
            self.bump();
        }
        TokenKind::Date(value)
    }

    fn bracketed(&mut self) -> TokenKind {
        self.bump();
        let start = self.offset;
        while self.peek().is_some_and(|ch| ch != ']') {
            self.bump();
        }
        let value = self.source[start..self.offset].to_string();
        if self.peek() == Some(']') {
            self.bump();
        }
        TokenKind::Bracketed(value)
    }

    fn number(&mut self) -> TokenKind {
        let start = self.offset;
        while self
            .peek()
            .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '&')
        {
            self.bump();
        }
        TokenKind::Number(self.source[start..self.offset].to_string())
    }

    fn comparison_operator(&mut self) -> TokenKind {
        let first = self.peek().unwrap();
        self.bump();
        if matches!(
            (first, self.peek()),
            ('<', Some('=' | '>')) | ('>', Some('='))
        ) {
            let second = self.peek().unwrap();
            self.bump();
            return TokenKind::Operator(format!("{first}{second}"));
        }
        TokenKind::Operator(first.to_string())
    }

    fn skip_space(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
    }

    fn peek(&self) -> Option<char> {
        self.source[self.offset..].chars().next()
    }

    fn peek_next(&self) -> Option<char> {
        let mut chars = self.source[self.offset..].chars();
        chars.next()?;
        chars.next()
    }

    fn bump(&mut self) {
        if let Some(ch) = self.peek() {
            self.offset += ch.len_utf8();
        }
    }
}

fn is_expr_ident_start(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_' || (ch as u32) >= 0x80
}

fn is_expr_ident_continue(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_' || ((ch as u32) >= 0x80 && !is_token_delimiter(ch))
}

fn is_type_declaration_suffix(ch: char) -> bool {
    matches!(ch, '$' | '%' | '&' | '!' | '#' | '@' | '^')
}

fn is_token_delimiter(ch: char) -> bool {
    ch.is_whitespace()
        || matches!(
            ch,
            ',' | ')'
                | '('
                | '.'
                | '!'
                | '+'
                | '-'
                | '*'
                | '/'
                | '\\'
                | '^'
                | '&'
                | '<'
                | '>'
                | '='
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_binary_member_call_and_named_args() {
        let expression = parse_expression("obj.Member(1, flag:=True) & \"x\"");
        assert!(matches!(expression.kind, ExpressionKind::Binary { .. }));
    }

    #[test]
    fn parses_bang_member_access_without_losing_type_suffixes() {
        let expression = parse_expression("recordset!Field");
        assert!(matches!(expression.kind, ExpressionKind::Member { .. }));

        let typed = parse_expression("typedSingle!");
        assert!(matches!(typed.kind, ExpressionKind::Identifier { .. }));
        assert_eq!(typed.source, "typedSingle!");
    }

    #[test]
    fn parses_non_ascii_identifier_member_access() {
        let expression = parse_expression("Œƒ½§½.BackStyle = 0");

        assert!(matches!(expression.kind, ExpressionKind::Binary { .. }));
        assert_eq!(expression.source, "Œƒ½§½.BackStyle = 0");
    }

    #[test]
    fn nested_expression_sources_use_local_slices() {
        let expression = parse_expression("LCase$(Trim$(\" Alpha \")) & CStr(value)");
        let ExpressionKind::Binary { left, right, .. } = expression.kind else {
            panic!("expected concatenation");
        };
        assert_eq!(left.source, "LCase$(Trim$(\" Alpha \"))");
        assert_eq!(right.source, "CStr(value)");
        let ExpressionKind::Call { callee, args } = left.kind else {
            panic!("expected left call");
        };
        assert_eq!(callee.source, "LCase$");
        assert_eq!(args[0].value.source, "Trim$(\" Alpha \")");
    }

    #[test]
    fn parses_typeof_and_addressof() {
        assert!(matches!(
            parse_expression("TypeOf target Is Worksheet").kind,
            ExpressionKind::TypeOfIs { .. }
        ));
        assert!(matches!(
            parse_expression("AddressOf Callback").kind,
            ExpressionKind::AddressOf { .. }
        ));
    }

    #[test]
    fn rejects_deep_expression_nesting_before_stack_overflow() {
        let source = format!("{}value{}", "(".repeat(256), ")".repeat(256));
        let expression = parse_expression(&source);

        assert!(matches!(expression.kind, ExpressionKind::Raw { .. }));
        assert_eq!(expression.source, source);
    }

    #[test]
    fn rejects_deep_expression_wrapping_before_stack_overflow() {
        let source = format!("{}value", "Not ".repeat(256));
        let expression = parse_expression(&source);

        assert!(matches!(expression.kind, ExpressionKind::Raw { .. }));
        assert_eq!(expression.source, source.trim());
    }
}
