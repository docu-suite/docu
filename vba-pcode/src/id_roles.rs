use std::collections::BTreeMap;

use crate::model::{PcodeLiftedExpr, PcodeLiftedStatement};

#[derive(Debug)]
pub(crate) struct PcodeIdRoleState {
    pub(crate) count: usize,
    pub(crate) first_line: usize,
    pub(crate) last_line: usize,
}

fn add_pcode_id_role(
    ids: &mut BTreeMap<u16, BTreeMap<String, PcodeIdRoleState>>,
    id: u16,
    role: &str,
    line: usize,
) {
    let state = ids
        .entry(id)
        .or_default()
        .entry(role.to_string())
        .or_insert(PcodeIdRoleState {
            count: 0,
            first_line: line,
            last_line: line,
        });
    state.count += 1;
    state.last_line = line;
}

pub(crate) fn collect_pcode_statement_ids(
    statement: &PcodeLiftedStatement,
    line: usize,
    ids: &mut BTreeMap<u16, BTreeMap<String, PcodeIdRoleState>>,
) {
    use PcodeLiftedStatement as S;
    match statement {
        S::Assign { target, value, .. } => {
            add_pcode_id_role(ids, *target, "store", line);
            collect_pcode_expr_ids(value, line, "read", ids);
        }
        S::Call { id, args, .. } => {
            add_pcode_id_role(ids, *id, "call", line);
            collect_pcode_expr_list_ids(args, line, ids);
        }
        S::MemberCall { id, args, .. } => {
            add_pcode_id_role(ids, *id, "member_call", line);
            collect_pcode_expr_list_ids(args, line, ids);
        }
        S::TargetedMemberCall {
            id, target, args, ..
        } => {
            add_pcode_id_role(ids, *id, "member_call", line);
            collect_pcode_expr_ids(target, line, "read", ids);
            collect_pcode_expr_list_ids(args, line, ids);
        }
        S::WithMemberCall { id, args, .. } => {
            add_pcode_id_role(ids, *id, "with_member_call", line);
            collect_pcode_expr_list_ids(args, line, ids);
        }
        S::RaiseEvent { id, args } => {
            add_pcode_id_role(ids, *id, "event_raise", line);
            collect_pcode_expr_list_ids(args, line, ids);
        }
        S::MemberAssign { id, value } => {
            add_pcode_id_role(ids, *id, "member_store", line);
            collect_pcode_expr_ids(value, line, "read", ids);
        }
        S::MemberSet { id, value } => {
            add_pcode_id_role(ids, *id, "member_set", line);
            collect_pcode_expr_ids(value, line, "read", ids);
        }
        S::TargetedMemberAssign { id, target, value } => {
            add_pcode_id_role(ids, *id, "member_store", line);
            collect_pcode_expr_ids(target, line, "read", ids);
            collect_pcode_expr_ids(value, line, "read", ids);
        }
        S::TargetedMemberSet { id, target, value } => {
            add_pcode_id_role(ids, *id, "member_set", line);
            collect_pcode_expr_ids(target, line, "read", ids);
            collect_pcode_expr_ids(value, line, "read", ids);
        }
        S::IndexedMemberAssign { id, args, value } => {
            add_pcode_id_role(ids, *id, "indexed_member_store", line);
            collect_pcode_expr_list_ids(args, line, ids);
            collect_pcode_expr_ids(value, line, "read", ids);
        }
        S::TargetedIndexedMemberAssign {
            id,
            target,
            args,
            value,
        } => {
            add_pcode_id_role(ids, *id, "indexed_member_store", line);
            collect_pcode_expr_ids(target, line, "read", ids);
            collect_pcode_expr_list_ids(args, line, ids);
            collect_pcode_expr_ids(value, line, "read", ids);
        }
        S::DictionaryAssign {
            id,
            target,
            args,
            value,
        } => {
            add_pcode_id_role(ids, *id, "dictionary_member_store", line);
            collect_pcode_expr_ids(target, line, "read", ids);
            collect_pcode_expr_list_ids(args, line, ids);
            collect_pcode_expr_ids(value, line, "read", ids);
        }
        S::IndexedSet { id, args, value } => {
            add_pcode_id_role(ids, *id, "indexed_set", line);
            collect_pcode_expr_list_ids(args, line, ids);
            collect_pcode_expr_ids(value, line, "read", ids);
        }
        S::IndexedMemberSet { id, args, value } => {
            add_pcode_id_role(ids, *id, "indexed_member_set", line);
            collect_pcode_expr_list_ids(args, line, ids);
            collect_pcode_expr_ids(value, line, "read", ids);
        }
        S::TargetedIndexedMemberSet {
            id,
            target,
            args,
            value,
        } => {
            add_pcode_id_role(ids, *id, "indexed_member_set", line);
            collect_pcode_expr_ids(target, line, "read", ids);
            collect_pcode_expr_list_ids(args, line, ids);
            collect_pcode_expr_ids(value, line, "read", ids);
        }
        S::Conditional { condition, .. } => collect_pcode_expr_ids(condition, line, "read", ids),
        S::StackOperands { operands, .. } => collect_pcode_expr_list_ids(operands, line, ids),
        S::Marker { id: Some(id), .. } => add_pcode_id_role(ids, *id, "control_marker", line),
        S::VariableDefinition {
            dimensions,
            initializer,
            ..
        } => {
            collect_pcode_expr_list_ids(dimensions, line, ids);
            collect_pcode_expr_list_ids(initializer, line, ids);
        }
        S::ValueOperands { operands, .. } => collect_pcode_expr_list_ids(operands, line, ids),
        S::FixedAndStackOperands { stack_operands, .. } => {
            collect_pcode_expr_list_ids(stack_operands, line, ids)
        }
        S::StackRemainder { values } => collect_pcode_expr_list_ids(values, line, ids),
        S::ProcedureStart { .. }
        | S::ProcedureEnd
        | S::Opcode { .. }
        | S::Marker { id: None, .. }
        | S::Comment { .. }
        | S::Unknown { .. } => {}
    }
}

fn collect_pcode_expr_list_ids(
    values: &[PcodeLiftedExpr],
    line: usize,
    ids: &mut BTreeMap<u16, BTreeMap<String, PcodeIdRoleState>>,
) {
    for value in values {
        collect_pcode_expr_ids(value, line, "read", ids);
    }
}

fn collect_pcode_expr_ids(
    value: &PcodeLiftedExpr,
    line: usize,
    default_role: &str,
    ids: &mut BTreeMap<u16, BTreeMap<String, PcodeIdRoleState>>,
) {
    use PcodeLiftedExpr as E;
    match value {
        E::Id { id } => add_pcode_id_role(ids, *id, default_role, line),
        E::Member { id } => add_pcode_id_role(ids, *id, "member_read", line),
        E::WithMember { id } => add_pcode_id_role(ids, *id, "with_member_read", line),
        E::MemberAccess { id, target } => {
            add_pcode_id_role(ids, *id, "member_read", line);
            collect_pcode_expr_ids(target, line, default_role, ids);
        }
        E::DictionaryAccess { id, target } => {
            add_pcode_id_role(ids, *id, "dictionary_member_read", line);
            collect_pcode_expr_ids(target, line, default_role, ids);
        }
        E::New { id } => add_pcode_id_role(ids, *id, "new", line),
        E::FileChannel { value } | E::ByVal { value } => {
            collect_pcode_expr_ids(value, line, default_role, ids)
        }
        E::TypeOf { target, .. } => collect_pcode_expr_ids(target, line, default_role, ids),
        E::Binary { left, right, .. } => {
            collect_pcode_expr_ids(left, line, default_role, ids);
            collect_pcode_expr_ids(right, line, default_role, ids);
        }
        E::Unary { expr, .. } => collect_pcode_expr_ids(expr, line, default_role, ids),
        E::Call { id, args } => {
            add_pcode_id_role(ids, *id, "call", line);
            collect_pcode_expr_list_ids(args, line, ids);
        }
        E::Array { args } => collect_pcode_expr_list_ids(args, line, ids),
        E::MemberCall { id, args } => {
            add_pcode_id_role(ids, *id, "member_call", line);
            collect_pcode_expr_list_ids(args, line, ids);
        }
        E::TargetedMemberCall { id, target, args } => {
            add_pcode_id_role(ids, *id, "member_call", line);
            collect_pcode_expr_ids(target, line, default_role, ids);
            collect_pcode_expr_list_ids(args, line, ids);
        }
        E::DictionaryCall { id, target, args } => {
            add_pcode_id_role(ids, *id, "dictionary_member_call", line);
            collect_pcode_expr_ids(target, line, default_role, ids);
            collect_pcode_expr_list_ids(args, line, ids);
        }
        E::BuiltinCall { args, .. } => collect_pcode_expr_list_ids(args, line, ids),
        E::NamedArg { id, value } => {
            add_pcode_id_role(ids, *id, "named_arg", line);
            collect_pcode_expr_ids(value, line, default_role, ids);
        }
        E::String { .. }
        | E::Integer { .. }
        | E::Number { .. }
        | E::Boolean { .. }
        | E::Null
        | E::Empty
        | E::Nothing
        | E::DefaultArg
        | E::OmittedArg
        | E::Unknown => {}
    }
}
