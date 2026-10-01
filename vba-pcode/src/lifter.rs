use crate::lifter_stack::*;
use crate::rendering::{pcode_coercion_function, render_binary_opcode};
use crate::{
    PcodeAssignmentKind, PcodeInstructionKind, PcodeLiftedExpr, PcodeLiftedLine,
    PcodeLiftedStatement, PcodeLine, PcodeSpecialLiteral,
};

pub(crate) fn variable_definition_operands(
    op_type: u16,
    operands: Vec<PcodeLiftedExpr>,
) -> (Vec<PcodeLiftedExpr>, Vec<PcodeLiftedExpr>) {
    if op_type & !0x10 == 2 {
        (Vec::new(), operands)
    } else {
        (operands, Vec::new())
    }
}

pub(crate) fn lift_line(line: &PcodeLine) -> PcodeLiftedLine {
    // special case: Office-generated fixtures plus independent p-code
    // disassembler comparison confirm these stack effects for compiled forms.
    // sha256: 075069f5d309eeb2b2e65387b6417fd75c7bf8de56e401468146688d82cfb40f
    // sha256: 4a87ee5ecd46a3fab735656b77d0e4fea8d3d72f3a6e0fb791999a2dfe8d59d2
    let mut stack = Vec::<PcodeLiftedExpr>::new();
    let mut statements = Vec::<PcodeLiftedStatement>::new();
    for instruction in &line.instructions {
        match &instruction.kind {
            PcodeInstructionKind::Simple {
                name: "OptionBase", ..
            } if line.instructions.iter().any(|instruction| {
                matches!(
                    instruction.kind,
                    PcodeInstructionKind::FixedOperands {
                        name: "Redim" | "RedimAs",
                        ..
                    } | PcodeInstructionKind::DwordArg {
                        name: "VarDefn",
                        ..
                    } | PcodeInstructionKind::SimpleArg {
                        name: "VarDefn",
                        ..
                    } | PcodeInstructionKind::ExtendedVarDefn { .. }
                )
            }) =>
            {
                // special case: Dim and ReDim keep one lower/upper pair per dimension;
                // OptionBase supplies an omitted lower bound from module options.
                // sha256: b1118a8b5f1c40e9455a209b445c37761b2759833ec8ee57bb691ace90bc9ebb
                // sha256: 4a87ee5ecd46a3fab735656b77d0e4fea8d3d72f3a6e0fb791999a2dfe8d59d2
                stack.push(PcodeLiftedExpr::DefaultArg);
            }
            PcodeInstructionKind::FuncDefn { operand } => {
                if !stack.is_empty() {
                    statements.push(PcodeLiftedStatement::StackOperands {
                        name: "FuncDefnAttributes",
                        operands: std::mem::take(&mut stack),
                    });
                }
                statements.push(PcodeLiftedStatement::ProcedureStart { operand: *operand });
            }
            PcodeInstructionKind::EndSub | PcodeInstructionKind::EndFunc => {
                flush_stack_remainder(&mut stack, &mut statements);
                statements.push(PcodeLiftedStatement::ProcedureEnd);
            }
            PcodeInstructionKind::Simple {
                name: "ParamOmitted",
                ..
            } => {
                stack.push(PcodeLiftedExpr::OmittedArg);
            }
            PcodeInstructionKind::Simple {
                name: "LitNothing", ..
            } => {
                stack.push(PcodeLiftedExpr::Nothing);
            }
            PcodeInstructionKind::Simple {
                name: "LitDefault", ..
            } => {
                stack.push(PcodeLiftedExpr::DefaultArg);
            }
            PcodeInstructionKind::Simple { name: "Sharp", .. } => {
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                stack.push(PcodeLiftedExpr::FileChannel {
                    value: Box::new(value),
                });
            }
            PcodeInstructionKind::Simple {
                name: "Coerce" | "CoerceVar",
                op_type,
                ..
            } => {
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                stack.push(PcodeLiftedExpr::BuiltinCall {
                    name: pcode_coercion_function(*op_type).unwrap_or("Coerce"),
                    args: vec![value],
                });
            }
            PcodeInstructionKind::Simple {
                name: "ParamByVal", ..
            } => {
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                stack.push(PcodeLiftedExpr::ByVal {
                    value: Box::new(value),
                });
            }
            PcodeInstructionKind::Simple { name, .. } if is_conditional_opcode(name) => {
                let condition = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                flush_stack_remainder(&mut stack, &mut statements);
                statements.push(PcodeLiftedStatement::Conditional { name, condition });
            }
            PcodeInstructionKind::Simple { name, .. }
                if stack_operand_count(name).is_some()
                    || builtin_function_arg_count(name, None).is_some() =>
            {
                if let Some(argc) = builtin_function_arg_count(name, None) {
                    let args = pop_args(&mut stack, argc);
                    stack.push(PcodeLiftedExpr::BuiltinCall { name, args });
                } else {
                    let operands =
                        pop_available_args(&mut stack, stack_operand_count(name).unwrap_or(0));
                    flush_stack_remainder(&mut stack, &mut statements);
                    statements.push(PcodeLiftedStatement::StackOperands { name, operands });
                }
            }
            PcodeInstructionKind::Simple { name, .. } => {
                flush_stack_remainder(&mut stack, &mut statements);
                statements.push(PcodeLiftedStatement::Opcode { name });
            }
            PcodeInstructionKind::SimpleArg { name, value, .. }
                if builtin_function_arg_count(name, Some(*value)).is_some() =>
            {
                let args = pop_args(
                    &mut stack,
                    builtin_function_arg_count(name, Some(*value)).unwrap_or(0),
                );
                stack.push(PcodeLiftedExpr::BuiltinCall { name, args });
            }
            PcodeInstructionKind::SimpleArg {
                name: "VarDefn",
                value,
                op_type,
                ..
            } => {
                let operands = std::mem::take(&mut stack);
                let (dimensions, initializer) = variable_definition_operands(*op_type, operands);
                statements.push(PcodeLiftedStatement::VariableDefinition {
                    value: u32::from(*value),
                    dimensions,
                    initializer,
                });
            }
            PcodeInstructionKind::SimpleArg { name, value, .. }
                if simple_arg_consumes_stack(name) =>
            {
                statements.push(PcodeLiftedStatement::ValueOperands {
                    name,
                    value: u32::from(*value),
                    operands: std::mem::take(&mut stack),
                });
            }
            PcodeInstructionKind::SimpleArg { name, value, .. } => {
                flush_stack_remainder(&mut stack, &mut statements);
                statements.push(PcodeLiftedStatement::Marker {
                    name,
                    id: None,
                    op_type: None,
                    value: Some(u32::from(*value)),
                    operands: Vec::new(),
                });
            }
            PcodeInstructionKind::Named {
                name, id, op_type, ..
            } => {
                if *name == "ParamNamed" {
                    let value = stack.pop().unwrap_or(PcodeLiftedExpr::OmittedArg);
                    stack.push(PcodeLiftedExpr::NamedArg {
                        id: *id,
                        value: Box::new(value),
                    });
                } else if *name == "LbConst" {
                    let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    statements.push(PcodeLiftedStatement::ValueOperands {
                        name,
                        value: u32::from(*id),
                        operands: vec![value],
                    });
                } else if *name == "New" {
                    stack.push(PcodeLiftedExpr::New { id: *id });
                } else if *name == "DictLd" {
                    // [VBA] The `!` operator is shorthand for dictionary-like
                    // collection access. Excel-generated p-code places the
                    // receiver on top of the stack for `target!Name`.
                    let target = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    stack.push(PcodeLiftedExpr::DictionaryAccess {
                        id: *id,
                        target: Box::new(target),
                    });
                } else if *name == "DictSt" {
                    // [VBA] `!` operator assignment: generated fixture
                    // `target!Name = value` compiles with stack order
                    // `[value, target]`.
                    let target = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    statements.push(PcodeLiftedStatement::DictionaryAssign {
                        id: *id,
                        target,
                        args: Vec::new(),
                        value,
                    });
                } else {
                    flush_stack_remainder(&mut stack, &mut statements);
                    statements.push(PcodeLiftedStatement::Marker {
                        name,
                        id: Some(*id),
                        op_type: Some(*op_type),
                        value: None,
                        operands: Vec::new(),
                    });
                }
            }
            PcodeInstructionKind::NamedArgCount { name, id, argc, .. } => {
                if *name == "ArgsDictLd" {
                    // [VBA] `target!Items(1)`: stack order is arguments first,
                    // then receiver on top. The bytecode operand stores the
                    // number of indexed arguments.
                    let target = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    let args = pop_args(&mut stack, *argc);
                    stack.push(PcodeLiftedExpr::DictionaryCall {
                        id: *id,
                        target: Box::new(target),
                        args,
                    });
                } else if *name == "ArgsDictSt" {
                    // [VBA] `target!Items(2) = value`: stack order is
                    // `[value, args..., target]`.
                    let target = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    let args = pop_args(&mut stack, *argc);
                    let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    statements.push(PcodeLiftedStatement::DictionaryAssign {
                        id: *id,
                        target,
                        args,
                        value,
                    });
                } else {
                    flush_stack_remainder(&mut stack, &mut statements);
                    statements.push(PcodeLiftedStatement::Marker {
                        name,
                        id: Some(*id),
                        op_type: None,
                        value: None,
                        operands: vec![*argc],
                    });
                }
            }
            PcodeInstructionKind::DwordArg {
                name: "VarDefn",
                value,
                op_type,
                ..
            }
            | PcodeInstructionKind::ExtendedVarDefn { value, op_type, .. } => {
                let operands = std::mem::take(&mut stack);
                let (dimensions, initializer) = variable_definition_operands(*op_type, operands);
                statements.push(PcodeLiftedStatement::VariableDefinition {
                    value: *value,
                    dimensions,
                    initializer,
                });
            }
            PcodeInstructionKind::DwordArg {
                name: "TypeOf",
                value,
                ..
            } => {
                let target = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                stack.push(PcodeLiftedExpr::TypeOf {
                    value: *value,
                    target: Box::new(target),
                });
            }
            PcodeInstructionKind::DwordArg { name, value, .. } => {
                flush_stack_remainder(&mut stack, &mut statements);
                statements.push(PcodeLiftedStatement::Marker {
                    name,
                    id: None,
                    op_type: None,
                    value: Some(*value),
                    operands: Vec::new(),
                });
            }
            PcodeInstructionKind::FixedOperands {
                name,
                op_type,
                operands,
                ..
            } if fixed_arg_consumes_stack(name) => {
                statements.push(PcodeLiftedStatement::FixedAndStackOperands {
                    name,
                    op_type: *op_type,
                    fixed_operands: operands.clone(),
                    stack_operands: std::mem::take(&mut stack),
                });
            }
            PcodeInstructionKind::FixedOperands {
                name: "IndexLd", ..
            } => {
                let args = std::mem::take(&mut stack);
                stack.push(PcodeLiftedExpr::BuiltinCall {
                    name: "IndexLd",
                    args,
                });
            }
            PcodeInstructionKind::FixedOperands {
                name,
                op_type,
                operands,
                ..
            } => {
                flush_stack_remainder(&mut stack, &mut statements);
                statements.push(PcodeLiftedStatement::Marker {
                    name,
                    id: None,
                    op_type: Some(*op_type),
                    value: None,
                    operands: operands.clone(),
                });
            }
            PcodeInstructionKind::BinaryOp { op } => {
                if stack.len() >= 2 {
                    push_binary_expr(&mut stack, *op);
                } else {
                    flush_stack_remainder(&mut stack, &mut statements);
                    statements.push(PcodeLiftedStatement::Opcode {
                        name: render_binary_opcode(*op),
                    });
                }
            }
            PcodeInstructionKind::UnaryOp { op } => push_unary_expr(&mut stack, *op),
            PcodeInstructionKind::LdLhs { id } => stack.push(PcodeLiftedExpr::Id { id: *id }),
            PcodeInstructionKind::Ld { id } => stack.push(PcodeLiftedExpr::Id { id: *id }),
            PcodeInstructionKind::MemLd { id } => {
                if let Some(target) = pop_member_target(&mut stack) {
                    stack.push(PcodeLiftedExpr::MemberAccess {
                        id: *id,
                        target: Box::new(target),
                    });
                } else {
                    stack.push(PcodeLiftedExpr::Member { id: *id });
                }
            }
            PcodeInstructionKind::MemLdWith { id } => {
                stack.push(PcodeLiftedExpr::WithMember { id: *id });
            }
            PcodeInstructionKind::LitStr { text } => {
                stack.push(PcodeLiftedExpr::String { text: text.clone() });
            }
            PcodeInstructionKind::LitStrLong { text } => {
                stack.push(PcodeLiftedExpr::String { text: text.clone() });
            }
            PcodeInstructionKind::LitDI2 { value } => {
                stack.push(PcodeLiftedExpr::Integer {
                    value: i64::from(*value),
                });
            }
            PcodeInstructionKind::LitDI4 { value } => {
                stack.push(PcodeLiftedExpr::Integer {
                    value: i64::from(*value),
                });
            }
            PcodeInstructionKind::LitHI2 { value } => {
                stack.push(PcodeLiftedExpr::Integer {
                    value: i64::from(*value),
                });
            }
            PcodeInstructionKind::LitHI4 { value } => {
                stack.push(PcodeLiftedExpr::Integer {
                    value: i64::from(*value),
                });
            }
            PcodeInstructionKind::NumericLiteral { name, parsed, .. } => {
                if let Some(value) = parsed {
                    stack.push(lift_numeric_literal(value));
                } else {
                    flush_stack_remainder(&mut stack, &mut statements);
                    statements.push(PcodeLiftedStatement::Opcode { name });
                }
            }
            PcodeInstructionKind::LitVarSpecial { value } => match value {
                PcodeSpecialLiteral::False => stack.push(PcodeLiftedExpr::Boolean { value: false }),
                PcodeSpecialLiteral::True => stack.push(PcodeLiftedExpr::Boolean { value: true }),
                PcodeSpecialLiteral::Null => stack.push(PcodeLiftedExpr::Null),
                PcodeSpecialLiteral::Empty => stack.push(PcodeLiftedExpr::Empty),
                _ => stack.push(PcodeLiftedExpr::Unknown),
            },
            PcodeInstructionKind::LineCont { .. } => {
                flush_stack_remainder(&mut stack, &mut statements);
                statements.push(PcodeLiftedStatement::Opcode { name: "LineCont" });
            }
            PcodeInstructionKind::ArgsLd { id, argc } => {
                let args = pop_call_args(&mut stack, *argc);
                let args = with_pending_call_args(&mut stack, args);
                stack.push(PcodeLiftedExpr::Call { id: *id, args });
            }
            PcodeInstructionKind::ArgsSt { id, argc } => {
                let args = pop_args(&mut stack, *argc);
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                statements.push(PcodeLiftedStatement::IndexedMemberAssign {
                    id: *id,
                    args,
                    value,
                });
            }
            PcodeInstructionKind::ArgsSet { id, argc } => {
                let args = pop_args(&mut stack, *argc);
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                statements.push(PcodeLiftedStatement::IndexedSet {
                    id: *id,
                    args,
                    value,
                });
            }
            PcodeInstructionKind::ArgsMemLd { id, argc } => {
                let target = pop_member_target(&mut stack);
                let args = pop_call_args(&mut stack, *argc);
                let args = with_pending_call_args(&mut stack, args);
                if let Some(target) = target {
                    stack.push(PcodeLiftedExpr::TargetedMemberCall {
                        id: *id,
                        target: Box::new(target),
                        args,
                    });
                } else {
                    stack.push(PcodeLiftedExpr::MemberCall { id: *id, args });
                }
            }
            PcodeInstructionKind::ArgsMemLdWith { id, argc } => {
                let args = pop_call_args(&mut stack, *argc);
                let args = with_pending_call_args(&mut stack, args);
                stack.push(PcodeLiftedExpr::MemberCall { id: *id, args });
            }
            PcodeInstructionKind::ArgsArray { argc, .. } => {
                if let Some(argc) = argc {
                    if *argc <= 4096 {
                        let args = pop_args(&mut stack, *argc);
                        stack.push(PcodeLiftedExpr::Array { args });
                    } else {
                        flush_stack_remainder(&mut stack, &mut statements);
                        statements.push(PcodeLiftedStatement::Opcode { name: "ArgsArray" });
                    }
                } else {
                    let args = std::mem::take(&mut stack);
                    stack.push(PcodeLiftedExpr::Array { args });
                }
            }
            PcodeInstructionKind::St { id } => {
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                statements.push(PcodeLiftedStatement::Assign {
                    assignment: PcodeAssignmentKind::St,
                    target: *id,
                    value,
                });
            }
            PcodeInstructionKind::Set { id } => {
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                statements.push(PcodeLiftedStatement::Assign {
                    assignment: PcodeAssignmentKind::Set,
                    target: *id,
                    value,
                });
            }
            PcodeInstructionKind::SetOrSt { id } => {
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                statements.push(PcodeLiftedStatement::Assign {
                    assignment: PcodeAssignmentKind::SetOrSt,
                    target: *id,
                    value,
                });
            }
            PcodeInstructionKind::MemSt { id } => {
                if stack.len() >= 2 {
                    let target = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    statements.push(PcodeLiftedStatement::TargetedMemberAssign {
                        id: *id,
                        target,
                        value,
                    });
                } else {
                    let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    statements.push(PcodeLiftedStatement::MemberAssign { id: *id, value });
                }
            }
            PcodeInstructionKind::MemStWith { id } => {
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                statements.push(PcodeLiftedStatement::MemberAssign { id: *id, value });
            }
            PcodeInstructionKind::MemSet { id } => {
                if stack.len() >= 2 {
                    let target = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    statements.push(PcodeLiftedStatement::TargetedMemberSet {
                        id: *id,
                        target,
                        value,
                    });
                } else {
                    let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                    statements.push(PcodeLiftedStatement::MemberSet { id: *id, value });
                }
            }
            PcodeInstructionKind::MemSetWith { id } => {
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                statements.push(PcodeLiftedStatement::MemberSet { id: *id, value });
            }
            PcodeInstructionKind::ArgsMemSt { id, argc } => {
                let target = pop_member_target(&mut stack);
                let args = pop_args(&mut stack, *argc);
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                if let Some(target) = target {
                    statements.push(PcodeLiftedStatement::TargetedIndexedMemberAssign {
                        id: *id,
                        target,
                        args,
                        value,
                    });
                } else {
                    statements.push(PcodeLiftedStatement::IndexedMemberAssign {
                        id: *id,
                        args,
                        value,
                    });
                }
            }
            PcodeInstructionKind::ArgsMemStWith { id, argc } => {
                let args = pop_args(&mut stack, *argc);
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                statements.push(PcodeLiftedStatement::IndexedMemberAssign {
                    id: *id,
                    args,
                    value,
                });
            }
            PcodeInstructionKind::ArgsMemSet { id, argc } => {
                let target = pop_member_target(&mut stack);
                let args = pop_args(&mut stack, *argc);
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                if let Some(target) = target {
                    statements.push(PcodeLiftedStatement::TargetedIndexedMemberSet {
                        id: *id,
                        target,
                        args,
                        value,
                    });
                } else {
                    statements.push(PcodeLiftedStatement::IndexedMemberSet {
                        id: *id,
                        args,
                        value,
                    });
                }
            }
            PcodeInstructionKind::ArgsMemSetWith { id, argc } => {
                let args = pop_args(&mut stack, *argc);
                let value = stack.pop().unwrap_or(PcodeLiftedExpr::Unknown);
                statements.push(PcodeLiftedStatement::IndexedMemberSet {
                    id: *id,
                    args,
                    value,
                });
            }
            PcodeInstructionKind::ArgsCall { flags, id, argc } => {
                let args = pop_call_args(&mut stack, *argc);
                let args = with_pending_call_args(&mut stack, args);
                statements.push(PcodeLiftedStatement::Call {
                    flags: *flags,
                    id: *id,
                    args,
                });
            }
            PcodeInstructionKind::RaiseEvent { id, argc } => {
                let args = pop_call_args(&mut stack, *argc);
                statements.push(PcodeLiftedStatement::RaiseEvent { id: *id, args });
            }
            PcodeInstructionKind::ArgsMemCall { flags, id, argc } => {
                let target = pop_member_target(&mut stack);
                let args = pop_call_args(&mut stack, *argc);
                let args = with_pending_call_args(&mut stack, args);
                if let Some(target) = target {
                    statements.push(PcodeLiftedStatement::TargetedMemberCall {
                        flags: *flags,
                        id: *id,
                        target,
                        args,
                    });
                } else {
                    statements.push(PcodeLiftedStatement::MemberCall {
                        flags: *flags,
                        id: *id,
                        args,
                    });
                }
            }
            PcodeInstructionKind::ArgsMemCallWith { flags, id, argc } => {
                let args = pop_member_call_args(&mut stack, *argc);
                let args = with_pending_call_args(&mut stack, args);
                statements.push(PcodeLiftedStatement::WithMemberCall {
                    flags: *flags,
                    id: *id,
                    args,
                });
            }
            PcodeInstructionKind::QuoteRem { text, .. }
            | PcodeInstructionKind::VarArgText { text, .. } => {
                flush_stack_remainder(&mut stack, &mut statements);
                statements.push(PcodeLiftedStatement::Comment { text: text.clone() });
            }
            PcodeInstructionKind::LineSentinel { .. } => {
                flush_stack_remainder(&mut stack, &mut statements);
                statements.push(PcodeLiftedStatement::Opcode {
                    name: "LineSentinel",
                });
            }
            PcodeInstructionKind::UnknownData { .. } => {
                flush_stack_remainder(&mut stack, &mut statements);
                statements.push(PcodeLiftedStatement::Unknown {
                    offset: instruction.offset,
                });
            }
        }
    }
    flush_stack_remainder(&mut stack, &mut statements);
    PcodeLiftedLine {
        index: line.index,
        statements,
    }
}
