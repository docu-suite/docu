use crate::ast::{
    BranchKind, Declarator, ObjectLifecycleOperation, OnErrorMode, SimpleStatementKind,
    StringAssignmentDirection,
};
use crate::expr::{Expression, ExpressionKind, parse_expression};

use super::declarations::parse_declarators;
use super::starts_with_keyword;
use super::{
    looks_like_callee, split_keyword_top_level, split_top_level, split_top_level_once,
    strip_keyword, take_parenthesized,
};

pub(super) fn parse_goto(code: &str) -> Option<String> {
    let rest = strip_keyword(code, "GoTo")?;
    Some(rest.trim().to_string()).filter(|value| !value.is_empty())
}

pub(super) fn parse_gosub(code: &str) -> Option<String> {
    let rest = strip_keyword(code, "GoSub")?;
    Some(rest.trim().to_string()).filter(|value| !value.is_empty())
}

pub(super) fn parse_on_error_statement(code: &str) -> Option<OnErrorMode> {
    let rest = strip_keyword(code, "On")?.trim();
    let mode = strip_keyword(rest, "Error")?.trim();
    if mode.eq_ignore_ascii_case("Resume Next") {
        return Some(OnErrorMode::ResumeNext);
    }
    if let Some(target) = strip_keyword(mode, "GoTo") {
        let target = target.trim();
        return Some(match target {
            "0" => OnErrorMode::GoToZero,
            "-1" => OnErrorMode::GoToMinusOne,
            _ if !target.is_empty() => OnErrorMode::GoTo {
                target: target.to_string(),
            },
            _ => OnErrorMode::Raw {
                text: mode.to_string(),
            },
        });
    }
    Some(OnErrorMode::Raw {
        text: mode.to_string(),
    })
}

pub(super) fn parse_on_branch_statement(
    code: &str,
) -> Option<(Expression, BranchKind, Vec<String>)> {
    let rest = strip_keyword(code, "On")?.trim();
    if starts_with_keyword(rest, "Error") {
        return None;
    }
    let (selector, branch_kind, targets) =
        if let Some((selector, targets)) = split_keyword_top_level(rest, "GoSub") {
            (selector, BranchKind::GoSub, targets)
        } else if let Some((selector, targets)) = split_keyword_top_level(rest, "GoTo") {
            (selector, BranchKind::GoTo, targets)
        } else {
            return None;
        };
    let selector = selector.trim();
    let targets = split_top_level(targets, ',')
        .into_iter()
        .map(|target| target.trim().to_string())
        .filter(|target| !target.is_empty())
        .collect::<Vec<_>>();
    (!selector.is_empty() && !targets.is_empty())
        .then(|| (parse_expression(selector), branch_kind, targets))
}

pub(super) fn parse_resume_statement(code: &str) -> Option<(Option<String>, bool)> {
    let rest = strip_keyword(code, "Resume")?.trim();
    if rest.is_empty() {
        Some((None, false))
    } else if rest.eq_ignore_ascii_case("Next") {
        Some((None, true))
    } else {
        Some((Some(rest.to_string()), false))
    }
}

pub(super) fn parse_simple_statement(code: &str) -> Option<SimpleStatementKind> {
    if code.eq_ignore_ascii_case("Stop") {
        Some(SimpleStatementKind::Stop)
    } else if code.eq_ignore_ascii_case("End") {
        Some(SimpleStatementKind::End)
    } else if code.eq_ignore_ascii_case("Return") {
        Some(SimpleStatementKind::Return)
    } else {
        None
    }
}

pub(super) fn parse_redim_statement(code: &str) -> Option<(bool, Vec<Declarator>)> {
    let rest = strip_keyword(code, "ReDim")?.trim();
    let (preserve, rest) = if let Some(next) = strip_keyword(rest, "Preserve") {
        (true, next.trim())
    } else {
        (false, rest)
    };
    let declarators = parse_declarators(rest);
    (!declarators.is_empty()).then_some((preserve, declarators))
}

pub(super) fn parse_object_lifecycle_statement(
    code: &str,
) -> Option<(ObjectLifecycleOperation, String)> {
    let (operation, target) = if let Some(target) = strip_keyword(code, "Load") {
        (ObjectLifecycleOperation::Load, target.trim())
    } else if let Some(target) = strip_keyword(code, "Unload") {
        (ObjectLifecycleOperation::Unload, target.trim())
    } else {
        return None;
    };
    (!target.is_empty()).then(|| (operation, target.to_string()))
}

pub(super) fn parse_raise_event_statement(code: &str) -> Option<(String, Vec<String>)> {
    let rest = strip_keyword(code, "RaiseEvent")?.trim();
    let name_end = rest
        .find(|ch: char| ch == '(' || ch.is_whitespace())
        .unwrap_or(rest.len());
    let name = rest[..name_end].trim();
    if name.is_empty() {
        return None;
    }
    let args = parse_argument_list(rest[name_end..].trim());
    Some((name.to_string(), args))
}

pub(super) fn parse_erase_statement(code: &str) -> Option<Vec<Expression>> {
    let rest = strip_keyword(code, "Erase")?.trim();
    let targets = split_top_level(rest, ',')
        .into_iter()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(parse_expression)
        .collect::<Vec<_>>();
    (!targets.is_empty()).then_some(targets)
}

pub(super) fn parse_assignment(code: &str) -> Option<(String, String, bool, bool)> {
    let (code, set, explicit_let) = if let Some(rest) = strip_keyword(code, "Set") {
        (rest.trim(), true, false)
    } else if let Some(rest) = strip_keyword(code, "Let") {
        (rest.trim(), false, true)
    } else {
        (code, false, false)
    };
    let (target, value) = split_top_level_once(code, '=')?;
    let target = target.trim();
    let value = value.trim();
    if target.is_empty() || value.is_empty() || target.contains(' ') && !target.contains('.') {
        return None;
    }
    Some((target.to_string(), value.to_string(), set, explicit_let))
}

pub(super) fn parse_string_assignment(
    code: &str,
) -> Option<(StringAssignmentDirection, String, String)> {
    let (direction, rest) = if let Some(rest) = strip_keyword(code, "LSet") {
        (StringAssignmentDirection::Left, rest.trim())
    } else if let Some(rest) = strip_keyword(code, "RSet") {
        (StringAssignmentDirection::Right, rest.trim())
    } else {
        return None;
    };
    let (target, value) = split_top_level_once(rest, '=')?;
    let target = target.trim();
    let value = value.trim();
    (!target.is_empty() && !value.is_empty())
        .then(|| (direction, target.to_string(), value.to_string()))
}

pub(super) fn parse_mid_assignment(
    code: &str,
) -> Option<(String, String, String, Option<String>, String)> {
    let (left, value) = split_top_level_once(code, '=')?;
    let left = left.trim();
    let value = value.trim();
    if value.is_empty() {
        return None;
    }

    let open = left.find('(')?;
    let variant = left[..open].trim();
    if !matches!(
        variant.to_ascii_uppercase().as_str(),
        "MID" | "MID$" | "MIDB"
    ) {
        return None;
    }
    let (args, rest) = take_parenthesized(left[open..].trim())?;
    if !rest.trim().is_empty() {
        return None;
    }

    let args = split_top_level(args, ',')
        .into_iter()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    if !(2..=3).contains(&args.len()) {
        return None;
    }

    Some((
        variant.to_string(),
        args[0].clone(),
        args[1].clone(),
        args.get(2).cloned(),
        value.to_string(),
    ))
}

pub(super) fn parse_call(code: &str) -> Option<(String, Vec<String>, bool)> {
    let (text, explicit_call) = if let Some(rest) = strip_keyword(code, "Call") {
        (rest.trim(), true)
    } else {
        (code, false)
    };
    let callee_end = call_callee_end(text);
    let callee = text[..callee_end].trim();
    if !looks_like_call_callee(callee) {
        return None;
    }
    let args = text[callee_end..].trim();
    Some((callee.to_string(), parse_argument_list(args), explicit_call))
}

pub(super) fn parse_named_argument_call(code: &str) -> Option<(String, Vec<String>, bool)> {
    let named_arg = code.find(":=")?;
    if code.find('=') != Some(named_arg + 1) {
        return None;
    }
    parse_call(code)
}

pub(super) fn parse_argument_list(args: &str) -> Vec<String> {
    let args = args.trim();
    if args.starts_with('(')
        && take_parenthesized(args).is_some_and(|(_, rest)| rest.trim().is_empty())
    {
        return take_parenthesized(args)
            .map(|(inside, _)| split_argument_list(inside))
            .unwrap_or_default();
    }
    split_argument_list(args)
}

fn split_argument_list(args: &str) -> Vec<String> {
    split_top_level(args, ',')
        .into_iter()
        .map(str::trim)
        .filter(|arg| !arg.is_empty())
        .map(str::to_string)
        .collect()
}

fn call_callee_end(text: &str) -> usize {
    let first_end = text
        .find(|ch: char| ch == '(' || ch == ' ' || ch == '\t')
        .unwrap_or(text.len());
    if !text[first_end..].starts_with('(') {
        return first_end;
    }

    let Some((_, rest)) = take_parenthesized(&text[first_end..]) else {
        return first_end;
    };
    let suffix_start = text.len() - rest.len();
    member_suffix_callee_end(text, suffix_start).unwrap_or(first_end)
}

fn member_suffix_callee_end(text: &str, mut index: usize) -> Option<usize> {
    let start = index;
    let mut end = index;
    loop {
        let rest = &text[index..];
        let trimmed = rest.trim_start();
        index += rest.len() - trimmed.len();
        let Some(separator) = text[index..].chars().next() else {
            break;
        };
        if separator != '.' && separator != '!' {
            break;
        }
        index += separator.len_utf8();
        let name_start = index;
        while let Some(ch) = text[index..].chars().next() {
            if !(ch.is_ascii_alphanumeric() || ch == '_') {
                break;
            }
            index += ch.len_utf8();
        }
        if index == name_start {
            break;
        }
        end = index;
        let after = text[index..].trim_start();
        if after.starts_with('(') || !(after.starts_with('.') || after.starts_with('!')) {
            break;
        }
    }
    (end > start).then_some(end)
}

fn looks_like_call_callee(callee: &str) -> bool {
    if looks_like_callee(callee) {
        return true;
    }
    matches!(
        parse_expression(callee).kind,
        ExpressionKind::Identifier { .. }
            | ExpressionKind::Member { .. }
            | ExpressionKind::Call { .. }
            | ExpressionKind::WithMember { .. }
    )
}
