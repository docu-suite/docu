use super::*;

#[test]
fn rendered_bindings_require_a_single_string_literal() {
    use crate::runtime_selection::unquote_pcode_rendered_string as literal;
    assert_eq!(literal(r#""a" + "b""#), None);
    assert_eq!(
        literal(r#""C:\\test\u{e1}\"x\"""#).as_deref(),
        Some("C:\\test\u{e1}\"x\"")
    );
}

#[test]
fn new_expression_does_not_use_internal_builtin_names() {
    let names = PcodeNameMap::from_project_identifiers(&[], Some(7), false);

    assert_eq!(
        render_lifted_expr_with_names(&PcodeLiftedExpr::New { id: 0x0020 }, &names),
        "new unresolved_type(0x0020)"
    );
    assert_eq!(
        render_lifted_expr_with_names(&PcodeLiftedExpr::Id { id: 0x0042 }, &names),
        "Close"
    );
}

#[test]
fn dictionary_opcodes_render_bang_access_without_stack_remainders() {
    let module = PcodeModule {
        module_name: "DictionaryAccessFixture".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "DictionaryAccessFixture".to_string(),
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
            test_pcode_line(
                1,
                vec![
                    PcodeInstructionKind::Ld { id: 0x0200 },
                    PcodeInstructionKind::Named {
                        opcode: 0x0022,
                        op_type: 0,
                        name: "DictLd",
                        id: 0x0106,
                    },
                    PcodeInstructionKind::St { id: 0x0202 },
                ],
            ),
            test_pcode_line(
                2,
                vec![
                    PcodeInstructionKind::Ld { id: 0x0202 },
                    PcodeInstructionKind::Ld { id: 0x0200 },
                    PcodeInstructionKind::Named {
                        opcode: 0x0029,
                        op_type: 0,
                        name: "DictSt",
                        id: 0x0106,
                    },
                ],
            ),
            test_pcode_line(
                3,
                vec![
                    PcodeInstructionKind::LitDI2 { value: 1 },
                    PcodeInstructionKind::Ld { id: 0x0200 },
                    PcodeInstructionKind::NamedArgCount {
                        opcode: 0x0026,
                        op_type: 0,
                        name: "ArgsDictLd",
                        id: 0x0236,
                        argc: 1,
                    },
                    PcodeInstructionKind::St { id: 0x0202 },
                ],
            ),
            test_pcode_line(
                4,
                vec![
                    PcodeInstructionKind::Ld { id: 0x0202 },
                    PcodeInstructionKind::LitDI2 { value: 2 },
                    PcodeInstructionKind::Ld { id: 0x0200 },
                    PcodeInstructionKind::NamedArgCount {
                        opcode: 0x002d,
                        op_type: 0,
                        name: "ArgsDictSt",
                        id: 0x0236,
                        argc: 1,
                    },
                ],
            ),
        ],
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "target")
        .with_identifier(0x0202, "value")
        .with_member(0x0106, "Name")
        .with_member(0x0236, "Items");

    let ir = module.render_lifted_ir_with_context(&names);

    assert!(ir.contains("value = target!Name"));
    assert!(ir.contains("target!Name = value"));
    assert!(ir.contains("value = target!Items(1)"));
    assert!(ir.contains("target!Items(2) = value"));
    assert!(!ir.contains("stack_remainder"));
    assert!(!ir.contains("<unknown>"));
}

#[test]
fn execution_preview_substitutes_only_proven_string_state() {
    let module = PcodeModule {
        module_name: "Module1".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "Module1".to_string(),
        version: Some(0x0097),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: false,
        line_count: Some(4),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext::default(),
        lines: vec![
            PcodeLine {
                index: 0,
                offset: Some(0),
                flags: 0,
                length: 1,
                instructions: vec![PcodeInstruction {
                    offset: 0,
                    kind: PcodeInstructionKind::FuncDefn { operand: 0 },
                }],
            },
            PcodeLine {
                index: 1,
                offset: Some(1),
                flags: 0,
                length: 2,
                instructions: vec![
                    PcodeInstruction {
                        offset: 1,
                        kind: PcodeInstructionKind::LitStr {
                            text: "cmd /c calc".to_string(),
                        },
                    },
                    PcodeInstruction {
                        offset: 2,
                        kind: PcodeInstructionKind::St { id: 0x0220 },
                    },
                ],
            },
            PcodeLine {
                index: 2,
                offset: Some(3),
                flags: 0,
                length: 2,
                instructions: vec![
                    PcodeInstruction {
                        offset: 3,
                        kind: PcodeInstructionKind::LitDI2 { value: 7 },
                    },
                    PcodeInstruction {
                        offset: 4,
                        kind: PcodeInstructionKind::St { id: 0x0222 },
                    },
                ],
            },
            PcodeLine {
                index: 3,
                offset: Some(5),
                flags: 0,
                length: 3,
                instructions: vec![
                    PcodeInstruction {
                        offset: 5,
                        kind: PcodeInstructionKind::Ld { id: 0x0220 },
                    },
                    PcodeInstruction {
                        offset: 6,
                        kind: PcodeInstructionKind::Ld { id: 0x0222 },
                    },
                    PcodeInstruction {
                        offset: 7,
                        kind: PcodeInstructionKind::ArgsCall {
                            flags: 0x40,
                            id: 0x0232,
                            argc: 2,
                        },
                    },
                ],
            },
            PcodeLine {
                index: 4,
                offset: Some(8),
                flags: 0,
                length: 1,
                instructions: vec![PcodeInstruction {
                    offset: 8,
                    kind: PcodeInstructionKind::EndSub,
                }],
            },
        ],
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x0220, "sCmd")
        .with_identifier(0x0222, "windowStyle")
        .with_identifier(0x0232, "Shell");
    let trace = module.render_execution_preview_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );
    let records = module.execution_trace_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );
    let operations = module.runtime_operations_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );

    assert!(trace.contains("StringValue     , sCmd -> \"cmd /c calc\""));
    assert!(trace.contains("Value           , windowStyle -> 7"));
    assert!(trace.contains("HostAction      , Shell(\"cmd /c calc\", 7)"));
    assert!(!trace.contains("sCmd[id="));
    assert!(!trace.contains("Shell[id="));
    assert_eq!(records.len(), 3);
    assert_eq!(records[0].module, "Module1");
    assert_eq!(records[0].line, 3);
    assert_eq!(records[0].procedure.as_deref(), Some("AutoOpen"));
    assert_eq!(records[0].status, PcodeExecutionTraceStatus::StringValue);
    assert_eq!(records[0].text, "sCmd -> \"cmd /c calc\"");
    assert_eq!(records[1].status, PcodeExecutionTraceStatus::Value);
    assert_eq!(records[1].text, "windowStyle -> 7");
    assert_eq!(records[2].status, PcodeExecutionTraceStatus::HostAction);
    assert_eq!(records[2].text, "Shell(\"cmd /c calc\", 7)");
    assert_eq!(operations.len(), 3);
    assert_eq!(
        operations[0].kind,
        PcodeRuntimeOperationKind::SetString {
            name: "sCmd".to_string(),
            value: "cmd /c calc".to_string(),
        }
    );
    assert_eq!(
        operations[1].kind,
        PcodeRuntimeOperationKind::SetScalar {
            name: "windowStyle".to_string(),
            value: PcodeRuntimeScalar::Number(7.0),
        }
    );
    assert_eq!(
        operations[2].kind,
        PcodeRuntimeOperationKind::HostAction {
            text: "Shell(\"cmd /c calc\", 7)".to_string(),
        }
    );
}

#[test]
fn execution_preview_logs_assigned_side_effect_host_action() {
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
                    PcodeInstructionKind::LitStr {
                        text: "cmd /c echo hi > %TMP%\\pcode.txt".to_string(),
                    },
                    PcodeInstructionKind::St { id: 0x0220 },
                ],
            ),
            test_pcode_line(
                2,
                vec![
                    PcodeInstructionKind::Ld { id: 0x0220 },
                    PcodeInstructionKind::LitDI2 { value: 7 },
                    PcodeInstructionKind::ArgsLd {
                        id: 0x0232,
                        argc: 2,
                    },
                    PcodeInstructionKind::St { id: 0x0224 },
                ],
            ),
            test_pcode_line(3, vec![PcodeInstructionKind::EndSub]),
        ],
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x0220, "sCmd")
        .with_identifier(0x0224, "n")
        .with_identifier(0x0232, "Shell");

    let records = module.execution_trace_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );
    let trace = module.render_execution_preview_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );

    assert!(trace.contains(
        "HostAction      , Shell(\"cmd /c echo hi > C:\\Users\\Public\\Temp\\\\pcode.txt\", 7)"
    ));
    assert!(records.iter().any(|record| {
        record.status == PcodeExecutionTraceStatus::HostAction
            && record.text == "Shell(\"cmd /c echo hi > C:\\Users\\Public\\Temp\\\\pcode.txt\", 7)"
    }));
    assert!(!trace.contains("n <- Shell"));
}

#[test]
fn execution_preview_skips_constant_false_if_body() {
    let module = preview_branch_module(false, None);
    let names = PcodeNameMap::new().with_identifier(0x0232, "Shell");
    let trace = module.render_execution_preview_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );
    let records = module.execution_trace_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );

    assert!(!trace.contains("HostAction"));
    assert!(!trace.contains("calc.exe"));
    assert!(records.is_empty());
}

#[test]
fn execution_trace_uses_scheduled_blocks_for_unconditional_goto() {
    let module = PcodeModule {
        module_name: "Module1".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "Module1".to_string(),
        version: Some(0x0097),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: false,
        line_count: Some(6),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext::default(),
        lines: vec![
            test_pcode_line(0, vec![PcodeInstructionKind::FuncDefn { operand: 0 }]),
            test_pcode_line(
                1,
                vec![PcodeInstructionKind::Named {
                    opcode: 0,
                    op_type: 0,
                    name: "GoTo",
                    id: 0x027a,
                }],
            ),
            test_pcode_line(
                2,
                vec![
                    PcodeInstructionKind::LitStr {
                        text: "skipped.exe".to_string(),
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
                vec![PcodeInstructionKind::Named {
                    opcode: 0,
                    op_type: 0,
                    name: "Label",
                    id: 0x027a,
                }],
            ),
            test_pcode_line(
                4,
                vec![
                    PcodeInstructionKind::LitStr {
                        text: "hit.exe".to_string(),
                    },
                    PcodeInstructionKind::ArgsCall {
                        flags: 0x40,
                        id: 0x0232,
                        argc: 1,
                    },
                ],
            ),
            test_pcode_line(5, vec![PcodeInstructionKind::EndSub]),
        ],
    };
    let names = PcodeNameMap::new().with_identifier(0x0232, "Shell");

    let records = module.execution_trace_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );
    let operations = module.runtime_operations_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );
    let trace = module.render_execution_preview_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );

    assert_eq!(records.len(), 1);
    assert_eq!(operations.len(), 1);
    assert_eq!(records[0].line, 4);
    assert_eq!(records[0].status, PcodeExecutionTraceStatus::HostAction);
    assert_eq!(records[0].text, "Shell(\"hit.exe\")");
    assert_eq!(
        operations[0].kind,
        PcodeRuntimeOperationKind::HostAction {
            text: "Shell(\"hit.exe\")".to_string(),
        }
    );
    assert!(trace.contains("Shell(\"hit.exe\")"));
    assert!(!trace.contains("skipped.exe"));
}

#[test]
fn execution_preview_marks_generic_calls_as_partial_evaluation() {
    let operation = pcode_call_operation("Helper", 1, "Helper(1)".to_string());
    assert_eq!(
        operation,
        PcodeRuntimeOperationKind::CallEvaluation {
            text: "Helper(1)".to_string()
        }
    );

    let record = PcodeRuntimeOperation {
        module: "Module1".to_string(),
        line: 1,
        procedure: Some("AutoOpen".to_string()),
        kind: operation,
    }
    .trace_record();

    assert_eq!(record.status, PcodeExecutionTraceStatus::PartialEvaluation);
    assert_eq!(record.text, "Helper(1)");
}

#[test]
fn exact_local_auto_macro_names_win_in_either_declaration_order() {
    for names in [["AutoOpen", "Auto_Open"], ["Auto_Open", "AutoOpen"]] {
        let declarations = names.map(|name| PcodeProcedureContext {
            name,
            kind: "sub",
            parameters: Vec::new(),
        });
        for callee in names {
            let operations = annotate_pcode_local_procedure_calls(
                "Module1",
                vec![PcodeRuntimeOperation {
                    module: "Module1".into(),
                    line: 1,
                    procedure: Some("Entry".into()),
                    kind: PcodeRuntimeOperationKind::CallEvaluation {
                        text: format!("{callee}()"),
                    },
                }],
                &declarations,
            );
            assert!(matches!(
                &operations[0].kind,
                PcodeRuntimeOperationKind::LocalProcedureCall { target_procedure, .. }
                    if target_procedure == callee
            ));
        }
    }
}

#[test]
fn execution_preview_marks_bound_local_procedure_calls() {
    let operations = annotate_pcode_local_procedure_calls(
        "Module1",
        vec![PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::CallEvaluation {
                text: "Helper()".to_string(),
            },
        }],
        &[PcodeProcedureContext {
            name: "Helper",
            kind: "sub",
            parameters: vec![
                PcodeProcedureParameter {
                    name: "cmd",
                    typ: Some("String"),
                },
                PcodeProcedureParameter {
                    name: "style",
                    typ: Some("Long"),
                },
            ],
        }],
    );

    assert_eq!(
        operations[0].kind,
        PcodeRuntimeOperationKind::LocalProcedureCall {
            text: "Helper()".to_string(),
            target_module: "Module1".to_string(),
            target_procedure: "Helper".to_string(),
            arguments: Vec::new(),
            references: Vec::new(),
            target_parameters: vec!["cmd".to_string(), "style".to_string()],
        }
    );
    let record = operations[0].trace_record();
    assert_eq!(record.status, PcodeExecutionTraceStatus::CallEvaluation);
    assert_eq!(record.text, "Helper()");

    let auto_open_alias = annotate_pcode_local_procedure_calls(
        "ThisDocument",
        vec![PcodeRuntimeOperation {
            module: "ThisDocument".to_string(),
            line: 2,
            procedure: None,
            kind: PcodeRuntimeOperationKind::CallEvaluation {
                text: "Auto_Open()".to_string(),
            },
        }],
        &[PcodeProcedureContext {
            name: "AutoOpen",
            kind: "sub",
            parameters: Vec::new(),
        }],
    );
    assert_eq!(
        auto_open_alias[0].kind,
        PcodeRuntimeOperationKind::LocalProcedureCall {
            text: "Auto_Open()".to_string(),
            target_module: "ThisDocument".to_string(),
            target_procedure: "AutoOpen".to_string(),
            arguments: Vec::new(),
            references: Vec::new(),
            target_parameters: Vec::new(),
        }
    );

    let generic = annotate_pcode_local_procedure_calls(
        "Module1",
        vec![PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::CallEvaluation {
                text: "Other.Helper()".to_string(),
            },
        }],
        &[PcodeProcedureContext {
            name: "Helper",
            kind: "sub",
            parameters: Vec::new(),
        }],
    );
    assert!(matches!(
        generic[0].kind,
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));
}

#[test]
fn entrypoint_selection_expands_local_procedure_calls() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::LocalProcedureCall {
                text: "Helper(\"calc\", 7)".to_string(),
                target_module: "Module1".to_string(),
                target_procedure: "Helper".to_string(),
                arguments: vec!["\"calc\"".to_string(), "7".to_string()],
                references: Vec::new(),
                target_parameters: vec!["cmd".to_string(), "style".to_string()],
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("Helper".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "Shell(cmd, style)".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 3,
            procedure: Some("Unrelated".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "Shell(\"skip\")".to_string(),
            },
        },
    ];

    let selected =
        select_pcode_runtime_operations_for_entrypoints(&operations, &["AutoOpen".to_string()]);

    assert_eq!(selected.len(), 4);
    assert_eq!(selected[0].procedure.as_deref(), Some("AutoOpen"));
    assert_eq!(selected[1].procedure.as_deref(), Some("Helper"));
    assert_eq!(
        selected[1].kind,
        PcodeRuntimeOperationKind::SetString {
            name: "cmd".to_string(),
            value: "calc".to_string(),
        }
    );
    assert_eq!(
        selected[2].kind,
        PcodeRuntimeOperationKind::SetScalar {
            name: "style".to_string(),
            value: PcodeRuntimeScalar::Number(7.0),
        }
    );
    assert_eq!(selected[3].procedure.as_deref(), Some("Helper"));
    assert!(matches!(
        selected[3].kind,
        PcodeRuntimeOperationKind::HostAction { .. }
    ));
}

#[test]
fn flow_selection_infers_outer_callgraph_entrypoints() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("Stage".to_string()),
            kind: PcodeRuntimeOperationKind::LocalProcedureCall {
                text: "Payload()".to_string(),
                target_module: "Module1".to_string(),
                target_procedure: "Payload".to_string(),
                arguments: Vec::new(),
                references: Vec::new(),
                target_parameters: Vec::new(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("Payload".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "Shell(\"calc.exe\")".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 3,
            procedure: Some("Unrelated".to_string()),
            kind: PcodeRuntimeOperationKind::CallEvaluation {
                text: "Debug.Print \"x\"".to_string(),
            },
        },
    ];

    let selection = select_pcode_runtime_operations_for_flow(&operations, &[]);

    assert_eq!(selection.flow.kind, PcodeEmulationFlowKind::CallGraph);
    assert_eq!(
        selection.flow.entrypoints,
        vec!["Module1::Stage".to_string()]
    );
    let selected = selection.operations;
    assert!(
        selected.iter().any(|operation| matches!(
            operation.kind,
            PcodeRuntimeOperationKind::HostAction { .. }
        )),
        "{:?}",
        selected
    );
    assert!(
        !selected
            .iter()
            .any(|operation| operation.procedure.as_deref() == Some("Unrelated"))
    );
}

#[test]
fn flow_selection_prefers_standard_auto_entrypoints_before_preview() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "NewMacros".to_string(),
            line: 1,
            procedure: Some("Auto_Open".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "Shell(\"calc.exe\")".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "NewMacros".to_string(),
            line: 2,
            procedure: Some("Helper".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "Shell(\"skip.exe\")".to_string(),
            },
        },
    ];

    let selection = select_pcode_runtime_operations_for_flow(&operations, &[]);

    assert_eq!(selection.flow.kind, PcodeEmulationFlowKind::Exact);
    assert_eq!(
        selection.flow.entrypoints,
        vec!["NewMacros::Auto_Open".to_string()]
    );
    let selected = selection.operations;
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].procedure.as_deref(), Some("Auto_Open"));
}

#[test]
fn flow_selection_reports_missing_explicit_entrypoint_without_preview() {
    let operations = vec![PcodeRuntimeOperation {
        module: "Module1".to_string(),
        line: 1,
        procedure: Some("Payload".to_string()),
        kind: PcodeRuntimeOperationKind::HostAction {
            text: "Shell(\"calc.exe\")".to_string(),
        },
    }];

    let selection =
        select_pcode_runtime_operations_for_flow(&operations, &["AutoOpen".to_string()]);

    assert_eq!(selection.flow.kind, PcodeEmulationFlowKind::NoEntryPoint);
    assert!(selection.operations.is_empty());
}

#[test]
fn entrypoint_selection_binds_local_procedure_arguments_from_proven_state() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::SetString {
                name: "payload".to_string(),
                value: "calc.exe".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::SetScalar {
                name: "mode".to_string(),
                value: PcodeRuntimeScalar::Number(7.0),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 3,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::SetBytes {
                name: "buf".to_string(),
                bytes: vec![0x41, 0x42],
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 4,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::LocalProcedureCall {
                text: "Helper((payload), mode, buf, payload & \"x\")".to_string(),
                target_module: "Module1".to_string(),
                target_procedure: "Helper".to_string(),
                arguments: vec![
                    "(payload)".to_string(),
                    "mode".to_string(),
                    "buf".to_string(),
                    "payload & \"x\"".to_string(),
                ],
                references: Vec::new(),
                target_parameters: vec![
                    "cmd".to_string(),
                    "style".to_string(),
                    "bytes".to_string(),
                    "dynamic".to_string(),
                ],
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 5,
            procedure: Some("Helper".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "Shell(cmd, style)".to_string(),
            },
        },
    ];

    let selected =
        select_pcode_runtime_operations_for_entrypoints(&operations, &["AutoOpen".to_string()]);

    assert_eq!(
        selected[4].kind,
        PcodeRuntimeOperationKind::SetString {
            name: "cmd".to_string(),
            value: "calc.exe".to_string(),
        }
    );
    assert_eq!(
        selected[5].kind,
        PcodeRuntimeOperationKind::SetScalar {
            name: "style".to_string(),
            value: PcodeRuntimeScalar::Number(7.0),
        }
    );
    assert_eq!(
        selected[6].kind,
        PcodeRuntimeOperationKind::SetBytes {
            name: "bytes".to_string(),
            bytes: vec![0x41, 0x42],
        }
    );
    assert_eq!(selected.len(), 8);
    assert_eq!(selected[7].procedure.as_deref(), Some("Helper"));
    assert!(matches!(
        selected[7].kind,
        PcodeRuntimeOperationKind::HostAction { .. }
    ));
}

#[test]
fn entrypoint_selection_expands_deferred_function_return_dependencies() {
    let read_function = |module: &str, procedure: &str, line, target_module: &str, name: &str| {
        PcodeRuntimeOperation {
            module: module.into(),
            procedure: Some(procedure.into()),
            line,
            kind: PcodeRuntimeOperationKind::FunctionValue {
                text: name.into(),
                target_module: target_module.into(),
                target_procedure: name.into(),
                arguments: vec![],
                references: Vec::new(),
                target_parameters: vec![],
            },
        }
    };
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Main".to_string(),
            line: 1,
            procedure: Some("AutoClose".to_string()),
            kind: PcodeRuntimeOperationKind::CallEvaluation {
                text: "RunPayload()".to_string(),
            },
        },
        read_function("Stage", "RunPayload", 2, "Payload", "Payload"),
        PcodeRuntimeOperation {
            module: "Stage".to_string(),
            line: 2,
            procedure: Some("RunPayload".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "Shell((Payload))".to_string(),
            },
        },
        read_function("Payload", "Payload", 3, "Parts", "Prefix"),
        read_function("Payload", "Payload", 3, "Parts", "Tail"),
        PcodeRuntimeOperation {
            module: "Payload".to_string(),
            line: 3,
            procedure: Some("Payload".to_string()),
            kind: PcodeRuntimeOperationKind::SetStringExpression {
                name: "Payload".to_string(),
                expression: "Prefix + Tail".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Parts".to_string(),
            line: 4,
            procedure: Some("Prefix".to_string()),
            kind: PcodeRuntimeOperationKind::SetString {
                name: "Prefix".to_string(),
                value: "calc".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Parts".to_string(),
            line: 5,
            procedure: Some("Tail".to_string()),
            kind: PcodeRuntimeOperationKind::SetString {
                name: "Tail".to_string(),
                value: ".exe".to_string(),
            },
        },
    ];

    let selected =
        select_pcode_runtime_operations_for_entrypoints(&operations, &["AutoClose".to_string()]);
    let selected_kinds = selected
        .iter()
        .map(|operation| match &operation.kind {
            PcodeRuntimeOperationKind::SetString { name, .. } => name.as_str(),
            PcodeRuntimeOperationKind::SetStringExpression { name, .. } => name.as_str(),
            PcodeRuntimeOperationKind::HostAction { .. } => "host",
            PcodeRuntimeOperationKind::CallEvaluation { .. } => "call",
            _ => "other",
        })
        .collect::<Vec<_>>();

    assert_eq!(
        selected_kinds,
        vec!["call", "Prefix", "Tail", "Payload", "host"]
    );
}

#[test]
fn pcode_call_operation_marks_host_actions_without_bare_native_shortcuts() {
    for (callee, argc) in [
        ("FileCopy", 2),
        ("Kill", 1),
        ("ActiveWorkbook.SaveAs", 2),
        ("ActiveDocument.SaveAs2", 1),
        ("Selection.Insert", 1),
        ("Selection.Delete", 1),
        ("Range.Select", 0),
        ("QueryTable.Refresh", 1),
        ("PivotTable.RefreshTable", 0),
        ("CodeModule.InsertLines", 2),
        ("ListBox.RemoveAllItems", 0),
        ("MsgBox", 3),
        ("InputBox", 3),
        ("DoEvents", 0),
        ("ActiveWindow.Close", 1),
        ("UserForm.Show", 0),
        ("Name", 2),
        ("ActiveDocument.Protect", 5),
        ("ActiveDocument.Unprotect", 1),
        ("VBProject.References.AddFromGuid", 3),
        ("CodeModule.DeleteLines", 2),
        ("SendKeys", 2),
        ("ChDir", 1),
        ("ChDrive", 1),
        ("Randomize", 0),
        ("Reset", 0),
        ("Unload", 1),
        ("ActiveWindow.SmallScroll", 1),
        ("ActiveWindow.LargeScroll", 1),
        ("ActiveWorkbook.ExclusiveAccess", 0),
        ("Application.FileDialog", 1),
    ] {
        assert_eq!(
            pcode_call_operation(callee, argc, format!("{callee}()")),
            PcodeRuntimeOperationKind::HostAction {
                text: format!("{callee}()")
            }
        );
    }
    assert_eq!(
        pcode_call_operation(
            "kernel32!CreateProcessA",
            10,
            "kernel32!CreateProcessA()".to_string()
        ),
        PcodeRuntimeOperationKind::HostAction {
            text: "kernel32!CreateProcessA()".to_string()
        }
    );
    assert_eq!(
        pcode_call_operation("CreateProcess", 10, "CreateProcess()".to_string()),
        PcodeRuntimeOperationKind::CallEvaluation {
            text: "CreateProcess()".to_string()
        }
    );
    for (callee, argc, text) in [
        ("Add", 1, "Add(\"item\")"),
        ("Write", 1, "Write(\"payload\")"),
        ("Close", 0, "Close"),
        ("Open", 1, "Open(\"x\")"),
        ("SaveAs", 1, "SaveAs(\"x\")"),
        ("Delete", 0, "Delete"),
    ] {
        assert_eq!(
            pcode_call_operation(callee, argc, text.to_string()),
            PcodeRuntimeOperationKind::CallEvaluation {
                text: text.to_string()
            },
            "bare object-like method {callee} should not be a host action"
        );
    }
    assert_eq!(
        pcode_call_operation("Codepanes", 1, "VBEModel.Codepanes(1)".to_string()),
        PcodeRuntimeOperationKind::HostAction {
            text: "VBEModel.Codepanes(1)".to_string()
        }
    );
    assert_eq!(
        pcode_call_operation("Lines", 2, "necro.Lines(1, necro.CountOfLines)".to_string()),
        PcodeRuntimeOperationKind::CallEvaluation {
            text: "necro.Lines(1, necro.CountOfLines)".to_string()
        }
    );
    assert_eq!(
        pcode_call_operation(
            "Lines",
            2,
            "necro[VBE.CodeModule].Lines(1, necro.CountOfLines)".to_string()
        ),
        PcodeRuntimeOperationKind::HostAction {
            text: "necro[VBE.CodeModule].Lines(1, necro.CountOfLines)".to_string()
        }
    );
    assert_eq!(
        pcode_call_operation(
            "ProcStartLine",
            2,
            "tcodemodule.ProcStartLine(\"runblackice\", vbext_pk_Proc)".to_string()
        ),
        PcodeRuntimeOperationKind::CallEvaluation {
            text: "tcodemodule.ProcStartLine(\"runblackice\", vbext_pk_Proc)".to_string()
        }
    );
    assert_eq!(
        pcode_call_operation(
            "ProcStartLine",
            2,
            "tcodemodule[VBE.CodeModule].ProcStartLine(\"runblackice\", vbext_pk_Proc)".to_string()
        ),
        PcodeRuntimeOperationKind::HostAction {
            text: "tcodemodule[VBE.CodeModule].ProcStartLine(\"runblackice\", vbext_pk_Proc)"
                .to_string()
        }
    );
    assert_eq!(
        pcode_call_operation(
            "ProcCountLines",
            2,
            "helper.ProcCountLines(\"runblackice\", vbext_pk_Proc)".to_string()
        ),
        PcodeRuntimeOperationKind::CallEvaluation {
            text: "helper.ProcCountLines(\"runblackice\", vbext_pk_Proc)".to_string()
        }
    );
    assert_eq!(
        pcode_call_operation("Lines", 2, "Lines(1, 2)".to_string()),
        PcodeRuntimeOperationKind::CallEvaluation {
            text: "Lines(1, 2)".to_string()
        }
    );
    assert_eq!(
        pcode_call_operation(
            "Run",
            1,
            "CreateObject(\"WScript.Shell\").Run(\"calc\")".to_string()
        ),
        PcodeRuntimeOperationKind::HostAction {
            text: "CreateObject(\"WScript.Shell\").Run(\"calc\")".to_string()
        }
    );
    assert_eq!(
        pcode_call_operation(
            "Run",
            1,
            "CreateObject(\"Unknown.LocalHelper\").Run(\"calc\")".to_string()
        ),
        PcodeRuntimeOperationKind::CallEvaluation {
            text: "CreateObject(\"Unknown.LocalHelper\").Run(\"calc\")".to_string()
        }
    );
    for (callee, argc, text) in [
        ("Open", 1, "helper.Open(\"x\")"),
        ("Write", 1, "writer.Write(\"payload\")"),
        ("Delete", 0, "localObj.Delete"),
        ("Show", 0, "localForm.Show"),
        ("Delete", 0, "obj[Unknown.LocalType].Delete"),
        ("Run", 1, "custom[Unknown.LocalType].Run(\"calc\")"),
        (
            "AdvancedFilter",
            4,
            "wsOrigine.Columns(\"A:AZ\").AdvancedFilter(<omitted>, <omitted>, <omitted>, <omitted>)",
        ),
        ("DoVerb", 1, "objOLE.DoVerb(200)"),
        ("AddItem", 1, "Me.ComboBox_Tipo_Ante.AddItem(\"door\")"),
        (
            "CreateFolder",
            1,
            "FileSystemObject.CreateFolder(\"C:\\\\Temp\\\\x\")",
        ),
        ("Display", 0, "MailItem.Display"),
        (
            "RegWrite",
            2,
            "WScriptShell.RegWrite(\"HKCU\\\\Software\\\\x\", \"y\")",
        ),
    ] {
        assert_eq!(
            pcode_call_operation(callee, argc, text.to_string()),
            PcodeRuntimeOperationKind::CallEvaluation {
                text: text.to_string()
            },
            "untyped receiver-qualified method {text} should not be a host action"
        );
    }
    for (callee, argc, text) in [
        ("SomeProc", 1, "ProjectModule!SomeProc(\"x\")"),
        ("CreateProcessA", 9, "kernel32!CreateProcessA()"),
        ("MysteryExport", 1, "kernel32!MysteryExport(\"x\")"),
        ("Run", 1, "obj[Unknown.LocalType].Run!(\"calc\")"),
    ] {
        assert_eq!(
            pcode_call_operation(callee, argc, text.to_string()),
            PcodeRuntimeOperationKind::CallEvaluation {
                text: text.to_string()
            },
            "bang-qualified non-native call {text} should not be a host action"
        );
    }
    for (callee, argc, text) in [
        ("Select", 0, "ActiveSheet.Shapes(\"x\").Select"),
        ("Activate", 0, "Windows(\"Book1.xls\").Activate"),
        (
            "Refresh",
            1,
            "Selection.QueryTable.Refresh(BackgroundQuery: false)",
        ),
        (
            "Open",
            3,
            "req[Microsoft.XMLHTTP].Open(\"GET\", \"http://example.invalid\", false)",
        ),
        ("Send", 0, "req[Microsoft.XMLHTTP].Send"),
        (
            "setRequestHeader",
            2,
            "objHTTP[MSXML2.ServerXMLHTTP].setRequestHeader(\"Content-type\", \"application/x-www-form-urlencoded\")",
        ),
        (
            "CreateFolder",
            1,
            "fso[Scripting.FileSystemObject].CreateFolder(\"C:\\\\Temp\\\\x\")",
        ),
        ("Display", 0, "mail[Outlook.MailItem].Display"),
        (
            "RegWrite",
            2,
            "shell[WScript.Shell].RegWrite(\"HKCU\\\\Software\\\\x\", \"y\")",
        ),
        ("Run", 1, "obj[External.COM.Object].Run!(\"calc\")"),
        ("Show", 0, "UserForm.Show"),
    ] {
        assert_eq!(
            pcode_call_operation(callee, argc, text.to_string()),
            PcodeRuntimeOperationKind::HostAction {
                text: text.to_string()
            },
            "known Office receiver-qualified method {text} should stay a host action"
        );
    }
    assert_eq!(
        pcode_call_operation(
            "CreateFile",
            2,
            "CreateFile(\"1\", \"D:\\\\Collected_Address:frag1.txt\")".to_string()
        ),
        PcodeRuntimeOperationKind::CallEvaluation {
            text: "CreateFile(\"1\", \"D:\\\\Collected_Address:frag1.txt\")".to_string()
        }
    );
}

#[test]
fn pcode_known_native_return_values_cover_lightweight_success_apis() {
    assert_eq!(
        pcode_known_native_return_value("createprocess", 10),
        Some(PcodeRuntimeScalar::Number(1.0))
    );
    assert_eq!(
        pcode_known_native_return_value("closehandle", 1),
        Some(PcodeRuntimeScalar::Number(1.0))
    );
    assert_eq!(
        pcode_known_native_return_value("getprocaddress", 2),
        Some(PcodeRuntimeScalar::Number(4096.0))
    );
    assert_eq!(pcode_known_native_return_value("createprocess", 9), None);
}

#[test]
fn pcode_execute_excel4_macro_assignment_returns_simple_deterministic_values() {
    assert_eq!(
        evaluate_pcode_execute_excel4_macro_return("\"payload\""),
        Some(PcodeExecuteExcel4MacroReturn::String("payload".to_string()))
    );
    assert_eq!(
        evaluate_pcode_execute_excel4_macro_return("=42"),
        Some(PcodeExecuteExcel4MacroReturn::Scalar(
            PcodeRuntimeScalar::Number(42.0)
        ))
    );
    assert_eq!(
        evaluate_pcode_execute_excel4_macro_return("ROW(ACTIVE.CELL())"),
        None
    );
    assert_eq!(
        evaluate_pcode_execute_excel4_macro_return("GET.FORMULA(\"R1C1\")"),
        None
    );
}

#[test]
fn execution_preview_marks_unresolved_assignment_once() {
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
                    PcodeInstructionKind::ArgsLd {
                        id: 0x0230,
                        argc: 0,
                    },
                    PcodeInstructionKind::St { id: 0x0220 },
                ],
            ),
            test_pcode_line(
                2,
                vec![
                    PcodeInstructionKind::ArgsLd {
                        id: 0x0230,
                        argc: 0,
                    },
                    PcodeInstructionKind::St { id: 0x0220 },
                ],
            ),
            test_pcode_line(
                3,
                vec![
                    PcodeInstructionKind::Ld { id: 0x0220 },
                    PcodeInstructionKind::ArgsCall {
                        flags: 0x40,
                        id: 0x0232,
                        argc: 1,
                    },
                ],
            ),
            test_pcode_line(4, vec![PcodeInstructionKind::EndSub]),
        ],
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x0220, "payload")
        .with_identifier(0x0230, "Shell")
        .with_identifier(0x0232, "Shell");
    let records = module.execution_trace_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );

    assert_eq!(
        records
            .iter()
            .filter(|record| record.status == PcodeExecutionTraceStatus::UnresolvedValue)
            .count(),
        1
    );
    let unresolved = records
        .iter()
        .find(|record| record.status == PcodeExecutionTraceStatus::UnresolvedValue)
        .expect("expected deferred unresolved value before symbolic use");
    assert_eq!(unresolved.line, 3);
    assert_eq!(unresolved.text, "payload <- Shell(); using symbolic name");
    assert!(records.iter().any(|record| record.text == "Shell(payload)"));
}

#[test]
fn runtime_operations_emit_assigned_native_call_before_symbolic_return_use() {
    let module = PcodeModule {
        module_name: "Module1".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "Module1".to_string(),
        version: Some(0x0097),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: false,
        line_count: Some(3),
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
                    PcodeInstructionKind::LitDI2 { value: 0 },
                    PcodeInstructionKind::LitDI2 { value: 32 },
                    PcodeInstructionKind::LitDI2 { value: 4096 },
                    PcodeInstructionKind::LitDI2 { value: 64 },
                    PcodeInstructionKind::ArgsLd {
                        id: 0x0230,
                        argc: 4,
                    },
                    PcodeInstructionKind::St { id: 0x0220 },
                ],
            ),
            test_pcode_line(2, vec![PcodeInstructionKind::EndSub]),
        ],
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x0220, "ptr")
        .with_identifier(0x0230, "VirtualAlloc");
    let operations = module.runtime_operations_with_context(
        &[PcodeProcedureName {
            name: "AutoOpen",
            kind: "sub",
        }],
        &names,
    );

    assert_eq!(
        operations
            .iter()
            .map(|operation| &operation.kind)
            .collect::<Vec<_>>(),
        vec![
            &PcodeRuntimeOperationKind::UnresolvedValue {
                name: "ptr".to_string(),
                expression: "VirtualAlloc(0, 32, 4096, 64)".to_string(),
            },
            &PcodeRuntimeOperationKind::HostAction {
                text: "VirtualAlloc(0, 32, 4096, 64)".to_string(),
            },
        ]
    );
}
