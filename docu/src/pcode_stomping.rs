use std::collections::BTreeSet;

use vba_pcode::{PcodeLiftedExpr, PcodeLiftedStatement, PcodeModule, PcodeNameMap};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct PcodeSourceComparison {
    pub(crate) possible_stomping: bool,
    pub(crate) pcode_token_count: usize,
    pub(crate) missing_token_count: usize,
    pub(crate) missing_name_count: usize,
    pub(crate) missing_string_count: usize,
    pub(crate) missing_tokens: Vec<String>,
}

pub(crate) fn compare_source_with_pcode(
    decoded: &PcodeModule,
    source: &str,
    names: &PcodeNameMap,
) -> PcodeSourceComparison {
    let source_lower = source.to_lowercase();
    let mut name_tokens = BTreeSet::<String>::new();
    let mut string_tokens = BTreeSet::<String>::new();
    for line in decoded.lift_lines() {
        for statement in &line.statements {
            collect_statement_tokens(statement, names, &mut name_tokens, &mut string_tokens);
        }
    }
    let missing_names = name_tokens
        .iter()
        .filter(|token| !source_lower.contains(token.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    let missing_strings = string_tokens
        .iter()
        .filter(|token| !source_lower.contains(token.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    let missing_tokens = missing_names
        .iter()
        .chain(missing_strings.iter())
        .cloned()
        .collect::<Vec<_>>();
    PcodeSourceComparison {
        possible_stomping: has_stomping_evidence(&missing_names, &missing_strings),
        pcode_token_count: name_tokens.len() + string_tokens.len(),
        missing_token_count: missing_tokens.len(),
        missing_name_count: missing_names.len(),
        missing_string_count: missing_strings.len(),
        missing_tokens,
    }
}

fn collect_statement_tokens(
    statement: &PcodeLiftedStatement,
    names: &PcodeNameMap,
    name_tokens: &mut BTreeSet<String>,
    string_tokens: &mut BTreeSet<String>,
) {
    match statement {
        PcodeLiftedStatement::Assign { target, value, .. } => {
            collect_name(names.identifier(*target), name_tokens);
            collect_expr_tokens(value, names, name_tokens, string_tokens);
        }
        PcodeLiftedStatement::IndexedSet { id, args, value } => {
            collect_name(names.identifier(*id), name_tokens);
            for arg in args {
                collect_expr_tokens(arg, names, name_tokens, string_tokens);
            }
            collect_expr_tokens(value, names, name_tokens, string_tokens);
        }
        PcodeLiftedStatement::Call { id, args, .. }
        | PcodeLiftedStatement::RaiseEvent { id, args } => {
            collect_name(names.identifier(*id), name_tokens);
            for arg in args {
                collect_expr_tokens(arg, names, name_tokens, string_tokens);
            }
        }
        PcodeLiftedStatement::MemberCall { id, args, .. }
        | PcodeLiftedStatement::WithMemberCall { id, args, .. } => {
            collect_name(names.member(*id), name_tokens);
            for arg in args {
                collect_expr_tokens(arg, names, name_tokens, string_tokens);
            }
        }
        PcodeLiftedStatement::TargetedMemberCall {
            id, target, args, ..
        } => {
            collect_name(names.member(*id), name_tokens);
            collect_expr_tokens(target, names, name_tokens, string_tokens);
            for arg in args {
                collect_expr_tokens(arg, names, name_tokens, string_tokens);
            }
        }
        PcodeLiftedStatement::MemberAssign { id, value }
        | PcodeLiftedStatement::MemberSet { id, value }
        | PcodeLiftedStatement::IndexedMemberAssign { id, value, .. }
        | PcodeLiftedStatement::IndexedMemberSet { id, value, .. } => {
            collect_name(names.member(*id), name_tokens);
            collect_expr_tokens(value, names, name_tokens, string_tokens);
        }
        PcodeLiftedStatement::TargetedMemberAssign { id, target, value }
        | PcodeLiftedStatement::TargetedMemberSet { id, target, value }
        | PcodeLiftedStatement::TargetedIndexedMemberAssign {
            id, target, value, ..
        }
        | PcodeLiftedStatement::TargetedIndexedMemberSet {
            id, target, value, ..
        } => {
            collect_name(names.member(*id), name_tokens);
            collect_expr_tokens(target, names, name_tokens, string_tokens);
            collect_expr_tokens(value, names, name_tokens, string_tokens);
        }
        PcodeLiftedStatement::DictionaryAssign {
            id,
            target,
            args,
            value,
        } => {
            collect_name(names.member(*id), name_tokens);
            collect_expr_tokens(target, names, name_tokens, string_tokens);
            for arg in args {
                collect_expr_tokens(arg, names, name_tokens, string_tokens);
            }
            collect_expr_tokens(value, names, name_tokens, string_tokens);
        }
        PcodeLiftedStatement::Conditional { condition, .. } => {
            collect_expr_tokens(condition, names, name_tokens, string_tokens);
        }
        PcodeLiftedStatement::StackOperands { operands, .. } => {
            for operand in operands {
                collect_expr_tokens(operand, names, name_tokens, string_tokens);
            }
        }
        PcodeLiftedStatement::VariableDefinition {
            dimensions,
            initializer,
            ..
        } => {
            for expr in dimensions.iter().chain(initializer) {
                collect_expr_tokens(expr, names, name_tokens, string_tokens);
            }
        }
        PcodeLiftedStatement::ValueOperands { operands, .. } => {
            for operand in operands {
                collect_expr_tokens(operand, names, name_tokens, string_tokens);
            }
        }
        PcodeLiftedStatement::FixedAndStackOperands { stack_operands, .. } => {
            for operand in stack_operands {
                collect_expr_tokens(operand, names, name_tokens, string_tokens);
            }
        }
        PcodeLiftedStatement::ProcedureStart { .. }
        | PcodeLiftedStatement::ProcedureEnd
        | PcodeLiftedStatement::Opcode { .. }
        | PcodeLiftedStatement::Marker { .. }
        | PcodeLiftedStatement::Comment { .. }
        | PcodeLiftedStatement::Unknown { .. }
        | PcodeLiftedStatement::StackRemainder { .. } => {}
    }
}

fn collect_expr_tokens(
    expr: &PcodeLiftedExpr,
    names: &PcodeNameMap,
    name_tokens: &mut BTreeSet<String>,
    string_tokens: &mut BTreeSet<String>,
) {
    match expr {
        PcodeLiftedExpr::Id { id } => {
            collect_name(names.identifier(*id), name_tokens);
        }
        PcodeLiftedExpr::Member { id } => {
            collect_name(names.member(*id), name_tokens);
        }
        PcodeLiftedExpr::WithMember { id } => {
            collect_name(names.member(*id), name_tokens);
        }
        PcodeLiftedExpr::MemberAccess { id, target }
        | PcodeLiftedExpr::DictionaryAccess { id, target } => {
            collect_name(names.member(*id), name_tokens);
            collect_expr_tokens(target, names, name_tokens, string_tokens);
        }
        PcodeLiftedExpr::String { text } => {
            collect_string(text, string_tokens);
        }
        PcodeLiftedExpr::FileChannel { value }
        | PcodeLiftedExpr::ByVal { value }
        | PcodeLiftedExpr::NamedArg { value, .. }
        | PcodeLiftedExpr::TypeOf { target: value, .. }
        | PcodeLiftedExpr::Unary { expr: value, .. } => {
            collect_expr_tokens(value, names, name_tokens, string_tokens);
        }
        PcodeLiftedExpr::Binary { left, right, .. } => {
            collect_expr_tokens(left, names, name_tokens, string_tokens);
            collect_expr_tokens(right, names, name_tokens, string_tokens);
        }
        PcodeLiftedExpr::Call { id, args } => {
            collect_name(names.identifier(*id), name_tokens);
            for arg in args {
                collect_expr_tokens(arg, names, name_tokens, string_tokens);
            }
        }
        PcodeLiftedExpr::MemberCall { id, args } => {
            collect_name(names.member(*id), name_tokens);
            for arg in args {
                collect_expr_tokens(arg, names, name_tokens, string_tokens);
            }
        }
        PcodeLiftedExpr::TargetedMemberCall { id, target, args }
        | PcodeLiftedExpr::DictionaryCall { id, target, args } => {
            collect_name(names.member(*id), name_tokens);
            collect_expr_tokens(target, names, name_tokens, string_tokens);
            for arg in args {
                collect_expr_tokens(arg, names, name_tokens, string_tokens);
            }
        }
        PcodeLiftedExpr::BuiltinCall { args, .. } | PcodeLiftedExpr::Array { args } => {
            for arg in args {
                collect_expr_tokens(arg, names, name_tokens, string_tokens);
            }
        }
        PcodeLiftedExpr::Integer { .. }
        | PcodeLiftedExpr::Number { .. }
        | PcodeLiftedExpr::Boolean { .. }
        | PcodeLiftedExpr::Null
        | PcodeLiftedExpr::Empty
        | PcodeLiftedExpr::Nothing
        | PcodeLiftedExpr::DefaultArg
        | PcodeLiftedExpr::OmittedArg
        | PcodeLiftedExpr::New { .. }
        | PcodeLiftedExpr::Unknown => {}
    }
}

fn collect_name(name: Option<&str>, tokens: &mut BTreeSet<String>) {
    let Some(name) = name else { return };
    let token = name.to_lowercase();
    if token.len() < 3 || token.starts_with("id_") || token.starts_with('<') {
        return;
    }
    if token.chars().any(|ch| ch.is_alphabetic()) {
        tokens.insert(token);
    }
}

fn has_stomping_evidence(missing_names: &[String], missing_strings: &[String]) -> bool {
    const HIGH_RISK_NAMES: &[&str] = &[
        "callbyname",
        "closehandle",
        "createfile",
        "createthread",
        "executeexcel4macro",
        "gettempfilename",
        "gettemppath",
        "rtlmovememory",
        "shell",
        "shellexecute",
        "virtualalloc",
        "writefile",
    ];
    if missing_names
        .iter()
        .any(|name| HIGH_RISK_NAMES.contains(&name.as_str()))
    {
        return true;
    }
    if missing_names.len() >= 4 {
        return true;
    }
    missing_names.len() >= 2 && missing_strings.len() >= 2
}

fn collect_string(value: &str, tokens: &mut BTreeSet<String>) {
    let token = value.trim().to_lowercase();
    if (4..=128).contains(&token.len()) && token.chars().any(|ch| ch.is_alphabetic()) {
        tokens.insert(token);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcode_bridge::tests::module_with_pcode;
    use crate::pcode_bridge::{decode_module_pcode, name_map_for_pcode};

    #[test]
    fn unresolved_operands_are_not_names_missing_from_source() {
        let module = module_with_pcode(
            "Example",
            "",
            &[],
            &[
                &[0x20, 0, 0, 2, 0x27, 0, 2, 2],
                &[0x20, 0, 4, 2, 0x27, 0, 6, 2],
            ],
        );
        let cache = module.pcode.as_ref().unwrap();
        let decoded = decode_module_pcode(&module, cache, Some(1252)).unwrap();
        let comparison = compare_source_with_pcode(&decoded, "", &name_map_for_pcode(cache));
        assert_eq!(comparison.pcode_token_count, 0);
        assert!(!comparison.possible_stomping);
    }

    #[test]
    fn high_risk_missing_names_force_stomping() {
        assert!(has_stomping_evidence(&["shell".to_string()], &[]));
        assert!(has_stomping_evidence(&["virtualalloc".to_string()], &[]));
    }

    #[test]
    fn literal_only_mismatches_do_not_force_stomping() {
        assert!(!has_stomping_evidence(
            &[],
            &["missing literal".to_string()]
        ));
    }

    #[test]
    fn small_non_high_risk_name_mismatch_does_not_force_stomping() {
        assert!(!has_stomping_evidence(&["office".to_string()], &[]));
        assert!(!has_stomping_evidence(
            &["office".to_string()],
            &["missing literal".to_string()]
        ));
        assert!(has_stomping_evidence(
            &["helper_one".to_string(), "helper_two".to_string()],
            &["literal one".to_string(), "literal two".to_string()]
        ));
    }
}
