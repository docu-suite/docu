use super::*;
use crate::array_state::PcodeRuntimeArray;
use crate::runtime_state::PcodeRuntimeState;
use crate::value_array::evaluate_pcode_runtime_array_bound;

const ARRAY: u16 = 0x0200;
const MSG: u16 = 0x0202;

#[test]
fn unknown_array_bounds_do_not_alias_indices_or_imply_an_empty_loop() {
    assert_eq!(
        messages(vec![
            assign(&[1, 1], 73),
            assign(&[1, 2], 91),
            show(&[1, 1]),
            show(&[1, 2])
        ]),
        ["MsgBox(73)", "MsgBox(91)"]
    );
    let mut state = PcodeRuntimeState::default();
    assert!(set_pcode_runtime_array_index(
        &mut state.array_states,
        ARRAY,
        &[
            PcodeLiftedExpr::Integer { value: 1 },
            PcodeLiftedExpr::Integer { value: 2 }
        ],
        &PcodeLiftedExpr::Integer { value: 73 },
        &state.string_states,
        &state.scalar_states,
        &names()
    ));
    assert_eq!(
        evaluate_pcode_runtime_array_bound(
            "UBound",
            &[PcodeLiftedExpr::Id { id: ARRAY }],
            &state.string_states,
            &state.scalar_states,
            &state.array_states,
            &names()
        ),
        None
    );
    assert!(matches!(
        module(Vec::new()).process_redim(&statement(true, &[(0, 2), (0, 3)]), &mut state, &names()),
        Some(PcodeRuntimeOperationKind::UnresolvedValue { .. })
    ));
}

fn module(lines: Vec<Vec<PcodeInstructionKind>>) -> PcodeModule {
    PcodeModule {
        module_name: "Resize".into(),
        module_kind: "procedural".into(),
        stream_name: "Resize".into(),
        version: Some(181),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(lines.len()),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext::default(),
        lines: lines
            .into_iter()
            .enumerate()
            .map(|(index, instructions)| test_pcode_line(index, instructions))
            .collect(),
    }
}

fn names() -> PcodeNameMap {
    PcodeNameMap::new()
        .with_identifier(ARRAY, "values")
        .with_identifier(MSG, "MsgBox")
}

fn resize(preserve: bool, bounds: &[(i16, i16)]) -> Vec<PcodeInstructionKind> {
    let mut instructions = bounds
        .iter()
        .flat_map(|&(lower, upper)| {
            [
                PcodeInstructionKind::LitDI2 { value: lower },
                PcodeInstructionKind::LitDI2 { value: upper },
            ]
        })
        .collect::<Vec<_>>();
    instructions.push(PcodeInstructionKind::FixedOperands {
        opcode: 0xe4,
        op_type: if preserve { 0x10 } else { 0 },
        name: "Redim",
        operands: vec![ARRAY, bounds.len() as u16, 0],
    });
    instructions
}

fn statement(preserve: bool, bounds: &[(i16, i16)]) -> PcodeLiftedStatement {
    module(vec![resize(preserve, bounds)]).lift_lines()[0].statements[0].clone()
}

fn assign(indices: &[i16], value: i16) -> Vec<PcodeInstructionKind> {
    let mut instructions = vec![PcodeInstructionKind::LitDI2 { value }];
    instructions.extend(
        indices
            .iter()
            .map(|&value| PcodeInstructionKind::LitDI2 { value }),
    );
    instructions.push(PcodeInstructionKind::ArgsSt {
        id: ARRAY,
        argc: indices.len() as u16,
    });
    instructions
}

fn show(indices: &[i16]) -> Vec<PcodeInstructionKind> {
    let mut instructions = indices
        .iter()
        .map(|&value| PcodeInstructionKind::LitDI2 { value })
        .collect::<Vec<_>>();
    instructions.extend([
        PcodeInstructionKind::ArgsLd {
            id: ARRAY,
            argc: indices.len() as u16,
        },
        PcodeInstructionKind::ArgsCall {
            flags: 0x40,
            id: MSG,
            argc: 1,
        },
    ]);
    instructions
}

fn messages(body: Vec<Vec<PcodeInstructionKind>>) -> Vec<String> {
    let mut lines = vec![vec![PcodeInstructionKind::FuncDefn { operand: 0 }]];
    lines.extend(body);
    lines.push(vec![PcodeInstructionKind::EndSub]);
    module(lines)
        .runtime_operations_with_procedure_contexts_and_call_targets(
            &[PcodeProcedureContext {
                name: "Resize",
                kind: "sub",
                parameters: Vec::new(),
            }],
            &[],
            &names(),
        )
        .into_iter()
        .filter_map(|operation| match operation.kind {
            PcodeRuntimeOperationKind::HostAction { text } if text.starts_with("MsgBox(") => {
                Some(text)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn redim_preserve_keeps_values_and_shrinking_does_not_resurrect_removed_elements() {
    assert_eq!(
        messages(vec![
            resize(false, &[(0, 2)]),
            assign(&[0], 73),
            assign(&[2], 91),
            resize(true, &[(0, 5)]),
            show(&[0]),
            show(&[2]),
            show(&[4]),
            resize(true, &[(0, 1)]),
            show(&[0]),
            show(&[2]),
            resize(true, &[(0, 5)]),
            show(&[2]),
            assign(&[2], 19),
            show(&[2]),
            resize(false, &[(0, 5)]),
            show(&[0]),
        ]),
        [
            "MsgBox(73)",
            "MsgBox(91)",
            "MsgBox(values(4))",
            "MsgBox(73)",
            "MsgBox(values(2))",
            "MsgBox(values(2))",
            "MsgBox(19)",
            "MsgBox(values(0))"
        ]
    );
}

#[test]
fn redim_preserve_keeps_string_values_from_split_and_evaluates_old_bounds_first() {
    let module = module(Vec::new());
    let mut state = PcodeRuntimeState::default();
    let split = PcodeLiftedExpr::BuiltinCall {
        name: "Split",
        args: vec![PcodeLiftedExpr::String {
            text: "first second".into(),
        }],
    };
    let array = evaluate_pcode_runtime_array_expr(
        &split,
        &state.string_states,
        &state.scalar_states,
        &state.array_states,
        &names(),
    )
    .unwrap();
    state.array_states.insert(ARRAY, array);
    let mut resize = statement(true, &[(0, 3)]);
    let PcodeLiftedStatement::FixedAndStackOperands { stack_operands, .. } = &mut resize else {
        unreachable!()
    };
    stack_operands[1] = PcodeLiftedExpr::BuiltinCall {
        name: "UBound",
        args: vec![PcodeLiftedExpr::Id { id: ARRAY }],
    };
    assert_eq!(module.process_redim(&resize, &mut state, &names()), None);
    assert_eq!(state.array_states[&ARRAY].bounds(), Some(vec![(0, 1)]));
    assert_eq!(
        state.array_states[&ARRAY].get(&[1]),
        Some(&PcodeRuntimeScalar::String("second".into()))
    );
}

#[test]
fn redim_preserve_after_indexed_set_keeps_bounds_and_object_bindings() {
    let create = 0x204;
    let result = 0x206;
    let lines = vec![
        vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
        resize(false, &[(1, 2)]),
        vec![
            PcodeInstructionKind::LitStr {
                text: "Example.Widget".into(),
            },
            PcodeInstructionKind::ArgsLd {
                id: create,
                argc: 1,
            },
            PcodeInstructionKind::LitDI2 { value: 1 },
            PcodeInstructionKind::ArgsSet { id: ARRAY, argc: 1 },
        ],
        resize(true, &[(1, 5)]),
        vec![
            PcodeInstructionKind::LitDI2 { value: 1 },
            PcodeInstructionKind::ArgsLd { id: ARRAY, argc: 1 },
            PcodeInstructionKind::Set { id: result },
        ],
        vec![PcodeInstructionKind::EndSub],
    ];
    let operations = module(lines).runtime_operations_with_procedure_contexts_and_call_targets(
        &[PcodeProcedureContext {
            name: "Resize",
            kind: "sub",
            parameters: Vec::new(),
        }],
        &[],
        &names()
            .with_identifier(create, "CreateObject")
            .with_identifier(result, "result"),
    );
    assert!(
        operations.iter().any(|operation| matches!(&operation.kind,
            PcodeRuntimeOperationKind::SetObjectFromCall { name, object_type, .. }
                if name == "result" && object_type == "Example.Widget"
        )),
        "{operations:#?}"
    );
}

#[test]
fn redim_preserve_is_not_applied_in_skipped_branches_or_empty_loops() {
    assert_eq!(
        messages(vec![
            resize(false, &[(0, 3)]),
            assign(&[2], 73),
            vec![
                PcodeInstructionKind::LitVarSpecial {
                    value: PcodeSpecialLiteral::False
                },
                test_simple_instruction("IfBlock")
            ],
            resize(true, &[(0, 1)]),
            vec![test_simple_instruction("EndIfBlock")],
            vec![
                PcodeInstructionKind::LitVarSpecial {
                    value: PcodeSpecialLiteral::False
                },
                test_simple_instruction("While")
            ],
            resize(true, &[(0, 1)]),
            vec![test_simple_instruction("Wend")],
            show(&[2]),
        ]),
        ["MsgBox(73)"]
    );
}

#[test]
fn redim_preserve_tracks_all_indices_and_negative_lower_bounds() {
    assert_eq!(
        messages(vec![
            resize(false, &[(-2, 1), (3, 5)]),
            assign(&[-1, 4], 73),
            assign(&[-1, 5], 91),
            resize(true, &[(-2, 1), (3, 8)]),
            show(&[-1, 4]),
            show(&[-1, 5]),
            show(&[-1, 6]),
            resize(true, &[(-2, 1), (3, 4)]),
            resize(true, &[(-2, 1), (3, 8)]),
            show(&[-1, 4]),
            show(&[-1, 5]),
        ]),
        [
            "MsgBox(73)",
            "MsgBox(91)",
            "MsgBox(values(-1, 6))",
            "MsgBox(73)",
            "MsgBox(values(-1, 5))"
        ]
    );
}

#[test]
fn redim_preserve_rejects_rank_lower_bound_and_nonfinal_dimension_changes() {
    let module = module(Vec::new());
    for new_bounds in [
        vec![(0, 4)],
        vec![(1, 2), (0, 4)],
        vec![(0, 3), (0, 4)],
        vec![(0, 2), (1, 4)],
        vec![(0, 2), (0, -1)],
    ] {
        let mut state = PcodeRuntimeState::default();
        module.process_redim(&statement(false, &[(0, 2), (0, 3)]), &mut state, &names());
        state
            .array_states
            .get_mut(&ARRAY)
            .unwrap()
            .set(vec![1, 2], PcodeRuntimeScalar::String("known".into()));
        let previous = state.array_states.clone();
        assert!(
            matches!(module.process_redim(&statement(true, &new_bounds), &mut state, &names()), Some(PcodeRuntimeOperationKind::CallEvaluation { text }) if text.contains("runtime error"))
        );
        assert_eq!(state.array_states, previous);
    }
}

#[test]
fn redim_preserve_keeps_object_slots_and_drops_only_truncated_slots() {
    let module = module(Vec::new());
    let mut state = PcodeRuntimeState::default();
    module.process_redim(&statement(false, &[(1, 3)]), &mut state, &names());
    state.indexed_object_states.insert(
        ARRAY,
        BTreeMap::from([
            (vec![1], "Example.Widget".into()),
            (vec![3], "Example.Other".into()),
        ]),
    );
    module.process_redim(&statement(true, &[(1, 6)]), &mut state, &names());
    assert_eq!(state.indexed_object_states[&ARRAY].len(), 2);
    module.process_redim(&statement(true, &[(1, 2)]), &mut state, &names());
    module.process_redim(&statement(true, &[(1, 6)]), &mut state, &names());
    assert_eq!(
        state.indexed_object_states[&ARRAY],
        BTreeMap::from([(vec![1], "Example.Widget".into())])
    );
}

#[test]
fn redim_preserve_with_unknown_bounds_clears_values_and_reports_uncertainty() {
    let module = module(Vec::new());
    let mut state = PcodeRuntimeState::default();
    state
        .array_states
        .insert(ARRAY, vec![PcodeRuntimeScalar::Number(73.0)].into());
    state
        .indexed_object_states
        .insert(ARRAY, BTreeMap::from([(vec![0], "Example.Widget".into())]));
    let mut resize = statement(true, &[(0, 3)]);
    let PcodeLiftedStatement::FixedAndStackOperands { stack_operands, .. } = &mut resize else {
        unreachable!()
    };
    stack_operands[1] = PcodeLiftedExpr::Id { id: 0x999 };
    assert!(matches!(
        module.process_redim(&resize, &mut state, &names()),
        Some(PcodeRuntimeOperationKind::UnresolvedValue { .. })
    ));
    assert!(!state.array_states.contains_key(&ARRAY));
    assert!(!state.indexed_object_states.contains_key(&ARRAY));
}

#[test]
fn redim_preserve_applies_option_base_and_reports_bounds_per_dimension() {
    for base in [0, 1] {
        let module = module(vec![vec![PcodeInstructionKind::Simple {
            opcode: 0xd0,
            op_type: base,
            name: "Option",
        }]]);
        let mut state = PcodeRuntimeState::default();
        let mut resize = statement(false, &[(0, 2), (3, 5)]);
        let PcodeLiftedStatement::FixedAndStackOperands { stack_operands, .. } = &mut resize else {
            unreachable!()
        };
        stack_operands[0] = PcodeLiftedExpr::DefaultArg;
        module.process_redim(&resize, &mut state, &names());
        for (callee, dimension, expected) in [
            ("LBound", 1, base as f64),
            ("UBound", 1, 2.0),
            ("LBound", 2, 3.0),
            ("UBound", 2, 5.0),
        ] {
            assert_eq!(
                evaluate_pcode_runtime_array_bound(
                    callee,
                    &[
                        PcodeLiftedExpr::Id { id: ARRAY },
                        PcodeLiftedExpr::Integer { value: dimension }
                    ],
                    &state.string_states,
                    &state.scalar_states,
                    &state.array_states,
                    &names()
                ),
                Some(PcodeRuntimeScalar::Number(expected))
            );
        }
    }
}

#[test]
fn redim_large_bounds_store_only_known_elements() {
    let module = module(Vec::new());
    let mut state = PcodeRuntimeState::default();
    let mut resize = statement(false, &[(0, 1)]);
    let PcodeLiftedStatement::FixedAndStackOperands { stack_operands, .. } = &mut resize else {
        unreachable!()
    };
    stack_operands[1] = PcodeLiftedExpr::Integer {
        value: i64::from(i32::MAX),
    };
    module.process_redim(&resize, &mut state, &names());
    let array = state.array_states.get_mut(&ARRAY).unwrap();
    assert!(array.set(vec![i32::MAX], PcodeRuntimeScalar::Number(73.0)));
    assert!(array.known_values().is_none());
    assert!(matches!(array, PcodeRuntimeArray::Bounded { values, .. } if values.len() == 1));
}

fn typed_module() -> PcodeModule {
    let mut module = module(Vec::new());
    module.is_64bit = false;
    let table = &mut module.declaration_context.indirect_table;
    table.resize(0x60, 0);
    table[0x08..0x0c].copy_from_slice(&[0x01, 0x00, 0x00, 0x00]);
    table[0x0c] = 0x04;
    table[0x18..0x1c].copy_from_slice(&[0x01, 0x00, 0x00, 0x00]);
    table[0x1c] = 0x08;
    table[0x28..0x2c].copy_from_slice(&[0x1b, 0x08, 0x08, 0x00]);
    table[0x38..0x3c].copy_from_slice(&[0x1b, 0x08, 0x08, 0x00]);
    table[0x48..0x4c].copy_from_slice(&[0x1b, 0x08, 0x18, 0x00]);
    module
}

fn typed_resize(preserve: bool, upper: i16, descriptor: u16) -> PcodeLiftedStatement {
    let mut resize = statement(preserve, &[(0, upper)]);
    let PcodeLiftedStatement::FixedAndStackOperands {
        name,
        fixed_operands,
        ..
    } = &mut resize
    else {
        unreachable!()
    };
    *name = "RedimAs";
    fixed_operands[2] = descriptor;
    resize
}

#[test]
fn redim_preserve_checks_resolved_element_type_not_descriptor_identity() {
    let module = typed_module();
    let mut state = PcodeRuntimeState::default();
    for (preserve, descriptor, upper) in [(false, 0x28, 2), (true, 0x38, 5), (true, 0x48, 6)] {
        let resize = typed_resize(preserve, upper, descriptor);
        let result = module.process_redim(&resize, &mut state, &names());
        if descriptor == 0x48 {
            assert!(matches!(
                result,
                Some(PcodeRuntimeOperationKind::CallEvaluation { .. })
            ));
            assert_eq!(state.array_states[&ARRAY].bounds(), Some(vec![(0, 5)]));
        } else {
            assert_eq!(result, None);
            if !preserve {
                state
                    .array_states
                    .get_mut(&ARRAY)
                    .unwrap()
                    .set(vec![1], PcodeRuntimeScalar::Number(73.0));
            }
        }
        assert_eq!(
            state.array_states[&ARRAY].get(&[1]),
            Some(&PcodeRuntimeScalar::Number(73.0))
        );
    }
}

#[test]
fn redim_preserve_as_string_keeps_split_values_and_rejects_type_changes() {
    let module = typed_module();
    let names = names();
    let mut state = PcodeRuntimeState::default();
    let split = PcodeLiftedExpr::BuiltinCall {
        name: "Split",
        args: vec![PcodeLiftedExpr::String {
            text: "known tail".into(),
        }],
    };
    let array = evaluate_pcode_runtime_array_expr(
        &split,
        &state.string_states,
        &state.scalar_states,
        &state.array_states,
        &names,
    )
    .unwrap();
    state.array_states.insert(ARRAY, array);
    assert_eq!(
        module.process_redim(&typed_resize(true, 3, 0x48), &mut state, &names),
        None
    );
    assert_eq!(state.array_states[&ARRAY].element_type(), Some("String"));
    assert_eq!(
        state.array_states[&ARRAY].get(&[0]),
        Some(&PcodeRuntimeScalar::String("known".into()))
    );
    assert_eq!(
        state.array_states[&ARRAY].get(&[1]),
        Some(&PcodeRuntimeScalar::String("tail".into()))
    );
    let before = state.array_states[&ARRAY].clone();
    assert!(matches!(
        module.process_redim(&typed_resize(true, 4, 0x28), &mut state, &names),
        Some(PcodeRuntimeOperationKind::CallEvaluation { .. })
    ));
    assert_eq!(state.array_states[&ARRAY], before);
    assert_eq!(
        module.process_redim(&typed_resize(true, 0, 0x48), &mut state, &names),
        None
    );
    assert_eq!(
        module.process_redim(&typed_resize(true, 3, 0x48), &mut state, &names),
        None
    );
    assert_eq!(state.array_states[&ARRAY].get(&[1]), None);
    assert_eq!(
        state.array_states[&ARRAY].get(&[0]),
        Some(&PcodeRuntimeScalar::String("known".into()))
    );
}

#[test]
fn redim_without_as_keeps_proven_element_type_for_later_preserve() {
    let module = typed_module();
    let mut state = PcodeRuntimeState::default();
    assert_eq!(
        module.process_redim(&typed_resize(false, 1, 0x48), &mut state, &names()),
        None
    );
    assert_eq!(
        module.process_redim(&statement(false, &[(0, 2)]), &mut state, &names()),
        None
    );
    state
        .array_states
        .get_mut(&ARRAY)
        .unwrap()
        .set(vec![0], PcodeRuntimeScalar::String("known".into()));
    assert_eq!(
        module.process_redim(&typed_resize(true, 3, 0x48), &mut state, &names()),
        None
    );
    assert_eq!(state.array_states[&ARRAY].element_type(), Some("String"));
    assert_eq!(
        state.array_states[&ARRAY].get(&[0]),
        Some(&PcodeRuntimeScalar::String("known".into()))
    );
    state.array_states.get_mut(&ARRAY).unwrap().invalidate(None);
    assert_eq!(
        module.process_redim(&typed_resize(true, 4, 0x48), &mut state, &names()),
        None
    );
    assert_eq!(state.array_states[&ARRAY].element_type(), Some("String"));
    assert_eq!(state.array_states[&ARRAY].get(&[0]), None);
}

#[test]
fn redim_preserve_fixture_bytes_keep_flags_and_implicit_bounds_in_rendering() {
    // special case: byte slices from our compile-only ResizeZero fixture:
    // ReDim Preserve values(5), matrix(-2 To 1, 3 To 8), typed(0 To 5) As String.
    // sha256: b1118a8b5f1c40e9455a209b445c37761b2759833ec8ee57bb691ace90bc9ebb
    let cases: &[(&[u8], &str)] = &[
        (
            &[
                0xd1, 0x00, 0xac, 0x00, 0x05, 0x00, 0xe4, 0x40, 0x30, 0x02, 0x01, 0x00, 0x38, 0x01,
                0x00, 0x00,
            ],
            "ReDim Preserve values(5)",
        ),
        (
            &[
                0xac, 0x00, 0x02, 0x00, 0x16, 0x00, 0xac, 0x00, 0x01, 0x00, 0xac, 0x00, 0x03, 0x00,
                0xac, 0x00, 0x08, 0x00, 0xe4, 0x40, 0x32, 0x02, 0x02, 0x00, 0xc0, 0x01, 0x00, 0x00,
            ],
            "ReDim Preserve matrix((-2) To 1, 3 To 8)",
        ),
        (
            &[
                0xac, 0x00, 0x00, 0x00, 0xac, 0x00, 0x05, 0x00, 0xe5, 0x40, 0x36, 0x02, 0x01, 0x00,
                0x10, 0x02, 0x00, 0x00,
            ],
            "ReDim Preserve typed(0 To 5) As type_ref=0x0210",
        ),
    ];
    for &(compiled, expected) in cases {
        let lines = [PcodeLineInput {
            index: 0,
            flags: 0,
            length: compiled.len(),
            offset: Some(0),
        }];
        let module = PcodeModule::decode(PcodeModuleInput {
            module_name: "ResizeZero",
            module_kind: "procedural",
            stream_name: "ResizeZero",
            codepage: Some(1252),
            version: Some(181),
            vba_version: Some(7),
            big_endian: false,
            is_64bit: true,
            line_count: Some(1),
            pcode_start: Some(0),
            lines: &lines,
            compiled,
        })
        .unwrap();
        let names = PcodeNameMap::new()
            .with_identifier(0x230, "values")
            .with_identifier(0x232, "matrix")
            .with_identifier(0x236, "typed");
        assert!(
            module.lift_lines()[0]
                .statements
                .iter()
                .any(|statement| matches!(
                    statement,
                    PcodeLiftedStatement::FixedAndStackOperands { op_type: 0x10, .. }
                ))
        );
        let rendered = module.render_decompiled_trace_with_context(&[], &names);
        assert!(rendered.contains(expected), "{rendered}");
        assert!(!rendered.contains("stack_remainder"));
    }
}
