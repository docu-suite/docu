mod branches;

use super::*;

const NAMES: &[&str] = &[
    "Visit",
    "Change",
    "item",
    "MsgBox",
    "Echo",
    "shared",
    "unknown",
    "SHARED",
    "Application",
    "Run",
    "Close",
];
const SHOW_ITEM: &[u8] = &[0x20, 0, 4, 2, 0x41, 0x40, 6, 2, 1, 0];
const SHOW_SHARED: &[u8] = &[0x20, 0, 10, 2, 0x41, 0x40, 6, 2, 1, 0];
const VISIT_SEVEN: &[u8] = &[0xac, 0, 7, 0, 0x41, 0x40, 0, 2, 1, 0];
const ITEM_SEVEN: &[u8] = &[0xac, 0, 7, 0, 0x27, 0, 4, 2];
const ITEM_NINE: &[u8] = &[0xac, 0, 9, 0, 0x27, 0, 4, 2];

#[test]
fn repeated_calls_in_one_statement_have_distinct_results() {
    let entry = fixture(
        "Caller",
        "Sub Entry()\nitem=7\nMsgBox Echo(item), Echo(item)\nEnd Sub",
        &[
            ITEM_SEVEN,
            &[
                0x20, 0, 4, 2, 0x24, 0, 8, 2, 1, 0, 0x20, 0, 4, 2, 0x24, 0, 8, 2, 1, 0, 0x41, 0x40,
                6, 2, 2, 0,
            ],
        ],
    );
    let echo = fixture(
        "Other",
        "Function Echo(ByRef item As Variant) As Variant\nEcho=item\nitem=9\nEnd Function",
        &[&[0x20, 0, 4, 2, 0x27, 0, 8, 2], ITEM_NINE],
    );
    assert_eq!(actions(vec![entry, echo]), ["MsgBox(7, 9)"]);
}

#[test]
fn copy_from_byref_result_uses_the_current_callers_value() {
    let entry = fixture(
        "Caller",
        "Sub Entry()\nitem=7\nChange item\nshared=item\nMsgBox shared\nEnd Sub",
        &[
            ITEM_SEVEN,
            &[0x20, 0, 4, 2, 0x41, 0x40, 2, 2, 1, 0],
            &[0x20, 0, 4, 2, 0x27, 0, 10, 2],
            SHOW_SHARED,
        ],
    );
    let change = fixture(
        "Other",
        "Sub Change(ByRef item As Variant)\nitem=9\nEnd Sub",
        &[ITEM_NINE],
    );
    assert_eq!(actions(vec![entry, change]), ["MsgBox(9)"]);
}

fn fixture(module: &str, source: &str, body: &[&[u8]]) -> VbaModule {
    let mut lines = vec![FUNC_DEFN];
    lines.extend_from_slice(body);
    lines.push(if source.ends_with("End Function") {
        &[0x69, 0]
    } else {
        END_SUB
    });
    module_with_pcode(module, source, NAMES, &lines)
}

fn actions(modules: Vec<VbaModule>) -> Vec<String> {
    fixture_selection(modules)
        .paths
        .iter()
        .flat_map(|p| crate::pcode_trace_adapter::replay_path(p))
        .filter(|r| r.status == TraceStatus::HostAction)
        .map(|r| r.text)
        .collect()
}

#[test]
fn caller_parameters_keep_object_provenance_across_calls_and_writes() {
    use vba_pcode::{
        PcodeProjectScope, PcodeRuntimeOperationKind as Op, plan_pcode_runtime_in_scope,
    };
    let op = |procedure: &str, line, kind| PcodeRuntimeOperation {
        module: "One".into(),
        procedure: Some(procedure.into()),
        line,
        kind,
    };
    let object = |source: &str| Op::SetObjectFromCall {
        name: "item".into(),
        object_type: "TextStream".into(),
        source: source.into(),
    };
    let call = |target: &str| Op::LocalProcedureCall {
        text: format!("{target}(item)"),
        target_module: "One".into(),
        target_procedure: target.into(),
        arguments: vec!["item".into()],
        target_parameters: vec!["item".into()],
        references: vec![("item".into(), "item".into())],
    };
    let ops = vec![
        op("Entry", 1, object("First()")),
        op("Entry", 2, call("ReadIt")),
        op("Entry", 3, call("ReplaceIt")),
        op("Entry", 4, call("ReadIt")),
        op(
            "ReadIt",
            8,
            Op::HostAction {
                text: "MsgBox(1)".into(),
            },
        ),
        op("ReplaceIt", 12, object("Second()")),
    ];
    let plan =
        plan_pcode_runtime_in_scope(&ops, &["One::Entry".into()], &PcodeProjectScope::default());
    let bound: Vec<_> = crate::pcode_trace_adapter::replay_path(&plan.paths[0])
        .into_iter()
        .filter(|r| {
            r.procedure.as_deref() == Some("ReadIt") && r.status == TraceStatus::FullEvaluation
        })
        .map(|r| r.text)
        .collect();
    assert_eq!(
        bound,
        [
            "item[TextStream] -> First()",
            "item[TextStream] -> Second()"
        ]
    );
}

#[test]
fn word_and_excel_use_different_automatic_but_not_manual_roots() {
    use vba_pcode::{PcodeProjectScope, plan_pcode_runtime_in_scope};
    let ops: Vec<_> = ["AutoOpen", "Workbook_Open", "Auto_Open"]
        .iter()
        .map(|p| PcodeRuntimeOperation {
            module: "Main".into(),
            procedure: Some((*p).into()),
            line: 1,
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "MsgBox(1)".into(),
            },
        })
        .collect();
    let mut scope = PcodeProjectScope::default();
    crate::pcode_project::configure_host_entrypoints(&mut scope, docu_core::OfficeFamily::Word);
    assert_eq!(
        plan_pcode_runtime_in_scope(&ops, &[], &scope)
            .flow
            .entrypoints,
        ["Main::AutoOpen"]
    );
    assert_eq!(
        plan_pcode_runtime_in_scope(&ops, &["Workbook_Open".into()], &scope)
            .flow
            .entrypoints,
        ["Main::Workbook_Open"]
    );
    crate::pcode_project::configure_host_entrypoints(&mut scope, docu_core::OfficeFamily::Excel);
    assert_eq!(
        plan_pcode_runtime_in_scope(&ops, &[], &scope).paths.len(),
        2
    );
}

#[test]
fn two_returns_feed_an_arithmetic_assignment() {
    let entry = fixture(
        "Caller",
        "Sub Entry()\nitem=7\nshared=Echo(item)+Echo(item)\nMsgBox shared\nEnd Sub",
        &[
            ITEM_SEVEN,
            &[
                0x20, 0, 4, 2, 0x24, 0, 8, 2, 1, 0, 0x20, 0, 4, 2, 0x24, 0, 8, 2, 1, 0, 0x0b, 0,
                0x27, 0, 10, 2,
            ],
            SHOW_SHARED,
        ],
    );
    let echo = fixture(
        "Other",
        "Function Echo(ByRef item As Variant) As Variant\nEcho=item\nitem=9\nEnd Function",
        &[&[0x20, 0, 4, 2, 0x27, 0, 8, 2], ITEM_NINE],
    );
    assert_eq!(actions(vec![entry, echo]), ["MsgBox(16)"]);
}

#[test]
fn standalone_preview_does_not_bind_project_call_parameters() {
    let worker = fixture(
        "Worker",
        "Sub Visit(ByVal item As Variant)\nshared=item\nMsgBox shared\nEnd Sub",
        &[&[0x20, 0, 4, 2, 0x27, 0, 10, 2], SHOW_SHARED],
    );
    let project = project_with_modules(vec![worker]);
    let module = &project.modules[0];
    let prepared = crate::prepare_module_pcode_artifacts(
        &project,
        module,
        module.pcode.as_ref().unwrap(),
        None,
    )
    .unwrap();
    prepared.validate_decoding().unwrap();
    let trace = prepared.standalone_runtime_trace_text();
    assert!(trace.contains("MsgBox(shared)"), "{trace}");
    assert!(!trace.contains("shared <- item"), "{trace}");
}

#[test]
fn byte_return_forwarded_by_value_keeps_the_full_buffer() {
    use vba_pcode::{PcodeReplayStep as Step, PcodeRuntimeOperationKind as Op};
    let bytes = vec![0x41; 4100];
    let op = |procedure: &str, line, kind| {
        Step::Operation(PcodeRuntimeOperation {
            module: "Main".into(),
            procedure: Some(procedure.into()),
            line,
            kind,
        })
    };
    let path = [
        Step::Call {
            line: 1,
            steps: vec![op(
                "Echo",
                8,
                Op::SetBytes {
                    name: "Echo".into(),
                    bytes: bytes.clone(),
                },
            )],
            inputs: vec![],
            references: vec![],
            result: Some(("Echo".into(), "Echo()".into())),
        },
        Step::Call {
            line: 1,
            steps: vec![op(
                "Visit",
                15,
                Op::HostAction {
                    text: "MsgBox(item)".into(),
                },
            )],
            inputs: vec![("Echo()".into(), "item".into())],
            references: vec![],
            result: None,
        },
    ];
    let records = crate::pcode_trace_adapter::replay_path(&path);
    assert_eq!(
        records.last().unwrap().text,
        format!("MsgBox({})", vba_macro::render_host_bytes_literal(&bytes))
    );
}

#[test]
fn grouped_byte_return_survives_assignment_and_copy_through_byref() {
    use vba_pcode::{PcodeReplayStep as Step, PcodeRuntimeOperationKind as Op};
    let bytes = vec![7; 4300];
    let op = |procedure: &str, line, kind| {
        Step::Operation(PcodeRuntimeOperation {
            module: "Main".into(),
            procedure: Some(procedure.into()),
            line,
            kind,
        })
    };
    let path = [
        Step::Call {
            line: 1,
            inputs: vec![],
            references: vec![],
            result: Some(("Echo".into(), "Echo()".into())),
            steps: vec![op(
                "Echo",
                8,
                Op::SetBytes {
                    name: "Echo".into(),
                    bytes: bytes.clone(),
                },
            )],
        },
        op(
            "Entry",
            1,
            Op::SetStringExpression {
                name: "item".into(),
                expression: "((Echo()))".into(),
            },
        ),
        op(
            "Entry",
            2,
            Op::HostAction {
                text: "MsgBox(item)".into(),
            },
        ),
        Step::Call {
            line: 3,
            inputs: vec![("item".into(), "source".into())],
            references: vec![("shared".into(), "dest".into())],
            result: None,
            steps: vec![op(
                "Visit",
                10,
                Op::SetStringExpression {
                    name: "dest".into(),
                    expression: "(source)".into(),
                },
            )],
        },
        op(
            "Entry",
            4,
            Op::HostAction {
                text: "MsgBox(shared)".into(),
            },
        ),
    ];
    let seen: Vec<_> = crate::pcode_trace_adapter::replay_path(&path)
        .into_iter()
        .filter(|r| r.status == TraceStatus::HostAction)
        .map(|r| r.text)
        .collect();
    let expected = format!("MsgBox({})", vba_macro::render_host_bytes_literal(&bytes));
    assert_eq!(seen, [expected.as_str(), expected.as_str()]);
}

#[test]
fn elseif_evaluates_a_byref_call_only_when_the_first_arm_was_not_taken() {
    for (first, expected) in [(1u8, "MsgBox(7)"), (0, "MsgBox(9)")] {
        let entry = fixture(
            "Caller",
            &format!(
                "Sub Entry()\nitem=7\nIf {first} Then\nMsgBox item\nElseIf Echo(item) Then\nMsgBox item\nEnd If\nEnd Sub"
            ),
            &[
                ITEM_SEVEN,
                &[0xac, 0, first, 0, 0x9c, 0],
                SHOW_ITEM,
                &[0x20, 0, 4, 2, 0x24, 0, 8, 2, 1, 0, 0x65, 0],
                SHOW_ITEM,
                &[0x6b, 0],
            ],
        );
        let echo = fixture(
            "Other",
            "Function Echo(ByRef item As Variant) As Variant\nitem=9\nEcho=1\nEnd Function",
            &[ITEM_NINE, &[0xac, 0, 1, 0, 0x27, 0, 8, 2]],
        );
        assert_eq!(actions(vec![entry, echo]), [expected], "If {first}");
    }
}

#[test]
fn nested_byref_write_invalidates_the_preview_of_an_alias() {
    let entry = fixture(
        "Caller",
        "Sub Entry()\nitem=7\nVisit item, item\nEnd Sub",
        &[
            ITEM_SEVEN,
            &[0x20, 0, 4, 2, 0x20, 0, 4, 2, 0x41, 0x40, 0, 2, 2, 0],
        ],
    );
    let visit = fixture(
        "Worker",
        "Sub Visit(ByRef item As Variant, ByRef shared As Variant)\nshared=0\nChange item\nIf shared Then\nMsgBox shared\nEnd If\nEnd Sub",
        &[
            &[0xac, 0, 0, 0, 0x27, 0, 10, 2],
            &[0x20, 0, 4, 2, 0x41, 0x40, 2, 2, 1, 0],
            &[0x20, 0, 10, 2, 0x9c, 0],
            SHOW_SHARED,
            &[0x6b, 0],
        ],
    );
    let change = fixture(
        "Other",
        "Sub Change(ByRef item As Variant)\nitem=9\nEnd Sub",
        &[ITEM_NINE],
    );
    assert_eq!(actions(vec![entry, visit, change]), ["MsgBox(9)"]);
}

#[test]
fn bare_function_passed_byref_supplies_a_temporary_value() {
    let entry = fixture(
        "Caller",
        "Sub Entry()\nVisit Echo\nVisit Echo\nEnd Sub",
        &[&[0x20, 0, 8, 2, 0x41, 0x40, 0, 2, 1, 0][..]; 2],
    );
    let echo = fixture(
        "Other",
        "Function Echo() As Variant\nEcho=7\nEnd Function",
        &[&[0xac, 0, 7, 0, 0x27, 0, 8, 2]],
    );
    let visit = fixture(
        "Worker",
        "Sub Visit(ByRef item As Variant)\nMsgBox item\nitem=9\nEnd Sub",
        &[SHOW_ITEM, ITEM_NINE],
    );
    assert_eq!(
        actions(vec![entry, visit, echo]),
        ["MsgBox(7)", "MsgBox(7)"]
    );
}

fn caller() -> VbaModule {
    fixture("Caller", "Sub Entry()\nVisit 7\nEnd Sub", &[VISIT_SEVEN])
}

#[test]
fn local_read_does_not_enter_an_unrelated_private_procedure() {
    let worker = fixture(
        "Worker",
        "Public Sub Visit(ByVal item As Variant)\nMsgBox item\nEnd Sub",
        &[SHOW_ITEM],
    );
    for (declaration, end) in [("Sub", "Sub"), ("Function", "Function")] {
        let other = fixture(
            "Other",
            &format!("Private {declaration} item()\nMsgBox 99\nEnd {end}"),
            &[&[0xac, 0, 99, 0, 0x41, 0x40, 6, 2, 1, 0]],
        );
        assert_eq!(
            actions(vec![caller(), worker.clone(), other]),
            ["MsgBox(7)"]
        );
    }
}

#[test]
fn writes_through_byref_but_not_byval_parameters() {
    for (mode, expected) in [
        ("ByRef ", "MsgBox(9)"),
        ("", "MsgBox(9)"),
        ("ByVal ", "MsgBox(7)"),
    ] {
        let worker = fixture(
            "Worker",
            "Public Sub Visit(ByVal item As Variant)\nChange item\nMsgBox item\nEnd Sub",
            &[&[0x20, 0, 4, 2, 0x41, 0x40, 2, 2, 1, 0], SHOW_ITEM],
        );
        let change = fixture(
            "Other",
            &format!("Public Sub Change({mode}item As Variant)\nitem = 9\nEnd Sub"),
            &[&[0xac, 0, 9, 0, 0x27, 0, 4, 2]],
        );
        assert_eq!(actions(vec![caller(), worker, change]), [expected]);
    }
}

#[test]
fn public_module_storage_survives_calls_but_locals_shadow_it() {
    let entry = fixture(
        "Caller",
        "Public shared As Variant\nSub Entry()\nshared = 7\nVisit\nMsgBox shared\nEnd Sub",
        &[
            &[0xac, 0, 7, 0, 0x27, 0, 10, 2],
            &[0x41, 0x40, 0, 2, 0, 0],
            SHOW_SHARED,
        ],
    );
    let change = fixture(
        "Worker",
        "Public Sub Visit()\nMsgBox shared\nshared = 9\nEnd Sub",
        &[SHOW_SHARED, &[0xac, 0, 9, 0, 0x27, 0, 10, 2]],
    );
    assert_eq!(
        actions(vec![entry.clone(), change]),
        ["MsgBox(7)", "MsgBox(9)"]
    );
    let shadow = fixture(
        "Worker",
        "Public Sub Visit()\nDim shared As Variant\nshared = 9\nMsgBox shared\nEnd Sub",
        &[&[0xac, 0, 9, 0, 0x27, 0, 10, 2], SHOW_SHARED],
    );
    assert_eq!(actions(vec![entry, shadow]), ["MsgBox(9)", "MsgBox(7)"]);
}

#[test]
fn passes_the_argument_and_consumes_a_function_result() {
    let entry = fixture(
        "Caller",
        "Sub Entry()\nMsgBox Echo(7)\nEnd Sub",
        &[&[0xac, 0, 7, 0, 0x24, 0, 8, 2, 1, 0, 0x41, 0x40, 6, 2, 1, 0]],
    );
    let echo = fixture(
        "Other",
        "Public Function Echo(ByVal item As Variant) As Variant\nMsgBox item\nEcho = item\nEnd Function",
        &[SHOW_ITEM, &[0x20, 0, 4, 2, 0x27, 0, 8, 2]],
    );
    assert_eq!(actions(vec![entry, echo]), ["MsgBox(7)", "MsgBox(7)"]);
}

#[test]
fn unknown_write_invalidates_a_differently_cased_parameter() {
    let worker = fixture(
        "Worker",
        "Public Sub Visit(ByVal shared As Variant)\nshared = unknown\nMsgBox shared\nEnd Sub",
        &[&[0x20, 0, 12, 2, 0x27, 0, 14, 2], SHOW_SHARED],
    );
    assert_eq!(actions(vec![caller(), worker]), ["MsgBox(shared)"]);
}

#[test]
fn assignment_keeps_the_host_call_around_a_function_argument() {
    let entry = fixture(
        "Caller",
        "Sub Entry()\nitem = Application.Run(Echo(7))\nMsgBox item\nEnd Sub",
        &[
            &[
                0xac, 0, 7, 0, 0x24, 0, 8, 2, 1, 0, 0x20, 0, 16, 2, 0x25, 0, 18, 2, 1, 0, 0x27, 0,
                4, 2,
            ],
            SHOW_ITEM,
        ],
    );
    let echo = fixture(
        "Other",
        "Function Echo(ByVal item As Variant) As Variant\nMsgBox item\nEcho = item\nEnd Function",
        &[SHOW_ITEM, &[0x20, 0, 4, 2, 0x27, 0, 8, 2]],
    );
    let seen = actions(vec![entry, echo]);
    assert_eq!(
        seen.iter().filter(|a| a.as_str() == "MsgBox(7)").count(),
        1,
        "{seen:?}"
    );
    assert!(seen.iter().any(|a| a == "Application.Run(7)"), "{seen:?}");
}

#[test]
fn exploring_both_branches_does_not_prove_a_function_return() {
    let entry = fixture(
        "Caller",
        "Sub Entry()\nMsgBox Echo(7)\nEnd Sub",
        &[&[0xac, 0, 7, 0, 0x24, 0, 8, 2, 1, 0, 0x41, 0x40, 6, 2, 1, 0]],
    );
    let echo = fixture(
        "Other",
        "Function Echo(ByVal item As Variant) As Variant\nIf unknown Then\nEcho=1\nElse\nEcho=2\nEnd If\nEnd Function",
        &[
            &[0x20, 0, 12, 2, 0x9c, 0],
            &[0xac, 0, 1, 0, 0x27, 0, 8, 2],
            &[0x64, 0],
            &[0xac, 0, 2, 0, 0x27, 0, 8, 2],
            &[0x6b, 0],
        ],
    );
    assert_eq!(actions(vec![entry, echo]), ["MsgBox(Echo(7))"]);
}

#[test]
fn two_byref_parameters_can_designate_the_same_caller_variable() {
    let worker = fixture(
        "Worker",
        "Sub Visit(ByVal item As Variant)\nChange item, item\nMsgBox item\nEnd Sub",
        &[
            &[0x20, 0, 4, 2, 0x20, 0, 4, 2, 0x41, 0x40, 2, 2, 2, 0],
            SHOW_ITEM,
        ],
    );
    let change = fixture(
        "Other",
        "Sub Change(ByRef item As Variant, ByRef shared As Variant)\nitem=1\nshared=2\nMsgBox item\nEnd Sub",
        &[
            &[0xac, 0, 1, 0, 0x27, 0, 4, 2],
            &[0xac, 0, 2, 0, 0x27, 0, 10, 2],
            SHOW_ITEM,
        ],
    );
    assert_eq!(
        actions(vec![caller(), worker, change]),
        ["MsgBox(2)", "MsgBox(2)"]
    );
}

#[test]
fn byref_can_replace_a_number_with_a_string_without_reading_the_parameter() {
    let worker = fixture(
        "Worker",
        "Public Sub Visit(ByVal item As Variant)\nChange item\nMsgBox item\nEnd Sub",
        &[&[0x20, 0, 4, 2, 0x41, 0x40, 2, 2, 1, 0], SHOW_ITEM],
    );
    let change = fixture(
        "Other",
        "Sub Change(ByRef item As Variant)\nitem = \"ok\"\nEnd Sub",
        &[&[0xb6, 0, 2, 0, b'o', b'k', 0x27, 0, 4, 2]],
    );
    assert_eq!(actions(vec![caller(), worker, change]), [r#"MsgBox("ok")"#]);
}

#[test]
fn nested_calls_pass_the_inner_result_to_the_outer_parameter() {
    let entry = fixture(
        "Caller",
        "Sub Entry()\nVisit Echo(7)\nEnd Sub",
        &[&[0xac, 0, 7, 0, 0x24, 0, 8, 2, 1, 0, 0x41, 0x40, 0, 2, 1, 0]],
    );
    let echo = fixture(
        "Other",
        "Function Echo(ByVal item As Variant) As Variant\nEcho = item\nEnd Function",
        &[&[0x20, 0, 4, 2, 0x27, 0, 8, 2]],
    );
    let visit = fixture(
        "Worker",
        "Sub Visit(ByVal item As Variant)\nMsgBox item\nEnd Sub",
        &[SHOW_ITEM],
    );
    assert_eq!(actions(vec![entry, echo, visit]), ["MsgBox(7)"]);
}

#[test]
fn typed_reference_keeps_the_callers_declared_stream_interface() {
    let entry = fixture(
        "Caller",
        "Sub Entry(ByVal item As TextStream)\nChange item\nitem.Close\nEnd Sub",
        &[
            &[0x20, 0, 4, 2, 0x41, 0x40, 2, 2, 1, 0],
            &[0x20, 0, 4, 2, 0x42, 0x40, 20, 2, 0, 0],
        ],
    );
    let change = fixture(
        "Other",
        "Sub Change(ByRef item As TextStream)\nMsgBox 1\nEnd Sub",
        &[&[0xac, 0, 1, 0, 0x41, 0x40, 6, 2, 1, 0]],
    );
    assert_eq!(
        actions(vec![entry, change]),
        ["MsgBox(1)", "item[Scripting.TextStream].Close"]
    );
}

#[test]
fn unmodelled_object_return_does_not_run_the_function_twice() {
    let entry = fixture(
        "Caller",
        "Sub Entry()\nSet shared = Echo(7)\nEnd Sub",
        &[&[0xac, 0, 7, 0, 0x24, 0, 8, 2, 1, 0, 0x2e, 0, 10, 2]],
    );
    let echo = fixture(
        "Other",
        "Function Echo(ByVal item As Variant) As Object\nMsgBox item\nEnd Function",
        &[SHOW_ITEM],
    );
    assert_eq!(actions(vec![entry, echo]), ["MsgBox(7)"]);
}

#[test]
fn a_value_written_in_an_error_handler_is_not_a_proven_return() {
    let entry = fixture(
        "Caller",
        "Sub Entry()\nMsgBox Echo(7)\nEnd Sub",
        &[&[0xac, 0, 7, 0, 0x24, 0, 8, 2, 1, 0, 0x41, 0x40, 6, 2, 1, 0]],
    );
    let echo = fixture(
        "Other",
        "Function Echo(ByVal item As Variant) As Variant\nOn Error GoTo unknown\nEcho=item\nExit Function\nunknown:\nEcho=9\nEnd Function",
        &[
            &[0xc9, 0, 12, 2],
            &[0x20, 0, 4, 2, 0x27, 0, 8, 2],
            &[0x7a, 0],
            &[0xa3, 0, 12, 2],
            &[0xac, 0, 9, 0, 0x27, 0, 8, 2],
        ],
    );
    assert_eq!(actions(vec![entry, echo]), ["MsgBox(Echo(7))"]);
}
