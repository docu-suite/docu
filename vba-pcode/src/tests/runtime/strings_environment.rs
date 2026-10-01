use super::*;

#[test]
fn pcode_preview_resolves_simple_replace_string_function_calls() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "Clean")
        .with_identifier(0x0202, "value")
        .with_identifier(0x0204, "Replace");
    let mut summaries = BTreeMap::new();
    summaries.insert(
        "clean".to_string(),
        PcodeStringFunctionSummary {
            parameter_id: 0x0202,
            kind: PcodeStringFunctionSummaryKind::ReplaceChain(vec![
                PcodeStringFunctionStep {
                    source: PcodeStringFunctionSource::Parameter,
                    from: "a".to_string(),
                    to: "".to_string(),
                },
                PcodeStringFunctionStep {
                    source: PcodeStringFunctionSource::ReturnValue,
                    from: " ".to_string(),
                    to: "".to_string(),
                },
            ]),
        },
    );
    let expr = PcodeLiftedExpr::Call {
        id: 0x0200,
        args: vec![PcodeLiftedExpr::String {
            text: " WSa ca ripa ta ".to_string(),
        }],
    };

    assert_eq!(
        render_pcode_preview_expr(
            &expr,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &summaries,
            &names,
        ),
        "\"WScript\""
    );
}

#[test]
fn pcode_preview_resolves_base64_decode_function_shape() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "DecodeText")
        .with_identifier(0x0202, "payload")
        .with_member(0x0300, "DataType")
        .with_member(0x0302, "Text")
        .with_member(0x0304, "ReadText");
    let lifted_lines = vec![
        PcodeLiftedLine {
            index: 1,
            statements: vec![PcodeLiftedStatement::ProcedureStart { operand: 0 }],
        },
        PcodeLiftedLine {
            index: 2,
            statements: vec![
                PcodeLiftedStatement::MemberAssign {
                    id: 0x0300,
                    value: PcodeLiftedExpr::String {
                        text: "bin.base64".to_string(),
                    },
                },
                PcodeLiftedStatement::MemberAssign {
                    id: 0x0302,
                    value: PcodeLiftedExpr::Id { id: 0x0202 },
                },
            ],
        },
        PcodeLiftedLine {
            index: 3,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0200,
                value: PcodeLiftedExpr::Member { id: 0x0304 },
            }],
        },
        PcodeLiftedLine {
            index: 4,
            statements: vec![PcodeLiftedStatement::ProcedureEnd],
        },
    ];
    let summaries = collect_pcode_string_function_summaries(
        &lifted_lines,
        &[PcodeProcedureContext {
            name: "DecodeText",
            kind: "function",
            parameters: vec![PcodeProcedureParameter {
                name: "payload",
                typ: Some("String"),
            }],
        }],
        &[PcodeProcedureName {
            name: "DecodeText",
            kind: "function",
        }],
        &names,
    );
    assert_eq!(
        pcode_base64_decode_function_parameter_id(
            &lifted_lines,
            "DecodeText",
            &[PcodeProcedureName {
                name: "DecodeText",
                kind: "function",
            }],
            &names
        ),
        Some(0x0202)
    );
    assert!(matches!(
        summaries.get("decodetext").map(|summary| &summary.kind),
        Some(PcodeStringFunctionSummaryKind::Base64Decode)
    ));
    let expr = PcodeLiftedExpr::Call {
        id: 0x0200,
        args: vec![PcodeLiftedExpr::String {
            text: "Y2FsYy5leGU=".to_string(),
        }],
    };

    assert_eq!(
        evaluate_pcode_string_function_call(
            &expr,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &summaries,
            &names
        ),
        Some("calc.exe".to_string())
    );
}

#[test]
fn pcode_preview_resolves_simple_local_function_returns() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "Decorate")
        .with_identifier(0x0202, "text")
        .with_identifier(0x0204, "AddOne")
        .with_identifier(0x0206, "value")
        .with_identifier(0x0208, "WrapCommand")
        .with_identifier(0x020a, "command")
        .with_identifier(0x020c, "AddTwo")
        .with_identifier(0x020e, "amount")
        .with_identifier(0x0210, "ConstCommand");
    let lifted_lines = vec![
        PcodeLiftedLine {
            index: 1,
            statements: vec![PcodeLiftedStatement::ProcedureStart { operand: 0 }],
        },
        PcodeLiftedLine {
            index: 2,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0200,
                value: PcodeLiftedExpr::Binary {
                    op: PcodeBinaryOp::Concat,
                    left: Box::new(PcodeLiftedExpr::String {
                        text: "cmd /c ".to_string(),
                    }),
                    right: Box::new(PcodeLiftedExpr::Id { id: 0x0202 }),
                },
            }],
        },
        PcodeLiftedLine {
            index: 3,
            statements: vec![PcodeLiftedStatement::ProcedureEnd],
        },
        PcodeLiftedLine {
            index: 4,
            statements: vec![PcodeLiftedStatement::ProcedureStart { operand: 0 }],
        },
        PcodeLiftedLine {
            index: 5,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0204,
                value: PcodeLiftedExpr::Binary {
                    op: PcodeBinaryOp::Add,
                    left: Box::new(PcodeLiftedExpr::Id { id: 0x0206 }),
                    right: Box::new(PcodeLiftedExpr::Integer { value: 1 }),
                },
            }],
        },
        PcodeLiftedLine {
            index: 6,
            statements: vec![PcodeLiftedStatement::ProcedureEnd],
        },
        PcodeLiftedLine {
            index: 7,
            statements: vec![PcodeLiftedStatement::ProcedureStart { operand: 0 }],
        },
        PcodeLiftedLine {
            index: 8,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0208,
                value: PcodeLiftedExpr::Binary {
                    op: PcodeBinaryOp::Concat,
                    left: Box::new(PcodeLiftedExpr::Call {
                        id: 0x0200,
                        args: vec![PcodeLiftedExpr::Id { id: 0x020a }],
                    }),
                    right: Box::new(PcodeLiftedExpr::String {
                        text: " /q".to_string(),
                    }),
                },
            }],
        },
        PcodeLiftedLine {
            index: 9,
            statements: vec![PcodeLiftedStatement::ProcedureEnd],
        },
        PcodeLiftedLine {
            index: 10,
            statements: vec![PcodeLiftedStatement::ProcedureStart { operand: 0 }],
        },
        PcodeLiftedLine {
            index: 11,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x020c,
                value: PcodeLiftedExpr::Call {
                    id: 0x0204,
                    args: vec![PcodeLiftedExpr::Call {
                        id: 0x0204,
                        args: vec![PcodeLiftedExpr::Id { id: 0x020e }],
                    }],
                },
            }],
        },
        PcodeLiftedLine {
            index: 12,
            statements: vec![PcodeLiftedStatement::ProcedureEnd],
        },
        PcodeLiftedLine {
            index: 13,
            statements: vec![PcodeLiftedStatement::ProcedureStart { operand: 0 }],
        },
        PcodeLiftedLine {
            index: 14,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0210,
                value: PcodeLiftedExpr::String {
                    text: "calc.exe".to_string(),
                },
            }],
        },
        PcodeLiftedLine {
            index: 15,
            statements: vec![PcodeLiftedStatement::ProcedureEnd],
        },
    ];
    let procedure_contexts = vec![
        PcodeProcedureContext {
            name: "Decorate",
            kind: "function",
            parameters: vec![PcodeProcedureParameter {
                name: "text",
                typ: Some("String"),
            }],
        },
        PcodeProcedureContext {
            name: "AddOne",
            kind: "function",
            parameters: vec![PcodeProcedureParameter {
                name: "value",
                typ: Some("Long"),
            }],
        },
        PcodeProcedureContext {
            name: "WrapCommand",
            kind: "function",
            parameters: vec![PcodeProcedureParameter {
                name: "command",
                typ: Some("String"),
            }],
        },
        PcodeProcedureContext {
            name: "AddTwo",
            kind: "function",
            parameters: vec![PcodeProcedureParameter {
                name: "amount",
                typ: Some("Long"),
            }],
        },
        PcodeProcedureContext {
            name: "ConstCommand",
            kind: "function",
            parameters: Vec::new(),
        },
    ];
    let procedure_names = procedure_contexts
        .iter()
        .map(PcodeProcedureContext::name_only)
        .collect::<Vec<_>>();
    let summaries = collect_pcode_string_function_summaries(
        &lifted_lines,
        &procedure_contexts,
        &procedure_names,
        &names,
    );

    let decorate_call = PcodeLiftedExpr::Call {
        id: 0x0200,
        args: vec![PcodeLiftedExpr::String {
            text: "calc.exe".to_string(),
        }],
    };
    assert_eq!(
        evaluate_pcode_string_function_call(
            &decorate_call,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &summaries,
            &names,
        ),
        Some("cmd /c calc.exe".to_string())
    );

    let wrap_call = PcodeLiftedExpr::Call {
        id: 0x0208,
        args: vec![PcodeLiftedExpr::String {
            text: "calc.exe".to_string(),
        }],
    };
    assert_eq!(
        evaluate_pcode_string_function_call(
            &wrap_call,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &summaries,
            &names,
        ),
        Some("cmd /c calc.exe /q".to_string())
    );

    let const_call = PcodeLiftedExpr::Call {
        id: 0x0210,
        args: Vec::new(),
    };
    assert_eq!(
        evaluate_pcode_string_function_call(
            &const_call,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &summaries,
            &names,
        ),
        Some("calc.exe".to_string())
    );

    let add_one_call = PcodeLiftedExpr::Call {
        id: 0x0204,
        args: vec![PcodeLiftedExpr::Integer { value: 41 }],
    };
    assert_eq!(
        evaluate_pcode_scalar_function_call(
            &add_one_call,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &summaries,
            &names,
        ),
        Some(PcodeRuntimeScalar::Number(42.0))
    );

    let add_two_call = PcodeLiftedExpr::Call {
        id: 0x020c,
        args: vec![PcodeLiftedExpr::Integer { value: 40 }],
    };
    assert_eq!(
        evaluate_pcode_scalar_function_call(
            &add_two_call,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &summaries,
            &names,
        ),
        Some(PcodeRuntimeScalar::Number(42.0))
    );
}

#[test]
fn pcode_preview_infers_source_less_simple_string_functions() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "ReverseArg")
        .with_identifier(0x0202, "wrapped")
        .with_identifier(0x0204, "StrReverse");
    let lifted_lines = vec![
        PcodeLiftedLine {
            index: 1,
            statements: vec![PcodeLiftedStatement::ProcedureStart { operand: 0 }],
        },
        PcodeLiftedLine {
            index: 2,
            statements: vec![PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: 0x0200,
                value: PcodeLiftedExpr::Call {
                    id: 0x0204,
                    args: vec![PcodeLiftedExpr::Id { id: 0x0202 }],
                },
            }],
        },
        PcodeLiftedLine {
            index: 3,
            statements: vec![PcodeLiftedStatement::ProcedureEnd],
        },
    ];
    let summaries = collect_pcode_string_function_summaries(&lifted_lines, &[], &[], &names);

    let call = PcodeLiftedExpr::Call {
        id: 0x0200,
        args: vec![PcodeLiftedExpr::String {
            text: "exe.gnitset\\".to_string(),
        }],
    };
    assert_eq!(
        evaluate_pcode_string_function_call(
            &call,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &summaries,
            &names,
        ),
        Some("\\testing.exe".to_string())
    );
}

#[test]
fn pcode_preview_records_environment_emulation() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "Environ")
        .with_identifier(0x0202, "CurDir")
        .with_identifier(0x0204, "Dir");
    let expr = PcodeLiftedExpr::Call {
        id: 0x0200,
        args: vec![PcodeLiftedExpr::String {
            text: "USERPROFILE".to_string(),
        }],
    };
    let curdir = PcodeLiftedExpr::Call {
        id: 0x0202,
        args: Vec::new(),
    };
    let dir = PcodeLiftedExpr::Call {
        id: 0x0204,
        args: vec![PcodeLiftedExpr::String {
            text: "c:\\navm.txt".to_string(),
        }],
    };

    assert_eq!(
        render_pcode_preview_expr(
            &expr,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"C:\\\\Users\\\\Public\""
    );
    assert_eq!(
        evaluate_pcode_environment_call(
            &expr,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        Some((
            "Environ(\"USERPROFILE\")".to_string(),
            "C:\\Users\\Public".to_string()
        ))
    );

    let nested = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Concat,
        left: Box::new(expr),
        right: Box::new(PcodeLiftedExpr::String {
            text: "\\payload.exe".to_string(),
        }),
    };
    assert_eq!(
        render_pcode_preview_expr(
            &nested,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"C:\\\\Users\\\\Public\\\\payload.exe\""
    );
    assert_eq!(
        evaluate_pcode_environment_call(
            &curdir,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        Some((
            "CurDir()".to_string(),
            "C:\\Users\\Public\\Documents".to_string()
        ))
    );
    assert_eq!(
        evaluate_pcode_environment_call(
            &dir,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        Some(("Dir(\"c:\\\\navm.txt\")".to_string(), String::new()))
    );
}

#[test]
fn pcode_preview_records_deterministic_datetime_environment() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "Now")
        .with_identifier(0x0202, "DateAdd");
    let now = PcodeLiftedExpr::Call {
        id: 0x0200,
        args: Vec::new(),
    };
    let dateadd = PcodeLiftedExpr::Call {
        id: 0x0202,
        args: vec![
            PcodeLiftedExpr::String {
                text: "n".to_string(),
            },
            PcodeLiftedExpr::Integer { value: -21 },
            now.clone(),
        ],
    };

    assert_eq!(
        evaluate_pcode_environment_call(
            &now,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        Some(("Now()".to_string(), "25.06.2026 00:00".to_string()))
    );
    assert_eq!(
        evaluate_pcode_environment_call(
            &dateadd,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        Some((
            "DateAdd(\"n\", -21, \"25.06.2026 00:00\")".to_string(),
            "24.06.2026 23:39".to_string()
        ))
    );

    let dateadd_bare_now = PcodeLiftedExpr::Call {
        id: 0x0202,
        args: vec![
            PcodeLiftedExpr::String {
                text: "n".to_string(),
            },
            PcodeLiftedExpr::Integer { value: -21 },
            PcodeLiftedExpr::Id { id: 0x0200 },
        ],
    };
    assert_eq!(
        evaluate_pcode_environment_call(
            &dateadd_bare_now,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        Some((
            "DateAdd(\"n\", -21, Now)".to_string(),
            "24.06.2026 23:39".to_string()
        ))
    );

    let builtin_dateadd = PcodeLiftedExpr::BuiltinCall {
        name: "FnDateAdd",
        args: vec![
            PcodeLiftedExpr::String {
                text: "d".to_string(),
            },
            PcodeLiftedExpr::Integer { value: 1 },
            PcodeLiftedExpr::BuiltinCall {
                name: "FnDate",
                args: Vec::new(),
            },
        ],
    };
    assert_eq!(
        evaluate_pcode_environment_call(
            &builtin_dateadd,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        Some((
            "FnDateAdd(\"d\", 1, \"25.06.2026\")".to_string(),
            "26.06.2026 00:00".to_string()
        ))
    );
}

#[test]
fn pcode_preview_resolves_known_host_properties() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "Application")
        .with_identifier(0x0202, "ThisWorkbook")
        .with_identifier(0x0204, "Left")
        .with_identifier(0x0206, "Me")
        .with_identifier(0x0208, "Sheets")
        .with_identifier(0x020a, "Worksheets")
        .with_identifier(0x020c, "ActivePresentation")
        .with_member(0x0100, "StartupPath")
        .with_member(0x0102, "Path")
        .with_member(0x0104, "Name")
        .with_member(0x0106, "Content")
        .with_member(0x0108, "Text")
        .with_member(0x010a, "Range")
        .with_member(0x010c, "Cells")
        .with_member(0x010e, "Slides")
        .with_member(0x0110, "Shapes")
        .with_member(0x0112, "TextFrame")
        .with_member(0x0114, "TextRange");

    let startup_path = PcodeLiftedExpr::MemberAccess {
        id: 0x0100,
        target: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
    };
    let workbook_payload = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Concat,
        left: Box::new(PcodeLiftedExpr::MemberAccess {
            id: 0x0102,
            target: Box::new(PcodeLiftedExpr::Id { id: 0x0202 }),
        }),
        right: Box::new(PcodeLiftedExpr::String {
            text: "\\payload.bin".to_string(),
        }),
    };
    let workbook_name = PcodeLiftedExpr::MemberAccess {
        id: 0x0104,
        target: Box::new(PcodeLiftedExpr::Id { id: 0x0202 }),
    };
    let workbook_stem = PcodeLiftedExpr::Call {
        id: 0x0204,
        args: vec![
            workbook_name.clone(),
            PcodeLiftedExpr::Binary {
                op: PcodeBinaryOp::Sub,
                left: Box::new(PcodeLiftedExpr::Unary {
                    op: PcodeUnaryOp::FnLen,
                    expr: Box::new(workbook_name.clone()),
                }),
                right: Box::new(PcodeLiftedExpr::Integer { value: 5 }),
            },
        ],
    };
    let document_text = PcodeLiftedExpr::MemberAccess {
        id: 0x0108,
        target: Box::new(PcodeLiftedExpr::MemberAccess {
            id: 0x0106,
            target: Box::new(PcodeLiftedExpr::Id { id: 0x0206 }),
        }),
    };
    let sheet_range = PcodeLiftedExpr::TargetedMemberCall {
        id: 0x010a,
        target: Box::new(PcodeLiftedExpr::Call {
            id: 0x0208,
            args: vec![PcodeLiftedExpr::String {
                text: "Docs".to_string(),
            }],
        }),
        args: vec![PcodeLiftedExpr::String {
            text: "A35".to_string(),
        }],
    };
    let sheet_cells = PcodeLiftedExpr::TargetedMemberCall {
        id: 0x010c,
        target: Box::new(PcodeLiftedExpr::Call {
            id: 0x020a,
            args: vec![PcodeLiftedExpr::String {
                text: "Docs".to_string(),
            }],
        }),
        args: vec![
            PcodeLiftedExpr::Integer { value: 2 },
            PcodeLiftedExpr::Integer { value: 18 },
        ],
    };
    let url_from_range = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Concat,
        left: Box::new(PcodeLiftedExpr::String {
            text: "http://".to_string(),
        }),
        right: Box::new(sheet_range.clone()),
    };
    let presentation_text = PcodeLiftedExpr::MemberAccess {
        id: 0x0108,
        target: Box::new(PcodeLiftedExpr::MemberAccess {
            id: 0x0114,
            target: Box::new(PcodeLiftedExpr::MemberAccess {
                id: 0x0112,
                target: Box::new(PcodeLiftedExpr::TargetedMemberCall {
                    id: 0x0110,
                    target: Box::new(PcodeLiftedExpr::TargetedMemberCall {
                        id: 0x010e,
                        target: Box::new(PcodeLiftedExpr::Id { id: 0x020c }),
                        args: vec![PcodeLiftedExpr::Integer { value: 1 }],
                    }),
                    args: vec![PcodeLiftedExpr::Integer { value: 1 }],
                }),
            }),
        }),
    };

    assert_eq!(
        render_pcode_preview_expr(
            &startup_path,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"C:\\\\Program Files\\\\Microsoft Office\\\\root\\\\Office16\\\\XLSTART\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &workbook_payload,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"C:\\\\Users\\\\Public\\\\Documents\\\\payload.bin\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &workbook_name,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"Book1.xlsm\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &workbook_stem,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"Book1\""
    );

    let mut host_data = PcodeHostData::new("invoice.xlsm", "D:\\cases", "D:\\Office\\XLSTART")
        .with_document_text("body text");
    host_data.insert_cell("Docs", "A35", "185.209.30.124/ds/11.gif");
    host_data.insert_cell("Docs", "R2", "C:\\porty\\weds.vcx");
    let names = names.with_host_data(host_data);
    assert_eq!(
        render_pcode_preview_expr(
            &startup_path,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"D:\\\\Office\\\\XLSTART\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &workbook_payload,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"D:\\\\cases\\\\payload.bin\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &workbook_stem,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"invoice\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &document_text,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"body text\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &presentation_text,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"body text\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &sheet_range,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"185.209.30.124/ds/11.gif\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &sheet_cells,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"C:\\\\porty\\\\weds.vcx\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &url_from_range,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"http://185.209.30.124/ds/11.gif\""
    );

    let document_title = PcodeLiftedExpr::MemberAccess {
        id: 0x0304,
        target: Box::new(PcodeLiftedExpr::TargetedMemberCall {
            id: 0x0302,
            target: Box::new(PcodeLiftedExpr::Id { id: 0x0300 }),
            args: vec![PcodeLiftedExpr::Integer { value: 1 }],
        }),
    };
    let custom_campaign = PcodeLiftedExpr::MemberAccess {
        id: 0x0304,
        target: Box::new(PcodeLiftedExpr::TargetedMemberCall {
            id: 0x0306,
            target: Box::new(PcodeLiftedExpr::Id { id: 0x0300 }),
            args: vec![PcodeLiftedExpr::String {
                text: "Campaign".to_string(),
            }],
        }),
    };
    let mut host_data = PcodeHostData::new("invoice.xlsm", "D:\\cases", "D:\\Office\\XLSTART");
    host_data.insert_document_property("Title", "Quarterly Plan");
    host_data.insert_document_property("Campaign", "Synthetic");
    let names = names
        .with_identifier(0x0300, "ActiveDocument")
        .with_member(0x0302, "BuiltinDocumentProperties")
        .with_member(0x0304, "Value")
        .with_member(0x0306, "CustomDocumentProperties")
        .with_host_data(host_data);
    assert_eq!(
        render_pcode_preview_expr(
            &document_title,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"Quarterly Plan\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &custom_campaign,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"Synthetic\""
    );
}

#[test]
fn pcode_preview_resolves_form_control_text_and_value() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "tlesihplciuand")
        .with_identifier(0x0201, "UserForm1")
        .with_member(0x0201, "UserForm1")
        .with_member(0x0202, "Label3")
        .with_identifier(0x0234, "pathfind")
        .with_member(0x0100, "Controls")
        .with_member(0x0102, "Text")
        .with_member(0x0104, "Value");
    let mut host_data = PcodeHostData::default();
    host_data.insert_form_control_property("tlesihplciuand", 0, "Text", "payload");
    host_data.insert_form_control_property("tlesihplciuand", 2, "Value", "POWERSHELL -Enc ");
    host_data.insert_named_form_control_property("UserForm1", "Label3", "Value", "mo1.exe");
    let names = names.with_host_data(host_data);
    let control_text = PcodeLiftedExpr::MemberAccess {
        id: 0x0102,
        target: Box::new(PcodeLiftedExpr::TargetedMemberCall {
            id: 0x0100,
            target: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
            args: vec![PcodeLiftedExpr::Integer { value: 0 }],
        }),
    };
    let control_value = PcodeLiftedExpr::MemberAccess {
        id: 0x0104,
        target: Box::new(PcodeLiftedExpr::TargetedMemberCall {
            id: 0x0100,
            target: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
            args: vec![PcodeLiftedExpr::Binary {
                op: PcodeBinaryOp::Div,
                left: Box::new(PcodeLiftedExpr::Integer { value: 6 }),
                right: Box::new(PcodeLiftedExpr::Integer { value: 3 }),
            }],
        }),
    };

    assert_eq!(
        render_pcode_preview_expr(
            &control_text,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"payload\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &control_value,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"POWERSHELL -Enc \""
    );

    let named_control_default = PcodeLiftedExpr::MemberAccess {
        id: 0x0202,
        target: Box::new(PcodeLiftedExpr::Member { id: 0x0201 }),
    };
    let named_control_default_from_id = PcodeLiftedExpr::MemberAccess {
        id: 0x0202,
        target: Box::new(PcodeLiftedExpr::Id { id: 0x0201 }),
    };
    assert_eq!(
        render_pcode_preview_expr(
            &named_control_default,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"mo1.exe\""
    );
    assert_eq!(
        render_pcode_preview_expr(
            &named_control_default_from_id,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "\"mo1.exe\""
    );

    let shell_arg = PcodeLiftedExpr::Unary {
        op: PcodeUnaryOp::Paren,
        expr: Box::new(PcodeLiftedExpr::Binary {
            op: PcodeBinaryOp::Concat,
            left: Box::new(PcodeLiftedExpr::Id { id: 0x0234 }),
            right: Box::new(PcodeLiftedExpr::Unary {
                op: PcodeUnaryOp::Paren,
                expr: Box::new(PcodeLiftedExpr::Binary {
                    op: PcodeBinaryOp::Add,
                    left: Box::new(PcodeLiftedExpr::String {
                        text: "\\".to_string(),
                    }),
                    right: Box::new(PcodeLiftedExpr::MemberAccess {
                        id: 0x0202,
                        target: Box::new(PcodeLiftedExpr::Id { id: 0x0201 }),
                    }),
                }),
            }),
        }),
    };
    assert_eq!(
        render_pcode_preview_arg_for_member(
            "Shell",
            &shell_arg,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "((pathfind & \"\\\\mo1.exe\"))"
    );
}
