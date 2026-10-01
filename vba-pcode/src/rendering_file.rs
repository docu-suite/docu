use crate::model::{PcodeLiftedExpr, PcodeLiftedStatement, PcodeUnaryOp};
use crate::name_map::PcodeNameMap;
use crate::rendering::render_lifted_expr_with_names;

pub(crate) fn render_file_channel_operand(
    channel: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> String {
    if let PcodeLiftedExpr::Unary {
        op: PcodeUnaryOp::Paren,
        expr,
    } = channel
    {
        if matches!(
            expr.as_ref(),
            PcodeLiftedExpr::Id { .. } | PcodeLiftedExpr::Integer { .. }
        ) {
            return render_file_channel_operand(expr, names);
        }
    }

    let rendered = render_lifted_expr_with_names(channel, names);
    if rendered.starts_with('#') {
        rendered
    } else {
        format!("#{rendered}")
    }
}

pub(crate) fn render_record_position_arg(value: &PcodeLiftedExpr, names: &PcodeNameMap) -> String {
    match value {
        PcodeLiftedExpr::DefaultArg => String::new(),
        _ => render_lifted_expr_with_names(value, names),
    }
}

pub(crate) fn render_print_file_statement(
    statements: &[PcodeLiftedStatement],
    start: usize,
    names: &PcodeNameMap,
) -> Option<(String, usize)> {
    if matches!(
        statements.get(start),
        Some(PcodeLiftedStatement::Opcode { name: "Debug" })
    ) {
        let mut consumed = 1usize;
        if matches!(
            statements.get(start + consumed),
            Some(PcodeLiftedStatement::StackOperands {
                name: "PrintObj",
                ..
            })
        ) {
            consumed += 1;
        }
        let (items, item_count) =
            render_print_items(statements, start + consumed, names, PrintItemMode::Debug)?;
        return Some((format!("Debug.Print{items}"), consumed + item_count));
    }

    let PcodeLiftedStatement::StackOperands {
        name: channel_opcode,
        operands,
    } = statements.get(start)?
    else {
        return None;
    };
    let verb = match *channel_opcode {
        "PrintChan" => "Print",
        "WriteChan" => "Write",
        _ => return None,
    };
    let [channel] = operands.as_slice() else {
        return None;
    };

    let mut rendered = format!("{verb} {}", render_file_channel_operand(channel, names));
    let (items, consumed_items) =
        render_print_items(statements, start + 1, names, PrintItemMode::File { verb })?;
    rendered.push_str(&items);
    Some((rendered, 1 + consumed_items))
}

#[derive(Clone, Copy)]
enum PrintItemMode<'a> {
    Debug,
    File { verb: &'a str },
}

fn render_print_items(
    statements: &[PcodeLiftedStatement],
    start: usize,
    names: &PcodeNameMap,
    mode: PrintItemMode<'_>,
) -> Option<(String, usize)> {
    let mut rendered = String::new();
    let mut consumed = 0usize;
    let mut previous_item = None::<&str>;
    while let Some(PcodeLiftedStatement::StackOperands {
        name: item_opcode,
        operands,
    }) = statements.get(start + consumed)
    {
        let [value] = operands.as_slice() else {
            break;
        };
        let is_item = matches!(
            *item_opcode,
            "PrintItemComma" | "PrintItemSemi" | "PrintItemNL"
        );
        if !is_item {
            break;
        }
        if previous_item.is_none() {
            match mode {
                PrintItemMode::Debug => rendered.push(' '),
                PrintItemMode::File { .. } => rendered.push_str(", "),
            }
        } else if matches!(mode, PrintItemMode::File { verb: "Write" })
            || previous_item == Some("PrintItemComma")
        {
            rendered.push_str(", ");
        } else {
            rendered.push_str("; ");
        }
        rendered.push_str(&render_lifted_expr_with_names(value, names));
        consumed += 1;
        let terminates_line = *item_opcode == "PrintItemNL";
        previous_item = Some(item_opcode);
        if terminates_line {
            break;
        }
    }
    (consumed > 0).then_some((rendered, consumed))
}

pub(crate) fn render_open_statement(
    value: u32,
    path: &PcodeLiftedExpr,
    channel: &PcodeLiftedExpr,
    record_length: &PcodeLiftedExpr,
    names: &PcodeNameMap,
) -> String {
    let mut text = format!(
        "Open {} {} As {}",
        render_lifted_expr_with_names(path, names),
        render_open_mode(value),
        render_file_channel_operand(channel, names)
    );
    if !matches!(record_length, PcodeLiftedExpr::DefaultArg) {
        text.push_str(&format!(
            " Len {}",
            render_lifted_expr_with_names(record_length, names)
        ));
    }
    text
}

pub(crate) fn render_open_mode(value: u32) -> String {
    // VBA `Open` operands encode mode, access, and lock in byte/nibble slots.
    // Unknown slots stay visible so malformed p-code is not silently rendered
    // as valid source.
    let mode = value & 0x00ff;
    let access = (value & 0x0f00) >> 8;
    let lock = (value & 0xf000) >> 12;
    let mut parts = vec!["For".to_string()];
    parts.push(
        open_mode_text(mode)
            .map(str::to_string)
            .unwrap_or_else(|| format!("mode=0x{mode:02x}")),
    );
    if let Some(access) = open_access_text(access) {
        parts.push("Access".to_string());
        parts.push(access.to_string());
    }
    if lock != 0 {
        if lock & 0x04 != 0 {
            parts.push("Shared".to_string());
        } else if let Some(lock) = open_lock_text(lock) {
            parts.push("Lock".to_string());
            parts.push(lock.to_string());
        } else {
            parts.push(format!("lock=0x{lock:x}"));
        }
    }
    parts.join(" ")
}

fn open_mode_text(mode: u32) -> Option<&'static str> {
    const MODE_BITS: &[(u32, &str)] = &[
        (0x01, "Input"),
        (0x02, "Output"),
        (0x04, "Random"),
        (0x08, "Append"),
    ];
    MODE_BITS
        .iter()
        .find_map(|(bit, name)| (mode & bit != 0).then_some(*name))
        .or((mode == 0x20).then_some("Binary"))
}

fn open_access_text(access: u32) -> Option<&'static str> {
    match access {
        1 => Some("Read"),
        2 => Some("Write"),
        3 => Some("Read Write"),
        _ => None,
    }
}

fn open_lock_text(lock: u32) -> Option<&'static str> {
    match lock {
        1 => Some("Read Write"),
        2 => Some("Write"),
        3 => Some("Read"),
        _ => None,
    }
}
