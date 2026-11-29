use super::{PcodeDeclarationContext, PcodeNameMap, pcode_type_name, read_u16_at, read_u32_at};
use crate::{PcodeInstructionKind, PcodeModule, PcodeModuleInput, PcodeOwnedProcedureContext};
use std::collections::BTreeSet;

pub(crate) struct Excel97Procedure {
    pub(crate) context: PcodeOwnedProcedureContext,
    pub(crate) signature: String,
}

impl PcodeDeclarationContext {
    pub(crate) fn from_excel97(input: &PcodeModuleInput<'_>) -> Option<Self> {
        if input.version != Some(0x5e) || input.big_endian || input.is_64bit {
            return None;
        }
        let prefix = input.compiled.get(..input.pcode_start?)?;
        // The length-prefixed header points to both the descriptor table and the line
        // directory. Check their bounds against the known start of the instructions.
        if !prefix.starts_with(&[1, 0x16, 1, 0]) || read_u16_at(prefix, 0x69, false)? != 0x0101 {
            return None;
        }
        let pointers = 0x6fusize.checked_add(read_u32_at(prefix, 0x6b, false)? as usize)?;
        let line_table =
            (read_u32_at(prefix, pointers.checked_add(4)?, false)? as usize).checked_add(0x58)?;
        let block = read_u32_at(prefix, pointers.checked_add(8)?, false)? as usize;
        if block < pointers.checked_add(12)?
            || read_u16_at(prefix, block.checked_add(8)?, false)? != 0x0101
            || read_u32_at(prefix, line_table, false)? != 0x0001_cafe
        {
            return None;
        }
        let count = usize::from(read_u16_at(prefix, line_table.checked_add(4)?, false)?);
        if Some(count) != input.line_count
            || line_table.checked_add(16 + count * 12)? != prefix.len()
        {
            return None;
        }
        let length = read_u32_at(prefix, block.checked_add(10)?, false)? as usize;
        let start = block.checked_add(14)?;
        let end = start.checked_add(length)?;
        if end.checked_add(204)? != line_table {
            return None;
        }
        Some(Self {
            indirect_table: prefix.get(start..end)?.to_vec(),
            ..Self::default()
        })
    }

    fn excel97_procedure(
        &self,
        operand: u32,
        function: bool,
        names: &PcodeNameMap,
    ) -> Option<Excel97Procedure> {
        let table = self.indirect_table.get(operand as usize..)?;
        let flags = read_u16_at(table, 0, false)?;
        // Only ordinary Sub/Function descriptors are verified, not Declare or Property.
        if flags & 0xf000 != 0x1000 || read_u16_at(table, 44, false)? != u16::MAX {
            return None;
        }
        let name = self.table_name((operand as usize).checked_add(2)?, names, false)?;
        let mut arg = read_u32_at(table, 36, false)?;
        let mut seen = BTreeSet::new();
        let mut parameters = Vec::new();
        let mut args = Vec::new();
        while arg != u32::MAX {
            if !seen.insert(arg) || seen.len() > 255 {
                return None;
            }
            let row = self.indirect_table.get(arg as usize..)?;
            if !matches!(read_u16_at(row, 0, false)?, 0x8349 | 0x8369) {
                return None;
            }
            let parameter = self.function_parameter_at(arg as usize, names, false, false)?;
            let qualifier = match read_u16_at(row, 24, false)? {
                0x0180 => "",
                0x0084 => "ByVal ",
                0x0380 => "Optional ",
                _ => return None,
            };
            let mut text = format!("{qualifier}{}", parameter.name);
            if let Some(typ) = &parameter.typ {
                text.push_str(" As ");
                text.push_str(typ);
            }
            args.push(text);
            parameters.push(parameter);
            arg = read_u32_at(row, 20, false)?;
        }
        let kind = if function { "function" } else { "sub" };
        let keyword = if function { "Function" } else { "Sub" };
        let mut signature = format!("{keyword} {name}({})", args.join(", "));
        let result = read_u32_at(table, 40, false)?;
        if function {
            if result >> 16 != 0xffff || result == u32::MAX {
                return None;
            }
            if flags & 0x20 != 0 {
                signature.push_str(" As ");
                signature.push_str(&pcode_type_name(result as u8)?);
            }
        } else if result != u32::MAX {
            return None;
        }
        Some(Excel97Procedure {
            context: PcodeOwnedProcedureContext {
                name,
                kind,
                parameters,
            },
            signature,
        })
    }
}

impl PcodeModule {
    pub(crate) fn excel97_procedures(&self, names: &PcodeNameMap) -> Option<Vec<Excel97Procedure>> {
        if self.vba_version != Some(5) || self.declaration_context.indirect_table.is_empty() {
            return None;
        }
        let mut procedures = Vec::new();
        let mut active = None;
        for instruction in self.lines.iter().flat_map(|line| &line.instructions) {
            match instruction.kind {
                PcodeInstructionKind::FuncDefn { operand } => {
                    if active.replace(operand).is_some() {
                        return None;
                    }
                }
                PcodeInstructionKind::EndFunc | PcodeInstructionKind::EndSub => {
                    let function = matches!(instruction.kind, PcodeInstructionKind::EndFunc);
                    procedures.push(self.declaration_context.excel97_procedure(
                        active.take()?,
                        function,
                        names,
                    )?);
                }
                _ => {}
            }
        }
        active.is_none().then_some(procedures)
    }
}
