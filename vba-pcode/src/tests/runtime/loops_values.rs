use super::*;
use crate::array_state::PcodeArrayStates;
use crate::runtime_state::PcodeRuntimeState;
use crate::value_state::PcodeStringState;

#[test]
fn runtime_operations_apply_known_file_api_out_parameters() {
    let module = PcodeModule {
        module_name: "Module1".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "Module1".to_string(),
        version: Some(0x0097),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: false,
        line_count: Some(5),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext::default(),
        lines: vec![
            test_pcode_line(0, vec![PcodeInstructionKind::FuncDefn { operand: 0 }]),
            test_pcode_line(
                1,
                vec![
                    PcodeInstructionKind::LitDI2 { value: 260 },
                    PcodeInstructionKind::Ld { id: 0x0220 },
                    PcodeInstructionKind::ArgsLd {
                        id: 0x0230,
                        argc: 2,
                    },
                    PcodeInstructionKind::St { id: 0x0222 },
                ],
            ),
            test_pcode_line(
                2,
                vec![
                    PcodeInstructionKind::LitDI2 { value: 65 },
                    PcodeInstructionKind::St { id: 0x0224 },
                ],
            ),
            test_pcode_line(
                3,
                vec![
                    PcodeInstructionKind::LitDI2 { value: 4096 },
                    PcodeInstructionKind::St { id: 0x0226 },
                ],
            ),
            test_pcode_line(
                4,
                vec![
                    PcodeInstructionKind::Ld { id: 0x0226 },
                    PcodeInstructionKind::Ld { id: 0x0224 },
                    PcodeInstructionKind::LitDI2 { value: 1 },
                    PcodeInstructionKind::Ld { id: 0x0228 },
                    PcodeInstructionKind::LitDI2 { value: 0 },
                    PcodeInstructionKind::ArgsLd {
                        id: 0x0232,
                        argc: 5,
                    },
                    PcodeInstructionKind::St { id: 0x0222 },
                ],
            ),
        ],
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x0220, "strTempPath")
        .with_identifier(0x0222, "ret")
        .with_identifier(0x0224, "buffer")
        .with_identifier(0x0226, "hFile")
        .with_identifier(0x0228, "NumberofBytesWritten")
        .with_identifier(0x0230, "GetTempPath")
        .with_identifier(0x0232, "WriteFile");
    let records = module.execution_trace_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );

    assert!(
        records
            .iter()
            .any(|record| record.text == "GetTempPath(260, strTempPath)")
    );
    assert!(
        records.iter().any(
            |record| record.text == "WriteFile(4096, BYTES[1](41), 1, NumberofBytesWritten, 0)"
        )
    );
    assert!(
        !records
            .iter()
            .any(|record| record.text.contains("ret <- GetTempPath"))
    );
}

#[test]
fn pcode_replays_bounded_while_loop_with_native_sink_transactionally() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "i")
        .with_identifier(0x0202, "hFile")
        .with_identifier(0x0204, "buffer")
        .with_identifier(0x0206, "NumberofBytesWritten")
        .with_identifier(0x0208, "WriteFile");
    let condition = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Lt,
        left: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
        right: Box::new(PcodeLiftedExpr::Integer { value: 2 }),
    };
    let lines = vec![
        PcodeLiftedLine {
            index: 10,
            statements: vec![PcodeLiftedStatement::Conditional {
                name: "While",
                condition: condition.clone(),
            }],
        },
        PcodeLiftedLine {
            index: 11,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0204,
                value: PcodeLiftedExpr::Binary {
                    op: PcodeBinaryOp::Add,
                    left: Box::new(PcodeLiftedExpr::Integer { value: 65 }),
                    right: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
                },
            }],
        },
        PcodeLiftedLine {
            index: 12,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0206,
                value: PcodeLiftedExpr::Call {
                    id: 0x0208,
                    args: vec![
                        PcodeLiftedExpr::Id { id: 0x0202 },
                        PcodeLiftedExpr::Id { id: 0x0204 },
                        PcodeLiftedExpr::Integer { value: 1 },
                        PcodeLiftedExpr::Id { id: 0x0206 },
                        PcodeLiftedExpr::Integer { value: 0 },
                    ],
                },
            }],
        },
        PcodeLiftedLine {
            index: 13,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0200,
                value: PcodeLiftedExpr::Binary {
                    op: PcodeBinaryOp::Add,
                    left: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
                    right: Box::new(PcodeLiftedExpr::Integer { value: 1 }),
                },
            }],
        },
        PcodeLiftedLine {
            index: 14,
            statements: vec![PcodeLiftedStatement::Opcode { name: "Wend" }],
        },
    ];
    let loop_range = PcodeLoopRange {
        kind: PcodeLoopKind::While,
        start_line: 10,
        end_line: 14,
        exit_line: Some(15),
    };
    let mut operations = Vec::new();
    let mut state = PcodeRuntimeState {
        scalar_states: BTreeMap::from([
            (0x0200, PcodeRuntimeScalar::Number(0.0)),
            (0x0202, PcodeRuntimeScalar::Number(4096.0)),
        ]),
        ..Default::default()
    };

    assert!(replay_pcode_simple_while_loop(
        &mut operations,
        "Module1",
        Some(PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }),
        &lines,
        &loop_range,
        &condition,
        &mut state,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &names,
    ));

    let trace = operations
        .iter()
        .map(|operation| operation.trace_record().text)
        .collect::<Vec<_>>();
    assert!(
        trace.contains(&"WriteFile(4096, BYTES[1](41), 1, NumberofBytesWritten, 0)".to_string()),
        "{trace:#?}"
    );
    assert!(
        trace.contains(&"WriteFile(4096, BYTES[1](42), 1, NumberofBytesWritten, 0)".to_string())
            || trace.contains(&"WriteFile(4096, BYTES[1](42), 1, 1, 0)".to_string()),
        "{trace:#?}"
    );
    assert_eq!(
        state.scalar_states.get(&0x0200),
        Some(&PcodeRuntimeScalar::Number(2.0))
    );
}

#[test]
fn pcode_replays_bounded_do_until_loop_with_native_sink_transactionally() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "i")
        .with_identifier(0x0202, "hFile")
        .with_identifier(0x0204, "buffer")
        .with_identifier(0x0206, "NumberofBytesWritten")
        .with_identifier(0x0208, "WriteFile");
    let condition = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Ge,
        left: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
        right: Box::new(PcodeLiftedExpr::Integer { value: 2 }),
    };
    let lines = vec![
        PcodeLiftedLine {
            index: 20,
            statements: vec![PcodeLiftedStatement::Conditional {
                name: "DoUntil",
                condition: condition.clone(),
            }],
        },
        PcodeLiftedLine {
            index: 21,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0204,
                value: PcodeLiftedExpr::Binary {
                    op: PcodeBinaryOp::Add,
                    left: Box::new(PcodeLiftedExpr::Integer { value: 65 }),
                    right: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
                },
            }],
        },
        PcodeLiftedLine {
            index: 22,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0206,
                value: PcodeLiftedExpr::Call {
                    id: 0x0208,
                    args: vec![
                        PcodeLiftedExpr::Id { id: 0x0202 },
                        PcodeLiftedExpr::Id { id: 0x0204 },
                        PcodeLiftedExpr::Integer { value: 1 },
                        PcodeLiftedExpr::Id { id: 0x0206 },
                        PcodeLiftedExpr::Integer { value: 0 },
                    ],
                },
            }],
        },
        PcodeLiftedLine {
            index: 23,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0200,
                value: PcodeLiftedExpr::Binary {
                    op: PcodeBinaryOp::Add,
                    left: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
                    right: Box::new(PcodeLiftedExpr::Integer { value: 1 }),
                },
            }],
        },
        PcodeLiftedLine {
            index: 24,
            statements: vec![PcodeLiftedStatement::Opcode { name: "Loop" }],
        },
    ];
    let loop_range = PcodeLoopRange {
        kind: PcodeLoopKind::Do,
        start_line: 20,
        end_line: 24,
        exit_line: Some(25),
    };
    let mut operations = Vec::new();
    let mut state = PcodeRuntimeState {
        scalar_states: BTreeMap::from([
            (0x0200, PcodeRuntimeScalar::Number(0.0)),
            (0x0202, PcodeRuntimeScalar::Number(4096.0)),
        ]),
        ..Default::default()
    };

    assert!(replay_pcode_simple_do_loop(
        &mut operations,
        "Module1",
        Some(PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }),
        &lines,
        &loop_range,
        Some(("DoUntil", &condition)),
        &mut state,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &names,
    ));

    let trace = operations
        .iter()
        .map(|operation| operation.trace_record().text)
        .collect::<Vec<_>>();
    assert!(
        trace.contains(&"WriteFile(4096, BYTES[1](41), 1, NumberofBytesWritten, 0)".to_string())
    );
    assert!(
        trace.contains(&"WriteFile(4096, BYTES[1](42), 1, NumberofBytesWritten, 0)".to_string())
            || trace.contains(&"WriteFile(4096, BYTES[1](42), 1, 1, 0)".to_string())
    );
    assert_eq!(
        state.scalar_states.get(&0x0200),
        Some(&PcodeRuntimeScalar::Number(2.0))
    );
}

#[test]
fn pcode_replays_bounded_loop_until_with_native_sink_transactionally() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "i")
        .with_identifier(0x0202, "hFile")
        .with_identifier(0x0204, "buffer")
        .with_identifier(0x0206, "NumberofBytesWritten")
        .with_identifier(0x0208, "WriteFile");
    let condition = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Ge,
        left: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
        right: Box::new(PcodeLiftedExpr::Integer { value: 2 }),
    };
    let lines = vec![
        PcodeLiftedLine {
            index: 30,
            statements: vec![PcodeLiftedStatement::Opcode { name: "Do" }],
        },
        PcodeLiftedLine {
            index: 31,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0204,
                value: PcodeLiftedExpr::Binary {
                    op: PcodeBinaryOp::Add,
                    left: Box::new(PcodeLiftedExpr::Integer { value: 65 }),
                    right: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
                },
            }],
        },
        PcodeLiftedLine {
            index: 32,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0206,
                value: PcodeLiftedExpr::Call {
                    id: 0x0208,
                    args: vec![
                        PcodeLiftedExpr::Id { id: 0x0202 },
                        PcodeLiftedExpr::Id { id: 0x0204 },
                        PcodeLiftedExpr::Integer { value: 1 },
                        PcodeLiftedExpr::Id { id: 0x0206 },
                        PcodeLiftedExpr::Integer { value: 0 },
                    ],
                },
            }],
        },
        PcodeLiftedLine {
            index: 33,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0200,
                value: PcodeLiftedExpr::Binary {
                    op: PcodeBinaryOp::Add,
                    left: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
                    right: Box::new(PcodeLiftedExpr::Integer { value: 1 }),
                },
            }],
        },
        PcodeLiftedLine {
            index: 34,
            statements: vec![PcodeLiftedStatement::Conditional {
                name: "LoopUntil",
                condition: condition.clone(),
            }],
        },
    ];
    let loop_range = PcodeLoopRange {
        kind: PcodeLoopKind::Do,
        start_line: 30,
        end_line: 34,
        exit_line: Some(35),
    };
    let mut operations = Vec::new();
    let mut state = PcodeRuntimeState {
        scalar_states: BTreeMap::from([
            (0x0200, PcodeRuntimeScalar::Number(0.0)),
            (0x0202, PcodeRuntimeScalar::Number(4096.0)),
        ]),
        ..Default::default()
    };

    assert!(replay_pcode_simple_do_loop(
        &mut operations,
        "Module1",
        Some(PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }),
        &lines,
        &loop_range,
        None,
        &mut state,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &names,
    ));

    let trace = operations
        .iter()
        .map(|operation| operation.trace_record().text)
        .collect::<Vec<_>>();
    assert!(
        trace.contains(&"WriteFile(4096, BYTES[1](41), 1, NumberofBytesWritten, 0)".to_string())
    );
    assert!(
        trace.contains(&"WriteFile(4096, BYTES[1](42), 1, NumberofBytesWritten, 0)".to_string())
            || trace.contains(&"WriteFile(4096, BYTES[1](42), 1, 1, 0)".to_string())
    );
    assert_eq!(
        state.scalar_states.get(&0x0200),
        Some(&PcodeRuntimeScalar::Number(2.0))
    );
}

#[test]
fn variable_initializer_state_seeds_runtime_folding() {
    let names = PcodeNameMap::new();
    let mut string_states = BTreeMap::<u16, PcodeStringState>::new();
    let mut scalar_states = BTreeMap::<u16, PcodeRuntimeScalar>::new();
    let mut array_states = PcodeArrayStates::new();

    seed_pcode_variable_initializer_state(
        0x0200,
        &[PcodeLiftedExpr::String {
            text: "\"".to_string(),
        }],
        1,
        &mut string_states,
        &mut scalar_states,
        &mut array_states,
        &names,
    );
    seed_pcode_variable_initializer_state(
        0x0202,
        &[PcodeLiftedExpr::Integer { value: 26 }],
        2,
        &mut string_states,
        &mut scalar_states,
        &mut array_states,
        &names,
    );

    assert_eq!(
        string_states.get(&0x0200).map(|state| state.value.as_str()),
        Some("\"")
    );
    assert_eq!(
        scalar_states.get(&0x0202),
        Some(&PcodeRuntimeScalar::Number(26.0))
    );
}

#[test]
fn runtime_value_folder_evaluates_simple_vba_intrinsics() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "Chr")
        .with_identifier(0x0202, "Len")
        .with_identifier(0x0204, "Left")
        .with_identifier(0x0206, "InStr")
        .with_identifier(0x0208, "IsNumeric")
        .with_identifier(0x020a, "Space")
        .with_identifier(0x020c, "String")
        .with_identifier(0x020e, "Str")
        .with_identifier(0x0210, "Trim")
        .with_identifier(0x0212, "Split")
        .with_identifier(0x0214, "Replace")
        .with_identifier(0x0216, "UCase")
        .with_identifier(0x0218, "InStrRev");
    let string_states = BTreeMap::<u16, PcodeStringState>::new();
    let scalar_states = BTreeMap::<u16, PcodeRuntimeScalar>::new();
    let text = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Concat,
        left: Box::new(PcodeLiftedExpr::Call {
            id: 0x0200,
            args: vec![PcodeLiftedExpr::Integer { value: 65 }],
        }),
        right: Box::new(PcodeLiftedExpr::Call {
            id: 0x0204,
            args: vec![
                PcodeLiftedExpr::String {
                    text: "BCDEF".to_string(),
                },
                PcodeLiftedExpr::Integer { value: 2 },
            ],
        }),
    };
    let length = PcodeLiftedExpr::Call {
        id: 0x0202,
        args: vec![text.clone()],
    };

    assert_eq!(
        evaluate_pcode_runtime_string_expr(&text, &string_states, &scalar_states, &names),
        Some("ABC".to_string())
    );
    assert_eq!(
        evaluate_pcode_runtime_scalar_expr(&length, &string_states, &scalar_states, &names),
        Some(PcodeRuntimeScalar::Number(3.0))
    );

    let contains_needle = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::And,
        left: Box::new(PcodeLiftedExpr::Binary {
            op: PcodeBinaryOp::Gt,
            left: Box::new(PcodeLiftedExpr::Call {
                id: 0x0206,
                args: vec![
                    PcodeLiftedExpr::String {
                        text: "abc".to_string(),
                    },
                    PcodeLiftedExpr::String {
                        text: "b".to_string(),
                    },
                ],
            }),
            right: Box::new(PcodeLiftedExpr::Integer { value: 0 }),
        }),
        right: Box::new(PcodeLiftedExpr::Call {
            id: 0x0208,
            args: vec![PcodeLiftedExpr::String {
                text: "123.5".to_string(),
            }],
        }),
    };
    let padded = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Concat,
        left: Box::new(PcodeLiftedExpr::Call {
            id: 0x020a,
            args: vec![PcodeLiftedExpr::Integer { value: 2 }],
        }),
        right: Box::new(PcodeLiftedExpr::Call {
            id: 0x020c,
            args: vec![
                PcodeLiftedExpr::Integer { value: 3 },
                PcodeLiftedExpr::String {
                    text: "x".to_string(),
                },
            ],
        }),
    };

    assert_eq!(
        evaluate_pcode_runtime_bool_expr(&contains_needle, &string_states, &scalar_states, &names),
        Some(true)
    );
    let last_separator = PcodeLiftedExpr::Call {
        id: 0x0218,
        args: vec![
            PcodeLiftedExpr::String {
                text: "a\\b\\c".to_string(),
            },
            PcodeLiftedExpr::String {
                text: "\\".to_string(),
            },
        ],
    };
    assert_eq!(
        evaluate_pcode_runtime_scalar_expr(&last_separator, &string_states, &scalar_states, &names),
        Some(PcodeRuntimeScalar::Number(4.0))
    );
    let bounded_separator = PcodeLiftedExpr::Call {
        id: 0x0218,
        args: vec![
            PcodeLiftedExpr::String {
                text: "a\\b\\c".to_string(),
            },
            PcodeLiftedExpr::String {
                text: "\\".to_string(),
            },
            PcodeLiftedExpr::Integer { value: 3 },
        ],
    };
    assert_eq!(
        evaluate_pcode_runtime_scalar_expr(
            &bounded_separator,
            &string_states,
            &scalar_states,
            &names
        ),
        Some(PcodeRuntimeScalar::Number(2.0))
    );
    assert_eq!(
        evaluate_pcode_runtime_string_expr(&padded, &string_states, &scalar_states, &names),
        Some("  xxx".to_string())
    );

    let trimmed_number = PcodeLiftedExpr::Call {
        id: 0x0210,
        args: vec![PcodeLiftedExpr::Call {
            id: 0x020e,
            args: vec![PcodeLiftedExpr::Integer { value: 8 }],
        }],
    };
    assert_eq!(
        evaluate_pcode_runtime_string_expr(&trimmed_number, &string_states, &scalar_states, &names),
        Some("8".to_string())
    );

    let bitwise_or = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Or,
        left: Box::new(PcodeLiftedExpr::Integer { value: 524288 }),
        right: Box::new(PcodeLiftedExpr::Integer { value: 16 }),
    };
    assert_eq!(
        evaluate_pcode_runtime_scalar_expr(&bitwise_or, &string_states, &scalar_states, &names),
        Some(PcodeRuntimeScalar::Number(524304.0))
    );

    let split = PcodeLiftedExpr::Call {
        id: 0x0212,
        args: vec![
            PcodeLiftedExpr::String {
                text: "alpha-beta-gamma".to_string(),
            },
            PcodeLiftedExpr::String {
                text: "-".to_string(),
            },
        ],
    };
    let mut array_states = PcodeArrayStates::new();
    array_states.insert(
        0x0300,
        evaluate_pcode_runtime_array_expr(
            &split,
            &string_states,
            &scalar_states,
            &BTreeMap::new(),
            &names,
        )
        .expect("split should produce an array"),
    );
    let second_part = PcodeLiftedExpr::Call {
        id: 0x0300,
        args: vec![PcodeLiftedExpr::Integer { value: 1 }],
    };
    assert_eq!(
        evaluate_pcode_runtime_scalar_expr_with_arrays(
            &second_part,
            &string_states,
            &scalar_states,
            &array_states,
            &names,
        ),
        Some(PcodeRuntimeScalar::String("beta".to_string()))
    );
    let replaced = PcodeLiftedExpr::Call {
        id: 0x0214,
        args: vec![
            second_part,
            PcodeLiftedExpr::String {
                text: "e".to_string(),
            },
            PcodeLiftedExpr::String {
                text: "3".to_string(),
            },
        ],
    };
    let upper_replaced = PcodeLiftedExpr::Call {
        id: 0x0216,
        args: vec![replaced],
    };
    assert_eq!(
        evaluate_pcode_runtime_string_expr_with_arrays(
            &upper_replaced,
            &string_states,
            &scalar_states,
            &array_states,
            &names,
        ),
        Some("B3TA".to_string())
    );

    let byte_extension = PcodeLiftedExpr::Call {
        id: 0x021a,
        args: vec![
            PcodeLiftedExpr::Id { id: 0x0302 },
            PcodeLiftedExpr::Id { id: 0x021c },
        ],
    };
    let names = names
        .with_identifier(0x021a, "StrConv")
        .with_identifier(0x021c, "vbUnicode")
        .with_identifier(0x0302, "suffix");
    array_states.insert(
        0x0302,
        vec![
            PcodeRuntimeScalar::Number(46.0),
            PcodeRuntimeScalar::Number(108.0),
            PcodeRuntimeScalar::Number(110.0),
            PcodeRuntimeScalar::Number(107.0),
        ]
        .into(),
    );
    assert_eq!(
        evaluate_pcode_runtime_string_expr_with_arrays(
            &byte_extension,
            &string_states,
            &scalar_states,
            &array_states,
            &names,
        ),
        Some(".lnk".to_string())
    );
}

#[test]
fn pcode_runtime_updates_indexed_array_state() {
    let names = PcodeNameMap::new().with_identifier(0x0200, "payload");
    let string_states = BTreeMap::<u16, PcodeStringState>::new();
    let scalar_states = BTreeMap::<u16, PcodeRuntimeScalar>::new();
    let mut array_states = PcodeArrayStates::new();

    assert!(set_pcode_runtime_array_index(
        &mut array_states,
        0x0200,
        &[PcodeLiftedExpr::Integer { value: 1 }],
        &PcodeLiftedExpr::Integer { value: 108 },
        &string_states,
        &scalar_states,
        &names,
    ));

    let array = &array_states[&0x0200];
    assert_eq!(array.get(&[1]), Some(&PcodeRuntimeScalar::Number(108.0)));
    assert_eq!(array.get(&[0]), None);
    assert_eq!(array.bounds(), None);
    assert_eq!(array.known_values(), None);
}

#[test]
fn execution_preview_skips_unselected_constant_if_else_branch() {
    let names = PcodeNameMap::new().with_identifier(0x0232, "Shell");

    let true_module = preview_branch_module(true, Some("false.exe"));
    let true_trace = true_module.render_execution_preview_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );
    assert!(true_trace.contains("Shell(\"calc.exe\")"));
    assert!(!true_trace.contains("false.exe"));

    let false_module = preview_branch_module(false, Some("false.exe"));
    let false_trace = false_module.render_execution_preview_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );
    assert!(!false_trace.contains("calc.exe"));
    assert!(false_trace.contains("Shell(\"false.exe\")"));
}

#[test]
fn execution_preview_selects_constant_else_if_branch() {
    let names = PcodeNameMap::new().with_identifier(0x0232, "Shell");
    let module = preview_else_if_branch_module();
    let trace = module.render_execution_preview_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );

    assert!(!trace.contains("first.exe"));
    assert!(trace.contains("Shell(\"second.exe\")"));
    assert!(!trace.contains("third.exe"));
}

#[test]
fn marker_else_block_is_false_branch_target() {
    let lines = vec![
        PcodeLiftedLine {
            index: 1,
            statements: vec![PcodeLiftedStatement::Conditional {
                name: "IfBlock",
                condition: PcodeLiftedExpr::Boolean { value: false },
            }],
        },
        PcodeLiftedLine {
            index: 2,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0200,
                value: PcodeLiftedExpr::Integer { value: -1 },
            }],
        },
        PcodeLiftedLine {
            index: 3,
            statements: vec![PcodeLiftedStatement::Marker {
                name: "ElseBlock",
                id: None,
                op_type: None,
                value: None,
                operands: Vec::new(),
            }],
        },
        PcodeLiftedLine {
            index: 4,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0200,
                value: PcodeLiftedExpr::Integer { value: 42 },
            }],
        },
        PcodeLiftedLine {
            index: 5,
            statements: vec![PcodeLiftedStatement::Opcode { name: "EndIfBlock" }],
        },
        PcodeLiftedLine {
            index: 6,
            statements: Vec::new(),
        },
    ];

    let targets = collect_structured_if_false_targets(&lines);

    assert_eq!(targets.get(&1), Some(&3));
}
