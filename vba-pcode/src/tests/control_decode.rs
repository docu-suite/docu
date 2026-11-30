use super::*;
use crate::lifter::lift_line;

#[test]
fn vba5_func_defn_consumes_a_dword_and_respects_line_bounds() {
    let compiled = [0x8f, 0x14, 0x78, 0x56, 0x34, 0x12, 0x6c, 0x00];
    let decode = |length| {
        PcodeModule::decode(PcodeModuleInput {
            module_name: "Example",
            module_kind: "procedural",
            stream_name: "Example",
            codepage: Some(1252),
            version: Some(0x5e),
            vba_version: Some(5),
            big_endian: false,
            is_64bit: false,
            line_count: Some(1),
            pcode_start: Some(0),
            lines: &[PcodeLineInput {
                index: 4,
                flags: 0,
                length,
                offset: Some(0),
            }],
            compiled: &compiled,
        })
        .unwrap()
    };
    let module = decode(compiled.len());
    module.validate_decoding().unwrap();
    assert!(matches!(
        module.lines[0].instructions.as_slice(),
        [
            PcodeInstruction {
                offset: 0,
                kind: PcodeInstructionKind::FuncDefn {
                    operand: 0x12345678
                }
            },
            PcodeInstruction {
                offset: 6,
                kind: PcodeInstructionKind::EndSub
            }
        ]
    ));
    for length in 2..6 {
        assert!(matches!(
            decode(length).validate_decoding(),
            Err(PcodeError::UnsupportedInstruction {
                line: 4,
                offset: 0,
                ..
            })
        ));
    }
}

#[test]
fn func_defn_dispatch_uses_the_full_translated_opcode() {
    for (generation, big_endian, bytes) in [
        (5, false, [0x8f, 0x08, 4, 3, 2, 1]),
        (6, false, [0x96, 0x04, 4, 3, 2, 1]),
        (7, true, [0x04, 0x96, 1, 2, 3, 4]),
    ] {
        assert!(matches!(
            decode_known_instruction(&bytes, None, big_endian, Some(generation), false),
            Some((
                PcodeInstructionKind::FuncDefn {
                    operand: 0x01020304
                },
                6
            ))
        ));
    }
    let bytes = [0x96, 0, 4, 3, 2, 1];
    assert!(matches!(
        decode_known_instruction(&bytes, None, false, Some(5), false),
        Some((PcodeInstructionKind::DwordArg { name: "TypeOf", .. }, 6))
    ));
    assert!(
        decode_known_instruction(&[0x96, 1, 4, 3, 2, 1], None, false, Some(7), false).is_none()
    );
}

#[test]
fn decodes_source_confirmed_signed_integer_literals() {
    let compiled = [
        0xac, 0x00, 0xff, 0xff, 0x27, 0x00, 0x78, 0x02, 0xac, 0x00, 0x01, 0x00, 0x27, 0x00, 0x7a,
        0x02,
    ];
    let lines = [
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 8,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 8,
            offset: Some(8),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(121),
        vba_version: Some(6),
        big_endian: false,
        is_64bit: false,
        line_count: Some(2),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("LitDI2 value=-1"));
    assert!(disassembly.contains("LitDI2 value=1"));
    let ir = module.render_lifted_ir();
    assert!(ir.contains("id(0x0278) = -1"));
    assert!(ir.contains("id(0x027a) = 1"));
}

#[test]
fn lifts_conditional_opcode_conditions_from_stack() {
    let compiled = [
        0xac, 0x00, 0x01, 0x00, 0xac, 0x00, 0xff, 0xff, 0x05, 0x00, 0x9c, 0x00,
    ];
    let lines = [PcodeLineInput {
        index: 1,
        flags: 0,
        length: compiled.len(),
        offset: Some(0),
    }];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(121),
        vba_version: Some(6),
        big_endian: false,
        is_64bit: false,
        line_count: Some(1),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let ir = module.render_lifted_ir();
    assert!(ir.contains("If (1 = -1) Then"));
    assert!(!ir.contains("stack_remainder [(1 = -1)]"));

    let structured = [
        0xac, 0x00, 0x01, 0x00, 0xac, 0x00, 0xff, 0xff, 0x05, 0x00, 0x9c, 0x00, // IfBlock
        0xac, 0x00, 0x2a, 0x00, 0x27, 0x00, 0x78, 0x02, // body assignment
        0x6b, 0x00, // EndIfBlock
        0x6f, 0x00, // EndSub
    ];
    let structured_lines = [
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 12,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 8,
            offset: Some(12),
        },
        PcodeLineInput {
            index: 3,
            flags: 0,
            length: 2,
            offset: Some(20),
        },
        PcodeLineInput {
            index: 4,
            flags: 0,
            length: 2,
            offset: Some(22),
        },
    ];
    let structured_module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(121),
        vba_version: Some(6),
        big_endian: false,
        is_64bit: false,
        line_count: Some(4),
        pcode_start: Some(0),
        lines: &structured_lines,
        compiled: &structured,
    })
    .expect("structured module should decode");
    let cfg = structured_module.render_control_flow_summary();
    assert!(cfg.contains("true_fallthrough=Line #2 false_target=Line #3"));
    assert!(cfg.contains("conditional_false -> block 2 (Line #3)"));
    assert!(cfg.contains("fallthrough -> block 1 (Line #2)"));
}

#[test]
fn recovers_else_if_as_previous_if_false_target() {
    let compiled = [
        0xac, 0x00, 0x01, 0x00, 0xac, 0x00, 0xff, 0xff, 0x05, 0x00, 0x9c,
        0x00, // IfBlock (1 = -1)
        0xac, 0x00, 0x2a, 0x00, 0x27, 0x00, 0x78, 0x02, // then assignment
        0xac, 0x00, 0x02, 0x00, 0xac, 0x00, 0x03, 0x00, 0x05, 0x00, 0x65,
        0x00, // ElseIfBlock (2 = 3)
        0xac, 0x00, 0x2b, 0x00, 0x27, 0x00, 0x78, 0x02, // elseif assignment
        0x64, 0x00, // ElseBlock
        0xac, 0x00, 0x2c, 0x00, 0x27, 0x00, 0x78, 0x02, // else assignment
        0x6b, 0x00, // EndIfBlock
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 12,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 8,
            offset: Some(12),
        },
        PcodeLineInput {
            index: 3,
            flags: 0,
            length: 12,
            offset: Some(20),
        },
        PcodeLineInput {
            index: 4,
            flags: 0,
            length: 8,
            offset: Some(32),
        },
        PcodeLineInput {
            index: 5,
            flags: 0,
            length: 2,
            offset: Some(40),
        },
        PcodeLineInput {
            index: 6,
            flags: 0,
            length: 8,
            offset: Some(42),
        },
        PcodeLineInput {
            index: 7,
            flags: 0,
            length: 2,
            offset: Some(50),
        },
        PcodeLineInput {
            index: 8,
            flags: 0,
            length: 2,
            offset: Some(52),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(121),
        vba_version: Some(6),
        big_endian: false,
        is_64bit: false,
        line_count: Some(lines.len()),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let cfg = module.render_control_flow_summary();
    assert!(
        cfg.contains("IfBlock condition=(1 = -1) true_fallthrough=Line #2 false_target=Line #3")
    );
    assert!(
        cfg.contains("ElseIfBlock condition=(2 = 3) true_fallthrough=Line #4 false_target=Line #5")
    );
    assert!(cfg.contains(
            "ElseIfBlock condition=(2 = 3) true_fallthrough=Line #4 false_target=Line #5 target_line=Line #5 skip_line=Line #7"
        ));
    assert!(cfg.contains("ElseBlock skip_target=Line #7"), "{cfg}");
    assert!(cfg.contains("conditional_false -> block 2 (Line #3)"));
    assert!(cfg.contains("conditional_false -> block 4 (Line #5)"));
    assert!(cfg.contains("branch -> block 6 (Line #7)"));
}

#[test]
fn decodes_source_confirmed_wide_integer_literals_and_index_store() {
    let compiled = [
        0xad, 0x00, 0x68, 0x64, 0x0f, 0x00, 0xaf, 0x00, 0xff, 0x00, 0xb0, 0x00, 0x14, 0x00, 0x15,
        0x00, 0x2b, 0x00, 0xaa, 0x03, 0x01, 0x00,
    ];
    let lines = [PcodeLineInput {
        index: 1,
        flags: 0,
        length: compiled.len(),
        offset: Some(0),
    }];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(2),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("LitDI4 value=1008744"));
    assert!(disassembly.contains("LitHI2 value=0x00ff"));
    assert!(disassembly.contains("LitHI4 value=0x00150014"));
    assert!(disassembly.contains("ArgsSt id=0x03aa argc=1"));
    let ir = module.render_lifted_ir();
    assert!(ir.contains("member(0x03aa)(1376276) = 255"));
}

#[test]
fn lifts_numeric_literal_byte_forms() {
    let compiled = [
        0xae, 0x00, 0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x27, 0x00, 0x78, 0x02, 0xb7,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x3f, 0x27, 0x00, 0x7a, 0x02, 0xa9, 0x00,
        0x40, 0xe2, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x27, 0x00, 0x7c, 0x02,
    ];
    let lines = [
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 14,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 14,
            offset: Some(14),
        },
        PcodeLineInput {
            index: 3,
            flags: 0,
            length: 14,
            offset: Some(28),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(3),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("LitDI8 opcode=0x00ae op_type=0x0 data=2a 00 00 00 00 00 00 00"));
    assert!(disassembly.contains("LitR8 opcode=0x00b7 op_type=0x0 data=00 00 00 00 00 00 f8 3f"));
    assert!(disassembly.contains("LitCy opcode=0x00a9 op_type=0x0 data=40 e2 01 00 00 00 00 00"));
    let ir = module.render_lifted_ir();
    assert!(ir.contains("id(0x0278) = 42"));
    assert!(ir.contains("id(0x027a) = 1.5"));
    assert!(ir.contains("id(0x027c) = 12.3456"));
}

#[test]
fn extended_variable_definition_consumes_trailing_word_and_keeps_initializer() {
    let bytes = [0xf2, 0x48, 0x10, 0x12, 0, 0, 0x2b, 0];
    let (kind, length) =
        decode_known_instruction(&bytes, Some(1252), false, Some(7), false).unwrap();
    assert_eq!(length, 8);
    assert!(matches!(
        kind,
        PcodeInstructionKind::ExtendedVarDefn {
            op_type: 0x12,
            value: 0x1210,
            extra: 0x2b
        }
    ));
    assert!(decode_known_instruction(&bytes[..7], Some(1252), false, Some(7), false).is_none());
    let line = lift_line(
        &test_pcode_line(46, vec![PcodeInstructionKind::LitHI2 { value: 1 }, kind]),
        Some(7),
    );
    assert_eq!(
        line.statements,
        vec![PcodeLiftedStatement::VariableDefinition {
            value: 0x1210,
            dimensions: Vec::new(),
            initializer: vec![PcodeLiftedExpr::Integer { value: 1 }],
        }]
    );
}

#[test]
fn decodes_source_confirmed_label_and_set_or_store_forms() {
    let compiled = [
        0xac, 0x00, 0x2a, 0x00, 0x05, 0x01, 0x78, 0x02, 0xff, 0x00, 0x00, 0x01, 0x01, 0x01, 0x02,
        0x01, 0x03, 0x01, 0x04, 0x01, 0x06, 0x01,
    ];
    let lines = [PcodeLineInput {
        index: 1,
        flags: 0,
        length: compiled.len(),
        offset: Some(0),
    }];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(1),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("SetOrSt id=0x0278"));
    assert!(disassembly.contains("LbEndIf opcode=0x00ff"));
    assert!(disassembly.contains("LbMark opcode=0x0100"));
    assert!(disassembly.contains("EndForVariable opcode=0x0101"));
    assert!(disassembly.contains("StartForVariable opcode=0x0102"));
    assert!(disassembly.contains("NewRedim opcode=0x0103"));
    assert!(disassembly.contains("StartWithExpr opcode=0x0104"));
    assert!(disassembly.contains("EndEnum opcode=0x0106"));
    let ir = module.render_lifted_ir();
    assert!(ir.contains("id(0x0278) = 42"));
    assert!(!ir.contains("LbEndIf"));
    assert!(!ir.contains("LbMark"));
    assert!(!ir.contains("EndForVariable"));
    assert!(!ir.contains("StartForVariable"));
    assert!(!ir.contains("StartWithExpr"));
}

#[test]
fn decodes_source_confirmed_statement_and_named_operand_forms() {
    let compiled = [
        0x46, 0x00, 0xff, 0x00, 0xc9, 0x04, 0x78, 0x02, 0xa3, 0x00, 0x7a, 0x02, 0x9a, 0x00, 0x7c,
        0x02, 0xcc, 0x00, 0x7e, 0x02, 0xd4, 0x00, 0x80, 0x02,
    ];
    let lines = [PcodeLineInput {
        index: 1,
        flags: 0,
        length: compiled.len(),
        offset: Some(0),
    }];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(1),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("BoS opcode=0x0046 value=0x00ff"));
    assert!(disassembly.contains("New opcode=0x00c9 op_type=0x1 id=0x0278"));
    assert!(disassembly.contains("Label opcode=0x00a3 id=0x027a"));
    assert!(disassembly.contains("GoTo opcode=0x009a id=0x027c"));
    assert!(disassembly.contains("OnError opcode=0x00cc id=0x027e"));
    assert!(disassembly.contains("ParamNamed opcode=0x00d4 id=0x0280"));
    assert!(!disassembly.contains("db "));
    let ir = module.render_lifted_ir();
    assert!(ir.contains("BoS value=0x00ff"));
    assert!(ir.contains("new unresolved_type(0x0278)"));
    assert!(ir.contains("On Error GoTo id(0x027e)"));
    assert!(ir.contains("named_arg(0x0280: <omitted>)"));
    let cfg = module.render_control_flow_summary();
    assert!(cfg.contains("Label id(0x027a)"));
    assert!(cfg.contains("GoTo target=id(0x027c) fallthrough=<end>"));
    assert!(cfg.contains("OnError target=id(0x027e) fallthrough=<end>"));
}

#[test]
fn lifted_ir_hides_ordinary_begin_statement_markers() {
    let compiled = [0x46, 0x00, 0x00, 0x00, 0x47, 0x00];
    let lines = [PcodeLineInput {
        index: 1,
        flags: 0,
        length: compiled.len(),
        offset: Some(0),
    }];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(1),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("BoS opcode=0x0046 value=0x0000"));
    assert!(disassembly.contains("BoSImplicit opcode=0x0047"));
    let ir = module.render_lifted_ir();
    assert!(!ir.contains("BoS value=0x0000"));
    assert!(!ir.contains("BoSImplicit"));
    assert!(ir.contains("Line #1:\n    <blank>"));
}

#[test]
fn lifted_ir_hides_line_sentinel_markers() {
    let compiled = [
        0xff, 0xff, 0xff, 0xff, 0x78, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
    ];
    let lines = [PcodeLineInput {
        index: 1,
        flags: 0,
        length: compiled.len(),
        offset: Some(0),
    }];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(1),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("LineSentinel ff ff ff ff 78 00"));
    let ir = module.render_lifted_ir();
    assert!(!ir.contains("LineSentinel"));
    assert!(ir.contains("Line #1:\n    <blank>"));
}

#[test]
fn lifted_ir_hides_mechanical_context_markers() {
    let compiled = [0xd1, 0x00, 0x04, 0x01];
    let lines = [PcodeLineInput {
        index: 1,
        flags: 0,
        length: compiled.len(),
        offset: Some(0),
    }];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(1),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("OptionBase opcode=0x00d1"));
    assert!(disassembly.contains("StartWithExpr opcode=0x0104"));
    let ir = module.render_lifted_ir();
    assert!(!ir.contains("OptionBase"));
    assert!(!ir.contains("StartWithExpr"));
    assert!(ir.contains("Line #1:\n    <blank>"));
}

#[test]
fn resolves_control_label_targets_in_cfg_summary() {
    let compiled = [
        0xa3, 0x00, 0x7a, 0x02, // Label id=0x027a
        0x9a, 0x00, 0x7a, 0x02, // GoTo id=0x027a
    ];
    let lines = [
        PcodeLineInput {
            index: 10,
            flags: 0,
            length: 4,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 11,
            flags: 0,
            length: 4,
            offset: Some(4),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(2),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let summary = module.control_flow_summary();
    assert_eq!(summary.procedures.len(), 0);
    assert_eq!(summary.execution_plan.procedures.len(), 0);
    assert_eq!(summary.execution_plan.module_body_blocks, vec![0, 1]);
    assert!(summary.execution_plan.orphan_blocks.is_empty());
    let branch = summary
        .controls
        .iter()
        .flat_map(|line| &line.controls)
        .find(|record| record.kind == PcodeControlKind::Branch)
        .expect("branch record should be present");
    assert_eq!(branch.target_id, Some(0x027a));
    assert_eq!(branch.target_line, Some(10));
    assert_eq!(branch.fallthrough_line, None);
    assert_eq!(summary.blocks.len(), 2);
    assert_eq!(summary.blocks[1].edges.len(), 1);
    assert_eq!(summary.blocks[1].edges[0].kind, PcodeBlockEdgeKind::Branch);
    assert_eq!(summary.blocks[1].edges[0].target_line, Some(10));
    assert_eq!(summary.blocks[1].edges[0].target_block, Some(0));
    assert!(
        module
            .render_control_flow_summary()
            .contains("GoTo target=id(0x027a) fallthrough=<end> target_line=Line #10")
    );
    assert!(
        module
            .render_control_flow_summary()
            .contains("branch -> block 0 (Line #10)")
    );
    assert!(
        module
            .render_control_flow_summary()
            .contains("module_body_blocks: 0, 1")
    );
}

#[test]
fn renders_same_line_conditional_branch_as_true_edge() {
    let compiled = [
        0x96, 0x04, 0x38, 0x00, 0x00, 0x00, // FuncDefn
        0xac, 0x00, 0x01, 0x00, // LitDI2 1
        0x9c, 0x00, // IfBlock
        0x9a, 0x00, 0x7a, 0x02, // GoTo id=0x027a
        0xac, 0x00, 0x02, 0x00, // LitDI2 2
        0x27, 0x00, 0x78, 0x02, // St id=0x0278
        0xa3, 0x00, 0x7a, 0x02, // Label id=0x027a
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 0,
            flags: 0,
            length: 6,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 10,
            offset: Some(6),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 8,
            offset: Some(16),
        },
        PcodeLineInput {
            index: 3,
            flags: 0,
            length: 6,
            offset: Some(24),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(4),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let cfg = module.render_control_flow_summary();
    assert!(
        cfg.contains("conditional_true -> block 3 (Line #3)"),
        "{cfg}"
    );
    assert!(
        cfg.contains("conditional_false -> block 2 (Line #2)"),
        "{cfg}"
    );
    assert!(cfg.contains("fallthrough -> block 2 (Line #2)"), "{cfg}");

    let summary = module.control_flow_summary();
    assert_eq!(summary.execution_plan.procedures.len(), 1);
    let procedure = &summary.execution_plan.procedures[0];
    assert_eq!(procedure.shape, PcodeScheduledProcedureShape::Branching);
    assert_eq!(procedure.metrics.exit_steps, 1);
    assert!(procedure.diagnostics.is_empty());
    let branch_step = procedure
        .scheduled_steps
        .iter()
        .find(|step| {
            step.transitions
                .iter()
                .any(|transition| transition.role == PcodeScheduledTransitionRole::IfTrue)
                && step
                    .transitions
                    .iter()
                    .any(|transition| transition.role == PcodeScheduledTransitionRole::IfFalse)
        })
        .expect("conditional GoTo line should schedule true and false branches");
    assert!(branch_step.transitions.iter().any(|transition| {
        transition.role == PcodeScheduledTransitionRole::IfTrue
            && transition.target_block == Some(3)
    }));
    assert!(branch_step.transitions.iter().any(|transition| {
        transition.role == PcodeScheduledTransitionRole::IfFalse
            && transition.target_block == Some(2)
    }));
}

#[test]
fn recovers_select_case_false_and_body_skip_edges() {
    let compiled = [
        0x96, 0x04, 0x38, 0x00, 0x00, 0x00, // FuncDefn
        0xac, 0x00, 0x01, 0x00, 0xed, 0x00, // SelectCase 1
        0xac, 0x00, 0x01, 0x00, 0x4b, 0x00, 0x54, 0x00, // Case 1
        0xac, 0x00, 0x0a, 0x00, 0x27, 0x00, 0x78, 0x02, // x = 10
        0xac, 0x00, 0x02, 0x00, 0x4b, 0x00, 0x54, 0x00, // Case 2
        0xac, 0x00, 0x14, 0x00, 0x27, 0x00, 0x78, 0x02, // x = 20
        0x6e, 0x00, // EndSelect
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 6,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 6,
            offset: Some(6),
        },
        PcodeLineInput {
            index: 3,
            flags: 0,
            length: 8,
            offset: Some(12),
        },
        PcodeLineInput {
            index: 4,
            flags: 0,
            length: 8,
            offset: Some(20),
        },
        PcodeLineInput {
            index: 5,
            flags: 0,
            length: 8,
            offset: Some(28),
        },
        PcodeLineInput {
            index: 6,
            flags: 0,
            length: 8,
            offset: Some(36),
        },
        PcodeLineInput {
            index: 7,
            flags: 0,
            length: 2,
            offset: Some(44),
        },
        PcodeLineInput {
            index: 8,
            flags: 0,
            length: 2,
            offset: Some(46),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(8),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let cfg = module.render_control_flow_summary();
    assert!(
        cfg.contains("Case 1 false_target=Line #5 fallthrough=Line #4"),
        "{cfg}"
    );
    assert!(
        cfg.contains("Case 2 false_target=Line #7 fallthrough=Line #6"),
        "{cfg}"
    );
    assert!(cfg.contains("CaseBodyDone skip_target=Line #7"), "{cfg}");
    assert!(
        cfg.contains("conditional_false -> block 4 (Line #5)"),
        "{cfg}"
    );
    assert!(cfg.contains("branch -> block 6 (Line #7)"), "{cfg}");

    let summary = module.control_flow_summary();
    assert_eq!(summary.execution_plan.procedures.len(), 1);
    let procedure = &summary.execution_plan.procedures[0];
    assert_eq!(procedure.shape, PcodeScheduledProcedureShape::Branching);
    assert_eq!(procedure.metrics.branch_steps, 2);
    assert_eq!(procedure.metrics.exit_steps, 1);
    assert!(procedure.diagnostics.is_empty());
    assert!(procedure.scheduled_steps.iter().any(|step| {
        step.transitions.iter().any(|transition| {
            transition.role == PcodeScheduledTransitionRole::IfFalse
                && transition.target_block == Some(4)
        })
    }));
}

#[test]
fn keeps_unresolved_resume_edges_visible_in_cfg_summary() {
    let compiled = [
        0x96, 0x04, 0x38, 0x00, 0x00, 0x00, // FuncDefn
        0xe8, 0x00, 0x00, 0x00, // Resume id=0x0000
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 0,
            flags: 0,
            length: 6,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 4,
            offset: Some(6),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 2,
            offset: Some(10),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(lines.len()),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let summary = module.control_flow_summary();
    assert_eq!(summary.blocks.len(), 3);
    assert_eq!(summary.blocks[1].edges.len(), 1);
    assert_eq!(summary.blocks[1].edges[0].kind, PcodeBlockEdgeKind::Branch);
    assert_eq!(summary.blocks[1].edges[0].target_line, None);
    assert_eq!(summary.execution_plan.procedures.len(), 1);
    let procedure = &summary.execution_plan.procedures[0];
    assert_eq!(procedure.shape, PcodeScheduledProcedureShape::Unresolved);
    assert_eq!(procedure.metrics.unresolved_steps, 1);
    assert_eq!(procedure.unresolved_edges.len(), 1);
    assert_eq!(procedure.scheduled_blocks, vec![0, 1]);
    assert_eq!(procedure.scheduled_steps.len(), 2);
    assert_eq!(
        procedure.scheduled_steps[0].kind,
        PcodeScheduledBlockStepKind::Linear
    );
    assert_eq!(
        procedure.scheduled_steps[1].kind,
        PcodeScheduledBlockStepKind::Unresolved
    );
    assert_eq!(procedure.scheduled_steps[1].transitions.len(), 1);
    assert_eq!(
        procedure.scheduled_steps[1].transitions[0].role,
        PcodeScheduledTransitionRole::Unresolved
    );
    assert!(procedure.diagnostics.is_empty());
    assert!(
        module
            .render_control_flow_summary()
            .contains("branch -> unresolved")
    );
    assert!(
        module
            .render_control_flow_summary()
            .contains("shape=unresolved")
    );
    assert!(
        module
            .render_control_flow_summary()
            .contains("runtime=unresolved")
    );
}

#[test]
fn models_resume_next_as_fallthrough_in_cfg_summary() {
    let compiled = [
        0x96, 0x04, 0x38, 0x00, 0x00, 0x00, // FuncDefn
        0xe8, 0x04, 0x00, 0x00, // ResumeNext id=0x0000
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 0,
            flags: 0,
            length: 6,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 4,
            offset: Some(6),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 2,
            offset: Some(10),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(lines.len()),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let cfg = module.render_control_flow_summary();
    assert!(cfg.contains("ResumeNext fallthrough=Line #2"));
    assert!(cfg.contains("fallthrough -> block 2 (Line #2)"));
    assert!(!cfg.contains("branch -> unresolved"));
    let summary = module.control_flow_summary();
    assert_eq!(summary.execution_plan.procedures.len(), 1);
    let procedure = &summary.execution_plan.procedures[0];
    assert_eq!(procedure.shape, PcodeScheduledProcedureShape::StraightLine);
    assert_eq!(procedure.metrics.unresolved_steps, 0);
    assert_eq!(procedure.scheduled_blocks, vec![0, 1, 2]);
    assert_eq!(procedure.scheduled_steps.len(), 3);
    assert_eq!(
        procedure.scheduled_steps[1].kind,
        PcodeScheduledBlockStepKind::Linear
    );
    assert_eq!(procedure.scheduled_steps[1].transitions.len(), 1);
    assert_eq!(
        procedure.scheduled_steps[1].transitions[0].role,
        PcodeScheduledTransitionRole::Next
    );
    assert_eq!(
        procedure.scheduled_steps[1].transitions[0].target_block,
        Some(2)
    );
    assert!(procedure.diagnostics.is_empty());
}

#[test]
fn renders_on_error_zero_id_variants_semantically() {
    let compiled = [
        0x96, 0x04, 0x38, 0x00, 0x00, 0x00, // FuncDefn
        0xcc, 0x04, 0x00, 0x00, // On Error Resume Next
        0xcc, 0x08, 0x00, 0x00, // On Error GoTo 0
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 0,
            flags: 0,
            length: 6,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 4,
            offset: Some(6),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 4,
            offset: Some(10),
        },
        PcodeLineInput {
            index: 3,
            flags: 0,
            length: 2,
            offset: Some(14),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(lines.len()),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let ir = module.render_lifted_ir();
    assert!(ir.contains("On Error Resume Next"));
    assert!(ir.contains("On Error GoTo 0"));
    assert!(!ir.contains("OnError id(0x0000) op_type=0x1"));
    assert!(!ir.contains("OnError id(0x0000) op_type=0x2"));

    let cfg = module.render_control_flow_summary();
    assert!(cfg.contains("OnErrorResumeNext fallthrough=Line #2"));
    assert!(cfg.contains("OnErrorGoTo0 fallthrough=Line #3"));
    let summary = module.control_flow_summary();
    assert_eq!(summary.execution_plan.procedures.len(), 1);
    let procedure = &summary.execution_plan.procedures[0];
    assert_eq!(procedure.shape, PcodeScheduledProcedureShape::StraightLine);
    assert_eq!(procedure.metrics.unresolved_steps, 0);
    assert_eq!(procedure.scheduled_blocks, vec![0, 1, 2, 3]);
    assert_eq!(procedure.scheduled_steps.len(), 4);
    assert_eq!(
        procedure.scheduled_steps[1].transitions[0].role,
        PcodeScheduledTransitionRole::Next
    );
    assert_eq!(
        procedure.scheduled_steps[2].transitions[0].role,
        PcodeScheduledTransitionRole::Next
    );
    assert!(procedure.diagnostics.is_empty());
}

#[test]
fn decodes_on_error_minus_one_and_on_go_branch_targets() {
    let compiled = [
        0x96, 0x04, 0x38, 0x00, 0x00, 0x00, // FuncDefn
        0xcc, 0x40, 0x00, 0x00, // On Error GoTo -1
        0xac, 0x00, 0x02, 0x00, // On selector literal 2
        0xcd, 0x00, 0x04, 0x00, 0x3c, 0x02, 0x3e, 0x02, // On 2 GoSub labels
        0xac, 0x00, 0x01, 0x00, // On selector literal 1
        0xce, 0x00, 0x04, 0x00, 0x3c, 0x02, 0x3e, 0x02, // On 1 GoTo labels
        0xa3, 0x00, 0x3c, 0x02, // Label cleanup
        0xa3, 0x00, 0x3e, 0x02, // Label numbered
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 0,
            flags: 0,
            length: 6,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 4,
            offset: Some(6),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 12,
            offset: Some(10),
        },
        PcodeLineInput {
            index: 3,
            flags: 0,
            length: 12,
            offset: Some(22),
        },
        PcodeLineInput {
            index: 4,
            flags: 0,
            length: 4,
            offset: Some(34),
        },
        PcodeLineInput {
            index: 5,
            flags: 0,
            length: 4,
            offset: Some(38),
        },
        PcodeLineInput {
            index: 6,
            flags: 0,
            length: 2,
            offset: Some(42),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(lines.len()),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");
    let names = PcodeNameMap::new()
        .with_identifier(0x023c, "cleanup")
        .with_identifier(0x023e, "numbered");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("OnGosub opcode=0x00cd operands=[0x0004,0x023c,0x023e]"));
    assert!(disassembly.contains("OnGoto opcode=0x00ce operands=[0x0004,0x023c,0x023e]"));
    assert!(!disassembly.contains("db "));

    let ir = module.render_lifted_ir_with_context(&names);
    assert!(ir.contains("On Error GoTo -1"));
    assert!(ir.contains("On 2 GoSub cleanup, numbered"));
    assert!(ir.contains("On 1 GoTo cleanup, numbered"));
    assert!(!ir.contains("OnError id(0x0000) op_type=0x10"));
    assert!(!ir.contains("unknown 0x"));
    assert!(!ir.contains("stack_remainder [2]"));

    let cfg = module.render_control_flow_summary();
    assert!(cfg.contains("OnErrorGoToMinus1 fallthrough=Line #2"));
    assert!(cfg.contains("OnGosub selector=[2] targets=[0x023c,0x023e]"));
    assert!(cfg.contains("OnGoto selector=[1] targets=[0x023c,0x023e]"));
    assert!(cfg.contains("branch -> block 4 (Line #4)"), "{cfg}");
    assert!(cfg.contains("branch -> block 5 (Line #5)"), "{cfg}");
    assert!(cfg.contains("shape=branching"), "{cfg}");

    let summary = module.control_flow_summary();
    assert_eq!(summary.execution_plan.procedures.len(), 1);
    let procedure = &summary.execution_plan.procedures[0];
    assert_eq!(procedure.shape, PcodeScheduledProcedureShape::Branching);
    assert_eq!(procedure.metrics.multiway_steps, 2);
    assert_eq!(procedure.metrics.unresolved_steps, 0);
    assert!(procedure.diagnostics.is_empty());
    let multiway_steps = procedure
        .scheduled_steps
        .iter()
        .filter(|step| step.kind == PcodeScheduledBlockStepKind::Multiway)
        .collect::<Vec<_>>();
    assert_eq!(multiway_steps.len(), 2);
    assert!(multiway_steps.iter().all(|step| {
        step.transitions
            .iter()
            .any(|transition| transition.role == PcodeScheduledTransitionRole::Branch)
    }));
}

#[test]
fn decodes_stack_fixed_operands_conservatively() {
    let compiled = [
        0xac, 0x00, 0x07, 0x00, // selector-like stack value
        0xf1, 0x00, 0x02, 0x00, 0x34, 0x12, // Stack fixed operands
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 10,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 2,
            offset: Some(10),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(lines.len()),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("Stack opcode=0x00f1 operands=[0x0002,0x1234]"));
    assert!(!disassembly.contains("db "));

    let ir = module.render_lifted_ir();
    assert!(ir.contains("Stack operands=[0x0002,0x1234] stack=[7]"));
    assert!(!ir.contains("stack_remainder [7]"));
}

#[test]
fn decodes_remaining_observed_table_entries_conservatively() {
    let cases: &[(&[u8], &str)] = &[
        (&[0x22, 0x00, 0x34, 0x12], "DictLd opcode=0x0022 id=0x1234"),
        (
            &[0x26, 0x00, 0x34, 0x12, 0x02, 0x00],
            "ArgsDictLd opcode=0x0026 id=0x1234 argc=2",
        ),
        (&[0x29, 0x00, 0x34, 0x12], "DictSt opcode=0x0029 id=0x1234"),
        (
            &[0x2d, 0x00, 0x34, 0x12, 0x02, 0x00],
            "ArgsDictSt opcode=0x002d id=0x1234 argc=2",
        ),
        (
            &[0x31, 0x00, 0x78, 0x56],
            "IndexSet opcode=0x0031 operands=[0x5678]",
        ),
        (
            &[0x36, 0x00, 0x34, 0x12],
            "DictLdWith opcode=0x0036 id=0x1234",
        ),
        (&[0x57, 0x00], "CloseAll opcode=0x0057"),
        (
            &[0x66, 0x00, 0x78, 0x56, 0x34, 0x12],
            "ElseIfTypeBlock opcode=0x0066 value=0x12345678",
        ),
        (
            &[0x76, 0x00, 0x34, 0x12, 0x02, 0x00],
            "ArgsMemRaiseEvent opcode=0x0076 id=0x1234 argc=2",
        ),
        (
            &[0x77, 0x00, 0x34, 0x12, 0x02, 0x00],
            "ArgsMemRaiseEventWith opcode=0x0077 id=0x1234 argc=2",
        ),
        (
            &[0xee, 0x00, 0x78, 0x56, 0x34, 0x12],
            "SelectIs opcode=0x00ee value=0x12345678",
        ),
    ];

    for (bytes, expected) in cases {
        let (kind, len) = decode_known_instruction(bytes, Some(1252), false, Some(7), true)
            .expect("opcode should decode");
        assert_eq!(len, bytes.len());
        let rendered = render_instruction(&PcodeInstruction { offset: 0, kind });
        assert_eq!(rendered, *expected);
    }
}

#[test]
fn recovers_for_next_cfg_edges() {
    let compiled = [
        0xac, 0x00, 0x01, 0x00, // LitDI2 1
        0xac, 0x00, 0x03, 0x00, // LitDI2 3
        0xac, 0x00, 0x01, 0x00, // LitDI2 1
        0x95, 0x00, // ForStep
        0x46, 0x00, 0xff, 0x00, // BoS
        0xca, 0x00, // Next
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 10,
            flags: 0,
            length: 14,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 11,
            flags: 0,
            length: 4,
            offset: Some(14),
        },
        PcodeLineInput {
            index: 12,
            flags: 0,
            length: 2,
            offset: Some(18),
        },
        PcodeLineInput {
            index: 13,
            flags: 0,
            length: 2,
            offset: Some(20),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(4),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let cfg = module.render_control_flow_summary();
    assert!(cfg.contains("ForStep 1, 3, 1 body_fallthrough=Line #11 exit_target=Line #13"));
    assert!(cfg.contains("Next back_target=Line #10 fallthrough=Line #13"));
    assert!(cfg.contains("conditional_false -> block 3 (Line #13)"));
    assert!(cfg.contains("branch -> block 0 (Line #10)"));
}

#[test]
fn recovers_exit_for_cfg_edge() {
    let compiled = [
        0xac, 0x00, 0x01, 0x00, // LitDI2 1
        0xac, 0x00, 0x03, 0x00, // LitDI2 3
        0xac, 0x00, 0x01, 0x00, // LitDI2 1
        0x95, 0x00, // ForStep
        0x79, 0x00, // ExitFor
        0xca, 0x00, // Next
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 10,
            flags: 0,
            length: 14,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 11,
            flags: 0,
            length: 2,
            offset: Some(14),
        },
        PcodeLineInput {
            index: 12,
            flags: 0,
            length: 2,
            offset: Some(16),
        },
        PcodeLineInput {
            index: 13,
            flags: 0,
            length: 2,
            offset: Some(18),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(4),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let cfg = module.render_control_flow_summary();
    assert!(cfg.contains("ExitFor exit_target=Line #13"));
    assert!(cfg.contains("branch -> block 3 (Line #13)"));

    let summary = module.control_flow_summary();
    let exit_for_block = summary
        .blocks
        .iter()
        .find(|block| block.start_line == 11)
        .expect("ExitFor block should be present");
    assert_eq!(exit_for_block.edges.len(), 1);
    assert_eq!(exit_for_block.edges[0].kind, PcodeBlockEdgeKind::Branch);
    assert_eq!(exit_for_block.edges[0].target_block, Some(3));
}

#[test]
fn recovers_while_wend_cfg_edges() {
    let compiled = [
        0xac, 0x00, 0x01, 0x00, // LitDI2 1
        0xac, 0x00, 0x01, 0x00, // LitDI2 1
        0x05, 0x00, // Eq
        0xf7, 0x00, // While
        0xac, 0x00, 0x2a, 0x00, // LitDI2 42
        0x27, 0x00, 0x78, 0x02, // St id(0x0278)
        0xf6, 0x00, // Wend
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 20,
            flags: 0,
            length: 12,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 21,
            flags: 0,
            length: 8,
            offset: Some(12),
        },
        PcodeLineInput {
            index: 22,
            flags: 0,
            length: 2,
            offset: Some(20),
        },
        PcodeLineInput {
            index: 23,
            flags: 0,
            length: 2,
            offset: Some(22),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(4),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let cfg = module.render_control_flow_summary();
    assert!(cfg.contains("While condition=(1 = 1) body_fallthrough=Line #21 exit_target=Line #23"));
    assert!(cfg.contains("Wend back_target=Line #20 fallthrough=Line #23"));
    assert!(cfg.contains("conditional_false -> block 3 (Line #23)"));
    assert!(cfg.contains("branch -> block 0 (Line #20)"));
}

#[test]
fn recovers_do_loop_until_cfg_edges() {
    let compiled = [
        0x5f, 0x00, // Do
        0xac, 0x00, 0x2a, 0x00, // LitDI2 42
        0x27, 0x00, 0x78, 0x02, // St id(0x0278)
        0xac, 0x00, 0x01, 0x00, // LitDI2 1
        0xac, 0x00, 0x01, 0x00, // LitDI2 1
        0x05, 0x00, // Eq
        0xbd, 0x00, // LoopUntil
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 30,
            flags: 0,
            length: 2,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 31,
            flags: 0,
            length: 8,
            offset: Some(2),
        },
        PcodeLineInput {
            index: 32,
            flags: 0,
            length: 12,
            offset: Some(10),
        },
        PcodeLineInput {
            index: 33,
            flags: 0,
            length: 2,
            offset: Some(22),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(4),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let cfg = module.render_control_flow_summary();
    assert!(cfg.contains("LoopUntil condition=(1 = 1) back_target=Line #30 fallthrough=Line #33"));
    assert!(cfg.contains("branch -> block 0 (Line #30)"));
    assert!(cfg.contains("fallthrough -> block 2 (Line #33)"), "{cfg}");
}

#[test]
fn recovers_exit_do_cfg_edge() {
    let compiled = [
        0x5f, 0x00, // Do
        0x78, 0x00, // ExitDo
        0xbc, 0x00, // Loop
        0x6f, 0x00, // EndSub
    ];
    let lines = [
        PcodeLineInput {
            index: 30,
            flags: 0,
            length: 2,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 31,
            flags: 0,
            length: 2,
            offset: Some(2),
        },
        PcodeLineInput {
            index: 32,
            flags: 0,
            length: 2,
            offset: Some(4),
        },
        PcodeLineInput {
            index: 33,
            flags: 0,
            length: 2,
            offset: Some(6),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(4),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let cfg = module.render_control_flow_summary();
    assert!(cfg.contains("ExitDo exit_target=Line #33"));
    assert!(cfg.contains("branch -> block 3 (Line #33)"));

    let summary = module.control_flow_summary();
    let exit_do_block = summary
        .blocks
        .iter()
        .find(|block| block.start_line == 31)
        .expect("ExitDo block should be present");
    assert_eq!(exit_do_block.edges.len(), 1);
    assert_eq!(exit_do_block.edges[0].kind, PcodeBlockEdgeKind::Branch);
    assert_eq!(exit_do_block.edges[0].target_block, Some(3));
}

#[test]
fn resolves_duplicate_label_ids_within_current_procedure() {
    let lines = vec![
        PcodeLiftedLine {
            index: 1,
            statements: vec![PcodeLiftedStatement::ProcedureStart { operand: 0 }],
        },
        PcodeLiftedLine {
            index: 2,
            statements: vec![PcodeLiftedStatement::Marker {
                name: "Label",
                id: Some(0x02da),
                op_type: None,
                value: None,
                operands: Vec::new(),
            }],
        },
        PcodeLiftedLine {
            index: 3,
            statements: vec![PcodeLiftedStatement::ProcedureEnd],
        },
        PcodeLiftedLine {
            index: 10,
            statements: vec![PcodeLiftedStatement::ProcedureStart { operand: 1 }],
        },
        PcodeLiftedLine {
            index: 11,
            statements: vec![PcodeLiftedStatement::Marker {
                name: "OnError",
                id: Some(0x02da),
                op_type: None,
                value: None,
                operands: Vec::new(),
            }],
        },
        PcodeLiftedLine {
            index: 12,
            statements: vec![PcodeLiftedStatement::Marker {
                name: "Label",
                id: Some(0x02da),
                op_type: None,
                value: None,
                operands: Vec::new(),
            }],
        },
        PcodeLiftedLine {
            index: 13,
            statements: vec![PcodeLiftedStatement::ProcedureEnd],
        },
    ];
    let procedures = collect_procedure_ranges(&lines);
    let labels = collect_control_labels(&lines, &procedures);
    let controls = collect_control_lines(&lines, &labels, &procedures);
    let on_error = controls
        .iter()
        .find(|line| line.line == 11)
        .and_then(|line| line.controls.first())
        .expect("OnError control should be present");

    assert_eq!(on_error.target_line, Some(12));
}

#[test]
fn decodes_source_confirmed_special_variant_literals() {
    let compiled = [
        0xb7, 0x00, 0x27, 0x00, 0x78, 0x02, 0xb7, 0x04, 0x27, 0x00, 0x7a, 0x02,
    ];
    let lines = [
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 6,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 6,
            offset: Some(6),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(121),
        vba_version: Some(6),
        big_endian: false,
        is_64bit: false,
        line_count: Some(2),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("LitVarSpecial value=false"));
    assert!(disassembly.contains("LitVarSpecial value=true"));
    let ir = module.render_lifted_ir();
    assert!(ir.contains("id(0x0278) = false"));
    assert!(ir.contains("id(0x027a) = true"));
}

#[test]
fn lifts_vba7_nothing_literal() {
    let compiled = [0xb2, 0x00, 0x27, 0x00, 0x7c, 0x02];
    let lines = [PcodeLineInput {
        index: 1,
        flags: 0,
        length: 6,
        offset: Some(0),
    }];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(1),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("LitNothing opcode=0x00b2"));
    let ir = module.render_lifted_ir();
    assert!(ir.contains("id(0x027c) = nothing"));
}

#[test]
fn lifts_byval_call_argument_modifier_without_flushing_stack() {
    let compiled = [
        0xac, 0x00, 0x0a, 0x00, 0xad, 0x00, 0x00, 0x00, 0x02, 0x00, 0xd2, 0x00, 0xac, 0x00, 0x03,
        0x00, 0x24, 0x00, 0x7c, 0x02, 0x03, 0x00, 0x27, 0x00, 0x7e, 0x02,
    ];
    let lines = [PcodeLineInput {
        index: 1,
        flags: 0,
        length: compiled.len(),
        offset: Some(0),
    }];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(1),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("ParamByVal opcode=0x00d2"));
    let ir = module.render_lifted_ir();
    assert!(ir.contains("byval("));
    assert!(ir.contains("id(0x027e) = id(0x027c)("));
    assert!(!ir.contains("stack_remainder"));
}

#[test]
fn preserves_underflowing_binary_opcode_as_marker() {
    let compiled = [0x00, 0x00];
    let lines = [PcodeLineInput {
        index: 1,
        flags: 0,
        length: compiled.len(),
        offset: Some(0),
    }];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(1),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let ir = module.render_lifted_ir();
    assert!(ir.contains("Imp"));
    assert!(!ir.contains("<unknown> imp <unknown>"));
}

#[test]
fn lifts_label_if_condition_from_stack() {
    let compiled = [0xfd, 0x00, 0x20, 0x00, 0x16, 0x02, 0xf9, 0x00];
    let lines = [PcodeLineInput {
        index: 1,
        flags: 0,
        length: compiled.len(),
        offset: Some(0),
    }];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "ThisDocument",
        module_kind: "document/class",
        stream_name: "ThisDocument",
        codepage: Some(1252),
        version: Some(151),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: false,
        line_count: Some(1),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let ir = module.render_lifted_ir();
    assert!(!ir.contains("LbMark"));
    assert!(ir.contains("#If id(0x0216) Then"));
    assert!(!ir.contains("stack_remainder"));
}

#[test]
fn decodes_source_confirmed_variable_markers() {
    let compiled = [
        0x5d, 0x00, 0xf2, 0x04, 0xa6, 0x00, 0x04, 0x00, 0x0d, 0x00, 0x08, 0x00,
    ];
    let lines = [
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 4,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 8,
            offset: Some(4),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(2),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("Dim opcode=0x005d"));
    assert!(disassembly.contains("Stop opcode=0x00f2 op_type=0x1"));
    assert!(disassembly.contains("LineCont data_len=4 0d 00 08 00"));
    let ir = module.render_lifted_ir();
    assert!(!ir.contains("Dim"));
    assert!(!ir.contains("LineCont"));
    assert!(!ir.contains("LineSentinel"));
}

#[test]
fn decodes_source_confirmed_stack_primitives() {
    let compiled = [
        0xb9, 0x00, 0x0f, 0x00, b'c', b':', b'\\', b'p', b'r', b'o', b'g', b'r', b'a', b'm', b'd',
        b'a', b't', b'a', b'\\', 0x00, 0x20, 0x00, 0x2c, 0x02, 0x0b, 0x00, 0x20, 0x00, 0x6a, 0x02,
        0x0b, 0x00, 0x27, 0x00, 0x5c, 0x02, 0x20, 0x00, 0x78, 0x02, 0xb9, 0x00, 0x01, 0x00, b'&',
        0x00, 0x24, 0x00, 0x7c, 0x02, 0x02, 0x00, 0x27, 0x00, 0x7a, 0x02, 0x12, 0x00, 0x03, 0x00,
        0x21, 0x00, 0x4c, 0x02, 0x11, 0x00, 0x41, 0x40, 0x74, 0x02, 0x02, 0x00, 0x42, 0x40, 0x96,
        0x02, 0x01, 0x00, 0x43, 0x40, 0x16, 0x01, 0x00, 0x00,
    ];
    let lines = [
        PcodeLineInput {
            index: 85,
            flags: 0,
            length: 36,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 95,
            flags: 0,
            length: 20,
            offset: Some(36),
        },
        PcodeLineInput {
            index: 96,
            flags: 0,
            length: 28,
            offset: Some(56),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(151),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(3),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("LitStr text_len=15 \"c:\\\\programdata\\\\\""));
    assert!(disassembly.contains("Ld id=0x022c"));
    assert!(disassembly.contains("Add"));
    assert!(disassembly.contains("St id=0x025c"));
    assert!(disassembly.contains("ArgsLd id=0x027c argc=2"));
    assert!(disassembly.contains("ArgsArray argc=3"));
    assert!(disassembly.contains("MemLd id=0x024c"));
    assert!(disassembly.contains("Concat"));
    assert!(disassembly.contains("ArgsCall flags=0x40 id=0x0274 argc=2"));
    assert!(disassembly.contains("ArgsMemCall flags=0x40 id=0x0296 argc=1"));
    assert!(disassembly.contains("ArgsMemCallWith flags=0x40 id=0x0116 argc=0"));
}

#[test]
fn lifts_member_receivers_separately_from_index_arguments() {
    let compiled = [
        // member(0x0200)(id(0x0100))
        0x20, 0x00, 0x00, 0x01, 0x21, 0x00, 0x00, 0x02, // member(0x0202)(id(0x0102); 7)
        0xac, 0x00, 0x07, 0x00, 0x20, 0x00, 0x02, 0x01, 0x25, 0x00, 0x02, 0x02, 0x01, 0x00,
        // member(0x0204)(id(0x0104); "x") = false
        0xba, 0x00, 0xb9, 0x00, 0x01, 0x00, b'x', 0x00, 0x20, 0x00, 0x04, 0x01, 0x2c, 0x00, 0x04,
        0x02, 0x01, 0x00,
        // member_call flags=0x40 id(0x0208)(id(0x0106); id(0x0206)("run"))
        0xb9, 0x00, 0x03, 0x00, b'r', b'u', b'n', 0x00, 0x24, 0x00, 0x06, 0x02, 0x01, 0x00, 0x20,
        0x00, 0x06, 0x01, 0x42, 0x40, 0x08, 0x02, 0x01, 0x00,
    ];
    let lines = [
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 8,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 14,
            offset: Some(8),
        },
        PcodeLineInput {
            index: 3,
            flags: 0,
            length: 18,
            offset: Some(22),
        },
        PcodeLineInput {
            index: 4,
            flags: 0,
            length: 24,
            offset: Some(40),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(4),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let ir = module.render_lifted_ir();
    assert!(ir.contains("id(0x0100).member(0x0200)"));
    assert!(ir.contains("id(0x0102).member(0x0202)(7)"));
    assert!(ir.contains("id(0x0104).member(0x0204)(\"x\") = false"));
    assert!(ir.contains("id(0x0106).member(0x0208)(id(0x0206)(\"run\"))"));
}

#[test]
fn rejects_pcode_start_past_compiled_stream() {
    let error = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "procedural",
        stream_name: "Module1",
        codepage: None,
        version: None,
        vba_version: None,
        big_endian: false,
        is_64bit: false,
        line_count: None,
        pcode_start: Some(4),
        lines: &[],
        compiled: &[1, 2, 3],
    })
    .expect_err("invalid start should fail");

    assert!(matches!(
        error,
        PcodeError::InvalidStart { start: 4, len: 3 }
    ));
}
