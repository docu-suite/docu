use crate::model::{PcodeInstruction, PcodeInstructionKind};
use crate::rendering::{
    escape_text, hex_bytes, render_binary_opcode, render_special_literal, render_unary_opcode,
};

pub(crate) fn render_instruction(instruction: &PcodeInstruction) -> String {
    match &instruction.kind {
        PcodeInstructionKind::FuncDefn { operand } => {
            format!("FuncDefn operand=0x{operand:08x}")
        }
        PcodeInstructionKind::EndSub => "EndSub".to_string(),
        PcodeInstructionKind::EndFunc => "EndFunc".to_string(),
        PcodeInstructionKind::Simple {
            opcode,
            op_type,
            name,
        } => {
            if *op_type == 0 {
                format!("{name} opcode=0x{opcode:04x}")
            } else {
                format!("{name} opcode=0x{opcode:04x} op_type=0x{op_type:x}")
            }
        }
        PcodeInstructionKind::SimpleArg {
            opcode,
            op_type,
            name,
            value,
        } => {
            if *op_type == 0 {
                format!("{name} opcode=0x{opcode:04x} value=0x{value:04x}")
            } else {
                format!("{name} opcode=0x{opcode:04x} op_type=0x{op_type:x} value=0x{value:04x}")
            }
        }
        PcodeInstructionKind::Named {
            opcode,
            op_type,
            name,
            id,
        } => {
            if *op_type == 0 {
                format!("{name} opcode=0x{opcode:04x} id=0x{id:04x}")
            } else {
                format!("{name} opcode=0x{opcode:04x} op_type=0x{op_type:x} id=0x{id:04x}")
            }
        }
        PcodeInstructionKind::NamedArgCount {
            opcode,
            op_type,
            name,
            id,
            argc,
        } => {
            if *op_type == 0 {
                format!("{name} opcode=0x{opcode:04x} id=0x{id:04x} argc={argc}")
            } else {
                format!(
                    "{name} opcode=0x{opcode:04x} op_type=0x{op_type:x} id=0x{id:04x} argc={argc}"
                )
            }
        }
        PcodeInstructionKind::DwordArg {
            opcode,
            op_type,
            name,
            value,
        } => {
            if *op_type == 0 {
                format!("{name} opcode=0x{opcode:04x} value=0x{value:08x}")
            } else {
                format!("{name} opcode=0x{opcode:04x} op_type=0x{op_type:x} value=0x{value:08x}")
            }
        }
        PcodeInstructionKind::FixedOperands {
            opcode,
            op_type,
            name,
            operands,
        } => {
            let operands = operands
                .iter()
                .map(|operand| format!("0x{operand:04x}"))
                .collect::<Vec<_>>()
                .join(",");
            if *op_type == 0 {
                format!("{name} opcode=0x{opcode:04x} operands=[{operands}]")
            } else {
                format!("{name} opcode=0x{opcode:04x} op_type=0x{op_type:x} operands=[{operands}]")
            }
        }
        PcodeInstructionKind::BinaryOp { op } => render_binary_opcode(*op).to_string(),
        PcodeInstructionKind::UnaryOp { op } => render_unary_opcode(*op).to_string(),
        PcodeInstructionKind::LdLhs { id } => format!("LdLHS id=0x{id:04x}"),
        PcodeInstructionKind::Ld { id } => format!("Ld id=0x{id:04x}"),
        PcodeInstructionKind::St { id } => format!("St id=0x{id:04x}"),
        PcodeInstructionKind::ArgsLd { id, argc } => {
            format!("ArgsLd id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::ArgsSt { id, argc } => {
            format!("ArgsSt id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::ExtendedVarDefn {
            op_type,
            value,
            extra,
        } => {
            format!("VarDefn op_type=0x{op_type:x} value=0x{value:08x} extra=0x{extra:04x}")
        }
        PcodeInstructionKind::ArgsSet { id, argc } => {
            format!("ArgsSet id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::ArgsMemLd { id, argc } => {
            format!("ArgsMemLd id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::ArgsMemLdWith { id, argc } => {
            format!("ArgsMemLdWith id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::ArgsMemSt { id, argc } => {
            format!("ArgsMemSt id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::ArgsMemSet { id, argc } => {
            format!("ArgsMemSet id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::ArgsMemStWith { id, argc } => {
            format!("ArgsMemStWith id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::ArgsMemSetWith { id, argc } => {
            format!("ArgsMemSetWith id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::ArgsCall { flags, id, argc } => {
            format!("ArgsCall flags=0x{flags:02x} id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::ArgsMemCall { flags, id, argc } => {
            format!("ArgsMemCall flags=0x{flags:02x} id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::ArgsMemCallWith { flags, id, argc } => {
            format!("ArgsMemCallWith flags=0x{flags:02x} id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::ArgsArray { id, argc } => match (*id, *argc) {
            (0, Some(argc)) => format!("ArgsArray argc={argc}"),
            (_, Some(argc)) => format!("ArgsArray id=0x{id:04x} arg=0x{argc:04x}"),
            (_, None) => format!("ArgsArray id=0x{id:04x}"),
        },
        PcodeInstructionKind::RaiseEvent { id, argc } => {
            format!("RaiseEvent id=0x{id:04x} argc={argc}")
        }
        PcodeInstructionKind::MemLd { id } => format!("MemLd id=0x{id:04x}"),
        PcodeInstructionKind::MemLdWith { id } => format!("MemLdWith id=0x{id:04x}"),
        PcodeInstructionKind::MemSt { id } => format!("MemSt id=0x{id:04x}"),
        PcodeInstructionKind::MemSet { id } => format!("MemSet id=0x{id:04x}"),
        PcodeInstructionKind::MemStWith { id } => format!("MemStWith id=0x{id:04x}"),
        PcodeInstructionKind::MemSetWith { id } => format!("MemSetWith id=0x{id:04x}"),
        PcodeInstructionKind::Set { id } => format!("Set id=0x{id:04x}"),
        PcodeInstructionKind::SetOrSt { id } => format!("SetOrSt id=0x{id:04x}"),
        PcodeInstructionKind::LitDI2 { value } => format!("LitDI2 value={value}"),
        PcodeInstructionKind::LitDI4 { value } => format!("LitDI4 value={value}"),
        PcodeInstructionKind::LitHI2 { value } => format!("LitHI2 value=0x{value:04x}"),
        PcodeInstructionKind::LitHI4 { value } => format!("LitHI4 value=0x{value:08x}"),
        PcodeInstructionKind::NumericLiteral {
            opcode,
            op_type,
            name,
            bytes,
            ..
        } => format!(
            "{name} opcode=0x{opcode:04x} op_type=0x{op_type:x} data={}",
            hex_bytes(bytes)
        ),
        PcodeInstructionKind::LitVarSpecial { value } => {
            format!("LitVarSpecial value={}", render_special_literal(*value))
        }
        PcodeInstructionKind::LineCont { bytes } => {
            format!("LineCont data_len={} {}", bytes.len(), hex_bytes(bytes))
        }
        PcodeInstructionKind::LitStr { text } => {
            format!("LitStr text_len={} \"{}\"", text.len(), escape_text(text))
        }
        PcodeInstructionKind::LitStrLong { text } => {
            format!(
                "LitStrLong text_len={} \"{}\"",
                text.len(),
                escape_text(text)
            )
        }
        PcodeInstructionKind::QuoteRem { indent, text } => {
            format!(
                "QuoteRem indent=0x{indent:04x} text_len={} \"{}\"",
                text.len(),
                escape_text(text)
            )
        }
        PcodeInstructionKind::VarArgText { name, text } => {
            format!("{name} text_len={} \"{}\"", text.len(), escape_text(text))
        }
        PcodeInstructionKind::LineSentinel { bytes } => {
            format!("LineSentinel {}", hex_bytes(bytes))
        }
        PcodeInstructionKind::UnknownData { bytes } => format!("db {}", hex_bytes(bytes)),
    }
}
