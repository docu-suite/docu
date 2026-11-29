use std::collections::BTreeSet;

use vba_pcode::{PcodeLiftedExpr, PcodeLiftedStatement, PcodeModule, PcodeNameMap};

use crate::pcode_source::PcodeSourceProcedureName;

pub(crate) fn inferred_code_model_call_target_names(
    decoded: &PcodeModule,
    names: &PcodeNameMap,
) -> Vec<PcodeSourceProcedureName> {
    let mut targets = BTreeSet::new();
    for line in decoded.lift_lines() {
        for statement in line.statements {
            collect_code_model_call_target_names_from_statement(&statement, names, &mut targets);
        }
    }
    targets
        .into_iter()
        .map(|name| PcodeSourceProcedureName {
            name,
            kind: "sub",
            project_visible: false,
            parameters: Vec::new(),
        })
        .collect()
}

fn collect_code_model_call_target_names_from_statement(
    statement: &PcodeLiftedStatement,
    names: &PcodeNameMap,
    targets: &mut BTreeSet<String>,
) {
    match statement {
        PcodeLiftedStatement::Assign { value, .. }
        | PcodeLiftedStatement::MemberAssign { value, .. }
        | PcodeLiftedStatement::MemberSet { value, .. }
        | PcodeLiftedStatement::TargetedMemberAssign { value, .. }
        | PcodeLiftedStatement::TargetedMemberSet { value, .. }
        | PcodeLiftedStatement::IndexedMemberAssign { value, .. }
        | PcodeLiftedStatement::TargetedIndexedMemberAssign { value, .. }
        | PcodeLiftedStatement::DictionaryAssign { value, .. }
        | PcodeLiftedStatement::IndexedMemberSet { value, .. }
        | PcodeLiftedStatement::IndexedSet { value, .. }
        | PcodeLiftedStatement::TargetedIndexedMemberSet { value, .. }
        | PcodeLiftedStatement::Conditional {
            condition: value, ..
        } => collect_code_model_call_target_names_from_expr(value, names, targets),
        PcodeLiftedStatement::Call { id, args, .. }
        | PcodeLiftedStatement::MemberCall { id, args, .. }
        | PcodeLiftedStatement::WithMemberCall { id, args, .. }
        | PcodeLiftedStatement::RaiseEvent { id, args } => {
            collect_code_model_call_target_name(*id, args, names, targets);
            for arg in args {
                collect_code_model_call_target_names_from_expr(arg, names, targets);
            }
        }
        PcodeLiftedStatement::TargetedMemberCall {
            id, target, args, ..
        } => {
            collect_code_model_call_target_name(*id, args, names, targets);
            collect_code_model_call_target_names_from_expr(target, names, targets);
            for arg in args {
                collect_code_model_call_target_names_from_expr(arg, names, targets);
            }
        }
        PcodeLiftedStatement::StackOperands { operands, .. }
        | PcodeLiftedStatement::ValueOperands { operands, .. } => {
            for operand in operands {
                collect_code_model_call_target_names_from_expr(operand, names, targets);
            }
        }
        PcodeLiftedStatement::FixedAndStackOperands { stack_operands, .. } => {
            for operand in stack_operands {
                collect_code_model_call_target_names_from_expr(operand, names, targets);
            }
        }
        PcodeLiftedStatement::VariableDefinition {
            dimensions,
            initializer,
            ..
        } => {
            for expr in dimensions.iter().chain(initializer) {
                collect_code_model_call_target_names_from_expr(expr, names, targets);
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

fn collect_code_model_call_target_names_from_expr(
    expr: &PcodeLiftedExpr,
    names: &PcodeNameMap,
    targets: &mut BTreeSet<String>,
) {
    match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            collect_code_model_call_target_name(*id, args, names, targets);
            for arg in args {
                collect_code_model_call_target_names_from_expr(arg, names, targets);
            }
        }
        PcodeLiftedExpr::BuiltinCall { args, .. } => {
            for arg in args {
                collect_code_model_call_target_names_from_expr(arg, names, targets);
            }
        }
        PcodeLiftedExpr::TargetedMemberCall { id, target, args }
        | PcodeLiftedExpr::DictionaryCall { id, target, args } => {
            collect_code_model_call_target_name(*id, args, names, targets);
            collect_code_model_call_target_names_from_expr(target, names, targets);
            for arg in args {
                collect_code_model_call_target_names_from_expr(arg, names, targets);
            }
        }
        PcodeLiftedExpr::MemberAccess { target, .. }
        | PcodeLiftedExpr::DictionaryAccess { target, .. }
        | PcodeLiftedExpr::FileChannel { value: target }
        | PcodeLiftedExpr::ByVal { value: target }
        | PcodeLiftedExpr::TypeOf { target, .. }
        | PcodeLiftedExpr::Unary { expr: target, .. }
        | PcodeLiftedExpr::NamedArg { value: target, .. } => {
            collect_code_model_call_target_names_from_expr(target, names, targets);
        }
        PcodeLiftedExpr::Binary { left, right, .. } => {
            collect_code_model_call_target_names_from_expr(left, names, targets);
            collect_code_model_call_target_names_from_expr(right, names, targets);
        }
        PcodeLiftedExpr::Array { args } => {
            for arg in args {
                collect_code_model_call_target_names_from_expr(arg, names, targets);
            }
        }
        PcodeLiftedExpr::Id { .. }
        | PcodeLiftedExpr::Member { .. }
        | PcodeLiftedExpr::WithMember { .. }
        | PcodeLiftedExpr::String { .. }
        | PcodeLiftedExpr::Integer { .. }
        | PcodeLiftedExpr::Number { .. }
        | PcodeLiftedExpr::Boolean { .. }
        | PcodeLiftedExpr::Null
        | PcodeLiftedExpr::Empty
        | PcodeLiftedExpr::Nothing
        | PcodeLiftedExpr::DefaultArg
        | PcodeLiftedExpr::New { .. }
        | PcodeLiftedExpr::OmittedArg
        | PcodeLiftedExpr::Unknown => {}
    }
}

fn collect_code_model_call_target_name(
    id: u16,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
    targets: &mut BTreeSet<String>,
) {
    let member = names.render_member_name(id);
    let identifier = names.render_identifier_name(id);
    if !matches!(
        member.to_ascii_lowercase().as_str(),
        "procstartline" | "proccountlines"
    ) && !matches!(
        identifier.to_ascii_lowercase().as_str(),
        "procstartline" | "proccountlines"
    ) {
        return;
    }
    let Some(PcodeLiftedExpr::String { text }) = args.first() else {
        return;
    };
    if is_plausible_vba_procedure_name(text) {
        targets.insert(text.clone());
    }
}

fn is_plausible_vba_procedure_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first == '_' || first.is_ascii_alphabetic())
        && chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use vba_pcode::{PcodeLiftedExpr, PcodeNameMap};

    use super::collect_code_model_call_target_name;

    #[test]
    fn code_model_call_target_inference_is_narrow() {
        let names = PcodeNameMap::new()
            .with_member(0x0200, "ProcStartLine")
            .with_member(0x0202, "Lines");
        let mut targets = BTreeSet::new();

        collect_code_model_call_target_name(
            0x0200,
            &[
                PcodeLiftedExpr::String {
                    text: "runblackice".to_string(),
                },
                PcodeLiftedExpr::Id { id: 0x0300 },
            ],
            &names,
            &mut targets,
        );
        collect_code_model_call_target_name(
            0x0200,
            &[PcodeLiftedExpr::String {
                text: "not a proc".to_string(),
            }],
            &names,
            &mut targets,
        );
        collect_code_model_call_target_name(
            0x0202,
            &[PcodeLiftedExpr::String {
                text: "helper".to_string(),
            }],
            &names,
            &mut targets,
        );

        assert_eq!(
            targets.into_iter().collect::<Vec<_>>(),
            vec!["runblackice".to_string()]
        );
    }
}
