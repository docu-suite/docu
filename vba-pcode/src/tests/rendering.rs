use super::*;

const ARBITRARY_UNRESOLVED_PCODE_CALL_ID: u16 = 0x03fe;

#[test]
fn decodes_unknown_data_rows_when_line_table_is_missing() {
    let compiled = (0u8..40).collect::<Vec<_>>();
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
        pcode_start: Some(8),
        lines: &[],
        compiled: &compiled,
    })
    .expect("module should decode");

    assert_eq!(module.body_size, 32);
    assert_eq!(module.lines[0].instructions.len(), 2);
    assert!(module.render_disassembly().contains("0x00000008: db 08 09"));
}

#[test]
fn decodes_fixture_confirmed_line_instructions() {
    let compiled = [
        0x96, 0x04, 0x38, 0x00, 0x00, 0x00, 0x6f, 0x00, 0xe0, 0x00, 0x00, 0x00, 0x08, 0x00, b' ',
        b'a', b' ', b'M', b'a', b'c', b'r', b'o',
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
            length: 2,
            offset: Some(6),
        },
        PcodeLineInput {
            index: 2,
            flags: 0,
            length: 14,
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
        line_count: Some(3),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("module should decode");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("FuncDefn operand=0x00000038"));
    assert!(disassembly.contains("EndSub"));
    assert!(disassembly.contains("QuoteRem indent=0x0000 text_len=8 \" a Macro\""));
    let trace = module.render_decompiled_trace_with_procedure_names(&[PcodeProcedureName {
        name: "Auto_Open",
        kind: "sub",
    }]);
    assert!(trace.contains("PCODE:Module1:Auto_Open:0"));
    assert!(trace.contains("Sub Auto_Open"));
    assert!(trace.contains("PCODE:Module1:Auto_Open:1"));
    let summary = module.control_flow_summary();
    assert_eq!(summary.procedures.len(), 1);
    assert_eq!(summary.procedures[0].entry_block, Some(0));
    assert_eq!(summary.execution_plan.procedures.len(), 1);
    assert_eq!(summary.execution_plan.procedures[0].entry_block, Some(0));
    assert_eq!(
        summary.execution_plan.procedures[0].reachable_blocks,
        vec![0, 1]
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_blocks,
        vec![0, 1]
    );
    assert_eq!(
        summary.execution_plan.procedures[0].shape,
        PcodeScheduledProcedureShape::StraightLine
    );
    assert!(summary.execution_plan.procedures[0].diagnostics.is_empty());
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_edges.len(),
        1
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_edges[0].source_block,
        0
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_edges[0].target_block,
        1
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_edges[0].kind,
        PcodeBlockEdgeKind::Fallthrough
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps.len(),
        2
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[0].block,
        0
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[0].kind,
        PcodeScheduledBlockStepKind::Linear
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[0].successors[0].target_block,
        1
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[0].successors[0].kind,
        PcodeBlockEdgeKind::Fallthrough
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[0]
            .transitions
            .len(),
        1
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[0].transitions[0].role,
        PcodeScheduledTransitionRole::Next
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[0].transitions[0].target_block,
        Some(1)
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[0]
            .decision
            .fallthrough,
        Some(1)
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[0]
            .decision
            .if_true,
        None
    );
    assert!(
        summary.execution_plan.procedures[0].scheduled_steps[0]
            .decision
            .backedges
            .is_empty()
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[1].block,
        1
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[1].kind,
        PcodeScheduledBlockStepKind::Exit
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[1].exits,
        1
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[1]
            .decision
            .fallthrough,
        None
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[1]
            .transitions
            .len(),
        1
    );
    assert_eq!(
        summary.execution_plan.procedures[0].scheduled_steps[1].transitions[0].role,
        PcodeScheduledTransitionRole::Exit
    );
    assert_eq!(summary.execution_plan.procedures[0].metrics.linear_steps, 1);
    assert_eq!(summary.execution_plan.procedures[0].metrics.exit_steps, 1);
    assert_eq!(
        summary.execution_plan.procedures[0]
            .metrics
            .real_conditional_steps,
        0
    );
    assert_eq!(
        summary.execution_plan.procedures[0].metrics.backedge_steps,
        0
    );
    assert_eq!(
        summary.execution_plan.procedures[0]
            .metrics
            .backedge_targets,
        0
    );
    assert_eq!(
        summary.execution_plan.procedures[0]
            .metrics
            .degenerate_conditionals,
        0
    );
    assert_eq!(summary.execution_plan.procedures[0].exit_blocks, vec![1]);
    assert_eq!(summary.execution_plan.interstitial_blocks, vec![2]);
    assert!(summary.execution_plan.orphan_blocks.is_empty());
}

#[test]
fn decodes_source_confirmed_string_and_rem_prefixes() {
    let compiled = [
        0xb9, 0x00, 0x03, 0x00, b'f', b'o', b'o', 0x00, 0x27, 0x00, 0x2c, 0x02, 0xe3, 0x00, 0x1c,
        0x00, 0x04, 0x00, b'n', b'o', b't', b'e',
    ];
    let lines = [
        PcodeLineInput {
            index: 0,
            flags: 0,
            length: 12,
            offset: Some(0),
        },
        PcodeLineInput {
            index: 1,
            flags: 0,
            length: 10,
            offset: Some(12),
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
    assert!(disassembly.contains("LitStr text_len=3 \"foo\""));
    assert!(disassembly.contains("St id=0x022c"));
    assert!(disassembly.contains("QuoteRem indent=0x001c text_len=4 \"note\""));
}

#[test]
fn decodes_source_confirmed_long_string_prefix() {
    let compiled = [
        0xb6, 0x00, 0x10, 0x00, b'a', b'b', b'c', b'd', b'e', b'f', b'g', b'h', b'i', b'j', b'k',
        b'l', b'm', b'n', b'o', b'p', 0x27, 0x00, 0x78, 0x02,
    ];
    let lines = [PcodeLineInput {
        index: 9,
        flags: 0,
        length: compiled.len(),
        offset: Some(0),
    }];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "ThisDocument",
        module_kind: "document/class",
        stream_name: "ThisDocument",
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

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("LitStr text_len=16 \"abcdefghijklmnop\""));
    assert!(disassembly.contains("St id=0x0278"));
    let ir = module.render_lifted_ir();
    assert!(ir.contains("id(0x0278) = \"abcdefghijklmnop\""));
    let strings = module
        .string_state_summary()
        .expect("stored long string should be summarized");
    assert_eq!(strings.variables.len(), 1);
    assert_eq!(strings.variables[0].id_hex, "0x0278");
    assert_eq!(strings.variables[0].byte_length, 16);
    let ids = module
        .id_references()
        .expect("store id should be summarized");
    assert_eq!(ids.ids.len(), 1);
    assert_eq!(ids.ids[0].id_hex, "0x0278");
    assert_eq!(ids.ids[0].roles[0].role, "store");
    assert_eq!(ids.ids[0].roles[0].first_line, 9);
}

#[test]
fn decompiled_trace_can_render_explicit_name_bindings() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0278, "payload")
        .with_named_argument(0x02e3, "prompt");
    let assignment = PcodeLiftedStatement::Assign {
        assignment: PcodeAssignmentKind::St,
        target: 0x0278,
        value: PcodeLiftedExpr::String {
            text: "abcdefghijklmnop".to_string(),
        },
    };
    let named_arg = PcodeLiftedExpr::NamedArg {
        id: 0x02e3,
        value: Box::new(PcodeLiftedExpr::Id { id: 0x0278 }),
    };

    assert_eq!(
        render_lifted_statement_with_names(&assignment, &names),
        "payload = \"abcdefghijklmnop\""
    );
    assert_eq!(
        render_lifted_expr_with_names(&named_arg, &names),
        "prompt: payload"
    );
    assert_eq!(
        render_lifted_expr_with_names(&PcodeLiftedExpr::Id { id: 0x9999 }, &names),
        "id(0x9999)"
    );
}

#[test]
fn decompiled_trace_hides_common_call_flags() {
    let names = PcodeNameMap::new().with_identifier(0x0200, "RunPayload");
    let normal_call = PcodeLiftedStatement::Call {
        flags: 0x40,
        id: 0x0200,
        args: vec![PcodeLiftedExpr::String {
            text: "calc".to_string(),
        }],
    };
    let direct_call = PcodeLiftedStatement::Call {
        flags: 0x00,
        id: 0x0200,
        args: Vec::new(),
    };
    let unusual_call = PcodeLiftedStatement::Call {
        flags: 0x50,
        id: 0x0200,
        args: Vec::new(),
    };

    assert_eq!(
        render_lifted_statement_with_names(&normal_call, &names),
        "RunPayload(\"calc\")"
    );
    assert_eq!(
        render_lifted_statement_with_names(&direct_call, &names),
        "RunPayload()"
    );
    assert_eq!(
        render_lifted_statement_with_names(&unusual_call, &names),
        "call flags=0x50 RunPayload()"
    );
}

#[test]
fn decompiled_trace_renders_bang_member_call_flags() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0230, "wscript")
        .with_identifier(0x0238, "payload")
        .with_member(0x0242, "Run");
    let call = PcodeLiftedStatement::TargetedMemberCall {
        flags: 0x50,
        id: 0x0242,
        target: PcodeLiftedExpr::Id { id: 0x0230 },
        args: vec![
            PcodeLiftedExpr::Id { id: 0x0238 },
            PcodeLiftedExpr::Integer { value: 9861 },
        ],
    };

    assert_eq!(
        render_lifted_statement_with_names(&call, &names),
        "wscript.Run!(payload, 9861)"
    );
}

#[test]
fn decompiled_trace_renders_observed_internal_vba_names() {
    let names = PcodeNameMap::from_project_identifiers(&[], Some(6), false);
    let call = PcodeLiftedExpr::Call {
        id: 0x00fa,
        args: vec![
            PcodeLiftedExpr::Id { id: 0x0278 },
            PcodeLiftedExpr::Integer { value: 1 },
            PcodeLiftedExpr::Integer { value: 1 },
        ],
    };
    let member_call = PcodeLiftedExpr::TargetedMemberCall {
        id: 0x0148,
        target: Box::new(PcodeLiftedExpr::Id { id: 0x027a }),
        args: Vec::new(),
    };

    assert_eq!(
        render_lifted_expr_with_names(&call, &names),
        "Mid(id(0x0278), 1, 1)"
    );
    assert_eq!(
        render_lifted_expr_with_names(&member_call, &names),
        "id(0x027a).Select"
    );
    assert_eq!(
        render_lifted_expr_with_names(&PcodeLiftedExpr::Id { id: 0xffff }, &names),
        "Me"
    );
}

#[test]
fn internal_names_cover_public_builtin_id_forms() {
    let names = PcodeNameMap::from_project_identifiers(&[], Some(7), false);
    let space_call = PcodeLiftedExpr::Call {
        id: 0x015c,
        args: vec![
            PcodeLiftedExpr::Integer { value: 20 },
            PcodeLiftedExpr::String {
                text: " ".to_string(),
            },
        ],
    };

    assert_eq!(
        render_lifted_expr_with_names(&space_call, &names),
        "Space(20, \" \")"
    );
}

#[test]
fn internal_names_include_the_second_withevents_slot() {
    let names = PcodeNameMap::from_project_identifiers(&[], Some(6), false);
    let member_call = PcodeLiftedStatement::WithMemberCall {
        flags: 0x40,
        id: 0x0186,
        args: vec![PcodeLiftedExpr::Id { id: 0x022e }],
    };
    let standalone_call = PcodeLiftedExpr::Call {
        id: 0x0186,
        args: Vec::new(),
    };
    let xor_call = PcodeLiftedExpr::Call {
        id: 0x0188,
        args: Vec::new(),
    };
    let xor_expr = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Xor,
        left: Box::new(PcodeLiftedExpr::Integer { value: 1 }),
        right: Box::new(PcodeLiftedExpr::Integer { value: 2 }),
    };

    assert_eq!(names.identifier(0x0182), Some("With"));
    assert_eq!(names.identifier(0x0184), Some("WithEvents"));
    assert_eq!(names.identifier(0x0186), Some("Write"));
    assert_eq!(names.identifier(0x0188), Some("Xor"));
    assert_eq!(names.member(0x0186), Some("Write"));

    assert_eq!(
        render_lifted_statement_with_names(&member_call, &names),
        "Write(id(0x022e))"
    );
    assert_eq!(
        render_lifted_expr_with_names(&standalone_call, &names),
        "Write()"
    );
    assert_eq!(render_lifted_expr_with_names(&xor_call, &names), "Xor()");
    assert_eq!(
        render_lifted_expr_with_names(&xor_expr, &names),
        "(1 xor 2)"
    );
}

#[test]
fn named_arguments_use_member_context_when_id_is_ambiguous() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0202, "Replace")
        .with_member(0x0200, "Add")
        .with_named_argument(0x0044, "vbTextCompare");
    let name_arg = PcodeLiftedExpr::NamedArg {
        id: 0x0106,
        value: Box::new(PcodeLiftedExpr::String {
            text: "Macro1".to_string(),
        }),
    };
    let type_arg = PcodeLiftedExpr::NamedArg {
        id: 0x016c,
        value: Box::new(PcodeLiftedExpr::Id { id: 0x0220 }),
    };
    let standalone = PcodeLiftedExpr::NamedArg {
        id: 0x016c,
        value: Box::new(PcodeLiftedExpr::Id { id: 0x0220 }),
    };
    let compare_arg = PcodeLiftedExpr::NamedArg {
        id: 0x0044,
        value: Box::new(PcodeLiftedExpr::Id { id: 0x0222 }),
    };

    assert_eq!(
        render_lifted_expr_with_names(
            &PcodeLiftedExpr::MemberCall {
                id: 0x0200,
                args: vec![name_arg, type_arg],
            },
            &names,
        ),
        "Add(Name: \"Macro1\", Type: id(0x0220))"
    );
    assert_eq!(
        render_lifted_expr_with_names(&standalone, &names),
        "named_arg(0x016c: id(0x0220))"
    );
    assert_eq!(
        render_lifted_expr_with_names(
            &PcodeLiftedExpr::Call {
                id: 0x0202,
                args: vec![compare_arg],
            },
            &names,
        ),
        "Replace(compare: id(0x0222))"
    );
}

#[test]
fn pcode_normalizes_excel_getsaveasfilename_alias() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "Application")
        .with_identifier(0x0202, "Save_Filter")
        .with_identifier(0x0204, "Save_Title")
        .with_member(0x0206, "FileNm")
        .with_named_argument(0x03ee, "GetSaveAsFilename")
        .with_named_argument(0x03f0, "FileFilter");
    let expr = PcodeLiftedExpr::TargetedMemberCall {
        id: 0x0206,
        target: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
        args: vec![
            PcodeLiftedExpr::NamedArg {
                id: 0x03ee,
                value: Box::new(PcodeLiftedExpr::Id { id: 0x0202 }),
            },
            PcodeLiftedExpr::NamedArg {
                id: 0x03f0,
                value: Box::new(PcodeLiftedExpr::Id { id: 0x0204 }),
            },
        ],
    };

    let expected = "Application.GetSaveAsFilename(FileFilter: Save_Filter, Title: Save_Title)";
    assert_eq!(render_lifted_expr_with_names(&expr, &names), expected);
    assert_eq!(
        render_pcode_preview_expr(
            &expr,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        expected
    );
}

#[test]
fn decompiled_trace_renders_member_chains_like_vba_receivers() {
    let names = PcodeNameMap::from_project_identifiers(&[], Some(6), false)
        .with_member(0x0100, "MultiPage1")
        .with_member(0x0102, "Pages")
        .with_member(0x0104, "Count")
        .with_member(0x0106, "Content")
        .with_member(0x0108, "Text");

    let count = PcodeLiftedExpr::MemberAccess {
        id: 0x0104,
        target: Box::new(PcodeLiftedExpr::TargetedMemberCall {
            id: 0x0102,
            target: Box::new(PcodeLiftedExpr::MemberAccess {
                id: 0x0100,
                target: Box::new(PcodeLiftedExpr::Id { id: 0xffff }),
            }),
            args: vec![PcodeLiftedExpr::Id { id: 0x0200 }],
        }),
    };
    let text = PcodeLiftedExpr::MemberAccess {
        id: 0x0108,
        target: Box::new(PcodeLiftedExpr::MemberAccess {
            id: 0x0106,
            target: Box::new(PcodeLiftedExpr::Id { id: 0xffff }),
        }),
    };

    assert_eq!(
        render_lifted_expr_with_names(&count, &names),
        "Me.MultiPage1.Pages(id(0x0200)).Count"
    );
    assert_eq!(
        render_lifted_expr_with_names(&text, &names),
        "Me.Content.Text"
    );
}

#[test]
fn decompiled_trace_renders_current_object_close_as_method() {
    let names = PcodeNameMap::from_project_identifiers(&[], Some(6), false);
    let statement = PcodeLiftedStatement::ValueOperands {
        name: "Close",
        value: 1,
        operands: vec![PcodeLiftedExpr::FileChannel {
            value: Box::new(PcodeLiftedExpr::Id { id: 0xffff }),
        }],
    };

    assert_eq!(
        render_lifted_statement_with_names(&statement, &names),
        "Me.Close"
    );
}

#[test]
fn decompiled_trace_hides_mechanical_markers() {
    for name in [
        "BoS",
        "BoSImplicit",
        "BoL",
        "LbMark",
        "LineCont",
        "LineSentinel",
        "CaseDone",
        "StartForVariable",
        "EndForVariable",
        "StartWithExpr",
    ] {
        assert!(is_hidden_decompiled_marker(name), "{name} should be hidden");
    }
    assert!(!is_hidden_decompiled_marker("For"));
    assert!(!is_hidden_decompiled_marker("Next"));
    assert!(!is_hidden_decompiled_marker("ElseBlock"));
    assert!(!is_hidden_decompiled_marker("EndIfBlock"));
    assert!(!is_hidden_decompiled_marker("LbElse"));
    assert!(!is_hidden_decompiled_marker("LbEndIf"));
}

#[test]
fn decompiled_trace_renders_file_open_and_close_statements() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "Kilerd")
        .with_identifier(0x0202, "Nedciok");
    let open = PcodeLiftedStatement::ValueOperands {
        name: "Open",
        value: 0x1020,
        operands: vec![
            PcodeLiftedExpr::Id { id: 0x0200 },
            PcodeLiftedExpr::FileChannel {
                value: Box::new(PcodeLiftedExpr::Id { id: 0x0202 }),
            },
            PcodeLiftedExpr::DefaultArg,
        ],
    };
    let close = PcodeLiftedStatement::ValueOperands {
        name: "Close",
        value: 1,
        operands: vec![PcodeLiftedExpr::FileChannel {
            value: Box::new(PcodeLiftedExpr::Id { id: 0x0202 }),
        }],
    };

    assert_eq!(
        render_lifted_statement_with_names(&open, &names),
        "Open Kilerd For Binary Lock Read Write As #Nedciok"
    );
    assert_eq!(
        render_lifted_statement_with_names(&close, &names),
        "Close #Nedciok"
    );
    let numeric_open = PcodeLiftedStatement::ValueOperands {
        name: "Open",
        value: 0x0002,
        operands: vec![
            PcodeLiftedExpr::String {
                text: "c:\\nec.reg".to_string(),
            },
            PcodeLiftedExpr::Integer { value: 1 },
            PcodeLiftedExpr::DefaultArg,
        ],
    };
    let variable_close = PcodeLiftedStatement::ValueOperands {
        name: "Close",
        value: 1,
        operands: vec![PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Paren,
            expr: Box::new(PcodeLiftedExpr::Id { id: 0x0202 }),
        }],
    };

    assert_eq!(
        render_lifted_statement_with_names(&numeric_open, &names),
        "Open \"c:\\\\nec.reg\" For Output As #1"
    );
    assert_eq!(
        render_lifted_statement_with_names(&variable_close, &names),
        "Close #Nedciok"
    );
    assert_eq!(render_open_mode(0x0002), "For Output");
    assert_eq!(render_open_mode(0x0202), "For Output Access Write");
}

#[test]
fn decompiled_trace_renders_redim_bounds_from_stack_operands() {
    let names = PcodeNameMap::new()
        .with_identifier(0x03aa, "v")
        .with_identifier(0x0286, "c")
        .with_identifier(0x039a, "sn")
        .with_identifier(0x0384, "n");
    let redim = PcodeLiftedStatement::FixedAndStackOperands {
        op_type: 0,
        name: "Redim",
        fixed_operands: vec![0x03aa, 0x0001, 0x07c0],
        stack_operands: vec![
            PcodeLiftedExpr::Integer { value: 1 },
            PcodeLiftedExpr::Id { id: 0x0286 },
        ],
    };
    let redim_as = PcodeLiftedStatement::FixedAndStackOperands {
        op_type: 0,
        name: "RedimAs",
        fixed_operands: vec![0x039a, 0x0001, 0x05d0],
        stack_operands: vec![PcodeLiftedExpr::Id { id: 0x0384 }],
    };

    assert_eq!(
        render_lifted_statement_with_names(&redim, &names),
        "ReDim v(1 To c)"
    );
    assert_eq!(
        render_lifted_statement_with_names(&redim_as, &names),
        "ReDim sn(n) As type_ref=0x05d0"
    );
}

#[test]
fn decompiled_trace_renders_file_and_string_statements() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0010, "values")
        .with_identifier(0x0012, "Line");
    let erase = PcodeLiftedStatement::ValueOperands {
        name: "Erase",
        value: 1,
        operands: vec![PcodeLiftedExpr::Id { id: 0x0010 }],
    };
    let lset = PcodeLiftedStatement::StackOperands {
        name: "LSet",
        operands: vec![
            PcodeLiftedExpr::String {
                text: "left".to_string(),
            },
            PcodeLiftedExpr::Id { id: 0x0012 },
        ],
    };
    let rset = PcodeLiftedStatement::StackOperands {
        name: "RSet",
        operands: vec![
            PcodeLiftedExpr::String {
                text: "right".to_string(),
            },
            PcodeLiftedExpr::Id { id: 0x0012 },
        ],
    };
    let line_input = PcodeLiftedStatement::StackOperands {
        name: "LineInput",
        operands: vec![
            PcodeLiftedExpr::Integer { value: 2 },
            PcodeLiftedExpr::Id { id: 0x0012 },
        ],
    };
    let lock = PcodeLiftedStatement::StackOperands {
        name: "Lock",
        operands: vec![
            PcodeLiftedExpr::FileChannel {
                value: Box::new(PcodeLiftedExpr::Integer { value: 4 }),
            },
            PcodeLiftedExpr::Integer { value: 1 },
            PcodeLiftedExpr::Integer { value: 2 },
        ],
    };
    let get_rec = PcodeLiftedStatement::StackOperands {
        name: "GetRec",
        operands: vec![
            PcodeLiftedExpr::FileChannel {
                value: Box::new(PcodeLiftedExpr::Integer { value: 3 }),
            },
            PcodeLiftedExpr::DefaultArg,
            PcodeLiftedExpr::Id { id: 0x0012 },
        ],
    };
    let put_rec = PcodeLiftedStatement::StackOperands {
        name: "PutRec",
        operands: vec![
            PcodeLiftedExpr::FileChannel {
                value: Box::new(PcodeLiftedExpr::Integer { value: 4 }),
            },
            PcodeLiftedExpr::Integer { value: 1 },
            PcodeLiftedExpr::Id { id: 0x0012 },
        ],
    };

    assert_eq!(
        render_lifted_statement_with_names(&erase, &names),
        "Erase values"
    );
    assert_eq!(
        render_lifted_statement_with_names(&lset, &names),
        "LSet Line, \"left\""
    );
    assert_eq!(
        render_lifted_statement_with_names(&rset, &names),
        "RSet Line, \"right\""
    );
    assert_eq!(
        render_lifted_statement_with_names(&line_input, &names),
        "Line Input #2, Line"
    );
    assert_eq!(
        render_lifted_statement_with_names(&lock, &names),
        "Lock #4, 1 To 2"
    );
    assert_eq!(
        render_lifted_statement_with_names(&get_rec, &names),
        "Get #3, , Line"
    );
    assert_eq!(
        render_lifted_statement_with_names(&put_rec, &names),
        "Put #4, 1, Line"
    );

    let print_line = vec![
        PcodeLiftedStatement::StackOperands {
            name: "PrintChan",
            operands: vec![PcodeLiftedExpr::Integer { value: 1 }],
        },
        PcodeLiftedStatement::StackOperands {
            name: "PrintItemNL",
            operands: vec![PcodeLiftedExpr::String {
                text: "tail".to_string(),
            }],
        },
    ];
    let write_line = vec![
        PcodeLiftedStatement::StackOperands {
            name: "WriteChan",
            operands: vec![PcodeLiftedExpr::Integer { value: 1 }],
        },
        PcodeLiftedStatement::StackOperands {
            name: "PrintItemComma",
            operands: vec![PcodeLiftedExpr::String {
                text: "hello".to_string(),
            }],
        },
        PcodeLiftedStatement::StackOperands {
            name: "PrintItemNL",
            operands: vec![PcodeLiftedExpr::Id { id: 0x0012 }],
        },
    ];
    let print_semicolon_line = vec![
        PcodeLiftedStatement::StackOperands {
            name: "PrintChan",
            operands: vec![PcodeLiftedExpr::Id { id: 0x0012 }],
        },
        PcodeLiftedStatement::StackOperands {
            name: "PrintItemSemi",
            operands: vec![PcodeLiftedExpr::String {
                text: String::new(),
            }],
        },
        PcodeLiftedStatement::StackOperands {
            name: "PrintItemSemi",
            operands: vec![PcodeLiftedExpr::Id { id: 0x0010 }],
        },
        PcodeLiftedStatement::StackOperands {
            name: "PrintItemNL",
            operands: vec![PcodeLiftedExpr::String {
                text: "=dword:00000001".to_string(),
            }],
        },
    ];
    let debug_print_line = vec![
        PcodeLiftedStatement::Opcode { name: "Debug" },
        PcodeLiftedStatement::StackOperands {
            name: "PrintObj",
            operands: Vec::new(),
        },
        PcodeLiftedStatement::StackOperands {
            name: "PrintItemNL",
            operands: vec![PcodeLiftedExpr::Id { id: 0x0012 }],
        },
    ];

    assert_eq!(
        render_print_file_statement(&print_line, 0, &names),
        Some(("Print #1, \"tail\"".to_string(), 2))
    );
    assert_eq!(
        render_print_file_statement(&write_line, 0, &names),
        Some(("Write #1, \"hello\", Line".to_string(), 3))
    );
    assert_eq!(
        render_print_file_statement(&print_semicolon_line, 0, &names),
        Some((
            "Print #Line, \"\"; values; \"=dword:00000001\"".to_string(),
            4,
        ))
    );
    assert_eq!(
        render_print_file_statement(&debug_print_line, 0, &names),
        Some(("Debug.Print Line".to_string(), 3))
    );
}

#[test]
fn decodes_implements_and_raise_event_forms() {
    let compiled = [
        0x9f, 0x04, 0x40, 0x00, 0x00, 0x00, // Implements table ref
        0x20, 0x00, 0x3a, 0x02, // Ld value
        0x20, 0x00, 0x3c, 0x02, // Ld bytes
        0x75, 0x00, 0x38, 0x02, 0x02, 0x00, // RaiseEvent Changed(value, bytes)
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
            length: 14,
            offset: Some(6),
        },
    ];
    let module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Module1",
        module_kind: "document/class",
        stream_name: "Module1",
        codepage: Some(1252),
        version: Some(181),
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
        .with_identifier(0x0238, "Changed")
        .with_identifier(0x023a, "value")
        .with_identifier(0x023c, "bytes");

    let disassembly = module.render_disassembly();
    assert!(disassembly.contains("Implements opcode=0x009f op_type=0x1 value=0x00000040"));
    assert!(disassembly.contains("RaiseEvent id=0x0238 argc=2"));
    assert!(!disassembly.contains("db "));

    let ir = module.render_lifted_ir_with_context(&names);
    assert!(ir.contains("Implements value=0x0040"));
    assert!(ir.contains("RaiseEvent Changed(value, bytes)"));
    assert!(!ir.contains("stack_remainder"));
    assert!(!ir.contains("unknown 0x"));
}

#[test]
fn declaration_table_names_render_implements_and_events() {
    let module = PcodeModule {
        module_name: "DeclarationClass".to_string(),
        module_kind: "document/class".to_string(),
        stream_name: "DeclarationClass".to_string(),
        version: Some(181),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(2),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext {
            declaration_table: Vec::new(),
            indirect_table: test_declaration_table(&[
                (0x40, 0x0232), // Implements PersonalData
                (0xc0, 0x0238), // Event Changed
            ]),
            object_table: Vec::new(),
        },
        lines: vec![
            test_pcode_line(
                1,
                vec![PcodeInstructionKind::DwordArg {
                    opcode: 0x009f,
                    op_type: 1,
                    name: "Implements",
                    value: 0x40,
                }],
            ),
            test_pcode_line(
                2,
                vec![PcodeInstructionKind::DwordArg {
                    opcode: 0x0074,
                    op_type: 0x14,
                    name: "EventDecl",
                    value: 0xc0,
                }],
            ),
        ],
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x0232, "PersonalData")
        .with_identifier(0x0238, "Changed");

    let trace = module.render_decompiled_trace_with_context(&[], &names);

    assert!(trace.contains("Decompiled      , Implements PersonalData"));
    assert!(trace.contains("Decompiled      , Event Changed"));
    assert!(!trace.contains("value=0x0040"));
    assert!(!trace.contains("value=0x00c0"));
}

fn test_declaration_table(entries: &[(usize, u16)]) -> Vec<u8> {
    let mut table = vec![0xff; 0x100];
    for (offset, name_id) in entries {
        let name_offset = offset + 2;
        table[name_offset..name_offset + 2].copy_from_slice(&name_id.to_le_bytes());
    }
    table
}

#[test]
fn def_type_marker_renders_source_letter_ranges() {
    let statement = PcodeLiftedStatement::Marker {
        name: "DefType",
        id: None,
        op_type: Some(2),
        value: None,
        operands: vec![0x3f00, 0x0000],
    };

    assert_eq!(
        render_lifted_statement_with_names(&statement, &PcodeNameMap::default()),
        "DefInt I-N"
    );
    assert_eq!(
        render_def_type_marker(Some(8), &[0x0003, 0x0200]).as_deref(),
        Some("DefStr A-B,Z")
    );
}

#[test]
fn coercion_opcodes_render_source_conversion_names() {
    let cases = [
        (0x2, "CInt"),
        (0x3, "CLng"),
        (0x4, "CSng"),
        (0x5, "CDbl"),
        (0x6, "CCur"),
        (0x7, "CDate"),
        (0x8, "CStr"),
        (0xa, "CVErr"),
        (0xb, "CBool"),
        (0x11, "CByte"),
    ];

    for (op_type, expected) in cases {
        let module = PcodeModule {
            module_name: "TypeConversionFixture".to_string(),
            module_kind: "procedural".to_string(),
            stream_name: "TypeConversionFixture".to_string(),
            version: Some(181),
            vba_version: Some(7),
            big_endian: false,
            is_64bit: true,
            line_count: Some(1),
            pcode_start: Some(0),
            compiled_size: 0,
            body_size: 0,
            diagnostics: Vec::new(),
            declaration_context: PcodeDeclarationContext::default(),
            lines: vec![test_pcode_line(
                1,
                vec![
                    PcodeInstructionKind::Ld { id: 0x025a },
                    PcodeInstructionKind::Simple {
                        opcode: 0x0058,
                        op_type,
                        name: "Coerce",
                    },
                    PcodeInstructionKind::St { id: 0x00e8 },
                ],
            )],
        };
        let names = PcodeNameMap::new()
            .with_identifier(0x025a, "flag")
            .with_identifier(0x00e8, "Line");

        let trace = module.render_decompiled_trace_with_context(&[], &names);

        assert!(trace.contains(&format!("Line = {expected}(flag)")));
        assert!(!trace.contains("Coerce(flag)"));
    }
}

#[test]
fn typeless_coercion_stays_explicit() {
    let module = PcodeModule {
        module_name: "DeclarationFixture".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "DeclarationFixture".to_string(),
        version: Some(181),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(1),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext::default(),
        lines: vec![test_pcode_line(
            1,
            vec![
                PcodeInstructionKind::Ld { id: 0x025a },
                PcodeInstructionKind::Simple {
                    opcode: 0x0058,
                    op_type: 0x0,
                    name: "Coerce",
                },
                PcodeInstructionKind::St { id: 0x00e8 },
            ],
        )],
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x025a, "flag")
        .with_identifier(0x00e8, "Line");

    let trace = module.render_decompiled_trace_with_context(&[], &names);

    assert!(trace.contains("Line = Coerce(flag)"));
}

#[test]
fn marker_opcodes_render_source_like_trace_rows() {
    assert!(is_hidden_decompiled_marker("SetStmt"));
    assert_eq!(typeof_type_name(0x0065_0008), "Worksheet");
    assert_eq!(typeof_type_name(0x0015_0000), "Collection");
    assert_eq!(
        render_lifted_marker(
            "EndIfBlock",
            None,
            None,
            None,
            &[],
            &PcodeNameMap::default()
        ),
        "End If"
    );
    assert_eq!(
        render_lifted_marker("EndWith", None, None, None, &[], &PcodeNameMap::default()),
        "End With"
    );
    assert_eq!(
        render_lifted_marker("NextVar", None, None, None, &[], &PcodeNameMap::default()),
        "Next"
    );
    assert_eq!(
        render_lifted_marker("EndIf", None, None, None, &[], &PcodeNameMap::default()),
        "End If"
    );
    assert_eq!(
        render_lifted_marker("ExitSub", None, None, None, &[], &PcodeNameMap::default()),
        "Exit Sub"
    );
    assert_eq!(
        render_lifted_marker("ExitFunc", None, None, None, &[], &PcodeNameMap::default()),
        "Exit Function"
    );
    assert_eq!(
        render_lifted_marker("ExitFor", None, None, None, &[], &PcodeNameMap::default()),
        "Exit For"
    );
    assert_eq!(
        render_lifted_marker("ExitDo", None, None, None, &[], &PcodeNameMap::default()),
        "Exit Do"
    );
    assert_eq!(
        render_lifted_marker(
            "OnError",
            Some(0x0200),
            None,
            None,
            &[],
            &PcodeNameMap::new().with_identifier(0x0200, "handler")
        ),
        "On Error GoTo handler"
    );
    assert_eq!(
        render_lifted_marker(
            "LineNum",
            Some(0x0246),
            None,
            None,
            &[],
            &PcodeNameMap::new().with_identifier(0x0246, "100")
        ),
        "100:"
    );
    assert_eq!(
        render_lifted_marker(
            "LineNum",
            None,
            None,
            Some(100),
            &[],
            &PcodeNameMap::default()
        ),
        "100:"
    );
    assert_eq!(
        render_lifted_marker(
            "Label",
            Some(0x0200),
            None,
            None,
            &[],
            &PcodeNameMap::new().with_identifier(0x0200, "handler")
        ),
        "handler:"
    );
}

#[test]
fn decompiled_trace_renders_source_like_control_rows() {
    let names = PcodeNameMap::new().with_identifier(0x0200, "items");
    let condition = PcodeLiftedStatement::Conditional {
        name: "IfBlock",
        condition: PcodeLiftedExpr::Binary {
            op: PcodeBinaryOp::Gt,
            left: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
            right: Box::new(PcodeLiftedExpr::Integer { value: 0 }),
        },
    };
    let elseif = PcodeLiftedStatement::Conditional {
        name: "ElseIfBlock",
        condition: PcodeLiftedExpr::Boolean { value: true },
    };
    let for_step = PcodeLiftedStatement::StackOperands {
        name: "ForStep",
        operands: vec![
            PcodeLiftedExpr::Integer { value: 1 },
            PcodeLiftedExpr::Id { id: 0x0200 },
            PcodeLiftedExpr::Integer { value: 2 },
        ],
    };
    let select_case = PcodeLiftedStatement::StackOperands {
        name: "SelectCase",
        operands: vec![PcodeLiftedExpr::Id { id: 0x0200 }],
    };

    assert_eq!(
        render_source_like_lifted_statement_with_names(&condition, &names, None).unwrap(),
        "If (items > 0) Then"
    );
    assert_eq!(
        render_source_like_lifted_statement_with_names(&elseif, &names, None).unwrap(),
        "ElseIf true Then"
    );
    assert_eq!(
        render_lifted_statement_with_names(&for_step, &names),
        "For 1 To items Step 2"
    );
    assert_eq!(
        render_lifted_statement_with_names(&select_case, &names),
        "Select Case items"
    );
    assert_eq!(
        render_source_like_lifted_statement_with_names(
            &PcodeLiftedStatement::Conditional {
                name: "LoopUntil",
                condition: PcodeLiftedExpr::Binary {
                    op: PcodeBinaryOp::Eq,
                    left: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
                    right: Box::new(PcodeLiftedExpr::Integer { value: 3 }),
                },
            },
            &names,
            None
        )
        .unwrap(),
        "Loop Until (items = 3)"
    );
    assert_eq!(
        render_source_like_lifted_statement_with_names(
            &PcodeLiftedStatement::Conditional {
                name: "LoopWhile",
                condition: PcodeLiftedExpr::Boolean { value: true },
            },
            &names,
            None
        )
        .unwrap(),
        "Loop While true"
    );
    assert_eq!(
        render_for_control_statement("ForStep", &for_step_operands(), &names, Some("i")).unwrap(),
        "For i = 1 To items Step 2"
    );
    assert_eq!(
        render_for_control_statement(
            "ForEach",
            &[PcodeLiftedExpr::MemberAccess {
                id: 0x0100,
                target: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
            }],
            &PcodeNameMap::new()
                .with_identifier(0x0200, "items")
                .with_member(0x0100, "Controls"),
            Some("ctr"),
        )
        .unwrap(),
        "For Each ctr In items.Controls"
    );
    assert_eq!(
        render_lifted_statement_with_names(
            &PcodeLiftedStatement::Opcode { name: "ElseBlock" },
            &names
        ),
        "Else"
    );
    assert_eq!(
        render_lifted_statement_with_names(
            &PcodeLiftedStatement::Opcode { name: "EndSelect" },
            &names
        ),
        "End Select"
    );
}

fn for_step_operands() -> Vec<PcodeLiftedExpr> {
    vec![
        PcodeLiftedExpr::Integer { value: 1 },
        PcodeLiftedExpr::Id { id: 0x0200 },
        PcodeLiftedExpr::Integer { value: 2 },
    ]
}

#[test]
fn decompiled_trace_renders_source_like_set_and_builtin_calls() {
    let names = PcodeNameMap::new()
        .with_member(0x0100, "obj")
        .with_identifier(0x0200, "payload");
    let set_statement = PcodeLiftedStatement::MemberSet {
        id: 0x0100,
        value: PcodeLiftedExpr::Id { id: 0x0200 },
    };
    let bound_call = PcodeLiftedExpr::BuiltinCall {
        name: "FnUBound",
        args: vec![PcodeLiftedExpr::Id { id: 0x0200 }],
    };
    let instr_call = PcodeLiftedExpr::BuiltinCall {
        name: "FnInStr3",
        args: vec![
            PcodeLiftedExpr::Integer { value: 1 },
            PcodeLiftedExpr::Id { id: 0x0200 },
            PcodeLiftedExpr::String {
                text: "x".to_string(),
            },
        ],
    };

    assert_eq!(
        render_lifted_statement_with_names(&set_statement, &names),
        "Set obj = payload"
    );
    assert_eq!(
        render_lifted_expr_with_names(&bound_call, &names),
        "UBound(payload)"
    );
    assert_eq!(
        render_lifted_expr_with_names(&instr_call, &names),
        "InStr(1, payload, \"x\")"
    );
}

#[test]
fn variable_definitions_distinguish_bounds_from_initializers() {
    let names = PcodeNameMap::new().with_identifier(0x0232, "constantName");
    let declaration = PcodeLiftedStatement::VariableDefinition {
        value: 0x0040,
        dimensions: Vec::new(),
        initializer: vec![PcodeLiftedExpr::String {
            text: "payload".to_string(),
        }],
    };
    let array = PcodeLiftedStatement::VariableDefinition {
        value: 0x0040,
        dimensions: vec![PcodeLiftedExpr::Integer { value: 260 }],
        initializer: Vec::new(),
    };

    assert_eq!(
        render_lifted_statement_with_names(&declaration, &names),
        "VarDefn value=0x0040 initializer=\"payload\""
    );
    assert_eq!(
        render_lifted_statement_with_names(&array, &names),
        "VarDefn value=0x0040 dimensions=[260]"
    );
    assert_eq!(
        variable_definition_operands(
            2,
            vec![PcodeLiftedExpr::String {
                text: "payload".to_string()
            }]
        ),
        (
            Vec::new(),
            vec![PcodeLiftedExpr::String {
                text: "payload".to_string()
            }]
        )
    );
}

#[test]
fn project_identifier_table_restores_vba7_32bit_pcode_ids() {
    let mut identifiers = vec![String::new(); 0x5e];
    identifiers[0x15] = "Shell".to_string();
    identifiers[0x32] = "vbExclamation".to_string();
    identifiers[0x5d] = "sBytes".to_string();

    let names = PcodeNameMap::from_project_identifiers(&identifiers, Some(7), false);

    assert_eq!(names.identifier(0x0232), Some("Shell"));
    assert_eq!(names.member(0x026c), Some("vbExclamation"));
    assert_eq!(names.named_argument(0x02c2), Some("sBytes"));
}

#[test]
fn project_identifier_table_accounts_for_vba7_64bit_id_bias() {
    let mut identifiers = vec![String::new(); 0x16];
    identifiers[0x15] = "Shell".to_string();

    let names = PcodeNameMap::from_project_identifiers(&identifiers, Some(7), true);

    assert_eq!(names.identifier(0x0238), Some("Shell"));
    assert_eq!(names.identifier(0x0232), None);
}

#[test]
fn project_identifier_table_keeps_high_slots_contiguous() {
    let mut identifiers = vec![String::new(); 0xc2];
    identifiers[0xbe] = "before".into();
    identifiers[0xbf] = "at".into();
    identifiers[0xc1] = "afterEmpty".into();
    for (version, is_64bit, ids) in [
        (Some(6), false, [0x037c, 0x037e, 0x0380, 0x0382]),
        (Some(7), false, [0x0384, 0x0386, 0x0388, 0x038a]),
        (Some(7), true, [0x038a, 0x038c, 0x038e, 0x0390]),
    ] {
        let names = PcodeNameMap::from_project_identifiers(&identifiers, version, is_64bit);
        for (id, expected) in
            ids.into_iter()
                .zip([Some("before"), Some("at"), None, Some("afterEmpty")])
        {
            assert_eq!(names.identifier(id), expected);
            assert_eq!(names.member(id), expected);
            assert_eq!(names.named_argument(id), expected);
        }
    }
}

#[test]
fn wmi_moniker_argument_does_not_name_an_unresolved_call() {
    let names = PcodeNameMap::from_project_identifiers(&[], Some(7), false);
    let call = PcodeLiftedExpr::Call {
        id: 0x0386,
        args: vec![PcodeLiftedExpr::String {
            text: "WinMgmts:".to_string(),
        }],
    };
    let other_unknown_call = PcodeLiftedExpr::Call {
        id: ARBITRARY_UNRESOLVED_PCODE_CALL_ID,
        args: vec![PcodeLiftedExpr::String {
            text: "WinMgmts:".to_string(),
        }],
    };
    let unrelated_call = PcodeLiftedExpr::Call {
        id: 0x0386,
        args: vec![PcodeLiftedExpr::String {
            text: "not-a-wmi-moniker".to_string(),
        }],
    };

    assert_eq!(
        render_lifted_expr_with_names(&call, &names),
        "id(0x0386)(\"WinMgmts:\")"
    );
    assert_eq!(
        render_lifted_expr_with_names(&other_unknown_call, &names),
        "id(0x03fe)(\"WinMgmts:\")"
    );
    assert_eq!(
        render_lifted_expr_with_names(&unrelated_call, &names),
        "id(0x0386)(\"not-a-wmi-moniker\")"
    );
    let mut identifiers = vec![String::new(); 0xc0];
    identifiers[0xbf] = "GetObject".into();
    let names = PcodeNameMap::from_project_identifiers(&identifiers, Some(7), false);
    assert_eq!(
        render_lifted_expr_with_names(&call, &names),
        "GetObject(\"WinMgmts:\")"
    );
    let names = names.with_identifier(0x0386, "OtherFunction");
    assert_eq!(
        render_lifted_expr_with_names(&call, &names),
        "OtherFunction(\"WinMgmts:\")"
    );
}

#[test]
fn project_identifier_table_resolves_wmi_call_and_member_at_boundary() {
    // sha256: 86aaf98415740a53d11d2793f3579d8b115a6d14864b108ff915102d69daa58a
    let mut identifiers = vec![String::new(); 0xc1];
    identifiers[0xbe] = "objs".into();
    identifiers[0xbf] = "GetObject".into();
    identifiers[0xc0] = "InstancesOf".into();
    let names = PcodeNameMap::from_project_identifiers(&identifiers, Some(7), false);
    let call = PcodeLiftedExpr::TargetedMemberCall {
        id: 0x0388,
        target: Box::new(PcodeLiftedExpr::Call {
            id: 0x0386,
            args: vec![PcodeLiftedExpr::String {
                text: "WinMgmts:".into(),
            }],
        }),
        args: vec![PcodeLiftedExpr::String {
            text: "Win32_Process".into(),
        }],
    };
    assert_eq!(
        render_lifted_expr_with_names(&call, &names),
        "GetObject(\"WinMgmts:\").InstancesOf(\"Win32_Process\")"
    );
}
#[test]
fn a_known_table_base_takes_precedence_over_platform_bias() {
    let identifiers = vec!["First".into(), "Second".into()];
    let table =
        PcodeNameMap::from_project_identifier_table(&identifiers, Some(0x107), Some(7), false);
    let fallback = PcodeNameMap::from_project_identifiers(&identifiers, Some(7), false);
    assert_eq!(table.explicit_identifier(0x20e), Some("First"));
    assert_eq!(table.explicit_identifier(0x210), Some("Second"));
    assert_eq!(fallback.explicit_identifier(0x208), Some("First"));
    assert!(table.project_identifier_bias_alternates.is_empty());
    assert!(!fallback.project_identifier_bias_alternates.is_empty());
}
