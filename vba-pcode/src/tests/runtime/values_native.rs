use super::*;

#[test]
fn pcode_runtime_resolves_literal_array_bounds_and_index_reads() {
    let names = PcodeNameMap::new().with_identifier(0x0252, "payload");
    let string_states = BTreeMap::new();
    let mut scalar_states = BTreeMap::new();
    let mut array_states = BTreeMap::new();
    let payload = PcodeLiftedExpr::Array {
        args: vec![
            PcodeLiftedExpr::Integer { value: 232 },
            PcodeLiftedExpr::Integer { value: 130 },
        ],
    };

    array_states.insert(
        0x0252,
        evaluate_pcode_runtime_array_expr(
            &payload,
            &string_states,
            &scalar_states,
            &array_states,
            &names,
        )
        .expect("array literal state"),
    );
    scalar_states.insert(0x0254, PcodeRuntimeScalar::Number(0.0));

    assert_eq!(
        evaluate_pcode_runtime_scalar_expr_with_arrays(
            &PcodeLiftedExpr::BuiltinCall {
                name: "FnUBound",
                args: vec![PcodeLiftedExpr::Id { id: 0x0252 }],
            },
            &string_states,
            &scalar_states,
            &array_states,
            &names,
        ),
        Some(PcodeRuntimeScalar::Number(1.0))
    );
    assert_eq!(
        evaluate_pcode_runtime_scalar_expr_with_arrays(
            &PcodeLiftedExpr::Call {
                id: 0x0252,
                args: vec![PcodeLiftedExpr::Id { id: 0x0254 }],
            },
            &string_states,
            &scalar_states,
            &array_states,
            &names,
        ),
        Some(PcodeRuntimeScalar::Number(232.0))
    );
}

#[test]
fn pcode_preview_emits_byte_array_values_for_native_arguments() {
    let names = PcodeNameMap::new().with_identifier(0x0252, "payload");
    let mut operations = Vec::new();
    let string_states = BTreeMap::new();
    let scalar_states = BTreeMap::new();
    let mut array_states = BTreeMap::new();
    let mut emitted_string_values = BTreeMap::new();
    let mut emitted_byte_values = BTreeMap::new();
    let mut emitted_scalar_values = BTreeMap::new();
    let mut emitted_unresolved_values = BTreeMap::new();
    array_states.insert(
        0x0252,
        vec![
            PcodeRuntimeScalar::Number(0x41 as f64),
            PcodeRuntimeScalar::Number(0x42 as f64),
        ]
        .into(),
    );
    let arg = PcodeLiftedExpr::Id { id: 0x0252 };

    push_pcode_preview_argument_values(
        &mut operations,
        "Module1",
        7,
        Some(PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }),
        &[&arg],
        &string_states,
        &scalar_states,
        &array_states,
        &BTreeMap::new(),
        &mut emitted_string_values,
        &mut emitted_byte_values,
        &mut emitted_scalar_values,
        &BTreeMap::new(),
        &mut emitted_unresolved_values,
        &names,
    );

    assert_eq!(operations.len(), 1);
    assert_eq!(
        operations[0].kind,
        PcodeRuntimeOperationKind::SetBytes {
            name: "payload".to_string(),
            bytes: vec![0x41, 0x42],
        }
    );
    assert_eq!(
        operations[0].trace_record().text,
        "payload -> BYTES[2](41 42)"
    );
}

#[test]
fn pcode_loop_body_replay_excludes_trailing_for_control_line() {
    let lines = vec![
        PcodeLiftedLine {
            index: 62,
            statements: vec![PcodeLiftedStatement::StackOperands {
                name: "For",
                operands: Vec::new(),
            }],
        },
        PcodeLiftedLine {
            index: 63,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0300,
                value: PcodeLiftedExpr::Id { id: 0x0302 },
            }],
        },
        PcodeLiftedLine {
            index: 64,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0304,
                value: PcodeLiftedExpr::Call {
                    id: 0x0306,
                    args: Vec::new(),
                },
            }],
        },
        PcodeLiftedLine {
            index: 65,
            statements: vec![PcodeLiftedStatement::Opcode { name: "NextVar" }],
        },
        PcodeLiftedLine {
            index: 66,
            statements: vec![PcodeLiftedStatement::Call {
                flags: 0x40,
                id: 0x0308,
                args: Vec::new(),
            }],
        },
    ];
    let loop_range = PcodeLoopRange {
        kind: PcodeLoopKind::For,
        start_line: 62,
        end_line: 66,
        exit_line: Some(66),
    };

    let body_lines = pcode_replayable_loop_body_lines(&lines, &loop_range);

    assert_eq!(
        body_lines.iter().map(|line| line.index).collect::<Vec<_>>(),
        vec![63, 64]
    );
}

#[test]
fn pcode_loop_sink_detection_uses_declared_native_aliases() {
    let names = PcodeNameMap::new().with_identifier(0x0306, "WriteStuff");
    let native_bindings = BTreeMap::from([(
        "writestuff".to_string(),
        PcodeNativeBinding {
            module: "kernel32".to_string(),
            procedure: "WriteProcessMemory".to_string(),
            arg_count: 5,
        },
    )]);
    let line = PcodeLiftedLine {
        index: 64,
        statements: vec![PcodeLiftedStatement::Assign {
            assignment: PcodeAssignmentKind::St,
            target: 0x0304,
            value: PcodeLiftedExpr::Call {
                id: 0x0306,
                args: Vec::new(),
            },
        }],
    };

    assert!(pcode_loop_body_contains_native_sink(
        &[&line],
        &native_bindings,
        &names,
    ));
}

#[test]
fn pcode_preview_renders_byte_arrays_in_native_copy_arguments() {
    let names = PcodeNameMap::new().with_identifier(0x0252, "payload");
    let mut operations = Vec::new();
    let string_states = BTreeMap::new();
    let scalar_states = BTreeMap::new();
    let mut array_states = BTreeMap::new();
    let mut emitted_string_values = BTreeMap::new();
    let mut emitted_byte_values = BTreeMap::new();
    let mut emitted_scalar_values = BTreeMap::new();
    let mut emitted_unresolved_values = BTreeMap::new();
    let native_bindings = BTreeMap::from([(
        "rtlmovememory".to_string(),
        PcodeNativeBinding {
            module: "kernel32".to_string(),
            procedure: "RtlMoveMemory".to_string(),
            arg_count: 3,
        },
    )]);
    array_states.insert(
        0x0252,
        vec![
            PcodeRuntimeScalar::Number(0x41 as f64),
            PcodeRuntimeScalar::Number(0x42 as f64),
        ]
        .into(),
    );
    let args = vec![
        PcodeLiftedExpr::Integer { value: 4096 },
        PcodeLiftedExpr::Id { id: 0x0252 },
        PcodeLiftedExpr::Integer { value: 2 },
    ];

    push_pcode_preview_host_action(
        &mut operations,
        "Module1",
        7,
        Some(PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }),
        "RtlMoveMemory".to_string(),
        &args,
        &string_states,
        &scalar_states,
        &array_states,
        &BTreeMap::new(),
        &mut emitted_string_values,
        &mut emitted_byte_values,
        &mut emitted_scalar_values,
        &BTreeMap::new(),
        &mut emitted_unresolved_values,
        &native_bindings,
        &names,
    );

    assert_eq!(operations.len(), 2);
    assert_eq!(
        operations[0].trace_record().text,
        "payload -> BYTES[2](41 42)"
    );
    assert_eq!(
        operations[1].kind,
        PcodeRuntimeOperationKind::HostAction {
            text: "kernel32!RtlMoveMemory(4096, BYTES[2](41 42), 2)".to_string(),
        }
    );
}

#[test]
fn pcode_preview_renders_scalar_byte_native_copy_arguments_when_size_is_one() {
    let names = PcodeNameMap::new().with_identifier(0x0252, "byteValue");
    let mut operations = Vec::new();
    let string_states = BTreeMap::new();
    let mut scalar_states = BTreeMap::new();
    let array_states = BTreeMap::new();
    let mut emitted_string_values = BTreeMap::new();
    let mut emitted_byte_values = BTreeMap::new();
    let mut emitted_scalar_values = BTreeMap::new();
    let mut emitted_unresolved_values = BTreeMap::new();
    let native_bindings = BTreeMap::from([(
        "rtlmovememory".to_string(),
        PcodeNativeBinding {
            module: "kernel32".to_string(),
            procedure: "RtlMoveMemory".to_string(),
            arg_count: 3,
        },
    )]);
    scalar_states.insert(0x0252, PcodeRuntimeScalar::Number(0xe8 as f64));
    let args = vec![
        PcodeLiftedExpr::Integer { value: 4096 },
        PcodeLiftedExpr::Id { id: 0x0252 },
        PcodeLiftedExpr::Integer { value: 1 },
    ];

    push_pcode_preview_host_action(
        &mut operations,
        "Module1",
        7,
        Some(PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }),
        "RtlMoveMemory".to_string(),
        &args,
        &string_states,
        &scalar_states,
        &array_states,
        &BTreeMap::new(),
        &mut emitted_string_values,
        &mut emitted_byte_values,
        &mut emitted_scalar_values,
        &BTreeMap::new(),
        &mut emitted_unresolved_values,
        &native_bindings,
        &names,
    );

    assert_eq!(
        operations[1].kind,
        PcodeRuntimeOperationKind::HostAction {
            text: "kernel32!RtlMoveMemory(4096, BYTES[1](E8), 1)".to_string(),
        }
    );
}
