use super::statements::parse_argument_list;
use super::{split_keyword_top_level, split_top_level_once, strip_keyword};
use crate::ast::{
    FileAccessMode, FileLockMode, FileLockOperation, FileOpenMode, FileRecordRange,
    FileStatementKind, FileSystemOperation, SettingsOperation, Statement, StatementKind,
};
use crate::expr::{Expression, parse_expression};

pub(super) fn parse_file_statement(line: usize, code: &str) -> Option<Statement> {
    if let Some((path, mode, access, lock, file_number, record_length)) = parse_open_statement(code)
    {
        return Some(Statement {
            line,
            kind: StatementKind::FileOpen {
                path,
                mode,
                access,
                lock,
                file_number,
                record_length,
            },
        });
    }
    if let Some((file_number, args)) = parse_hash_file_statement(code, "Line Input") {
        return Some(Statement {
            line,
            kind: StatementKind::FileStatement {
                kind: FileStatementKind::LineInput,
                file_number,
                args,
            },
        });
    }
    for (keyword, kind) in [
        ("Close", FileStatementKind::Close),
        ("Input", FileStatementKind::Input),
        ("Print", FileStatementKind::Print),
        ("Write", FileStatementKind::Write),
        ("Get", FileStatementKind::Get),
        ("Put", FileStatementKind::Put),
        ("Seek", FileStatementKind::Seek),
    ] {
        if let Some((file_number, args)) = parse_hash_file_statement(code, keyword) {
            return Some(Statement {
                line,
                kind: StatementKind::FileStatement {
                    kind,
                    file_number,
                    args,
                },
            });
        }
    }
    if let Some((operation, file_number, record_range)) = parse_file_lock_statement(code) {
        return Some(Statement {
            line,
            kind: StatementKind::FileLock {
                operation,
                file_number,
                record_range,
            },
        });
    }
    None
}

pub(super) fn parse_file_system_statement(code: &str) -> Option<FileSystemOperation> {
    if let Some((old_path, new_path)) = parse_name_as_statement(code) {
        return Some(FileSystemOperation::NameAs { old_path, new_path });
    }
    if code.eq_ignore_ascii_case("Reset") {
        return Some(FileSystemOperation::Reset);
    }
    if let Some((source, destination)) = parse_two_arg_statement(code, "FileCopy") {
        return Some(FileSystemOperation::FileCopy {
            source: parse_expression(&source),
            destination: parse_expression(&destination),
        });
    }
    if let Some((path, attributes)) = parse_two_arg_statement(code, "SetAttr") {
        return Some(FileSystemOperation::SetAttr {
            path: parse_expression(&path),
            attributes: parse_expression(&attributes),
        });
    }
    if let Some(path) = parse_one_arg_statement(code, "Kill") {
        return Some(FileSystemOperation::Kill {
            path: parse_expression(&path),
        });
    }
    if let Some(path) = parse_one_arg_statement(code, "MkDir") {
        return Some(FileSystemOperation::MkDir {
            path: parse_expression(&path),
        });
    }
    if let Some(path) = parse_one_arg_statement(code, "RmDir") {
        return Some(FileSystemOperation::RmDir {
            path: parse_expression(&path),
        });
    }
    if let Some(path) = parse_one_arg_statement(code, "ChDir") {
        return Some(FileSystemOperation::ChDir {
            path: parse_expression(&path),
        });
    }
    if let Some(drive) = parse_one_arg_statement(code, "ChDrive") {
        return Some(FileSystemOperation::ChDrive {
            drive: parse_expression(&drive),
        });
    }
    None
}

pub(super) fn parse_settings_statement(code: &str) -> Option<SettingsOperation> {
    if let Some(args) = parse_statement_args(code, "SaveSetting") {
        if args.len() == 4 {
            return Some(SettingsOperation::SaveSetting {
                app_name: parse_expression(&args[0]),
                section: parse_expression(&args[1]),
                key: parse_expression(&args[2]),
                setting: parse_expression(&args[3]),
            });
        }
    }
    if let Some(args) = parse_statement_args(code, "DeleteSetting") {
        if (1..=3).contains(&args.len()) {
            return Some(SettingsOperation::DeleteSetting {
                app_name: parse_expression(&args[0]),
                section: args.get(1).map(|arg| parse_expression(arg)),
                key: args.get(2).map(|arg| parse_expression(arg)),
            });
        }
    }
    None
}

fn parse_name_as_statement(code: &str) -> Option<(Expression, Expression)> {
    let rest = strip_keyword(code, "Name")?.trim();
    let (old_path, new_path) = split_keyword_top_level(rest, "As")?;
    let old_path = old_path.trim();
    let new_path = new_path.trim();
    (!old_path.is_empty() && !new_path.is_empty())
        .then(|| (parse_expression(old_path), parse_expression(new_path)))
}

fn parse_one_arg_statement(code: &str, keyword: &str) -> Option<String> {
    let args = parse_statement_args(code, keyword)?;
    (args.len() == 1).then(|| args[0].clone())
}

fn parse_two_arg_statement(code: &str, keyword: &str) -> Option<(String, String)> {
    let args = parse_statement_args(code, keyword)?;
    (args.len() == 2).then(|| (args[0].clone(), args[1].clone()))
}

fn parse_statement_args(code: &str, keyword: &str) -> Option<Vec<String>> {
    let rest = strip_keyword(code, keyword)?.trim();
    if rest.is_empty() {
        return Some(Vec::new());
    }
    Some(parse_argument_list(rest))
}

fn parse_file_lock_statement(
    code: &str,
) -> Option<(
    FileLockOperation,
    Option<Expression>,
    Option<FileRecordRange>,
)> {
    let (operation, rest) = if let Some(rest) = strip_keyword(code, "Lock") {
        (FileLockOperation::Lock, rest.trim())
    } else if let Some(rest) = strip_keyword(code, "Unlock") {
        (FileLockOperation::Unlock, rest.trim())
    } else {
        return None;
    };
    if rest.is_empty() {
        return Some((operation, None, None));
    }
    let rest = rest.strip_prefix('#').map(str::trim_start).unwrap_or(rest);
    let (file_number, record_range) = split_top_level_once(rest, ',')
        .map(|(left, right)| (left.trim(), Some(right.trim().to_string())))
        .unwrap_or((rest.trim(), None));
    let record_range = record_range
        .filter(|range| !range.is_empty())
        .map(|range| parse_file_record_range(&range));
    Some((
        operation,
        (!file_number.is_empty()).then(|| parse_expression(trim_file_number(file_number))),
        record_range,
    ))
}

fn parse_file_record_range(text: &str) -> FileRecordRange {
    if let Some((start, end)) = split_keyword_top_level(text, "To") {
        let start = start.trim();
        let end = end.trim();
        if !start.is_empty() && !end.is_empty() {
            return FileRecordRange::Range {
                start: parse_expression(start),
                end: parse_expression(end),
            };
        }
    }
    FileRecordRange::Single {
        value: parse_expression(text.trim()),
    }
}

fn parse_open_statement(
    code: &str,
) -> Option<(
    Expression,
    FileOpenMode,
    Option<FileAccessMode>,
    Option<FileLockMode>,
    Expression,
    Option<Expression>,
)> {
    let rest = strip_keyword(code, "Open")?.trim();
    let (path, rest) = split_keyword_top_level(rest, "For")?;
    let (mode_and_flags, file_part) = split_keyword_top_level(rest, "As")?;
    let (file_number, record_length) = split_len_clause(file_part.trim());
    let mode_words = split_words_top_level(mode_and_flags);
    let mode = parse_file_open_mode(mode_words.first()?);
    let access = keyword_arg(&mode_words, "Access")
        .as_deref()
        .map(parse_file_access_mode);
    let lock = parse_file_lock_words(&mode_words);
    Some((
        parse_expression(path.trim()),
        mode,
        access,
        lock,
        parse_expression(trim_file_number(file_number.trim())),
        record_length.map(|value| parse_expression(&value)),
    ))
}

fn parse_file_open_mode(text: &str) -> FileOpenMode {
    if text.eq_ignore_ascii_case("Append") {
        FileOpenMode::Append
    } else if text.eq_ignore_ascii_case("Binary") {
        FileOpenMode::Binary
    } else if text.eq_ignore_ascii_case("Input") {
        FileOpenMode::Input
    } else if text.eq_ignore_ascii_case("Output") {
        FileOpenMode::Output
    } else if text.eq_ignore_ascii_case("Random") {
        FileOpenMode::Random
    } else {
        FileOpenMode::Raw {
            text: text.to_string(),
        }
    }
}

fn parse_file_access_mode(text: &str) -> FileAccessMode {
    if text.eq_ignore_ascii_case("Read") {
        FileAccessMode::Read
    } else if text.eq_ignore_ascii_case("Write") {
        FileAccessMode::Write
    } else if text.eq_ignore_ascii_case("Read Write") {
        FileAccessMode::ReadWrite
    } else {
        FileAccessMode::Raw {
            text: text.to_string(),
        }
    }
}

fn parse_file_lock_words(words: &[&str]) -> Option<FileLockMode> {
    words
        .iter()
        .position(|word| word.eq_ignore_ascii_case("Lock"))
        .map(|index| parse_file_lock_mode(&words[index..].join(" ")))
        .or_else(|| {
            words
                .iter()
                .any(|word| word.eq_ignore_ascii_case("Shared"))
                .then_some(FileLockMode::Shared)
        })
}

fn parse_file_lock_mode(text: &str) -> FileLockMode {
    if text.eq_ignore_ascii_case("Shared") {
        FileLockMode::Shared
    } else if text.eq_ignore_ascii_case("Lock Read") {
        FileLockMode::LockRead
    } else if text.eq_ignore_ascii_case("Lock Write") {
        FileLockMode::LockWrite
    } else if text.eq_ignore_ascii_case("Lock Read Write") {
        FileLockMode::LockReadWrite
    } else {
        FileLockMode::Raw {
            text: text.to_string(),
        }
    }
}

fn parse_hash_file_statement(
    code: &str,
    keyword: &str,
) -> Option<(Option<Expression>, Vec<Expression>)> {
    let rest = strip_keyword(code, keyword)?.trim();
    if rest.is_empty() {
        return Some((None, Vec::new()));
    }
    let rest = rest.strip_prefix('#').map(str::trim_start).unwrap_or(rest);
    let Some((file_number, args)) = split_top_level_once(rest, ',') else {
        return Some((Some(parse_expression(trim_file_number(rest))), Vec::new()));
    };
    Some((
        Some(parse_expression(trim_file_number(file_number.trim()))),
        parse_argument_list(args)
            .into_iter()
            .map(|arg| parse_expression(&arg))
            .collect(),
    ))
}

fn split_len_clause(text: &str) -> (&str, Option<String>) {
    if let Some((left, right)) = split_keyword_top_level(text, "Len") {
        let right = right.trim().strip_prefix('=').unwrap_or(right).trim();
        (left.trim(), (!right.is_empty()).then(|| right.to_string()))
    } else {
        (text.trim(), None)
    }
}

fn keyword_arg(words: &[&str], keyword: &str) -> Option<String> {
    words
        .iter()
        .position(|word| word.eq_ignore_ascii_case(keyword))
        .and_then(|index| words.get(index + 1))
        .map(|value| (*value).to_string())
}

fn trim_file_number(text: &str) -> &str {
    text.trim()
        .strip_prefix('#')
        .map(str::trim)
        .unwrap_or(text.trim())
}

fn split_words_top_level(text: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut start = None::<usize>;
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
                ch if depth == 0 && ch.is_whitespace() => {
                    if let Some(word_start) = start.take() {
                        words.push(&text[word_start..index]);
                    }
                }
                _ => {
                    start.get_or_insert(index);
                }
            }
        } else {
            start.get_or_insert(index);
        }
    }
    if let Some(word_start) = start {
        words.push(&text[word_start..]);
    }
    words
}
