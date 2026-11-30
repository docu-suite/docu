use std::mem::take;

use crate::{
    PcodeBinaryOp, PcodeLiftedExpr, PcodeLiftedStatement, PcodeNumericLiteral, PcodeUnaryOp,
};

pub(crate) fn push_binary_expr(stack: &mut Vec<PcodeLiftedExpr>, op: PcodeBinaryOp) {
    let right = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
    let left = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
    stack.push(PcodeLiftedExpr::Binary {
        op,
        left: Box::new(left),
        right: Box::new(right),
    });
}

pub(crate) fn push_unary_expr(stack: &mut Vec<PcodeLiftedExpr>, op: PcodeUnaryOp) {
    let expr = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
    stack.push(PcodeLiftedExpr::Unary {
        op,
        expr: Box::new(expr),
    });
}

pub(crate) fn lift_numeric_literal(value: &PcodeNumericLiteral) -> PcodeLiftedExpr {
    match value {
        PcodeNumericLiteral::Integer { value } => PcodeLiftedExpr::Integer { value: *value },
        PcodeNumericLiteral::Number { text } => PcodeLiftedExpr::Number { text: text.clone() },
    }
}

pub(crate) fn pop_args(stack: &mut Vec<PcodeLiftedExpr>, argc: u16) -> Vec<PcodeLiftedExpr> {
    let mut args = (0..argc)
        .map(|_| stack.pop().unwrap_or(PcodeLiftedExpr::Unknown))
        .collect::<Vec<_>>();
    args.reverse();
    args
}

pub(crate) fn pop_call_args(stack: &mut Vec<PcodeLiftedExpr>, argc: u16) -> Vec<PcodeLiftedExpr> {
    let mut args = (0..argc)
        .map(|_| stack.pop().unwrap_or(PcodeLiftedExpr::OmittedArg))
        .collect::<Vec<_>>();
    args.reverse();
    args
}

pub(crate) fn pop_available_args(
    stack: &mut Vec<PcodeLiftedExpr>,
    argc: u16,
) -> Vec<PcodeLiftedExpr> {
    let count = usize::min(argc as usize, stack.len());
    let mut args = (0..count).filter_map(|_| stack.pop()).collect::<Vec<_>>();
    args.reverse();
    args
}

pub(crate) fn pop_member_target(stack: &mut Vec<PcodeLiftedExpr>) -> Option<PcodeLiftedExpr> {
    if matches!(
        stack.last(),
        None | Some(PcodeLiftedExpr::NamedArg { .. } | PcodeLiftedExpr::OmittedArg)
    ) {
        return None;
    }
    stack.pop()
}

pub(crate) fn pop_member_call_args(
    stack: &mut Vec<PcodeLiftedExpr>,
    argc: u16,
) -> Vec<PcodeLiftedExpr> {
    if argc == 0
        && !matches!(
            stack.last(),
            None | Some(PcodeLiftedExpr::NamedArg { .. } | PcodeLiftedExpr::OmittedArg)
        )
    {
        return pop_call_args(stack, 1);
    }
    pop_call_args(stack, argc)
}

pub(crate) fn with_pending_call_args(
    stack: &mut Vec<PcodeLiftedExpr>,
    mut args: Vec<PcodeLiftedExpr>,
) -> Vec<PcodeLiftedExpr> {
    let mut pending = Vec::new();
    while matches!(
        stack.last(),
        Some(PcodeLiftedExpr::NamedArg { .. } | PcodeLiftedExpr::OmittedArg)
    ) {
        if let Some(value) = stack.pop() {
            pending.push(value);
        }
    }
    pending.reverse();
    args.extend(pending);
    args
}

pub(crate) fn is_conditional_opcode(name: &str) -> bool {
    matches!(
        name,
        "If" | "IfBlock"
            | "ElseIfBlock"
            | "LbIf"
            | "LbElseIf"
            | "While"
            | "DoWhile"
            | "DoUntil"
            | "LoopWhile"
            | "LoopUntil"
    )
}

pub(crate) fn stack_operand_count(name: &str) -> Option<u16> {
    Some(match name {
        "SelectCase" | "Case" | "CaseGt" | "CaseLt" | "CaseGe" | "CaseLe" | "CaseNe" | "CaseEq"
        | "EndForVariable" | "With" | "PrintChan" | "PrintItemComma" | "PrintItemNL"
        | "PrintItemSemi" | "InputItem" | "PrintObj" | "PrintSpc" | "PrintTab" | "WriteChan" => 1,
        "CaseTo" | "ForEach" | "LineInput" | "LSet" | "Name" | "RSet" | "Seek" => 2,
        "For" | "ForStep" | "Lock" | "PutRec" | "GetRec" | "Unlock" => 3,
        "Mid" | "MidB" => 4,
        _ => return None,
    })
}

pub(crate) fn simple_arg_consumes_stack(name: &str) -> bool {
    matches!(name, "Close" | "Erase" | "Open")
}

pub(crate) fn fixed_arg_consumes_stack(name: &str) -> bool {
    matches!(
        name,
        "Redim"
            | "RedimAs"
            | "MemRedim"
            | "MemRedimAs"
            | "MemRedimWith"
            | "MemRedimAsWith"
            | "OnGosub"
            | "OnGoto"
            | "Stack"
    )
}

pub(crate) fn builtin_function_arg_count(name: &str, value: Option<u16>) -> Option<u16> {
    Some(match name {
        "FnCurDir" | "FnDir" | "FnError" | "FnFormat" | "FnFreeFile" | "FnStringVar"
        | "FnStringStr" => 1,
        "FnInStr" | "FnInStrB" | "FnMid" | "FnMidB" | "FnStrComp" => 2,
        "FnInStr3" | "FnInStrB3" | "FnStrComp3" => 3,
        "FnInStr4" | "FnInStrB4" => 4,
        "FnLBound" | "FnUBound" => value.unwrap_or(0).saturating_add(1),
        _ => return None,
    })
}

pub(crate) fn flush_stack_remainder(
    stack: &mut Vec<PcodeLiftedExpr>,
    statements: &mut Vec<PcodeLiftedStatement>,
) {
    if matches!(stack.as_slice(), [PcodeLiftedExpr::TypeOf { .. }])
        && let Some(PcodeLiftedExpr::TypeOf { value, target }) = stack.pop()
    {
        statements.push(PcodeLiftedStatement::ValueOperands {
            name: "TypeOf",
            value,
            operands: vec![*target],
        });
        return;
    }
    if !stack.is_empty() {
        statements.push(PcodeLiftedStatement::StackRemainder {
            values: take(stack),
        });
    }
}
