use crate::decoder::{decode_line_bytes, decode_lines, is_line_sentinel};
use crate::model::PcodeDeclarationContext;
use crate::{
    PcodeDiagnostic, PcodeError, PcodeInstructionKind, PcodeLine, PcodeModule, PcodeModuleInput,
    Result,
};

impl PcodeModule {
    /// Reject incomplete decoding without relying on rendered warning text.
    pub fn validate_decoding(&self) -> Result<()> {
        for line in &self.lines {
            for instruction in &line.instructions {
                if matches!(instruction.kind, PcodeInstructionKind::UnknownData { .. }) {
                    return Err(PcodeError::UnsupportedInstruction {
                        module: self.module_name.clone(),
                        line: line.index,
                        offset: instruction.offset,
                    });
                }
            }
        }
        if let Some(diagnostic) = self.diagnostics.first() {
            return Err(PcodeError::IncompleteDecoding {
                module: self.module_name.clone(),
                message: diagnostic.message.clone(),
            });
        }
        Ok(())
    }

    pub fn decode(input: PcodeModuleInput<'_>) -> Result<Self> {
        // [MS-OVBA] 1.6: a cache with this version is not executable Office bytecode
        // of a known generation. Keep the extracted bytes, not guessed instructions.
        if input.version == Some(u16::MAX) {
            return Err(PcodeError::IncompleteDecoding {
                module: input.module_name.to_string(),
                message: "_VBA_PROJECT version 0xffff does not identify a P-code instruction set"
                    .into(),
            });
        }
        let start = input.pcode_start.unwrap_or(0);
        if start > input.compiled.len() {
            return Err(PcodeError::InvalidStart {
                start,
                len: input.compiled.len(),
            });
        }
        let body = &input.compiled[start..];
        let mut diagnostics = Vec::new();
        if input.pcode_start.is_none() {
            diagnostics.push(PcodeDiagnostic {
                offset: None,
                message:
                    "p-code body offset is unknown; disassembly starts at compiled stream offset 0"
                        .to_string(),
            });
        }

        let lines = if input.lines.is_empty() {
            if input.line_count != Some(0) || !is_line_sentinel(body) {
                diagnostics.push(PcodeDiagnostic {
                    offset: Some(start),
                    message:
                        "line table entries are unavailable; bytes are emitted as unknown data rows"
                            .to_string(),
                });
            }
            vec![PcodeLine {
                index: 0,
                offset: Some(start),
                flags: 0,
                length: body.len(),
                instructions: decode_line_bytes(
                    start,
                    body,
                    input.codepage,
                    input.big_endian,
                    input.vba_version,
                    input.is_64bit,
                ),
            }]
        } else {
            decode_lines(
                input.compiled,
                input.lines,
                input.codepage,
                input.big_endian,
                input.vba_version,
                input.is_64bit,
                &mut diagnostics,
            )
        };

        if lines.iter().any(|line| {
            line.instructions.iter().any(|instruction| {
                matches!(instruction.kind, PcodeInstructionKind::UnknownData { .. })
            })
        }) {
            diagnostics.push(PcodeDiagnostic {
                offset: Some(start),
                message: "some p-code bytes are not decoded yet".to_string(),
            });
        }

        let declaration_context = if input.vba_version == Some(5) {
            PcodeDeclarationContext::from_excel97(&input).unwrap_or_default()
        } else {
            PcodeDeclarationContext::from_compiled(input.compiled, input.big_endian, input.is_64bit)
        };

        Ok(Self {
            module_name: input.module_name.to_string(),
            module_kind: input.module_kind.to_string(),
            stream_name: input.stream_name.to_string(),
            version: input.version,
            vba_version: input.vba_version,
            big_endian: input.big_endian,
            is_64bit: input.is_64bit,
            line_count: input.line_count,
            pcode_start: input.pcode_start,
            compiled_size: input.compiled.len(),
            body_size: body.len(),
            lines,
            diagnostics,
            declaration_context,
        })
    }
}
