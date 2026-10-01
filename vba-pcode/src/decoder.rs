use encoding_rs::{Encoding, WINDOWS_1252};

use crate::decoder_tables::*;
use crate::{
    PcodeDiagnostic, PcodeInstruction, PcodeInstructionKind, PcodeLine, PcodeLineInput,
    PcodeNumericLiteral, PcodeSpecialLiteral,
};

pub(crate) fn decode_lines(
    compiled: &[u8],
    inputs: &[PcodeLineInput],
    codepage: Option<u16>,
    big_endian: bool,
    vba_version: Option<u8>,
    is_64bit: bool,
    diagnostics: &mut Vec<PcodeDiagnostic>,
) -> Vec<PcodeLine> {
    inputs
        .iter()
        .map(|line| {
            let instructions = match line.offset {
                Some(offset) => {
                    let end = offset.saturating_add(line.length);
                    if end > compiled.len() {
                        diagnostics.push(PcodeDiagnostic {
                            offset: Some(offset),
                            message: format!("line {} extends past compiled stream", line.index),
                        });
                        Vec::new()
                    } else {
                        decode_line_bytes(
                            offset,
                            &compiled[offset..end],
                            codepage,
                            big_endian,
                            vba_version,
                            is_64bit,
                        )
                    }
                }
                None => Vec::new(),
            };
            PcodeLine {
                index: line.index,
                offset: line.offset,
                flags: line.flags,
                length: line.length,
                instructions,
            }
        })
        .collect()
}

pub(crate) fn decode_line_bytes(
    offset: usize,
    bytes: &[u8],
    codepage: Option<u16>,
    big_endian: bool,
    vba_version: Option<u8>,
    is_64bit: bool,
) -> Vec<PcodeInstruction> {
    // special case: Office-generated fixtures plus independent p-code
    // disassembler comparison confirm these compiled VBA p-code forms.
    // sha256: 075069f5d309eeb2b2e65387b6417fd75c7bf8de56e401468146688d82cfb40f
    // sha256: 4a87ee5ecd46a3fab735656b77d0e4fea8d3d72f3a6e0fb791999a2dfe8d59d2
    let mut instructions = Vec::new();
    if is_line_sentinel(bytes) {
        instructions.push(PcodeInstruction {
            offset,
            kind: PcodeInstructionKind::LineSentinel {
                bytes: bytes.to_vec(),
            },
        });
        return instructions;
    }
    let mut cursor = 0usize;
    while cursor < bytes.len() {
        let instruction_offset = offset + cursor;
        let Some((kind, length)) = decode_known_instruction(
            &bytes[cursor..],
            codepage,
            big_endian,
            vba_version,
            is_64bit,
        ) else {
            push_unknown_data(&mut instructions, instruction_offset, &bytes[cursor..]);
            break;
        };
        instructions.push(PcodeInstruction {
            offset: instruction_offset,
            kind,
        });
        cursor += length;
    }
    instructions
}

pub(crate) fn decode_known_instruction(
    bytes: &[u8],
    codepage: Option<u16>,
    big_endian: bool,
    vba_version: Option<u8>,
    is_64bit: bool,
) -> Option<(PcodeInstructionKind, usize)> {
    let raw = bytes.get(..2).map(|bytes| read_u16_code(bytes, big_endian));
    let opcode = raw.map(|raw| translate_opcode(raw & 0x03ff, vba_version, is_64bit));
    let op_type = raw.map(|raw| raw >> 10).unwrap_or(0);
    if bytes.len() >= 6 && bytes[0] == 0x96 {
        let operand = read_u32_code(&bytes[2..6], big_endian);
        return Some((PcodeInstructionKind::FuncDefn { operand }, 6));
    }
    if opcode == Some(0x006f) {
        return Some((PcodeInstructionKind::EndSub, 2));
    }
    if opcode == Some(0x0069) {
        return Some((PcodeInstructionKind::EndFunc, 2));
    }
    if bytes.len() >= 4 && opcode == Some(0x001f) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        return Some((PcodeInstructionKind::LdLhs { id }, 4));
    }
    if bytes.len() >= 4 && opcode == Some(0x0020) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        return Some((PcodeInstructionKind::Ld { id }, 4));
    }
    if bytes.len() >= 4 && opcode == Some(0x0021) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        return Some((PcodeInstructionKind::MemLd { id }, 4));
    }
    if bytes.len() >= 6 && opcode == Some(0x0024) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::ArgsLd { id, argc }, 6));
    }
    if bytes.len() >= 6 && opcode == Some(0x0025) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::ArgsMemLd { id, argc }, 6));
    }
    if bytes.len() >= 6 && opcode == Some(0x002b) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::ArgsSt { id, argc }, 6));
    }
    if bytes.len() >= 4 && opcode == Some(0x0027) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        return Some((PcodeInstructionKind::St { id }, 4));
    }
    if bytes.len() >= 4 && opcode == Some(0x0028) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        return Some((PcodeInstructionKind::MemSt { id }, 4));
    }
    if bytes.len() >= 6 && opcode == Some(0x002c) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::ArgsMemSt { id, argc }, 6));
    }
    if bytes.len() >= 6 && opcode == Some(0x0075) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::RaiseEvent { id, argc }, 6));
    }
    if bytes.len() >= 6 {
        if let Some(name) = opcode.and_then(named_arg_count_opcode_name) {
            let id = read_u16_code(&bytes[2..4], big_endian);
            let argc = read_u16_code(&bytes[4..6], big_endian);
            return Some((
                PcodeInstructionKind::NamedArgCount {
                    opcode: opcode?,
                    op_type,
                    name,
                    id,
                    argc,
                },
                6,
            ));
        }
    }
    if bytes.len() >= 4 && opcode == Some(0x002e) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        return Some((PcodeInstructionKind::Set { id }, 4));
    }
    if bytes.len() >= 4 && opcode == Some(0x0105) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        return Some((PcodeInstructionKind::SetOrSt { id }, 4));
    }
    if bytes.len() >= 4 {
        let raw = read_u16_code(&bytes[0..2], big_endian);
        let opcode = translate_opcode(raw & 0x03ff, vba_version, is_64bit);
        let op_type = raw >> 10;
        if bytes.len() >= 6 {
            if let Some(name) = dword_arg_opcode_name(opcode) {
                // special case: VBA7 extended VarDefn includes a trailing word.
                // Black-box decoder output retains that word as an operand;
                // its meaning is unresolved, so keep it without interpreting it.
                // sha256: 08e387fe6398e4dc400009134edd728981e64a23f9d749a256bec09148b2a831
                if name == "VarDefn" && op_type & 0x10 != 0 {
                    return Some((
                        PcodeInstructionKind::ExtendedVarDefn {
                            op_type,
                            value: read_u32_code(&bytes[2..6], big_endian),
                            extra: read_u16_code(bytes.get(6..8)?, big_endian),
                        },
                        8,
                    ));
                }
                return Some((
                    PcodeInstructionKind::DwordArg {
                        opcode,
                        op_type,
                        name,
                        value: read_u32_code(&bytes[2..6], big_endian),
                    },
                    6,
                ));
            }
        }
        if matches!(opcode, 0x00cd | 0x00ce) && bytes.len() >= 4 {
            let byte_count = read_u16_code(&bytes[2..4], big_endian);
            let label_bytes = usize::from(byte_count);
            if label_bytes % 2 == 0 {
                let instruction_len = 4usize.checked_add(label_bytes)?;
                if instruction_len <= bytes.len() {
                    let mut operands = vec![byte_count];
                    operands.extend((0..(label_bytes / 2)).map(|index| {
                        let start = 4 + index * 2;
                        read_u16_code(&bytes[start..start + 2], big_endian)
                    }));
                    return Some((
                        PcodeInstructionKind::FixedOperands {
                            opcode,
                            op_type,
                            name: if opcode == 0x00cd {
                                "OnGosub"
                            } else {
                                "OnGoto"
                            },
                            operands,
                        },
                        instruction_len,
                    ));
                }
            }
        }
        if let Some((name, operand_count)) = fixed_word_operand_opcode(opcode) {
            let instruction_len = 2 + operand_count * 2;
            if instruction_len <= bytes.len() {
                let operands = (0..operand_count)
                    .map(|index| {
                        let start = 2 + index * 2;
                        read_u16_code(&bytes[start..start + 2], big_endian)
                    })
                    .collect();
                return Some((
                    PcodeInstructionKind::FixedOperands {
                        opcode,
                        op_type,
                        name,
                        operands,
                    },
                    instruction_len,
                ));
            }
        }
        if let Some(name) = simple_u16_opcode_name(opcode) {
            return Some((
                PcodeInstructionKind::SimpleArg {
                    opcode,
                    op_type,
                    name,
                    value: read_u16_code(&bytes[2..4], big_endian),
                },
                4,
            ));
        }
        if let Some(name) = named_opcode_name(opcode) {
            return Some((
                PcodeInstructionKind::Named {
                    opcode,
                    op_type,
                    name,
                    id: read_u16_code(&bytes[2..4], big_endian),
                },
                4,
            ));
        }
    }
    if bytes.len() >= 4 && opcode == Some(0x002f) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        return Some((PcodeInstructionKind::MemSet { id }, 4));
    }
    // special case: source-backed VBA6/32-bit ArgsSet stores the target id and
    // index count after the opcode. Both DataExtractor stores agree with source
    // and black-box decoder output.
    // sha256: dad6325e53197ebc6702c62ef00a90a55a1ce9a9df510c9a06e5750eb63c903f
    if bytes.len() >= 6 && opcode == Some(0x0032) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::ArgsSet { id, argc }, 6));
    }
    if bytes.len() >= 6 && opcode == Some(0x0033) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::ArgsMemSet { id, argc }, 6));
    }
    if bytes.len() >= 4 && opcode == Some(0x0035) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        return Some((PcodeInstructionKind::MemLdWith { id }, 4));
    }
    if bytes.len() >= 6 && opcode == Some(0x0037) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::ArgsMemLdWith { id, argc }, 6));
    }
    if bytes.len() >= 4 && opcode == Some(0x0039) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        return Some((PcodeInstructionKind::MemStWith { id }, 4));
    }
    if bytes.len() >= 6 && opcode == Some(0x003b) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::ArgsMemStWith { id, argc }, 6));
    }
    if bytes.len() >= 4 && opcode == Some(0x003d) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        return Some((PcodeInstructionKind::MemSetWith { id }, 4));
    }
    if bytes.len() >= 6 && opcode == Some(0x003f) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::ArgsMemSetWith { id, argc }, 6));
    }
    if bytes.len() >= 4 && opcode == Some(0x00ac) {
        let value = read_u16_code(&bytes[2..4], big_endian) as i16;
        return Some((PcodeInstructionKind::LitDI2 { value }, 4));
    }
    if bytes.len() >= 6 && opcode == Some(0x00ad) {
        let value = read_u32_code(&bytes[2..6], big_endian) as i32;
        return Some((PcodeInstructionKind::LitDI4 { value }, 6));
    }
    if bytes.len() >= 4 && opcode == Some(0x00af) {
        let value = read_u16_code(&bytes[2..4], big_endian);
        return Some((PcodeInstructionKind::LitHI2 { value }, 4));
    }
    if bytes.len() >= 6 && opcode == Some(0x00b0) {
        let value = read_u32_code(&bytes[2..6], big_endian);
        return Some((PcodeInstructionKind::LitHI4 { value }, 6));
    }
    if bytes.len() >= 2 {
        let raw = read_u16_code(&bytes[0..2], big_endian);
        let opcode = translate_opcode(raw & 0x03ff, vba_version, is_64bit);
        let op_type = raw >> 10;
        if let Some((name, operand_len)) = numeric_literal_opcode(opcode) {
            let instruction_len = 2 + operand_len;
            if instruction_len <= bytes.len() {
                return Some((
                    PcodeInstructionKind::NumericLiteral {
                        opcode,
                        op_type,
                        name,
                        bytes: bytes[2..instruction_len].to_vec(),
                        parsed: parse_numeric_literal(name, &bytes[2..instruction_len], big_endian),
                    },
                    instruction_len,
                ));
            }
        }
    }
    if bytes.len() >= 2 && opcode == Some(0x00ba) {
        let value = match op_type {
            0x00 => PcodeSpecialLiteral::False,
            0x01 => PcodeSpecialLiteral::True,
            0x02 => PcodeSpecialLiteral::Null,
            0x03 => PcodeSpecialLiteral::Empty,
            other => PcodeSpecialLiteral::Unknown(other as u8),
        };
        return Some((PcodeInstructionKind::LitVarSpecial { value }, 2));
    }
    if bytes.len() >= 4 && opcode == Some(0x00a6) {
        let length = read_u16_code(&bytes[2..4], big_endian) as usize;
        let payload_start = 4usize;
        let payload_end = payload_start.saturating_add(length);
        let instruction_len = payload_end + usize::from(length % 2 != 0);
        if instruction_len <= bytes.len() {
            return Some((
                PcodeInstructionKind::LineCont {
                    bytes: bytes[payload_start..payload_end].to_vec(),
                },
                instruction_len,
            ));
        }
    }
    if bytes.len() >= 4 && opcode == Some(0x0012) {
        let argc = read_u16_code(&bytes[2..4], big_endian);
        let maybe_next_opcode = translate_opcode(argc & 0x03ff, vba_version, is_64bit);
        if argc <= 64 && !is_multibyte_opcode_start(maybe_next_opcode) {
            return Some((
                PcodeInstructionKind::ArgsArray {
                    id: 0,
                    argc: Some(argc),
                },
                4,
            ));
        }
    }
    if bytes.len() >= 4 && opcode == Some(0x0044) {
        let id = read_u16_code(&bytes[2..4], big_endian);
        if bytes.len() >= 6 {
            let argc = read_u16_code(&bytes[4..6], big_endian);
            return Some((
                PcodeInstructionKind::ArgsArray {
                    id,
                    argc: Some(argc),
                },
                6,
            ));
        }
        return Some((PcodeInstructionKind::ArgsArray { id, argc: None }, 4));
    }
    if bytes.len() >= 6 && opcode == Some(0x0041) && !big_endian {
        let flags = bytes[1];
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::ArgsCall { flags, id, argc }, 6));
    }
    if bytes.len() >= 6 && opcode == Some(0x0042) && !big_endian {
        let flags = bytes[1];
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::ArgsMemCall { flags, id, argc }, 6));
    }
    if bytes.len() >= 6 && opcode == Some(0x0043) && !big_endian {
        let flags = bytes[1];
        let id = read_u16_code(&bytes[2..4], big_endian);
        let argc = read_u16_code(&bytes[4..6], big_endian);
        return Some((PcodeInstructionKind::ArgsMemCallWith { flags, id, argc }, 6));
    }
    if bytes.len() >= 4 && opcode == Some(0x00b9) {
        let length = read_u16_code(&bytes[2..4], big_endian);
        let text_start = 4usize;
        let text_end = text_start.saturating_add(length as usize);
        let instruction_len = text_end + usize::from(length % 2 != 0);
        if instruction_len <= bytes.len() {
            let text = decode_codepage_text(&bytes[text_start..text_end], codepage);
            return Some((PcodeInstructionKind::LitStr { text }, instruction_len));
        }
    }
    if bytes.len() >= 4 && opcode == Some(0x00b6) {
        let length = read_u16_code(&bytes[2..4], big_endian);
        let text_start = 4usize;
        let text_end = text_start.saturating_add(length as usize);
        let instruction_len = text_end + usize::from(length % 2 != 0);
        if instruction_len <= bytes.len() {
            let text = decode_codepage_text(&bytes[text_start..text_end], codepage);
            return Some((PcodeInstructionKind::LitStrLong { text }, instruction_len));
        }
    }
    if bytes.len() >= 6 && (opcode == Some(0x00e0) || opcode == Some(0x00e3)) {
        let indent = read_u16_code(&bytes[2..4], big_endian);
        let length = read_u16_code(&bytes[4..6], big_endian);
        let text_start = 6usize;
        let text_end = text_start.saturating_add(length as usize);
        let instruction_len = text_end + usize::from(length % 2 != 0);
        if instruction_len <= bytes.len() {
            let text = decode_codepage_text(&bytes[text_start..text_end], codepage);
            return Some((
                PcodeInstructionKind::QuoteRem { indent, text },
                instruction_len,
            ));
        }
    }
    if bytes.len() >= 4 && (opcode == Some(0x00e6) || opcode == Some(0x00e7)) {
        let length = read_u16_code(&bytes[2..4], big_endian);
        let text_start = 4usize;
        let text_end = text_start.saturating_add(length as usize);
        let instruction_len = text_end + usize::from(length % 2 != 0);
        if instruction_len <= bytes.len() {
            let name = if opcode == Some(0x00e6) {
                "Reparse"
            } else {
                "Rem"
            };
            let text = decode_codepage_text(&bytes[text_start..text_end], codepage);
            return Some((
                PcodeInstructionKind::VarArgText { name, text },
                instruction_len,
            ));
        }
    }
    if bytes.len() >= 2 {
        let raw = read_u16_code(&bytes[0..2], big_endian);
        let opcode = translate_opcode(raw & 0x03ff, vba_version, is_64bit);
        let op_type = raw >> 10;
        if let Some(op) = binary_opcode(opcode) {
            return Some((PcodeInstructionKind::BinaryOp { op }, 2));
        }
        if let Some(op) = unary_opcode(opcode) {
            return Some((PcodeInstructionKind::UnaryOp { op }, 2));
        }
        if let Some(name) = simple_opcode_name(opcode) {
            return Some((
                PcodeInstructionKind::Simple {
                    opcode,
                    op_type,
                    name,
                },
                2,
            ));
        }
    }
    None
}

fn parse_numeric_literal(
    name: &str,
    bytes: &[u8],
    big_endian: bool,
) -> Option<PcodeNumericLiteral> {
    match name {
        "LitDI8" if bytes.len() == 8 => Some(PcodeNumericLiteral::Integer {
            value: read_i64_code(bytes, big_endian),
        }),
        "LitHI8" | "LitOI8" if bytes.len() == 8 => {
            let value = read_u64_code(bytes, big_endian);
            Some(match i64::try_from(value) {
                Ok(value) => PcodeNumericLiteral::Integer { value },
                Err(_) => PcodeNumericLiteral::Number {
                    text: value.to_string(),
                },
            })
        }
        "LitOI2" if bytes.len() == 2 => Some(PcodeNumericLiteral::Integer {
            value: i64::from(read_u16_code(bytes, big_endian)),
        }),
        "LitOI4" if bytes.len() == 4 => Some(PcodeNumericLiteral::Integer {
            value: i64::from(read_u32_code(bytes, big_endian)),
        }),
        "LitR4" if bytes.len() == 4 => {
            let value = f32::from_bits(read_u32_code(bytes, big_endian));
            Some(PcodeNumericLiteral::Number {
                text: format_f32(value),
            })
        }
        "LitR8" | "LitDate" if bytes.len() == 8 => {
            let value = f64::from_bits(read_u64_code(bytes, big_endian));
            Some(PcodeNumericLiteral::Number {
                text: format_f64(value),
            })
        }
        "LitCy" if bytes.len() == 8 => {
            let raw = read_i64_code(bytes, big_endian);
            Some(PcodeNumericLiteral::Number {
                text: format_currency(raw),
            })
        }
        _ => None,
    }
}

fn format_f32(value: f32) -> String {
    if value.is_finite() {
        format!("{value:?}")
    } else {
        value.to_string()
    }
}

fn format_f64(value: f64) -> String {
    if value.is_finite() {
        format!("{value:?}")
    } else {
        value.to_string()
    }
}

fn format_currency(raw: i64) -> String {
    let sign = if raw < 0 { "-" } else { "" };
    let absolute = raw.unsigned_abs();
    let major = absolute / 10_000;
    let minor = absolute % 10_000;
    if minor == 0 {
        format!("{sign}{major}")
    } else {
        let mut fraction = format!("{minor:04}");
        while fraction.ends_with('0') {
            fraction.pop();
        }
        format!("{sign}{major}.{fraction}")
    }
}

fn translate_opcode(opcode: u16, vba_version: Option<u8>, is_64bit: bool) -> u16 {
    // The compiled VBA p-code stream is undocumented by [MS-OVBA]. Older VBA
    // versions store raw opcode indexes that must be translated to the VBA7
    // opcode table before mnemonic lookup. Keep this narrow and table-shaped
    // so each future correction is auditable against fixture/sample bytes.
    match vba_version {
        Some(3) => match opcode {
            0..=67 => opcode,
            68..=70 => opcode + 2,
            71..=111 => opcode + 4,
            112..=150 => opcode + 8,
            151..=164 => opcode + 9,
            165..=166 => opcode + 10,
            167..=169 => opcode + 11,
            170..=238 => opcode + 12,
            239 => opcode + 24,
            _ => opcode,
        },
        Some(5) => match opcode {
            0..=68 => opcode,
            69..=71 => opcode + 1,
            72..=112 => opcode + 3,
            113..=151 => opcode + 7,
            152..=165 => opcode + 8,
            166..=167 => opcode + 9,
            168..=170 => opcode + 10,
            171..=252 => opcode + 11,
            _ => opcode,
        },
        Some(6 | 7) if !is_64bit => match opcode {
            0..=173 => opcode,
            174..=175 => opcode + 1,
            176..=178 => opcode + 2,
            179..=260 => opcode + 3,
            _ => opcode,
        },
        _ => opcode,
    }
}

pub(crate) fn is_line_sentinel(bytes: &[u8]) -> bool {
    if matches!(
        bytes,
        [
            0xff, 0xff, 0xff, 0xff, 0x78, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00
        ]
    ) {
        return true;
    }
    if bytes.iter().all(|byte| *byte == 0xff) {
        return true;
    }
    bytes.len() >= 12
        && bytes.starts_with(&[
            0xff, 0xff, 0xff, 0xff, 0x78, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff,
        ])
}

fn read_u16_code(bytes: &[u8], big_endian: bool) -> u16 {
    let bytes: [u8; 2] = bytes.try_into().expect("slice length checked");
    if big_endian {
        u16::from_be_bytes(bytes)
    } else {
        u16::from_le_bytes(bytes)
    }
}

fn read_u32_code(bytes: &[u8], big_endian: bool) -> u32 {
    let bytes: [u8; 4] = bytes.try_into().expect("slice length checked");
    if big_endian {
        u32::from_be_bytes(bytes)
    } else {
        u32::from_le_bytes(bytes)
    }
}

pub(crate) fn read_u16_at(data: &[u8], offset: usize, big_endian: bool) -> Option<u16> {
    let bytes = data.get(offset..offset.checked_add(2)?)?;
    Some(read_u16_code(bytes, big_endian))
}

pub(crate) fn read_u32_at(data: &[u8], offset: usize, big_endian: bool) -> Option<u32> {
    let bytes = data.get(offset..offset.checked_add(4)?)?;
    Some(read_u32_code(bytes, big_endian))
}

fn read_i64_code(bytes: &[u8], big_endian: bool) -> i64 {
    let bytes: [u8; 8] = bytes.try_into().expect("slice length checked");
    if big_endian {
        i64::from_be_bytes(bytes)
    } else {
        i64::from_le_bytes(bytes)
    }
}

fn read_u64_code(bytes: &[u8], big_endian: bool) -> u64 {
    let bytes: [u8; 8] = bytes.try_into().expect("slice length checked");
    if big_endian {
        u64::from_be_bytes(bytes)
    } else {
        u64::from_le_bytes(bytes)
    }
}

fn decode_codepage_text(bytes: &[u8], codepage: Option<u16>) -> String {
    if codepage == Some(65001) {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let encoding = codepage
        .and_then(|codepage| Encoding::for_label(format!("windows-{codepage}").as_bytes()))
        .unwrap_or(WINDOWS_1252);
    let (decoded, _, _) = encoding.decode(bytes);
    decoded.into_owned()
}

fn push_unknown_data(instructions: &mut Vec<PcodeInstruction>, offset: usize, bytes: &[u8]) {
    instructions.extend(
        bytes
            .chunks(16)
            .enumerate()
            .map(|(index, bytes)| PcodeInstruction {
                offset: offset + index * 16,
                kind: PcodeInstructionKind::UnknownData {
                    bytes: bytes.to_vec(),
                },
            }),
    );
}
