use std::array::from_fn;

use super::*;
use crate::runtime_declarations::PcodeModuleDeclarations;
use crate::runtime_state::PcodeRuntimeState;

fn declaration(
    id: u16,
    op_type: u16,
    mut operands: Vec<PcodeInstructionKind>,
) -> Vec<PcodeInstructionKind> {
    operands.push(PcodeInstructionKind::DwordArg {
        opcode: 0xf2,
        op_type,
        name: "VarDefn",
        value: (id - 0x0200) as u32 * 8,
    });
    operands
}

fn module(lines: Vec<Vec<PcodeInstructionKind>>) -> PcodeModule {
    let mut indirect_table = vec![0; 128];
    for id in (0x0200u16..=0x020e).step_by(2) {
        let offset = (id - 0x0200) as usize * 8;
        indirect_table[offset + 2..offset + 4].copy_from_slice(&id.to_le_bytes());
    }
    PcodeModule {
        module_name: "Declarations".into(),
        module_kind: "procedural".into(),
        stream_name: "Declarations".into(),
        version: Some(0x6d),
        vba_version: Some(6),
        big_endian: false,
        is_64bit: false,
        line_count: Some(lines.len()),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext {
            indirect_table,
            ..Default::default()
        },
        lines: lines
            .into_iter()
            .enumerate()
            .map(|(i, kinds)| test_pcode_line(i, kinds))
            .collect(),
    }
}

fn names() -> PcodeNameMap {
    PcodeNameMap::new()
        .with_identifier(0x0200, "firstSlot")
        .with_identifier(0x0202, "nextSlot")
        .with_identifier(0x0204, "label")
        .with_identifier(0x0206, "item")
        .with_identifier(0x0208, "items")
        .with_identifier(0x020a, "localOnly")
        .with_identifier(0x020c, "mutable")
        .with_identifier(0x020e, "unknown")
        .with_identifier(0x0210, "MsgBox")
        .with_constructor_type(0x0300, "Example.Widget")
}

fn emit(id: u16) -> Vec<PcodeInstructionKind> {
    vec![
        PcodeInstructionKind::Ld { id },
        PcodeInstructionKind::ArgsCall {
            flags: 0x40,
            id: 0x0210,
            argc: 1,
        },
    ]
}

fn context(name: &str) -> PcodeProcedureContext<'_> {
    PcodeProcedureContext {
        name,
        kind: "sub",
        parameters: Vec::new(),
    }
}

fn host_actions(operations: &[PcodeRuntimeOperation]) -> Vec<&str> {
    operations
        .iter()
        .filter_map(|operation| match &operation.kind {
            PcodeRuntimeOperationKind::HostAction { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

fn fixed_array(id: u16, lower: i16, upper: i16) -> Vec<PcodeInstructionKind> {
    declaration(
        id,
        1,
        vec![
            PcodeInstructionKind::LitDI2 { value: lower },
            PcodeInstructionKind::LitDI2 { value: upper },
        ],
    )
}

fn write_item(index: i16, value: i16) -> Vec<PcodeInstructionKind> {
    vec![
        PcodeInstructionKind::LitDI2 { value },
        PcodeInstructionKind::LitDI2 { value: index },
        PcodeInstructionKind::ArgsSt {
            id: 0x0208,
            argc: 1,
        },
    ]
}

fn show_item(index: i16) -> Vec<PcodeInstructionKind> {
    vec![
        PcodeInstructionKind::LitDI2 { value: index },
        PcodeInstructionKind::ArgsLd {
            id: 0x0208,
            argc: 1,
        },
        PcodeInstructionKind::ArgsCall {
            flags: 0x40,
            id: 0x0210,
            argc: 1,
        },
    ]
}

fn show_upper_bound() -> Vec<PcodeInstructionKind> {
    vec![
        PcodeInstructionKind::Ld { id: 0x0208 },
        PcodeInstructionKind::SimpleArg {
            opcode: 0,
            op_type: 0,
            name: "FnUBound",
            value: 0,
        },
        PcodeInstructionKind::ArgsCall {
            flags: 0x40,
            id: 0x0210,
            argc: 1,
        },
    ]
}

fn erase_items() -> Vec<PcodeInstructionKind> {
    vec![
        PcodeInstructionKind::Ld { id: 0x0208 },
        PcodeInstructionKind::SimpleArg {
            opcode: 0x71,
            op_type: 0,
            name: "Erase",
            value: 1,
        },
    ]
}

#[test]
fn dim_scope_keeps_module_bounds_and_does_not_clear_late_local_writes() {
    let module = module(vec![
        fixed_array(0x0208, 0, 1),
        vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
        write_item(0, 73),
        show_item(0),
        show_upper_bound(),
        vec![PcodeInstructionKind::EndSub],
        vec![PcodeInstructionKind::FuncDefn { operand: 1 }],
        write_item(0, 91),
        fixed_array(0x0208, 0, 2),
        show_item(0),
        show_upper_bound(),
        vec![PcodeInstructionKind::EndSub],
        vec![PcodeInstructionKind::FuncDefn { operand: 2 }],
        show_item(0),
        show_upper_bound(),
        vec![PcodeInstructionKind::EndSub],
    ]);
    let operations = module.runtime_operations_with_procedure_contexts_and_call_targets(
        &[
            context("ModuleFirst"),
            context("Local"),
            context("ModuleNext"),
        ],
        &[],
        &names(),
    );
    assert_eq!(
        host_actions(&operations),
        [
            "MsgBox(73)",
            "MsgBox(1)",
            "MsgBox(91)",
            "MsgBox(2)",
            "MsgBox(items(0))",
            "MsgBox(1)",
        ]
    );
}

#[test]
fn dim_scope_includes_skipped_declarations_and_local_constant_bounds() {
    let module = module(vec![
        vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
        vec![
            PcodeInstructionKind::LitDI2 { value: 0 },
            PcodeInstructionKind::Simple {
                opcode: 0,
                op_type: 0,
                name: "IfBlock",
            },
        ],
        declaration(
            0x0208,
            1,
            vec![
                PcodeInstructionKind::LitDI2 { value: 0 },
                PcodeInstructionKind::Ld { id: 0x0200 },
            ],
        ),
        declaration(0x0200, 2, vec![PcodeInstructionKind::LitDI2 { value: 2 }]),
        vec![PcodeInstructionKind::Simple {
            opcode: 0,
            op_type: 0,
            name: "EndIfBlock",
        }],
        write_item(0, 73),
        show_item(0),
        show_upper_bound(),
        vec![PcodeInstructionKind::EndSub],
    ]);
    let operations = module.runtime_operations_with_procedure_contexts_and_call_targets(
        &[context("Skipped")],
        &[],
        &names(),
    );
    assert_eq!(host_actions(&operations), ["MsgBox(73)", "MsgBox(2)"]);
}

#[test]
fn declarations_on_the_same_line_keep_source_order_for_constant_bounds() {
    let mut same_line = declaration(0x0202, 2, vec![PcodeInstructionKind::LitDI2 { value: 2 }]);
    same_line.extend(declaration(
        0x0200,
        2,
        vec![PcodeInstructionKind::Ld { id: 0x0202 }],
    ));
    same_line.extend(declaration(
        0x0208,
        1,
        vec![
            PcodeInstructionKind::LitDI2 { value: 0 },
            PcodeInstructionKind::Ld { id: 0x0200 },
        ],
    ));
    for local in [false, true] {
        let start = vec![PcodeInstructionKind::FuncDefn { operand: 0 }];
        let mut lines = if local {
            vec![start, same_line.clone()]
        } else {
            vec![same_line.clone(), start]
        };
        lines.extend([
            emit(0x0200),
            show_upper_bound(),
            vec![PcodeInstructionKind::EndSub],
        ]);
        let operations = module(lines).runtime_operations_with_procedure_contexts_and_call_targets(
            &[context("SameLine")],
            &[],
            &names(),
        );
        assert_eq!(host_actions(&operations), ["MsgBox(2)", "MsgBox(2)"]);
    }
}

#[test]
fn dim_scope_parameters_and_scalar_locals_shadow_module_array_bounds() {
    let module = module(vec![
        fixed_array(0x0208, 0, 1),
        vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
        show_upper_bound(),
        declaration(0x0208, 0, Vec::new()),
        vec![PcodeInstructionKind::EndSub],
        vec![PcodeInstructionKind::FuncDefn { operand: 1 }],
        show_upper_bound(),
        vec![PcodeInstructionKind::EndSub],
        vec![PcodeInstructionKind::FuncDefn { operand: 2 }],
        show_upper_bound(),
        vec![PcodeInstructionKind::EndSub],
    ]);
    let mut parameter = context("Parameter");
    parameter.parameters.push(PcodeProcedureParameter {
        name: "ITEMS",
        typ: Some("Variant"),
    });
    let operations = module.runtime_operations_with_procedure_contexts_and_call_targets(
        &[context("Local"), parameter, context("Module")],
        &[],
        &names(),
    );
    assert_eq!(
        host_actions(&operations),
        [
            "MsgBox(UBound(items))",
            "MsgBox(UBound(items))",
            "MsgBox(1)"
        ]
    );
}

#[test]
fn erase_fixed_array_keeps_bounds_but_discards_old_elements() {
    let module = module(vec![
        vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
        fixed_array(0x0208, 0, 1),
        write_item(0, 73),
        erase_items(),
        show_item(0),
        show_upper_bound(),
        write_item(1, 91),
        show_item(1),
        write_item(2, 19),
        show_item(2),
        show_upper_bound(),
        vec![PcodeInstructionKind::EndSub],
    ]);
    let operations = module.runtime_operations_with_procedure_contexts_and_call_targets(
        &[context("Erase")],
        &[],
        &names(),
    );
    assert_eq!(
        host_actions(&operations),
        [
            "MsgBox(items(0))",
            "MsgBox(1)",
            "MsgBox(91)",
            "MsgBox(items(2))",
            "MsgBox(1)",
        ]
    );
}

#[test]
fn erase_fixed_array_keeps_type_and_all_dimensions_without_copying_its_declaration() {
    let mut module = module(vec![
        declaration(
            0x0208,
            1,
            vec![
                PcodeInstructionKind::LitDI2 { value: -1 },
                PcodeInstructionKind::LitDI2 { value: 1 },
                PcodeInstructionKind::LitDI2 { value: 2 },
                PcodeInstructionKind::LitDI2 { value: 3 },
            ],
        ),
        vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
        vec![PcodeInstructionKind::EndSub],
    ]);
    let table = &mut module.declaration_context.indirect_table;
    table[0x40] = 0x20;
    table[0x4c] = 12;
    table[0x4e..0x50].copy_from_slice(&0xffffu16.to_le_bytes());
    let lines = module.lift_lines();
    let declarations = PcodeModuleDeclarations::collect(&module, &lines, &[], &names());
    let mut state = PcodeRuntimeState::default();
    declarations.seed_procedure(&module, 0, &mut state, &names());
    state
        .array_states
        .get_mut(&0x0208)
        .unwrap()
        .set(vec![-1, 2], PcodeRuntimeScalar::Number(73.0));
    state.indexed_object_states.insert(
        0x0208,
        BTreeMap::from([(vec![1, 3], "Example.Widget".into())]),
    );
    state.emitted_byte_values.insert(0x0208, vec![73]);
    assert!(crate::runtime_assignment::try_pcode_array_assignment(
        &mut state,
        0x020a,
        &PcodeLiftedExpr::Id { id: 0x0208 },
        &names(),
    ));
    assert!(!state.fixed_array_declarations.contains_key(&0x020a));
    state.erase_array(0x0208);
    let array = &state.array_states[&0x0208];
    assert_eq!(array.bounds(), Some(vec![(-1, 1), (2, 3)]));
    assert_eq!(array.element_type(), Some("Variant"));
    assert_eq!(array.get(&[-1, 2]), None);
    assert!(!state.indexed_object_states.contains_key(&0x0208));
    assert!(!state.emitted_byte_values.contains_key(&0x0208));
    assert_eq!(
        state.array_states[&0x020a].get(&[-1, 2]),
        Some(&PcodeRuntimeScalar::Number(73.0))
    );
    state.erase_array(0x020a);
    assert!(!state.array_states.contains_key(&0x020a));
    assert!(!state.indexed_object_states.contains_key(&0x020a));
    state.clear_procedure();
    assert!(state.fixed_array_declarations.is_empty());
}

#[test]
fn dim_scope_does_not_guess_duplicate_or_unresolved_array_bounds() {
    let module = module(vec![
        fixed_array(0x0208, 0, 1),
        vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
        fixed_array(0x0208, 0, 2),
        fixed_array(0x0208, 0, 3),
        show_upper_bound(),
        vec![PcodeInstructionKind::EndSub],
        vec![PcodeInstructionKind::FuncDefn { operand: 1 }],
        declaration(
            0x0208,
            1,
            vec![
                PcodeInstructionKind::LitDI2 { value: 0 },
                PcodeInstructionKind::Ld { id: 0x020e },
            ],
        ),
        show_upper_bound(),
        vec![PcodeInstructionKind::EndSub],
    ]);
    let operations = module.runtime_operations_with_procedure_contexts_and_call_targets(
        &[context("Duplicate"), context("Unknown")],
        &[],
        &names(),
    );
    assert_eq!(
        host_actions(&operations),
        ["MsgBox(UBound(items))", "MsgBox(UBound(items))"]
    );
}

#[test]
fn redim_does_not_replace_a_fixed_declaration_or_its_values() {
    for preserve in [false, true] {
        let module = module(vec![
            vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
            fixed_array(0x0208, 0, 1),
            write_item(0, 73),
            vec![
                PcodeInstructionKind::LitDI2 { value: 0 },
                PcodeInstructionKind::LitDI2 { value: 2 },
                PcodeInstructionKind::FixedOperands {
                    opcode: 0xe4,
                    op_type: if preserve { 0x10 } else { 0 },
                    name: "Redim",
                    operands: vec![0x0208, 1, 0],
                },
            ],
            show_item(0),
            show_upper_bound(),
            vec![PcodeInstructionKind::EndSub],
        ]);
        let operations = module.runtime_operations_with_procedure_contexts_and_call_targets(
            &[context("Fixed")],
            &[],
            &names(),
        );
        assert_eq!(host_actions(&operations), ["MsgBox(73)", "MsgBox(1)"]);
        assert!(operations.iter().any(|operation| matches!(&operation.kind,
            PcodeRuntimeOperationKind::CallEvaluation { text } if text.contains("fixed-size array cannot be resized")
        )));
    }
}

#[test]
fn fixed_array_declarations_keep_proven_bounds_and_complete_byte_values() {
    for (option_base, explicit_lower, lower, erase) in [
        (0, false, 0, false),
        (1, false, 1, false),
        (1, true, -2, false),
        (0, false, 0, true),
        (1, false, 1, true),
        (1, true, -2, true),
    ] {
        let upper = lower + 3;
        let mut lines = vec![
            vec![PcodeInstructionKind::Simple {
                opcode: 0,
                op_type: option_base,
                name: "Option",
            }],
            vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
            declaration(
                0x0208,
                1,
                vec![
                    if explicit_lower {
                        PcodeInstructionKind::LitDI2 { value: lower }
                    } else {
                        PcodeInstructionKind::Simple {
                            opcode: 0xd1,
                            op_type: 0,
                            name: "OptionBase",
                        }
                    },
                    PcodeInstructionKind::LitDI2 { value: upper },
                ],
            ),
        ];
        if erase {
            lines.push(write_item(lower, 73));
            lines.push(erase_items());
        }
        for name in ["FnLBound", "FnUBound"] {
            lines.push(vec![
                PcodeInstructionKind::Ld { id: 0x0208 },
                PcodeInstructionKind::SimpleArg {
                    opcode: 0,
                    op_type: 0,
                    name,
                    value: 0,
                },
                PcodeInstructionKind::ArgsCall {
                    flags: 0x40,
                    id: 0x0210,
                    argc: 1,
                },
            ]);
        }
        for (offset, value) in b"test".iter().enumerate() {
            lines.push(vec![
                PcodeInstructionKind::LitDI2 {
                    value: *value as i16,
                },
                PcodeInstructionKind::LitDI2 {
                    value: lower + offset as i16,
                },
                PcodeInstructionKind::ArgsSt {
                    id: 0x0208,
                    argc: 1,
                },
            ]);
        }
        lines.push(vec![
            PcodeInstructionKind::Ld { id: 0x0208 },
            PcodeInstructionKind::Ld { id: 0x0218 },
            PcodeInstructionKind::ArgsLd {
                id: 0x0216,
                argc: 2,
            },
            PcodeInstructionKind::ArgsCall {
                flags: 0x40,
                id: 0x0210,
                argc: 1,
            },
        ]);
        lines.push(vec![PcodeInstructionKind::EndSub]);
        let mut module = module(lines);
        let table = &mut module.declaration_context.indirect_table;
        table[0x40] = 0x20;
        table[0x4c] = 17;
        table[0x4e..0x50].copy_from_slice(&0xffffu16.to_le_bytes());
        let names = names()
            .with_identifier(0x0216, "StrConv")
            .with_identifier(0x0218, "vbUnicode");
        let bounds = if explicit_lower {
            format!("{lower} To {upper}")
        } else {
            upper.to_string()
        };
        assert!(
            module
                .render_lifted_ir_with_context(&names)
                .contains(&format!("items As Byte dimensions=[{bounds}]"))
        );
        let operations = module.runtime_operations_with_procedure_contexts_and_call_targets(
            &[context("FixedArray")],
            &[],
            &names,
        );
        assert_eq!(
            host_actions(&operations),
            [
                format!("MsgBox({lower})"),
                format!("MsgBox({upper})"),
                "MsgBox(\"test\")".into(),
            ]
        );
    }
}

#[test]
fn module_constants_seed_each_procedure_and_fold_indexed_object_stores() {
    let mut lines = vec![
        declaration(0x0200, 2, vec![PcodeInstructionKind::LitDI2 { value: 0 }]),
        declaration(
            0x0202,
            2,
            vec![
                PcodeInstructionKind::Ld { id: 0x0200 },
                PcodeInstructionKind::LitDI2 { value: 1 },
                PcodeInstructionKind::BinaryOp {
                    op: PcodeBinaryOp::Add,
                },
            ],
        ),
        declaration(
            0x0204,
            2,
            vec![PcodeInstructionKind::LitStr {
                text: "example".into(),
            }],
        ),
        declaration(0x020c, 0, Vec::new()),
    ];
    for index in 0..2 {
        lines.push(vec![PcodeInstructionKind::FuncDefn { operand: index }]);
        lines.push(vec![
            PcodeInstructionKind::Named {
                opcode: 0,
                op_type: 0,
                name: "New",
                id: 0x0300,
            },
            PcodeInstructionKind::Set { id: 0x0206 },
        ]);
        for id in [0x0200, 0x0202] {
            lines.push(vec![
                PcodeInstructionKind::Ld { id: 0x0206 },
                PcodeInstructionKind::Ld { id },
                PcodeInstructionKind::ArgsSet {
                    id: 0x0208,
                    argc: 1,
                },
            ]);
        }
        lines.push(emit(0x0204));
        if index == 0 {
            lines.push(vec![
                PcodeInstructionKind::LitDI2 { value: 7 },
                PcodeInstructionKind::St { id: 0x020c },
            ]);
        }
        lines.push(emit(0x020c));
        lines.push(vec![PcodeInstructionKind::EndSub]);
    }
    let module = module(lines);
    let operations = module.runtime_operations_with_procedure_contexts_and_call_targets(
        &[context("First"), context("Second")],
        &[],
        &names(),
    );
    for procedure in ["First", "Second"] {
        for index in [0, 1] {
            assert!(operations.iter().any(|operation| {
                operation.procedure.as_deref() == Some(procedure)
                    && matches!(
                        &operation.kind,
                        PcodeRuntimeOperationKind::SetObjectFromCall { name, object_type, source }
                            if name == &format!("items({index})")
                                && object_type == "Example.Widget"
                                && source == "item"
                    )
            }));
        }
    }
    assert_eq!(
        host_actions(&operations),
        [
            "MsgBox(\"example\")",
            "MsgBox(7)",
            "MsgBox(\"example\")",
            "MsgBox(mutable)"
        ]
    );
}

#[test]
fn local_declarations_and_parameters_shadow_module_constants_without_leaking() {
    let module = module(vec![
        declaration(0x0200, 2, vec![PcodeInstructionKind::LitDI2 { value: 1 }]),
        vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
        emit(0x0200),
        declaration(0x0200, 0, Vec::new()),
        declaration(0x020a, 2, vec![PcodeInstructionKind::LitDI2 { value: 9 }]),
        emit(0x020a),
        vec![PcodeInstructionKind::EndSub],
        vec![PcodeInstructionKind::FuncDefn { operand: 1 }],
        emit(0x0200),
        vec![PcodeInstructionKind::EndSub],
        vec![PcodeInstructionKind::FuncDefn { operand: 2 }],
        declaration(0x0200, 2, vec![PcodeInstructionKind::LitDI2 { value: 3 }]),
        emit(0x0200),
        vec![PcodeInstructionKind::EndSub],
        vec![PcodeInstructionKind::FuncDefn { operand: 3 }],
        emit(0x0200),
        emit(0x020a),
        vec![PcodeInstructionKind::EndSub],
    ]);
    let mut parameter = context("Parameter");
    parameter.parameters.push(PcodeProcedureParameter {
        name: "FIRSTslot",
        typ: None,
    });
    let operations = module.runtime_operations_with_procedure_contexts_and_call_targets(
        &[
            context("Local"),
            parameter,
            context("LocalConstant"),
            context("Module"),
        ],
        &[],
        &names(),
    );
    assert_eq!(
        host_actions(&operations),
        [
            "MsgBox(firstSlot)",
            "MsgBox(9)",
            "MsgBox(firstSlot)",
            "MsgBox(3)",
            "MsgBox(1)",
            "MsgBox(localOnly)"
        ]
    );

    // Scope follows FuncDefn/EndSub, not optional procedure labels.
    let unnamed =
        module.runtime_operations_with_procedure_contexts_and_call_targets(&[], &[], &names());
    assert_eq!(host_actions(&unnamed).last(), Some(&"MsgBox(localOnly)"));
}

#[test]
fn module_constants_do_not_evaluate_calls_or_ambiguous_declarations() {
    let module = module(vec![
        declaration(0x0200, 2, vec![PcodeInstructionKind::LitDI2 { value: 1 }]),
        declaration(0x0202, 2, vec![PcodeInstructionKind::Ld { id: 0x0200 }]),
        declaration(0x0200, 2, vec![PcodeInstructionKind::LitDI2 { value: 2 }]),
        declaration(
            0x0204,
            2,
            vec![
                PcodeInstructionKind::LitStr { text: "abc".into() },
                PcodeInstructionKind::UnaryOp {
                    op: PcodeUnaryOp::FnLen,
                },
            ],
        ),
        declaration(0x020e, 2, vec![PcodeInstructionKind::Ld { id: 0x020c }]),
        vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
        emit(0x0200),
        emit(0x0202),
        emit(0x0204),
        emit(0x020e),
        vec![PcodeInstructionKind::EndSub],
    ]);
    let operations = module.runtime_operations_with_procedure_contexts_and_call_targets(
        &[context("Example")],
        &[],
        &names(),
    );
    assert_eq!(
        host_actions(&operations),
        [
            "MsgBox(firstSlot)",
            "MsgBox(nextSlot)",
            "MsgBox(label)",
            "MsgBox(unknown)"
        ]
    );
}

#[test]
fn vba7_high_index_constant_names_keep_their_compiled_values() {
    // Observed descriptor IDs and declaration bytes, independent of the ID encoder.
    // sha256: 08e387fe6398e4dc400009134edd728981e64a23f9d749a256bec09148b2a831
    let compiled = [
        0x5d, 0x44, 0xac, 0x00, 0x03, 0x00, 0xf2, 0x08, 0x80, 0x00, 0x00, 0x00, 0x5d, 0x44, 0xac,
        0x00, 0x01, 0x00, 0xf2, 0x08, 0x98, 0x00, 0x00, 0x00, 0x5d, 0x44, 0xac, 0x00, 0x02, 0x00,
        0xf2, 0x08, 0xb0, 0x00, 0x00, 0x00,
    ];
    let lines: [_; 3] = from_fn(|index| PcodeLineInput {
        index,
        flags: 0,
        length: 12,
        offset: Some(index * 12),
    });
    let mut module = PcodeModule::decode(PcodeModuleInput {
        module_name: "Constants",
        module_kind: "procedural",
        stream_name: "Constants",
        codepage: Some(1252),
        version: Some(0xa3),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: false,
        line_count: Some(3),
        pcode_start: Some(0),
        lines: &lines,
        compiled: &compiled,
    })
    .expect("constant declarations decode");
    let mut indirect_table = vec![0; 0xc8];
    for (offset, id) in [(0x80, 0x0490u16), (0x98, 0x0492), (0xb0, 0x0494)] {
        indirect_table[offset..offset + 24].copy_from_slice(&[
            0x40, 0x94, 0, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x4c, 0, 0xff, 0xff,
            0, 0, 0, 0, 0, 0, 0, 0,
        ]);
        indirect_table[offset + 2..offset + 4].copy_from_slice(&id.to_le_bytes());
    }
    module.declaration_context.indirect_table = indirect_table;
    let mut identifiers = vec![String::new(); 0x147];
    identifiers[0x144] = "DMDUP_HORIZONTAL".into();
    identifiers[0x145] = "DMDUP_SIMPLEX".into();
    identifiers[0x146] = "DMDUP_VERTICAL".into();
    let names = PcodeNameMap::from_project_identifiers(&identifiers, Some(7), false)
        .with_identifier(0x0210, "MsgBox");
    let ir = module.render_lifted_ir_with_context(&names);
    for declaration in [
        "DMDUP_HORIZONTAL = 3",
        "DMDUP_SIMPLEX = 1",
        "DMDUP_VERTICAL = 2",
    ] {
        assert!(ir.contains(declaration), "missing {declaration}: {ir}");
    }
    module.lines.push(test_pcode_line(
        3,
        vec![PcodeInstructionKind::FuncDefn { operand: 0 }],
    ));
    for (index, name) in ["DMDUP_HORIZONTAL", "DMDUP_SIMPLEX", "DMDUP_VERTICAL"]
        .into_iter()
        .enumerate()
    {
        module.lines.push(test_pcode_line(
            index + 4,
            emit(names.identifier_id(name).unwrap()),
        ));
    }
    module
        .lines
        .push(test_pcode_line(7, vec![PcodeInstructionKind::EndSub]));
    let operations = module.runtime_operations_with_procedure_contexts_and_call_targets(
        &[context("Example")],
        &[],
        &names,
    );
    assert_eq!(
        host_actions(&operations),
        ["MsgBox(3)", "MsgBox(1)", "MsgBox(2)"]
    );
}
