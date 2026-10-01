use super::*;

mod array_reset;
mod declarations;
mod flow;
mod indexed_arrays;
mod loops_values;
mod objects;
mod redim;
mod strings_environment;
mod values_native;

fn preview_branch_module(condition: bool, else_command: Option<&str>) -> PcodeModule {
    let mut lines = vec![
        test_pcode_line(0, vec![PcodeInstructionKind::FuncDefn { operand: 0 }]),
        test_pcode_line(
            1,
            vec![
                PcodeInstructionKind::LitVarSpecial {
                    value: if condition {
                        PcodeSpecialLiteral::True
                    } else {
                        PcodeSpecialLiteral::False
                    },
                },
                test_simple_instruction("IfBlock"),
            ],
        ),
        test_pcode_line(
            2,
            vec![
                PcodeInstructionKind::LitStr {
                    text: "calc.exe".to_string(),
                },
                PcodeInstructionKind::ArgsCall {
                    flags: 0x40,
                    id: 0x0232,
                    argc: 1,
                },
            ],
        ),
    ];
    if let Some(command) = else_command {
        lines.push(test_pcode_line(
            3,
            vec![test_simple_instruction("ElseBlock")],
        ));
        lines.push(test_pcode_line(
            4,
            vec![
                PcodeInstructionKind::LitStr {
                    text: command.to_string(),
                },
                PcodeInstructionKind::ArgsCall {
                    flags: 0x40,
                    id: 0x0232,
                    argc: 1,
                },
            ],
        ));
        lines.push(test_pcode_line(
            5,
            vec![test_simple_instruction("EndIfBlock")],
        ));
        lines.push(test_pcode_line(6, vec![PcodeInstructionKind::EndSub]));
    } else {
        lines.push(test_pcode_line(
            3,
            vec![test_simple_instruction("EndIfBlock")],
        ));
        lines.push(test_pcode_line(4, vec![PcodeInstructionKind::EndSub]));
    }
    PcodeModule {
        module_name: "Module1".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "Module1".to_string(),
        version: Some(0x0097),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: false,
        line_count: Some(lines.len()),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext::default(),
        lines,
    }
}

fn preview_else_if_branch_module() -> PcodeModule {
    let lines = vec![
        test_pcode_line(0, vec![PcodeInstructionKind::FuncDefn { operand: 0 }]),
        test_pcode_line(
            1,
            vec![
                PcodeInstructionKind::LitVarSpecial {
                    value: PcodeSpecialLiteral::False,
                },
                test_simple_instruction("IfBlock"),
            ],
        ),
        test_pcode_line(
            2,
            vec![
                PcodeInstructionKind::LitStr {
                    text: "first.exe".to_string(),
                },
                PcodeInstructionKind::ArgsCall {
                    flags: 0x40,
                    id: 0x0232,
                    argc: 1,
                },
            ],
        ),
        test_pcode_line(
            3,
            vec![
                PcodeInstructionKind::LitVarSpecial {
                    value: PcodeSpecialLiteral::True,
                },
                test_simple_instruction("ElseIfBlock"),
            ],
        ),
        test_pcode_line(
            4,
            vec![
                PcodeInstructionKind::LitStr {
                    text: "second.exe".to_string(),
                },
                PcodeInstructionKind::ArgsCall {
                    flags: 0x40,
                    id: 0x0232,
                    argc: 1,
                },
            ],
        ),
        test_pcode_line(5, vec![test_simple_instruction("ElseBlock")]),
        test_pcode_line(
            6,
            vec![
                PcodeInstructionKind::LitStr {
                    text: "third.exe".to_string(),
                },
                PcodeInstructionKind::ArgsCall {
                    flags: 0x40,
                    id: 0x0232,
                    argc: 1,
                },
            ],
        ),
        test_pcode_line(7, vec![test_simple_instruction("EndIfBlock")]),
        test_pcode_line(8, vec![PcodeInstructionKind::EndSub]),
    ];
    PcodeModule {
        module_name: "Module1".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "Module1".to_string(),
        version: Some(0x0097),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: false,
        line_count: Some(lines.len()),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext::default(),
        lines,
    }
}
