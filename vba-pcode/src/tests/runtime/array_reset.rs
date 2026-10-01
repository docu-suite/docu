use super::*;

const ITEMS: u16 = 0x0200;
const VALUES: u16 = 0x0202;
const ITEM: u16 = 0x0204;
const RESULT: u16 = 0x0206;
const CREATE: u16 = 0x0208;
const MSG: u16 = 0x020a;
const COUNTER: u16 = 0x020c;
const WRITE: u16 = 0x020e;
const KEEP: u16 = 0x0210;
const EXECUTE: u16 = 0x0212;

fn names() -> PcodeNameMap {
    PcodeNameMap::new()
        .with_identifier(ITEMS, "items")
        .with_identifier(VALUES, "values")
        .with_identifier(ITEM, "item")
        .with_identifier(RESULT, "result")
        .with_identifier(CREATE, "CreateObject")
        .with_identifier(MSG, "MsgBox")
        .with_identifier(COUNTER, "i")
        .with_identifier(WRITE, "WriteFile")
        .with_identifier(KEEP, "keep")
        .with_identifier(EXECUTE, "ExecuteExcel4Macro")
}

fn resets(name: &'static str) -> Vec<PcodeInstructionKind> {
    if name == "Erase" {
        vec![
            PcodeInstructionKind::Ld { id: ITEMS },
            PcodeInstructionKind::Ld { id: VALUES },
            PcodeInstructionKind::SimpleArg {
                opcode: 0x72,
                op_type: 0,
                name,
                value: 2,
            },
        ]
    } else {
        [ITEMS, VALUES]
            .into_iter()
            .flat_map(|id| {
                vec![
                    PcodeInstructionKind::LitDI2 { value: 2 },
                    PcodeInstructionKind::FixedOperands {
                        opcode: if name == "Redim" { 0xe4 } else { 0xe5 },
                        op_type: 0,
                        name,
                        operands: vec![id, 1, 0],
                    },
                ]
            })
            .collect()
    }
}

fn operations(body: Vec<Vec<PcodeInstructionKind>>) -> Vec<PcodeRuntimeOperation> {
    let mut lines = vec![
        vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
        vec![
            PcodeInstructionKind::LitStr {
                text: "Example.Widget".into(),
            },
            PcodeInstructionKind::ArgsLd {
                id: CREATE,
                argc: 1,
            },
            PcodeInstructionKind::Set { id: ITEM },
        ],
        vec![
            PcodeInstructionKind::Ld { id: ITEM },
            PcodeInstructionKind::LitDI2 { value: 0 },
            PcodeInstructionKind::ArgsSet { id: ITEMS, argc: 1 },
        ],
        vec![
            PcodeInstructionKind::LitDI2 { value: 73 },
            PcodeInstructionKind::LitDI2 { value: 0 },
            PcodeInstructionKind::ArgsSt {
                id: VALUES,
                argc: 1,
            },
        ],
    ];
    lines.extend(body);
    lines.extend([
        vec![
            PcodeInstructionKind::LitDI2 { value: 0 },
            PcodeInstructionKind::ArgsLd { id: ITEMS, argc: 1 },
            PcodeInstructionKind::Set { id: RESULT },
        ],
        vec![
            PcodeInstructionKind::LitDI2 { value: 0 },
            PcodeInstructionKind::ArgsLd {
                id: VALUES,
                argc: 1,
            },
            PcodeInstructionKind::ArgsCall {
                flags: 0x40,
                id: MSG,
                argc: 1,
            },
        ],
        vec![
            PcodeInstructionKind::Ld { id: ITEM },
            PcodeInstructionKind::Set { id: KEEP },
        ],
        vec![PcodeInstructionKind::EndSub],
    ]);
    let module = PcodeModule {
        module_name: "ArrayReset".into(),
        module_kind: "procedural".into(),
        stream_name: "ArrayReset".into(),
        version: Some(0x6d),
        vba_version: Some(6),
        big_endian: false,
        is_64bit: false,
        line_count: Some(lines.len()),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext::default(),
        lines: lines
            .into_iter()
            .enumerate()
            .map(|(i, kinds)| test_pcode_line(i, kinds))
            .collect(),
    };
    module.runtime_operations_with_procedure_contexts_and_call_targets(
        &[PcodeProcedureContext {
            name: "Example",
            kind: "sub",
            parameters: Vec::new(),
        }],
        &[],
        &names(),
    )
}

fn has_object(operations: &[PcodeRuntimeOperation], expected_name: &str) -> bool {
    operations.iter().any(|op| {
        matches!(
            &op.kind,
            PcodeRuntimeOperationKind::SetObjectFromCall { name, object_type, .. }
                if name == expected_name && object_type == "Example.Widget"
        )
    })
}

fn assert_reset(operations: &[PcodeRuntimeOperation]) {
    assert!(!has_object(operations, "result"), "{operations:#?}");
    assert!(has_object(operations, "keep"));
    let messages = operations
        .iter()
        .filter_map(|op| match &op.kind {
            PcodeRuntimeOperationKind::HostAction { text } if text.starts_with("MsgBox(") => {
                Some(text.as_str())
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(messages, ["MsgBox(values(0))"]);
}

#[test]
fn array_reset_invalidates_object_and_scalar_elements_without_clearing_other_variables() {
    let unchanged = operations(Vec::new());
    assert!(has_object(&unchanged, "result"));
    assert!(
        unchanged
            .iter()
            .any(|op| op.trace_record().text == "MsgBox(73)")
    );
    for name in ["Erase", "Redim", "RedimAs"] {
        assert_reset(&operations(vec![resets(name)]));
    }
}

#[test]
fn native_assignment_clears_object_elements_and_keeps_known_return_values() {
    for (formula, expected_value, expected_message) in [
        (
            "7",
            PcodeRuntimeOperationKind::SetScalar {
                name: "items".into(),
                value: PcodeRuntimeScalar::Number(7.0),
            },
            "MsgBox(7)",
        ),
        (
            "\"text\"",
            PcodeRuntimeOperationKind::SetString {
                name: "items".into(),
                value: "text".into(),
            },
            "MsgBox(\"text\")",
        ),
    ] {
        let operations = operations(vec![
            vec![
                PcodeInstructionKind::LitStr {
                    text: formula.into(),
                },
                PcodeInstructionKind::ArgsLd {
                    id: EXECUTE,
                    argc: 1,
                },
                PcodeInstructionKind::St { id: ITEMS },
            ],
            vec![
                PcodeInstructionKind::Ld { id: ITEMS },
                PcodeInstructionKind::ArgsCall {
                    flags: 0x40,
                    id: MSG,
                    argc: 1,
                },
            ],
        ]);
        assert!(!has_object(&operations, "result"), "{operations:#?}");
        assert!(has_object(&operations, "keep"));
        assert!(operations.iter().any(|op| op.kind == expected_value));
        for message in [expected_message, "MsgBox(73)"] {
            assert!(
                operations
                    .iter()
                    .any(|op| op.trace_record().text == message),
                "{operations:#?}"
            );
        }
        assert!(operations.iter().any(|op| matches!(&op.kind,
            PcodeRuntimeOperationKind::CallEvaluation { text } if text == "items(0)"
        )));
    }
}

#[test]
fn native_assignment_clears_object_elements_when_return_value_is_unknown() {
    let operations = operations(vec![vec![
        PcodeInstructionKind::LitStr {
            text: "ROW(ACTIVE.CELL())".into(),
        },
        PcodeInstructionKind::ArgsLd {
            id: EXECUTE,
            argc: 1,
        },
        PcodeInstructionKind::St { id: ITEMS },
    ]]);
    assert!(!has_object(&operations, "result"), "{operations:#?}");
    assert!(has_object(&operations, "keep"));
    assert!(operations.iter().any(|op| matches!(&op.kind,
        PcodeRuntimeOperationKind::HostAction { text }
            if text == "ExecuteExcel4Macro(\"ROW(ACTIVE.CELL())\")"
    )));
    assert!(operations.iter().any(|op| matches!(&op.kind,
        PcodeRuntimeOperationKind::CallEvaluation { text } if text == "items(0)"
    )));
    assert!(!operations.iter().any(|op| matches!(&op.kind,
        PcodeRuntimeOperationKind::SetScalar { name, .. }
            | PcodeRuntimeOperationKind::SetString { name, .. } if name == "items"
    )));
    assert!(
        operations
            .iter()
            .any(|op| op.trace_record().text == "MsgBox(73)")
    );
}

#[test]
fn array_reset_in_a_skipped_branch_keeps_existing_elements() {
    for name in ["Erase", "Redim", "RedimAs"] {
        let result = operations(vec![
            vec![
                PcodeInstructionKind::LitVarSpecial {
                    value: PcodeSpecialLiteral::False,
                },
                test_simple_instruction("IfBlock"),
            ],
            resets(name),
            vec![test_simple_instruction("EndIfBlock")],
        ]);
        assert!(has_object(&result, "result"));
        assert!(
            result
                .iter()
                .any(|op| op.trace_record().text == "MsgBox(73)")
        );
    }
}

#[test]
fn array_reset_inside_a_native_sink_loop_is_not_skipped_by_scalar_replay() {
    for name in ["Erase", "Redim", "RedimAs"] {
        let result = operations(vec![
            vec![
                PcodeInstructionKind::Ld { id: COUNTER },
                test_simple_instruction("EndForVariable"),
                PcodeInstructionKind::LitDI2 { value: 1 },
                PcodeInstructionKind::LitDI2 { value: 1 },
                test_simple_instruction("For"),
            ],
            resets(name),
            vec![PcodeInstructionKind::ArgsCall {
                flags: 0x40,
                id: WRITE,
                argc: 0,
            }],
            vec![test_simple_instruction("Next")],
        ]);
        assert_reset(&result);
        assert!(
            result
                .iter()
                .any(|op| op.trace_record().text == "WriteFile()")
        );
    }
}

#[test]
fn array_reset_inside_while_and_do_loops_is_not_skipped_by_scalar_replay() {
    for (start, end) in [("While", "Wend"), ("DoWhile", "Loop")] {
        for name in ["Erase", "Redim", "RedimAs"] {
            let result = operations(vec![
                vec![
                    PcodeInstructionKind::LitDI2 { value: 0 },
                    PcodeInstructionKind::St { id: COUNTER },
                ],
                vec![
                    PcodeInstructionKind::Ld { id: COUNTER },
                    PcodeInstructionKind::LitDI2 { value: 1 },
                    PcodeInstructionKind::BinaryOp {
                        op: PcodeBinaryOp::Lt,
                    },
                    test_simple_instruction(start),
                ],
                resets(name),
                vec![PcodeInstructionKind::ArgsCall {
                    flags: 0x40,
                    id: WRITE,
                    argc: 0,
                }],
                vec![
                    PcodeInstructionKind::LitDI2 { value: 1 },
                    PcodeInstructionKind::St { id: COUNTER },
                ],
                vec![test_simple_instruction(end)],
            ]);
            assert_reset(&result);
            assert!(
                result
                    .iter()
                    .any(|op| op.trace_record().text == "WriteFile()")
            );
        }
    }
}

#[test]
fn array_reset_with_unresolved_redim_bounds_discards_old_elements() {
    for name in ["Redim", "RedimAs"] {
        let mut instructions = resets(name);
        for instruction in &mut instructions {
            if matches!(instruction, PcodeInstructionKind::LitDI2 { .. }) {
                *instruction = PcodeInstructionKind::Ld { id: COUNTER };
            }
        }
        assert_reset(&operations(vec![instructions]));
    }
}

#[test]
fn array_reset_in_a_zero_iteration_loop_keeps_existing_elements() {
    let for_start = vec![
        PcodeInstructionKind::Ld { id: COUNTER },
        test_simple_instruction("EndForVariable"),
        PcodeInstructionKind::LitDI2 { value: 2 },
        PcodeInstructionKind::LitDI2 { value: 1 },
        test_simple_instruction("For"),
    ];
    for (start, end) in [
        (for_start, "Next"),
        (
            vec![
                PcodeInstructionKind::LitVarSpecial {
                    value: PcodeSpecialLiteral::False,
                },
                test_simple_instruction("While"),
            ],
            "Wend",
        ),
        (
            vec![
                PcodeInstructionKind::LitVarSpecial {
                    value: PcodeSpecialLiteral::True,
                },
                test_simple_instruction("DoUntil"),
            ],
            "Loop",
        ),
    ] {
        for name in ["Erase", "Redim", "RedimAs"] {
            let result = operations(vec![
                start.clone(),
                resets(name),
                vec![PcodeInstructionKind::ArgsCall {
                    flags: 0x40,
                    id: WRITE,
                    argc: 0,
                }],
                vec![test_simple_instruction(end)],
            ]);
            assert!(has_object(&result, "result"), "{end} {name}: {result:#?}");
            assert!(
                result
                    .iter()
                    .any(|op| op.trace_record().text == "MsgBox(73)")
            );
            assert!(
                !result
                    .iter()
                    .any(|op| op.trace_record().text == "WriteFile()")
            );
        }
    }
}

#[test]
fn array_reset_allows_new_object_and_scalar_assignments() {
    for name in ["Erase", "Redim", "RedimAs"] {
        let result = operations(vec![
            resets(name),
            vec![
                PcodeInstructionKind::Ld { id: ITEM },
                PcodeInstructionKind::LitDI2 { value: 0 },
                PcodeInstructionKind::ArgsSet { id: ITEMS, argc: 1 },
            ],
            vec![
                PcodeInstructionKind::LitDI2 { value: 91 },
                PcodeInstructionKind::LitDI2 { value: 0 },
                PcodeInstructionKind::ArgsSt {
                    id: VALUES,
                    argc: 1,
                },
            ],
        ]);
        assert!(has_object(&result, "result"));
        assert!(
            result
                .iter()
                .any(|op| op.trace_record().text == "MsgBox(91)")
        );
    }
}
