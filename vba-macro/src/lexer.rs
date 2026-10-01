use serde::{Deserialize, Serialize};

use crate::diagnostic::Span;

// [MS-VBAL] lexical grammar: identifiers, string literals, comments, line
// terminators, and statement separators. This lexer keeps source spans so the
// parser/emulator can report diagnostics without losing original VBA layout.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum TokenKind {
    Identifier(String),
    Keyword(Keyword),
    StringLiteral(String),
    Number(String),
    Comment(String),
    Newline,
    Colon,
    Comma,
    Dot,
    LParen,
    RParen,
    Operator(String),
    Eof,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Keyword {
    Attribute,
    Option,
    Explicit,
    Public,
    Private,
    Friend,
    Sub,
    Function,
    Property,
    Get,
    Let,
    Set,
    End,
    Rem,
}

impl Keyword {
    fn from_ident(value: &str) -> Option<Self> {
        match value.to_ascii_uppercase().as_str() {
            "ATTRIBUTE" => Some(Self::Attribute),
            "OPTION" => Some(Self::Option),
            "EXPLICIT" => Some(Self::Explicit),
            "PUBLIC" => Some(Self::Public),
            "PRIVATE" => Some(Self::Private),
            "FRIEND" => Some(Self::Friend),
            "SUB" => Some(Self::Sub),
            "FUNCTION" => Some(Self::Function),
            "PROPERTY" => Some(Self::Property),
            "GET" => Some(Self::Get),
            "LET" => Some(Self::Let),
            "SET" => Some(Self::Set),
            "END" => Some(Self::End),
            "REM" => Some(Self::Rem),
            _ => None,
        }
    }
}

pub fn lex(source: &str) -> Vec<Token> {
    Lexer::new(source).collect()
}

pub struct Lexer<'a> {
    source: &'a str,
    bytes: &'a [u8],
    offset: usize,
    line: usize,
    column: usize,
    emitted_eof: bool,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            bytes: source.as_bytes(),
            offset: 0,
            line: 1,
            column: 1,
            emitted_eof: false,
        }
    }

    fn make_token(&self, start: usize, line: usize, column: usize, kind: TokenKind) -> Token {
        Token {
            kind,
            span: Span::new(start, self.offset, line, column),
        }
    }

    fn bump(&mut self) -> Option<u8> {
        let byte = *self.bytes.get(self.offset)?;
        self.offset += 1;
        if byte == b'\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(byte)
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.offset).copied()
    }

    fn skip_inline_space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | 0x0C)) {
            self.bump();
        }
    }

    fn read_while(&mut self, predicate: impl Fn(u8) -> bool) -> &'a str {
        let start = self.offset;
        while self.peek().is_some_and(&predicate) {
            self.bump();
        }
        &self.source[start..self.offset]
    }
}

impl Iterator for Lexer<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        self.skip_inline_space();
        if self.offset >= self.bytes.len() {
            if self.emitted_eof {
                return None;
            }
            self.emitted_eof = true;
            return Some(Token {
                kind: TokenKind::Eof,
                span: Span::new(self.offset, self.offset, self.line, self.column),
            });
        }

        let start = self.offset;
        let line = self.line;
        let column = self.column;
        match self.peek()? {
            b'\r' => {
                self.bump();
                if self.peek() == Some(b'\n') {
                    self.bump();
                }
                Some(self.make_token(start, line, column, TokenKind::Newline))
            }
            b'\n' => {
                self.bump();
                Some(self.make_token(start, line, column, TokenKind::Newline))
            }
            b'\'' => {
                // [MS-VBAL] apostrophe starts a comment through the physical line end.
                self.bump();
                let text = self.read_while(|byte| !matches!(byte, b'\r' | b'\n'));
                Some(self.make_token(start, line, column, TokenKind::Comment(text.to_string())))
            }
            b'"' => {
                // [MS-VBAL] doubled quotes inside string literals represent one quote.
                self.bump();
                let mut value = String::new();
                while let Some(byte) = self.peek() {
                    self.bump();
                    if byte == b'"' {
                        if self.peek() == Some(b'"') {
                            self.bump();
                            value.push('"');
                        } else {
                            break;
                        }
                    } else {
                        value.push(byte as char);
                    }
                }
                Some(self.make_token(start, line, column, TokenKind::StringLiteral(value)))
            }
            b':' => {
                self.bump();
                Some(self.make_token(start, line, column, TokenKind::Colon))
            }
            b',' => {
                self.bump();
                Some(self.make_token(start, line, column, TokenKind::Comma))
            }
            b'.' => {
                self.bump();
                Some(self.make_token(start, line, column, TokenKind::Dot))
            }
            b'(' => {
                self.bump();
                Some(self.make_token(start, line, column, TokenKind::LParen))
            }
            b')' => {
                self.bump();
                Some(self.make_token(start, line, column, TokenKind::RParen))
            }
            byte if byte.is_ascii_digit() => {
                // [MS-VBAL] numeric literals can carry type/exponent suffix text;
                // the parser keeps raw text for later semantic interpretation.
                let value = self.read_while(|byte| byte.is_ascii_alphanumeric() || byte == b'.');
                Some(self.make_token(start, line, column, TokenKind::Number(value.to_string())))
            }
            byte if is_ident_start(byte) => {
                let value = self.read_while(is_ident_continue);
                if let Some(keyword) = Keyword::from_ident(value) {
                    Some(self.make_token(start, line, column, TokenKind::Keyword(keyword)))
                } else {
                    Some(self.make_token(
                        start,
                        line,
                        column,
                        TokenKind::Identifier(value.to_string()),
                    ))
                }
            }
            byte => {
                self.bump();
                Some(self.make_token(
                    start,
                    line,
                    column,
                    TokenKind::Operator((byte as char).to_string()),
                ))
            }
        }
    }
}

fn is_ident_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_' || byte >= 0x80
}

fn is_ident_continue(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexes_strings_comments_and_keywords() {
        let tokens = lex("Public Sub A()\nDebug.Print \"x\"\"y\" ' tail\nEnd Sub");
        assert!(matches!(
            tokens[0].kind,
            TokenKind::Keyword(Keyword::Public)
        ));
        assert!(
            tokens
                .iter()
                .any(|token| token.kind == TokenKind::StringLiteral("x\"y".to_string()))
        );
        assert!(
            tokens
                .iter()
                .any(|token| matches!(token.kind, TokenKind::Comment(_)))
        );
    }

    #[test]
    fn lexes_non_ascii_identifiers() {
        let tokens = lex("Œƒ½§½.BackStyle = 0");

        assert!(matches!(
            &tokens[0].kind,
            TokenKind::Identifier(name) if name == "Œƒ½§½"
        ));
        assert!(matches!(
            &tokens[2].kind,
            TokenKind::Identifier(name) if name == "BackStyle"
        ));
    }
}
