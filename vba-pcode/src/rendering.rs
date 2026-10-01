use crate::control_flow::on_go_target_operands;
use crate::model::{PcodeLiftedExpr, PcodeLiftedStatement};
use crate::name_map::PcodeNameMap;
use crate::rendering_control::render_conditional_statement;
pub(crate) use crate::rendering_control::{
    is_hidden_decompiled_marker, is_hidden_lifted_ir_marker, is_redim_implicit_marker_tail,
    render_array_bounds, render_for_control_statement, render_procedure_end_kind,
    render_procedure_kind, render_redim_statement, render_source_like_lifted_statement_with_names,
    should_render_structured_conditional_source_like,
};
pub(crate) use crate::rendering_expr::{
    contextual_named_argument, has_resolved_new_type,
    normalize_pcode_targeted_member_for_rendering, render_binary_opcode, render_builtin_call_name,
    render_dictionary_access_with_names, render_identifier, render_lifted_args,
    render_lifted_args_with_names, render_lifted_binary_op, render_lifted_expr,
    render_lifted_expr_with_names, render_lifted_unary_op, render_member, render_special_literal,
    render_statement_call, render_statement_member_call, render_statement_member_call_with_names,
    render_statement_member_name, render_statement_targeted_member_with_names,
    render_targeted_member_with_names, render_unary_opcode, typeof_type_name,
};
pub(crate) use crate::rendering_file::render_print_file_statement;
use crate::rendering_file::{
    render_file_channel_operand, render_open_statement, render_record_position_arg,
};
pub(crate) use crate::rendering_instruction::render_instruction;
pub(crate) use crate::rendering_marker::{
    pcode_coercion_function, render_lifted_marker, render_source_like_marker,
};
pub(crate) use crate::rendering_trace::{
    pcode_trace_context, pcode_trace_context_name, pcode_trace_statement_status,
    push_rendered_trace_record, push_trace_record,
};

pub(crate) fn render_lifted_statement_with_names(
    statement: &PcodeLiftedStatement,
    names: &PcodeNameMap,
) -> String {
    match statement {
        PcodeLiftedStatement::ProcedureStart { .. } => "procedure_start".to_string(),
        PcodeLiftedStatement::ProcedureEnd => "proc_end".to_string(),
        PcodeLiftedStatement::Assign { target, value, .. } => {
            format!(
                "{} = {}",
                render_identifier(*target, names),
                render_lifted_expr_with_names(value, names)
            )
        }
        PcodeLiftedStatement::Call { flags, id, args } => render_statement_call(
            *flags,
            format!(
                "{}({})",
                render_identifier(*id, names),
                render_lifted_args_with_names(args, names)
            ),
        ),
        PcodeLiftedStatement::MemberCall { flags, id, args } => render_statement_member_call(
            *flags,
            render_statement_member_call_with_names(*flags, *id, args, names),
        ),
        PcodeLiftedStatement::TargetedMemberCall {
            flags,
            id,
            target,
            args,
        } => render_statement_member_call(
            *flags,
            render_statement_targeted_member_with_names(*flags, *id, target, args, names),
        ),
        PcodeLiftedStatement::WithMemberCall { flags, id, args } => render_statement_member_call(
            *flags,
            render_statement_member_call_with_names(*flags, *id, args, names),
        ),
        PcodeLiftedStatement::RaiseEvent { id, args } => {
            format!(
                "RaiseEvent {}({})",
                render_identifier(*id, names),
                render_lifted_args_with_names(args, names)
            )
        }
        PcodeLiftedStatement::MemberAssign { id, value } => {
            format!(
                "{} = {}",
                render_member(*id, names),
                render_lifted_expr_with_names(value, names)
            )
        }
        PcodeLiftedStatement::MemberSet { id, value } => {
            format!(
                "Set {} = {}",
                render_member(*id, names),
                render_lifted_expr_with_names(value, names)
            )
        }
        PcodeLiftedStatement::TargetedMemberAssign { id, target, value } => {
            format!(
                "{} = {}",
                render_targeted_member_with_names(*id, target, &[], names),
                render_lifted_expr_with_names(value, names)
            )
        }
        PcodeLiftedStatement::TargetedMemberSet { id, target, value } => {
            format!(
                "Set {} = {}",
                render_targeted_member_with_names(*id, target, &[], names),
                render_lifted_expr_with_names(value, names)
            )
        }
        PcodeLiftedStatement::IndexedMemberAssign { id, args, value } => {
            format!(
                "{}({}) = {}",
                render_member(*id, names),
                render_lifted_args_with_names(args, names),
                render_lifted_expr_with_names(value, names)
            )
        }
        PcodeLiftedStatement::TargetedIndexedMemberAssign {
            id,
            target,
            args,
            value,
        } => {
            format!(
                "{} = {}",
                render_targeted_member_with_names(*id, target, args, names),
                render_lifted_expr_with_names(value, names)
            )
        }
        PcodeLiftedStatement::DictionaryAssign {
            id,
            target,
            args,
            value,
        } => {
            format!(
                "{} = {}",
                render_dictionary_access_with_names(*id, target, args, names),
                render_lifted_expr_with_names(value, names)
            )
        }
        PcodeLiftedStatement::IndexedSet { id, args, value } => {
            format!(
                "Set {}({}) = {}",
                render_identifier(*id, names),
                args.iter()
                    .map(|arg| render_lifted_expr_with_names(arg, names))
                    .collect::<Vec<_>>()
                    .join(", "),
                render_lifted_expr_with_names(value, names),
            )
        }
        PcodeLiftedStatement::IndexedMemberSet { id, args, value } => {
            format!(
                "Set {}({}) = {}",
                render_member(*id, names),
                render_lifted_args_with_names(args, names),
                render_lifted_expr_with_names(value, names)
            )
        }
        PcodeLiftedStatement::TargetedIndexedMemberSet {
            id,
            target,
            args,
            value,
        } => {
            format!(
                "Set {} = {}",
                render_targeted_member_with_names(*id, target, args, names),
                render_lifted_expr_with_names(value, names)
            )
        }
        PcodeLiftedStatement::Conditional { name, condition } => {
            if should_render_structured_conditional_source_like(name) {
                render_conditional_statement(name, condition, names)
            } else {
                format!("{name} {}", render_lifted_expr_with_names(condition, names))
            }
        }
        PcodeLiftedStatement::StackOperands { name, operands } => {
            if let Some(rendered) = render_special_stack_operands(name, operands, names) {
                return rendered;
            }
            format!("{name} {}", render_lifted_args_with_names(operands, names))
        }
        PcodeLiftedStatement::Opcode { name } => {
            render_source_like_marker(name).unwrap_or(name).to_string()
        }
        PcodeLiftedStatement::Marker {
            name,
            id,
            op_type,
            value,
            operands,
        } => render_lifted_marker(name, *id, *op_type, *value, operands, names),
        PcodeLiftedStatement::VariableDefinition {
            value,
            dimensions,
            initializer,
        } => render_variable_definition_marker(*value, dimensions, initializer, names),
        PcodeLiftedStatement::ValueOperands {
            name,
            value,
            operands,
        } => {
            if let Some(rendered) = render_special_value_operands(name, *value, operands, names) {
                return rendered;
            }
            if operands.is_empty() {
                format!("{name} value=0x{value:04x}")
            } else {
                format!(
                    "{name} value=0x{value:04x} operands=[{}]",
                    render_lifted_args_with_names(operands, names)
                )
            }
        }
        PcodeLiftedStatement::FixedAndStackOperands {
            name,
            op_type,
            fixed_operands,
            stack_operands,
        } => {
            if let Some(rendered) = render_special_fixed_and_stack_operands(
                name,
                *op_type,
                fixed_operands,
                stack_operands,
                names,
            ) {
                return rendered;
            }
            let fixed_operands = fixed_operands
                .iter()
                .map(|operand| format!("0x{operand:04x}"))
                .collect::<Vec<_>>()
                .join(",");
            if stack_operands.is_empty() {
                format!("{name} operands=[{fixed_operands}]")
            } else {
                format!(
                    "{name} operands=[{fixed_operands}] stack=[{}]",
                    render_lifted_args_with_names(stack_operands, names)
                )
            }
        }
        PcodeLiftedStatement::Comment { text } => {
            format!("comment \"{}\"", escape_text(text))
        }
        PcodeLiftedStatement::Unknown { offset } => {
            format!("unknown 0x{offset:08x}")
        }
        PcodeLiftedStatement::StackRemainder { values } => {
            format!(
                "stack_remainder [{}]",
                render_lifted_args_with_names(values, names)
            )
        }
    }
}

pub(crate) fn render_variable_definition_marker(
    value: u32,
    dimensions: &[PcodeLiftedExpr],
    initializer: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> String {
    let mut rendered = format!("VarDefn value=0x{value:04x}");
    if !dimensions.is_empty() {
        rendered.push_str(&format!(
            " dimensions=[{}]",
            render_array_bounds(dimensions, dimensions.len() / 2, names)
        ));
    }
    if !initializer.is_empty() {
        rendered.push_str(" initializer=");
        if initializer.len() == 1 {
            rendered.push_str(&render_lifted_expr_with_names(&initializer[0], names));
        } else {
            rendered.push('[');
            rendered.push_str(&render_lifted_args_with_names(initializer, names));
            rendered.push(']');
        }
    }
    rendered
}

pub(crate) fn render_special_fixed_and_stack_operands(
    name: &str,
    op_type: u16,
    fixed_operands: &[u16],
    stack_operands: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> Option<String> {
    match name {
        "OnGosub" | "OnGoto" => {
            let keyword = if name == "OnGosub" { "GoSub" } else { "GoTo" };
            let selector = render_lifted_args_with_names(stack_operands, names);
            let targets = on_go_target_operands(fixed_operands)
                .iter()
                .map(|operand| render_identifier(*operand, names))
                .collect::<Vec<_>>()
                .join(", ");
            Some(format!("On {selector} {keyword} {targets}"))
        }
        // special case: compiled p-code `Redim` and `RedimAs` records carry the
        // target variable id and dimension count in fixed operands, while the
        // concrete bounds are emitted as stack operands.
        // sha256: 1c7e069b92805296b607b1a1fb8f3312266e03c700870f304e1d3fde40ca561f
        // sha256: 78c255a98003a101fa5ba3f49c50c6922b52ede601edac5db036ab72efc57629
        // sha256: b6841194305eaa993aa2c540f9c4cf13f23358bb7e00fd960d881b0c11ca85ce
        "Redim" | "RedimAs" if fixed_operands.len() >= 2 => Some(render_redim_statement(
            name,
            op_type,
            fixed_operands,
            stack_operands,
            names,
            None,
        )),
        _ => None,
    }
}

pub(crate) fn render_special_stack_operands(
    name: &str,
    operands: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> Option<String> {
    match (name, operands) {
        ("For", [start, end]) => Some(format!(
            "For {} To {}",
            render_lifted_expr_with_names(start, names),
            render_lifted_expr_with_names(end, names)
        )),
        ("ForStep", [start, end, step]) => Some(format!(
            "For {} To {} Step {}",
            render_lifted_expr_with_names(start, names),
            render_lifted_expr_with_names(end, names),
            render_lifted_expr_with_names(step, names)
        )),
        ("SelectCase", [value]) => Some(format!(
            "Select Case {}",
            render_lifted_expr_with_names(value, names)
        )),
        ("With", [value]) => Some(format!(
            "With {}",
            render_lifted_expr_with_names(value, names)
        )),
        ("LineInput", [channel, target]) => Some(format!(
            "Line Input {}, {}",
            render_file_channel_operand(channel, names),
            render_lifted_expr_with_names(target, names)
        )),
        ("LSet" | "RSet", [value, target]) => Some(format!(
            "{name} {}, {}",
            render_lifted_expr_with_names(target, names),
            render_lifted_expr_with_names(value, names)
        )),
        ("Lock" | "Unlock", [channel, start, end]) => Some(format!(
            "{name} {}, {} To {}",
            render_file_channel_operand(channel, names),
            render_lifted_expr_with_names(start, names),
            render_lifted_expr_with_names(end, names)
        )),
        ("GetRec" | "PutRec", [channel, record, value]) => {
            let verb = if name == "GetRec" { "Get" } else { "Put" };
            Some(format!(
                "{verb} {}, {}, {}",
                render_file_channel_operand(channel, names),
                render_record_position_arg(record, names),
                render_lifted_expr_with_names(value, names)
            ))
        }
        _ => None,
    }
}

pub(crate) fn render_end_for_variable_operand(
    operands: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> Option<String> {
    match operands {
        [value] => Some(render_lifted_expr_with_names(value, names)),
        _ => None,
    }
}

pub(crate) fn pcode_for_variable_id(operands: &[PcodeLiftedExpr]) -> Option<u16> {
    match operands {
        [PcodeLiftedExpr::Id { id }] => Some(*id),
        _ => None,
    }
}

pub(crate) fn render_special_value_operands(
    name: &str,
    value: u32,
    operands: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> Option<String> {
    match (name, operands) {
        ("Open", [path, channel, record_length]) => Some(render_open_statement(
            value,
            path,
            channel,
            record_length,
            names,
        )),
        ("Close", [PcodeLiftedExpr::FileChannel { value }])
            if matches!(value.as_ref(), PcodeLiftedExpr::Id { id: 0xffff }) =>
        {
            Some(format!(
                "{}.Close",
                render_lifted_expr_with_names(value, names)
            ))
        }
        ("Close", [channel]) => Some(format!(
            "Close {}",
            render_file_channel_operand(channel, names)
        )),
        ("Erase", [target]) => Some(format!(
            "Erase {}",
            render_lifted_expr_with_names(target, names)
        )),
        ("LbConst", [const_value]) => Some(format!(
            "#Const {} = {}",
            render_identifier(value as u16, names),
            render_lifted_expr_with_names(const_value, names)
        )),
        ("TypeOf", [target]) => Some(format!(
            "TypeOf {} Is {}",
            render_lifted_expr_with_names(target, names),
            typeof_type_name(value)
        )),
        _ => None,
    }
}

pub(crate) fn escape_text(value: &str) -> String {
    value
        .chars()
        .flat_map(|ch| ch.escape_default())
        .collect::<String>()
}

pub(crate) fn render_scalar_number(value: f64) -> String {
    if value.fract() == 0.0 && value.is_finite() {
        format!("{}", value as i64)
    } else {
        value.to_string()
    }
}

pub(crate) fn hex_bytes(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
