use crate::ast::{
    DeclarationKind, Declarator, DeclareKind, OptionKind, Parameter, ParameterMode, ProcedureKind,
    Statement, StatementKind, Visibility,
};
use crate::expr::parse_expression;

use super::{
    ProcedureStart, find_keyword_top_level, is_identifier, is_line_number, matching_open_paren,
    split_keyword_top_level, split_top_level, split_top_level_once, starts_with_keyword,
    strip_keyword, take_parenthesized, take_string_literal,
};

pub(super) fn parse_attribute(line: &str) -> Option<(String, String)> {
    let rest = strip_keyword(line, "Attribute")?;
    let (name, value) = split_top_level_once(rest, '=')?;
    Some((name.trim().to_string(), value.trim().to_string()))
}

pub(super) fn parse_option_statement(code: &str) -> OptionKind {
    // [MS-VBAL] Option statements include Explicit, Base, Compare, and Private Module.
    let Some(rest) = strip_keyword(code, "Option") else {
        return OptionKind::Raw {
            text: code.to_string(),
        };
    };
    let rest = rest.trim();
    if rest.eq_ignore_ascii_case("Explicit") {
        return OptionKind::Explicit;
    }
    if let Some(value) = strip_keyword(rest, "Base") {
        return OptionKind::Base {
            value: value.trim().to_string(),
        };
    }
    if let Some(mode) = strip_keyword(rest, "Compare") {
        return OptionKind::Compare {
            mode: mode.trim().to_string(),
        };
    }
    if rest.eq_ignore_ascii_case("Private Module") {
        return OptionKind::PrivateModule;
    }
    OptionKind::Raw {
        text: code.to_string(),
    }
}

pub(super) fn parse_procedure_start(line: &str, line_number: usize) -> Option<ProcedureStart> {
    // [MS-VBAL] procedure declarations can include visibility, Static,
    // Sub/Function/Property kind, parameters, and optional return type.
    let mut rest = line.trim();
    let visibility = if let Some(next) = strip_keyword(rest, "Public") {
        rest = next.trim();
        Visibility::Public
    } else if let Some(next) = strip_keyword(rest, "Private") {
        rest = next.trim();
        Visibility::Private
    } else if let Some(next) = strip_keyword(rest, "Friend") {
        rest = next.trim();
        Visibility::Friend
    } else {
        Visibility::Default
    };
    let is_static = if let Some(next) = strip_keyword(rest, "Static") {
        rest = next.trim();
        true
    } else {
        false
    };

    let (kind, after_kind) = if let Some(next) = strip_keyword(rest, "Sub") {
        (ProcedureKind::Sub, next.trim())
    } else if let Some(next) = strip_keyword(rest, "Function") {
        (ProcedureKind::Function, next.trim())
    } else if let Some(next) = strip_keyword(rest, "Property Get") {
        (ProcedureKind::PropertyGet, next.trim())
    } else if let Some(next) = strip_keyword(rest, "Property Let") {
        (ProcedureKind::PropertyLet, next.trim())
    } else if let Some(next) = strip_keyword(rest, "Property Set") {
        (ProcedureKind::PropertySet, next.trim())
    } else {
        return None;
    };

    let name_end = after_kind
        .find(|ch: char| ch == '(' || ch.is_whitespace())
        .unwrap_or(after_kind.len());
    let name = after_kind[..name_end].trim().to_string();
    if name.is_empty() {
        return None;
    }
    let after_name = after_kind[name_end..].trim();
    let (parameters, after_params) = if after_name.starts_with('(') {
        let (inside, rest) = take_parenthesized(after_name)?;
        (parse_parameters(inside), rest.trim())
    } else {
        (Vec::new(), after_name)
    };
    let return_type = strip_keyword(after_params, "As").map(|value| value.trim().to_string());
    Some(ProcedureStart {
        line: line_number,
        name,
        kind,
        visibility,
        is_static,
        parameters,
        return_type,
    })
}

fn parse_parameters(text: &str) -> Vec<Parameter> {
    split_top_level(text, ',')
        .into_iter()
        .filter_map(|part| parse_parameter(part.trim()))
        .collect()
}

fn parse_parameter(text: &str) -> Option<Parameter> {
    // [MS-VBAL] parameter declarations support Optional, ParamArray, ByVal/ByRef,
    // declarator dimensions, type clauses, and defaults.
    if text.is_empty() {
        return None;
    }
    let mut rest = text;
    let mut optional = false;
    let mut param_array = false;
    let mut mode = None;
    loop {
        if let Some(next) = strip_keyword(rest, "Optional") {
            optional = true;
            rest = next.trim();
        } else if let Some(next) = strip_keyword(rest, "ParamArray") {
            param_array = true;
            rest = next.trim();
        } else if let Some(next) = strip_keyword(rest, "ByVal") {
            mode = Some(ParameterMode::ByVal);
            rest = next.trim();
        } else if let Some(next) = strip_keyword(rest, "ByRef") {
            mode = Some(ParameterMode::ByRef);
            rest = next.trim();
        } else {
            break;
        }
    }

    let (before_default, default) = split_top_level_once(rest, '=')
        .map(|(left, right)| (left.trim(), Some(parse_expression(right.trim()))))
        .unwrap_or((rest, None));
    let (name_part, typ) = split_keyword_top_level(before_default, "As")
        .map(|(left, right)| (left.trim(), Some(right.trim().to_string())))
        .unwrap_or((before_default.trim(), None));
    let (name, dimensions) = split_declarator_name_dimensions(name_part)?;
    (!name.is_empty()).then_some(Parameter {
        name,
        dimensions,
        mode,
        optional,
        param_array,
        typ,
        default,
    })
}

pub(super) fn parse_label(code: &str) -> Option<String> {
    let trimmed = code.trim_end_matches(':').trim();
    if trimmed.len() == code.trim().len() {
        return None;
    }
    (is_identifier(trimmed) || is_line_number(trimmed)).then(|| trimmed.to_string())
}

pub(super) fn parse_standalone_line_number(code: &str) -> Option<String> {
    let trimmed = code.trim();
    (is_line_number(trimmed) && trimmed.len() == code.len()).then(|| trimmed.to_string())
}

fn parse_visibility_prefix(code: &str) -> (Visibility, &str) {
    let code = code.trim();
    if let Some(rest) = strip_keyword(code, "Public") {
        (Visibility::Public, rest.trim())
    } else if let Some(rest) = strip_keyword(code, "Private") {
        (Visibility::Private, rest.trim())
    } else if let Some(rest) = strip_keyword(code, "Friend") {
        (Visibility::Friend, rest.trim())
    } else if let Some(rest) = strip_keyword(code, "Global") {
        (Visibility::Public, rest.trim())
    } else {
        (Visibility::Default, code)
    }
}

pub(super) fn parse_declaration_statement(
    code: &str,
) -> Option<(Visibility, DeclarationKind, Vec<Declarator>)> {
    // [MS-VBAL] declaration statements include Dim, Static, Const, and implicit
    // member declarations after a visibility prefix.
    let (visibility, code) = parse_visibility_prefix(code);
    let (kind, body) = if let Some(rest) = strip_keyword(code, "DIM") {
        (DeclarationKind::Dim, rest.trim())
    } else if let Some(rest) = strip_keyword(code, "STATIC") {
        (DeclarationKind::Static, rest.trim())
    } else if let Some(rest) = strip_keyword(code, "CONST") {
        (DeclarationKind::Const, rest.trim())
    } else if visibility != Visibility::Default && !code.is_empty() {
        (DeclarationKind::Dim, code)
    } else {
        return None;
    };
    let declarators = parse_declarators(body);
    (!declarators.is_empty()).then_some((visibility, kind, declarators))
}

pub(super) fn parse_declare_statement(code: &str) -> Option<StatementKind> {
    // [MS-VBAL] Declare statements bind external DLL Sub/Function signatures.
    let (visibility, rest) = parse_visibility_prefix(code);
    let mut rest = strip_keyword(rest, "Declare")?.trim();
    let ptr_safe = if let Some(next) = strip_keyword(rest, "PtrSafe") {
        rest = next.trim();
        true
    } else {
        false
    };
    let (kind, after_kind) = if let Some(next) = strip_keyword(rest, "Sub") {
        (DeclareKind::Sub, next.trim())
    } else if let Some(next) = strip_keyword(rest, "Function") {
        (DeclareKind::Function, next.trim())
    } else {
        return None;
    };
    let lib_index = find_keyword_top_level(after_kind, "Lib")?;
    let name = after_kind[..lib_index].trim();
    if name.is_empty() {
        return None;
    }
    let after_lib = after_kind[lib_index + "Lib".len()..].trim();
    let (lib, after_lib_name) = take_string_literal(after_lib)?;
    let mut rest = after_lib_name.trim();
    let alias = if let Some(after_alias) = strip_keyword(rest, "Alias") {
        let (alias, after_alias_value) = take_string_literal(after_alias.trim())?;
        rest = after_alias_value.trim();
        Some(alias)
    } else {
        None
    };
    let (parameters, after_params) = if rest.starts_with('(') {
        let (inside, trailing) = take_parenthesized(rest)?;
        (parse_parameters(inside), trailing.trim())
    } else {
        (Vec::new(), rest)
    };
    let return_type = strip_keyword(after_params, "As").map(|value| value.trim().to_string());
    Some(StatementKind::Declare {
        visibility,
        ptr_safe,
        kind,
        name: name.to_string(),
        lib,
        alias,
        parameters,
        return_type,
    })
}

pub(super) fn parse_event_statement(code: &str) -> Option<(Visibility, String, Vec<Parameter>)> {
    let (visibility, rest) = parse_visibility_prefix(code);
    let rest = strip_keyword(rest, "Event")?.trim();
    let name_end = rest
        .find(|ch: char| ch == '(' || ch.is_whitespace())
        .unwrap_or(rest.len());
    let name = rest[..name_end].trim().to_string();
    if name.is_empty() {
        return None;
    }
    let after_name = rest[name_end..].trim();
    let parameters = if after_name.starts_with('(') {
        let (inside, trailing) = take_parenthesized(after_name)?;
        if !trailing.trim().is_empty() {
            return None;
        }
        parse_parameters(inside)
    } else {
        Vec::new()
    };
    Some((visibility, name, parameters))
}

pub(super) fn parse_implements_statement(code: &str) -> Option<String> {
    let rest = strip_keyword(code, "Implements")?.trim();
    (!rest.is_empty()).then(|| rest.to_string())
}

pub(super) fn parse_def_type_statement(code: &str) -> Option<(String, Vec<String>)> {
    let keyword = [
        "DefLngLng",
        "DefLngPtr",
        "DefBool",
        "DefByte",
        "DefCur",
        "DefDate",
        "DefDbl",
        "DefDec",
        "DefInt",
        "DefLng",
        "DefObj",
        "DefSng",
        "DefStr",
        "DefVar",
    ]
    .into_iter()
    .find(|keyword| starts_with_keyword(code, keyword))?;
    let ranges = strip_keyword(code, keyword)?
        .trim()
        .split(',')
        .map(|range| range.trim().to_string())
        .filter(|range| !range.is_empty())
        .collect::<Vec<_>>();
    (!ranges.is_empty()).then(|| (keyword.to_string(), ranges))
}

pub(super) fn parse_pp_const_statement(code: &str) -> Option<(String, String)> {
    let rest = strip_keyword(code, "#Const")?.trim();
    let (name, value) = split_top_level_once(rest, '=')?;
    let name = name.trim();
    let value = value.trim();
    (!name.is_empty() && !value.is_empty()).then(|| (name.to_string(), value.to_string()))
}

pub(super) fn parse_type_header(code: &str) -> Option<(Visibility, String)> {
    let (visibility, rest) = parse_visibility_prefix(code);
    let name = strip_keyword(rest, "Type")?.trim();
    (!name.is_empty()).then(|| (visibility, name.to_string()))
}

pub(super) fn parse_enum_header(code: &str) -> Option<(Visibility, String)> {
    let (visibility, rest) = parse_visibility_prefix(code);
    let name = strip_keyword(rest, "Enum")?.trim();
    (!name.is_empty()).then(|| (visibility, name.to_string()))
}

pub(super) fn statements_to_type_fields(statements: &[Statement]) -> Vec<Declarator> {
    statements
        .iter()
        .filter_map(|statement| match &statement.kind {
            StatementKind::Declaration { declarators, .. } => declarators.first().cloned(),
            StatementKind::Call { callee, args, .. }
                if args
                    .first()
                    .is_some_and(|arg| arg.source.to_ascii_uppercase().starts_with("AS ")) =>
            {
                let args = args.first()?;
                Some(Declarator {
                    name: callee.source.clone(),
                    dimensions: None,
                    with_events: false,
                    new: false,
                    typ: Some(args.source[3..].trim().to_string()),
                    value: None,
                })
            }
            StatementKind::Raw { text } => parse_declarators(text).into_iter().next(),
            _ => None,
        })
        .collect()
}

pub(super) fn statements_to_enum_members(statements: &[Statement]) -> Vec<Declarator> {
    statements
        .iter()
        .filter_map(|statement| match &statement.kind {
            StatementKind::Assignment { target, value, .. } => Some(Declarator {
                name: target.source.clone(),
                dimensions: None,
                with_events: false,
                new: false,
                typ: None,
                value: Some(value.clone()),
            }),
            StatementKind::Call { callee, args, .. } if args.is_empty() => Some(Declarator {
                name: callee.source.clone(),
                dimensions: None,
                with_events: false,
                new: false,
                typ: None,
                value: None,
            }),
            StatementKind::Raw { text } => parse_declarators(text).into_iter().next(),
            _ => None,
        })
        .collect()
}

pub(super) fn parse_declarators(text: &str) -> Vec<Declarator> {
    split_top_level(text, ',')
        .into_iter()
        .filter_map(|part| parse_declarator(part.trim()))
        .collect()
}

fn parse_declarator(text: &str) -> Option<Declarator> {
    if text.is_empty() {
        return None;
    }
    let (before_value, value) = split_top_level_once(text, '=')
        .map(|(left, right)| (left.trim(), Some(parse_expression(right.trim()))))
        .unwrap_or((text, None));
    let (name_part, typ_part) = split_keyword_top_level(before_value, "As")
        .map(|(left, right)| (left.trim(), Some(right.trim())))
        .unwrap_or((before_value.trim(), None));
    let (with_events, name_part) = if let Some(rest) = strip_keyword(name_part, "WithEvents") {
        (true, rest.trim())
    } else {
        (false, name_part)
    };
    let (name, dimensions) = split_declarator_name_dimensions(name_part)?;
    let (new, typ) = typ_part
        .map(|typ| {
            if let Some(rest) = strip_keyword(typ, "New") {
                (true, Some(rest.trim().to_string()))
            } else {
                (false, Some(typ.to_string()))
            }
        })
        .unwrap_or((false, None));
    Some(Declarator {
        name,
        dimensions,
        with_events,
        new,
        typ,
        value,
    })
}

fn split_declarator_name_dimensions(text: &str) -> Option<(String, Option<String>)> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    if text.ends_with(')') {
        if let Some(index) = matching_open_paren(text) {
            let name = text[..index].trim();
            if !name.is_empty() {
                return Some((
                    name.to_string(),
                    Some(text[index + 1..text.len() - 1].to_string()),
                ));
            }
        }
    }
    Some((text.to_string(), None))
}
