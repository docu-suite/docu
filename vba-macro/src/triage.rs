//! Static source evidence. A token or literal is not evidence that a procedure executed.
use std::net::Ipv4Addr;

use serde::Serialize;

use crate::{ModuleItem, TokenKind, lex, parse_module};

pub(crate) const AUTO_ENTRYPOINTS: [&str; 5] = [
    "AutoOpen",
    "Auto_Open",
    "Document_Open",
    "Workbook_Open",
    "AutoExec",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    AutoEntrypoint,
    HostIdentifier,
    UrlLiteral,
    IpLiteral,
}

#[derive(Clone, Debug, Serialize)]
pub struct SourceEvidence {
    pub kind: EvidenceKind,
    pub line: usize,
    pub value: String,
}

/// Return source-located observations, excluding comments and unresolved expressions.
pub fn scan_source(source: &str) -> Vec<SourceEvidence> {
    let mut out = Vec::new();
    for item in parse_module(source, &Default::default()).items {
        if let ModuleItem::Procedure { procedure } = item
            && AUTO_ENTRYPOINTS
                .iter()
                .any(|n| procedure.name.eq_ignore_ascii_case(n))
        {
            out.push(SourceEvidence {
                kind: EvidenceKind::AutoEntrypoint,
                line: procedure.line,
                value: procedure.name,
            });
        }
    }
    for token in lex(source) {
        let line = token.span.line;
        match token.kind {
            TokenKind::Identifier(name)
                if [
                    "Shell",
                    "CreateObject",
                    "GetObject",
                    "CallByName",
                    "OpenProcess",
                    "WriteProcessMemory",
                    "ShellExecute",
                    "URLDownloadToFile",
                    "SaveToFile",
                ]
                .iter()
                .any(|n| name.eq_ignore_ascii_case(n)) =>
            {
                out.push(SourceEvidence {
                    kind: EvidenceKind::HostIdentifier,
                    line,
                    value: name,
                });
            }
            TokenKind::StringLiteral(text) => {
                for word in text.split(|c: char| c.is_whitespace() || matches!(c, '"' | '<' | '>'))
                {
                    let kind = if word.split_once("://").is_some_and(|(scheme, rest)| {
                        !rest.is_empty()
                            && ["http", "https", "ftp"]
                                .iter()
                                .any(|s| scheme.eq_ignore_ascii_case(s))
                    }) {
                        EvidenceKind::UrlLiteral
                    } else if word.parse::<Ipv4Addr>().is_ok() {
                        EvidenceKind::IpLiteral
                    } else {
                        continue;
                    };
                    out.push(SourceEvidence {
                        kind,
                        line,
                        value: word.to_owned(),
                    });
                }
            }
            _ => {}
        }
    }
    out.sort_by_key(|f| f.line);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_declared_entrypoints_from_comments_and_string_mentions() {
        let source = "Sub AutoOpen()\n' CreateObject https://ignored.invalid\nMsgBox \"Shell 192.0.2.1\"\nEnd Sub";
        let evidence = scan_source(source);
        assert_eq!(evidence.len(), 2);
        assert_eq!(evidence[0].kind, EvidenceKind::AutoEntrypoint);
        assert_eq!(evidence[1].kind, EvidenceKind::IpLiteral);
        assert_eq!(evidence[1].line, 3);
    }
}
