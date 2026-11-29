mod call_scope;

use docu_core::vba::{VbaModule, VbaModuleKind, VbaProject};
use vba_macro::TraceStatus;
use vba_pcode::{PcodeRuntimeOperation, PcodeRuntimeOperationKind, PcodeRuntimeScalar};

use super::{
    pcode_operation_to_vba_trace_record, pcode_operations_to_standalone_trace_text,
    pcode_operations_to_vba_trace_records,
};

use crate::pcode_bridge::tests::module_with_pcode;

const FUNC_DEFN: &[u8] = &[0x96, 4, 0, 0, 0, 0];
const END_SUB: &[u8] = &[0x6f, 0];

fn project_with_modules(modules: Vec<VbaModule>) -> VbaProject {
    VbaProject {
        source_path: "example".into(),
        source_sha256: String::new(),
        codepage: Some(1252),
        properties: Default::default(),
        entries: Vec::new(),
        host_extenders: Vec::new(),
        workspace: Vec::new(),
        references: Vec::new(),
        reference_details: Vec::new(),
        unknown_records: Vec::new(),
        protection: None,
        form_properties: Vec::new(),
        form_controls: Vec::new(),
        form_strings: Vec::new(),
        warnings: Vec::new(),
        modules,
    }
}

#[test]
fn direct_calls_enter_the_exporting_module_and_bind_its_parameters() {
    let identifiers = ["RecordValue", "MsgBox"];
    let caller = module_with_pcode(
        "Caller",
        "Sub Entry()\nRecordValue 7\nEnd Sub",
        &identifiers,
        &[FUNC_DEFN, &[0xac, 0, 7, 0, 0x41, 0x40, 0, 2, 1, 0], END_SUB],
    );
    let callee = module_with_pcode(
        "Worker",
        "Public Sub RecordValue(value As Integer)\nMsgBox 1\nEnd Sub",
        &identifiers,
        &[FUNC_DEFN, &[0xac, 0, 1, 0, 0x41, 0x40, 2, 2, 1, 0], END_SUB],
    );
    for modules in [
        vec![caller.clone(), callee.clone()],
        vec![callee.clone(), caller.clone()],
    ] {
        let ops = select_fixture_entry(modules);
        assert!(
            matches!(&ops[0].kind, PcodeRuntimeOperationKind::LocalProcedureCall { target_module, .. } if target_module == "Worker"),
            "{ops:?}"
        );
        assert_eq!(ops.len(), 3, "{ops:?}");
        for op in &ops[1..] {
            assert_eq!(op.module, "Worker");
            assert_eq!(op.procedure.as_deref(), Some("RecordValue"));
        }
        assert!(
            matches!(&ops[1].kind, PcodeRuntimeOperationKind::SetScalar { name, value: PcodeRuntimeScalar::Number(7.0) } if name == "value")
        );
        assert_eq!(
            pcode_operation_to_vba_trace_record(&ops[2]).text,
            "MsgBox(1)"
        );
    }
    let mut other = callee.clone();
    other.name = "Other".into();
    let mut private = callee.clone();
    private.source = private.source.replace("Public", "Private");
    let mut class = callee.clone();
    class.kind = VbaModuleKind::DocumentOrClass;
    for modules in [
        vec![caller.clone(), callee, other],
        vec![caller.clone(), private],
        vec![caller, class],
    ] {
        let ops = select_fixture_entry(modules);
        assert_eq!(ops.len(), 1);
        assert!(matches!(
            ops[0].kind,
            PcodeRuntimeOperationKind::UnresolvedProcedureCall { .. }
        ));
    }
}

#[test]
fn zero_argument_calls_respect_module_scope() {
    let ids = ["Auto_open", "MsgBox"];
    let call = &[0x41, 0x40, 0, 2, 0, 0][..]; // ArgsCall Auto_open()
    let show = &[0xac, 0, 1, 0, 0x41, 0x40, 2, 2, 1, 0][..]; // LitDI2; ArgsCall MsgBox(1)
    let caller = module_with_pcode(
        "Caller",
        "Sub Entry()\nAuto_open\nEnd Sub",
        &ids,
        &[FUNC_DEFN, call, END_SUB],
    );
    let worker = |visibility: &str| {
        module_with_pcode(
            "Worker",
            &format!("{visibility} Sub Auto_open()\nMsgBox 1\nEnd Sub"),
            &ids,
            &[FUNC_DEFN, show, END_SUB],
        )
    };
    let ops = select_fixture_entry(vec![caller.clone(), worker("Public")]);
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[1].module, "Worker");
    assert_eq!(ops[1].procedure.as_deref(), Some("Auto_open"));
    let ops = select_fixture_entry(vec![caller, worker("Private")]);
    assert_eq!(ops.len(), 1);
    assert!(matches!(
        &ops[0].kind,
        PcodeRuntimeOperationKind::UnresolvedProcedureCall { .. }
    ));

    let caller = module_with_pcode(
        "Caller",
        "Sub Entry()\nAuto_open\nEnd Sub\nPrivate Sub Auto_open()\nMsgBox 1\nEnd Sub",
        &ids,
        &[FUNC_DEFN, call, END_SUB, FUNC_DEFN, show, END_SUB],
    );
    let ops = select_fixture_entry(vec![caller.clone(), worker("Public")]);
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[1].module, "Caller");
    assert_eq!(ops[1].procedure.as_deref(), Some("Auto_open"));
    let mut alias = caller;
    alias.source = alias
        .source
        .replace("Private Sub Auto_open", "Private Sub AutoOpen");
    let ops = select_fixture_entry(vec![alias, worker("Public")]);
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[1].module, "Worker");
    assert_eq!(ops[1].procedure.as_deref(), Some("Auto_open"));
}

fn select_fixture_entry(modules: Vec<VbaModule>) -> Vec<PcodeRuntimeOperation> {
    fixture_selection(modules).into_selection().operations
}

fn fixture_selection(modules: Vec<VbaModule>) -> vba_pcode::PcodeReplayPlan {
    let runtime = crate::DocumentRuntime::from_bytes("fixture", b"fixture").unwrap();
    let project = crate::pcode_project::collect_pcode_project_operations(
        &project_with_modules(modules),
        &runtime,
        true,
    )
    .unwrap();
    vba_pcode::plan_pcode_runtime_in_scope(
        &project.operations,
        &["Caller::Entry".into()],
        &project.scope,
    )
}

#[test]
fn compiled_allocations_bind_the_current_host_return_on_every_call() {
    let ids = [
        "Reserve",
        "VirtualAlloc",
        "slot",
        "MsgBox",
        "ReportSlot",
        "arg",
    ];
    let call = &[0x41, 0x40, 0, 2, 0, 0][..];
    let caller = module_with_pcode(
        "Caller",
        "Sub Entry()\nReserve\nReserve\nEnd Sub",
        &ids,
        &[FUNC_DEFN, call, call, END_SUB],
    );
    let worker = module_with_pcode(
        "Worker",
        "Sub Reserve()\nslot = VirtualAlloc(0, 32, 4096, 4)\nReportSlot slot\nEnd Sub",
        &ids,
        &[
            FUNC_DEFN,
            &[
                0xac, 0, 0, 0, 0xac, 0, 32, 0, 0xac, 0, 0, 16, 0xac, 0, 4, 0, 0x24, 0, 2, 2, 4, 0,
                0x27, 0, 4, 2,
            ],
            &[0x20, 0, 4, 2, 0x41, 0x40, 8, 2, 1, 0],
            END_SUB,
        ],
    );
    let reporter = module_with_pcode(
        "Reporter",
        "Sub ReportSlot(ByVal arg As Long)\nMsgBox arg\nEnd Sub",
        &ids,
        &[
            FUNC_DEFN,
            &[0x20, 0, 10, 2, 0x41, 0x40, 6, 2, 1, 0],
            END_SUB,
        ],
    );
    let selection = fixture_selection(vec![caller, worker, reporter]);
    let records = crate::pcode_trace_adapter::replay_path(&selection.paths[0]);
    let returns: Vec<_> = records
        .iter()
        .flat_map(|r| &r.winrt_calls)
        .map(|c| c.return_value as i64)
        .collect();
    assert_eq!(returns.len(), 2, "{records:?}");
    assert_ne!(returns[0], returns[1]);
    let uses: Vec<_> = records
        .iter()
        .filter(|r| r.text.starts_with("MsgBox("))
        .map(|r| r.text.as_str())
        .collect();
    assert_eq!(
        uses,
        returns
            .iter()
            .map(|n| format!("MsgBox({n})"))
            .collect::<Vec<_>>()
    );
}

#[test]
fn unknown_assignment_invalidates_a_bound_parameter_before_its_next_use() {
    let caller = module_with_pcode(
        "Caller",
        "Sub Entry()\nRecordValue 7\nEnd Sub",
        &["RecordValue", "item", "unknown", "MsgBox"],
        &[FUNC_DEFN, &[0xac, 0, 7, 0, 0x41, 0x40, 0, 2, 1, 0], END_SUB],
    );
    let worker = module_with_pcode(
        "Worker",
        "Sub RecordValue(item As Integer)\nitem = unknown\nMsgBox item\nEnd Sub",
        &["RecordValue", "item", "unknown", "MsgBox"],
        &[
            FUNC_DEFN,
            &[0x20, 0, 4, 2, 0x27, 0, 2, 2],
            &[0x20, 0, 2, 2, 0x41, 0x40, 6, 2, 1, 0],
            END_SUB,
        ],
    );
    let selection = fixture_selection(vec![caller, worker]);
    let records = crate::pcode_trace_adapter::replay_path(&selection.paths[0]);
    let last = records.last().unwrap();
    assert_eq!(last.module, "Worker");
    assert_eq!(last.text, "MsgBox(item)", "{records:?}");
    assert!(records.iter().any(|record| record.text == "item -> 7"));
}

fn replay_actions(
    operations: &[PcodeRuntimeOperation],
    entries: &[String],
) -> Vec<vba_macro::TraceRecord> {
    let selection = vba_pcode::plan_pcode_runtime_for_flow(operations, entries);
    selection
        .paths
        .iter()
        .flat_map(|p| crate::pcode_trace_adapter::replay_path(p))
        .collect()
}

fn fixture_op(
    module: &str,
    procedure: &str,
    line: usize,
    kind: PcodeRuntimeOperationKind,
) -> PcodeRuntimeOperation {
    PcodeRuntimeOperation {
        module: module.into(),
        procedure: Some(procedure.into()),
        line,
        kind,
    }
}

#[test]
fn entrypoints_start_with_independent_host_state_but_calls_share_their_host() {
    use PcodeRuntimeOperationKind::{HostAction, LocalProcedureCall, UnresolvedValue};
    let allocate = "VirtualAlloc(0, 32, 4096, 4)";
    let call = || LocalProcedureCall {
        text: "Reserve()".into(),
        target_module: "Worker".into(),
        target_procedure: "Reserve".into(),
        arguments: vec![],
        references: Vec::new(),
        target_parameters: vec![],
    };
    let ops = [
        fixture_op("Caller", "First", 1, call()),
        fixture_op("Caller", "First", 2, call()),
        fixture_op("Caller", "Second", 3, call()),
        fixture_op(
            "Worker",
            "Reserve",
            1,
            UnresolvedValue {
                name: "slot".into(),
                expression: allocate.into(),
            },
        ),
        fixture_op(
            "Worker",
            "Reserve",
            1,
            HostAction {
                text: allocate.into(),
            },
        ),
    ];
    let records = replay_actions(&ops, &["First".into(), "Second".into()]);
    let returns: Vec<_> = records
        .iter()
        .flat_map(|r| &r.winrt_calls)
        .map(|c| c.return_value as i64)
        .collect();
    assert_eq!(returns.len(), 3);
    assert_ne!(returns[0], returns[1]);
    assert_eq!(returns[0], returns[2]);
    let assigned: Vec<_> = records
        .iter()
        .filter_map(|r| r.text.strip_prefix("slot -> "))
        .collect();
    assert_eq!(
        assigned,
        returns.iter().map(i64::to_string).collect::<Vec<_>>()
    );
}

#[test]
fn repeated_calls_cannot_inherit_a_parameter_or_change_the_callers_local() {
    use PcodeRuntimeOperationKind::{HostAction, InvalidateValue, LocalProcedureCall, SetString};
    let call = |arg: &str| LocalProcedureCall {
        text: format!("WorkerProc({arg})"),
        target_module: "Worker".into(),
        target_procedure: "WorkerProc".into(),
        arguments: vec![arg.into()],
        references: Vec::new(),
        target_parameters: vec!["item".into()],
    };
    let show = || HostAction {
        text: "MsgBox(item)".into(),
    };
    let mut ops = vec![
        fixture_op(
            "Caller",
            "Entry",
            1,
            SetString {
                name: "item".into(),
                value: "caller".into(),
            },
        ),
        fixture_op("Caller", "Entry", 2, call("7")),
        fixture_op("Caller", "Entry", 3, call("unknown")),
        fixture_op("Caller", "Entry", 4, show()),
        fixture_op("Worker", "WorkerProc", 5, show()),
    ];
    for invalidate in [false, true] {
        if invalidate {
            ops.push(fixture_op(
                "Worker",
                "WorkerProc",
                6,
                InvalidateValue {
                    name: "item".into(),
                },
            ));
        }
        let records = replay_actions(&ops, &["Entry".into()]);
        let actions: Vec<_> = records
            .iter()
            .filter(|r| r.status == TraceStatus::HostAction)
            .map(|r| r.text.as_str())
            .collect();
        assert_eq!(
            actions,
            ["MsgBox(7)", "MsgBox(item)", r#"MsgBox("caller")"#]
        );
    }
}

#[test]
fn preparing_an_independent_argument_keeps_the_native_return_binding() {
    use PcodeRuntimeOperationKind::{HostAction, SetStringExpression, UnresolvedValue};
    let expression = "VirtualAlloc(0, 32, 4096, 4)";
    let ops = [
        UnresolvedValue {
            name: "slot".into(),
            expression: expression.into(),
        },
        SetStringExpression {
            name: "label".into(),
            expression: r#""slot""#.into(),
        },
        HostAction {
            text: expression.into(),
        },
        HostAction {
            text: "MsgBox(slot)".into(),
        },
    ]
    .into_iter()
    .enumerate()
    .map(|(i, k)| fixture_op("Example", "Entry", i, k))
    .collect::<Vec<_>>();
    let records = replay_actions(&ops, &["Entry".into()]);
    assert_eq!(records.last().unwrap().text, "MsgBox(4096)");
}

#[test]
fn unresolved_value_is_forgotten_before_another_assignment_reads_it() {
    use PcodeRuntimeOperationKind::{HostAction, SetString, SetStringExpression, UnresolvedValue};
    let ops = [
        SetString {
            name: "item".into(),
            value: "old".into(),
        },
        UnresolvedValue {
            name: "item".into(),
            expression: "Unknown()".into(),
        },
        SetStringExpression {
            name: "copy".into(),
            expression: "item".into(),
        },
        HostAction {
            text: "MsgBox(copy)".into(),
        },
    ]
    .into_iter()
    .enumerate()
    .map(|(i, k)| fixture_op("Example", "Entry", i, k))
    .collect::<Vec<_>>();
    let records = replay_actions(&ops, &["Entry".into()]);
    assert_eq!(records.last().unwrap().text, "MsgBox(copy)");
}

#[test]
fn unresolved_writes_do_not_clear_a_later_assignment_or_an_unrelated_value() {
    use PcodeRuntimeOperationKind::{HostAction, SetString, SetStringExpression, UnresolvedValue};
    let set = |name: &str, text: &str| SetString {
        name: name.into(),
        value: text.into(),
    };
    let show = || HostAction {
        text: "MsgBox(item, other)".into(),
    };
    let operations = [
        set("item", "first"),
        set("other", "stays"),
        UnresolvedValue {
            name: "item".into(),
            expression: "Unknown()".into(),
        },
        set("item", "next"),
        show(),
        SetStringExpression {
            name: "item".into(),
            expression: "missing".into(),
        },
        show(),
    ]
    .into_iter()
    .enumerate()
    .map(|(line, kind)| PcodeRuntimeOperation {
        module: "Example".into(),
        procedure: Some("Entry".into()),
        line,
        kind,
    })
    .collect::<Vec<_>>();
    let records = pcode_operations_to_vba_trace_records(&operations);
    let actions: Vec<_> = records
        .iter()
        .filter(|record| record.status == TraceStatus::HostAction)
        .map(|record| record.text.as_str())
        .collect();
    assert_eq!(
        actions,
        [r#"MsgBox("next", "stays")"#, r#"MsgBox(item, "stays")"#]
    );
}

#[test]
fn unified_trace_keeps_decode_warnings_without_a_matching_entrypoint() {
    use super::{PcodeProjectTraceOptions, push_vba_pcode_project_trace};
    use crate::pcode_bridge::tests::module_with_unknown_pcode;
    use crate::runtime::DocumentRuntime;
    use crate::trace_model::{Trace, TraceStatus as DocTraceStatus};

    let project = project_with_modules(vec![module_with_unknown_pcode()]);
    let runtime = DocumentRuntime::from_bytes("example", b"example").unwrap();
    for strict in [false, true] {
        let mut trace = Trace::document();
        let result = push_vba_pcode_project_trace(
            &mut trace,
            &project,
            0,
            "DOC:embedded/example",
            &runtime,
            PcodeProjectTraceOptions {
                entrypoints: &["MissingProcedure".into()],
                strict,
            },
        );
        if strict {
            let error = result.unwrap_err().to_string();
            assert!(
                error.contains("strict VBA P-code decoding failed"),
                "{error}"
            );
            assert!(error.contains("module Example line 0"), "{error}");
            assert!(
                error.contains("unsupported instruction at 0x00000000"),
                "{error}"
            );
            continue;
        }
        result.unwrap();
        for expected in [
            "example layout warning",
            "some p-code bytes are not decoded yet",
        ] {
            let warning = trace
                .records()
                .iter()
                .find(|record| record.text().contains(expected))
                .unwrap();
            assert_eq!(warning.status(), DocTraceStatus::RuntimeWarning);
            assert!(warning.text().contains("module Example"));
        }
        assert!(trace.render_text().contains("DOC:embedded/example"));
    }
}

#[test]
fn maps_pcode_string_and_host_operations_to_vba_trace_records() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::SetString {
                name: "cmd".to_string(),
                value: "calc\n".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 3,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "Shell(cmd)".to_string(),
            },
        },
    ];

    let records = pcode_operations_to_vba_trace_records(&operations);

    assert_eq!(records.len(), 2);
    assert_eq!(records[0].module, "Module1");
    assert_eq!(records[0].line, 2);
    assert_eq!(records[0].procedure.as_deref(), Some("AutoOpen"));
    assert_eq!(records[0].status, TraceStatus::StringValue);
    assert_eq!(records[0].text, "cmd -> \"calc\\n\"");
    assert!(records[0].winrt_calls.is_empty());
    assert_eq!(records[1].status, TraceStatus::HostAction);
    assert_eq!(records[1].text, "Shell(\"calc\\n\")");
}

#[test]
fn renders_standalone_pcode_trace_through_shared_runtime_adapter() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::SetString {
                name: "cmd".to_string(),
                value: "calc.exe".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 3,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "Shell(cmd)".to_string(),
            },
        },
    ];

    let trace = pcode_operations_to_standalone_trace_text(&operations);

    assert!(trace.contains("PCODE:Module1:AutoOpen:2"));
    assert!(trace.contains(", StringValue"));
    assert!(trace.contains("PCODE:Module1:AutoOpen:3"));
    assert!(trace.contains(", HostAction"));
    assert!(trace.contains("Shell(\"calc.exe\")"));
}

#[test]
fn attaches_winrt_call_for_declared_dll_host_action() {
    let record = pcode_operation_to_vba_trace_record(&PcodeRuntimeOperation {
        module: "Module1".to_string(),
        line: 4,
        procedure: Some("AutoOpen".to_string()),
        kind: PcodeRuntimeOperationKind::HostAction {
            text: "kernel32!VirtualAlloc(0, 4096, 12288, 64)".to_string(),
        },
    });

    assert_eq!(record.status, TraceStatus::HostAction);
    assert_eq!(record.winrt_calls.len(), 1);
    assert_eq!(record.winrt_calls[0].module, "kernel32");
    assert_eq!(record.winrt_calls[0].procedure, "VirtualAlloc");
    assert_eq!(
        record.winrt_calls[0].args,
        vec![
            "lpAddress=0x0",
            "dwSize=4096",
            "flAllocationType=0x3000",
            "flProtect=0x40"
        ]
    );
}

#[test]
fn leaves_non_declared_host_actions_without_winrt_calls() {
    let record = pcode_operation_to_vba_trace_record(&PcodeRuntimeOperation {
        module: "Module1".to_string(),
        line: 4,
        procedure: Some("AutoOpen".to_string()),
        kind: PcodeRuntimeOperationKind::HostAction {
            text: "Shell(\"calc.exe\")".to_string(),
        },
    });

    assert!(record.winrt_calls.is_empty());
}

#[test]
fn attaches_winrt_call_for_bare_known_native_host_action() {
    let record = pcode_operation_to_vba_trace_record(&PcodeRuntimeOperation {
        module: "Module1".to_string(),
        line: 4,
        procedure: Some("AutoOpen".to_string()),
        kind: PcodeRuntimeOperationKind::HostAction {
            text: "VirtualAlloc(0, 4096, 12288, 64)".to_string(),
        },
    });

    assert_eq!(record.status, TraceStatus::HostAction);
    assert_eq!(record.winrt_calls.len(), 1);
    assert_eq!(record.winrt_calls[0].module, "kernel32");
    assert_eq!(record.winrt_calls[0].procedure, "VirtualAlloc");
    assert_eq!(record.winrt_calls[0].rendered_return_value, "0x1000");
}

#[test]
fn attaches_winrt_call_for_bare_msvcrt_and_ntdll_host_actions() {
    let memcpy = pcode_operation_to_vba_trace_record(&PcodeRuntimeOperation {
        module: "Module1".to_string(),
        line: 4,
        procedure: Some("AutoOpen".to_string()),
        kind: PcodeRuntimeOperationKind::HostAction {
            text: "memcpy(0, 1, 1)".to_string(),
        },
    });
    let memset = pcode_operation_to_vba_trace_record(&PcodeRuntimeOperation {
        module: "Module1".to_string(),
        line: 5,
        procedure: Some("AutoOpen".to_string()),
        kind: PcodeRuntimeOperationKind::HostAction {
            text: "memset(0, 0, 1)".to_string(),
        },
    });

    assert_eq!(memcpy.winrt_calls.len(), 1);
    assert_eq!(memcpy.winrt_calls[0].module, "msvcrt");
    assert_eq!(memset.winrt_calls.len(), 1);
    assert_eq!(memset.winrt_calls[0].module, "ntdll");
}

#[test]
fn attaches_winrt_call_for_bare_thread_creation_host_action() {
    let record = pcode_operation_to_vba_trace_record(&PcodeRuntimeOperation {
        module: "Module1".to_string(),
        line: 4,
        procedure: Some("AutoOpen".to_string()),
        kind: PcodeRuntimeOperationKind::HostAction {
            text: "CreateThread(0, 0, 4096, 0, 0, 0)".to_string(),
        },
    });

    assert_eq!(record.winrt_calls.len(), 1);
    assert_eq!(record.winrt_calls[0].module, "kernel32");
    assert_eq!(record.winrt_calls[0].procedure, "CreateThread");
    assert_eq!(record.winrt_calls[0].rendered_return_value, "0x1");
}

#[test]
fn attaches_winrt_call_for_bare_thread_creation_with_symbolic_start() {
    let record = pcode_operation_to_vba_trace_record(&PcodeRuntimeOperation {
        module: "Module1".to_string(),
        line: 4,
        procedure: Some("AutoOpen".to_string()),
        kind: PcodeRuntimeOperationKind::HostAction {
            text: "CreateThread(0, 0, Hejiyj, 0, 0, 0)".to_string(),
        },
    });

    assert_eq!(record.winrt_calls.len(), 1);
    assert_eq!(record.winrt_calls[0].args[2], "lpStartAddress=Hejiyj");
    assert_eq!(record.winrt_calls[0].rendered_return_value, "0x1");
}

#[test]
fn pcode_winrt_calls_share_runtime_state_across_operations() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "VirtualAlloc(0, 32, 12288, 64)".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "WriteProcessMemory(-1, 4096, BYTES[2](50 51), 2, 0)".to_string(),
            },
        },
    ];

    let records = pcode_operations_to_vba_trace_records(&operations);

    assert_eq!(records.len(), 2);
    assert_eq!(records[0].winrt_calls[0].rendered_return_value, "0x1000");
    assert_eq!(records[1].winrt_calls.len(), 1);
    assert_eq!(records[1].winrt_calls[0].rendered_return_value, "TRUE");
}

#[test]
fn resolved_native_return_assignment_feeds_later_winrt_arguments() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::UnresolvedValue {
                name: "ptr".to_string(),
                expression: "VirtualAlloc(0, 32, 12288, 64)".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "VirtualAlloc(0, 32, 12288, 64)".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "CreateThread(0, 0, ptr, 0, 0, 0)".to_string(),
            },
        },
    ];

    let records = pcode_operations_to_vba_trace_records(&operations);

    assert_eq!(records.len(), 3);
    assert_eq!(records[0].status, TraceStatus::HostAction);
    assert_eq!(records[1].text, "ptr -> 4096");
    assert_eq!(records[2].winrt_calls[0].args[2], "lpStartAddress=0x1000");
}

#[test]
fn assigned_execute_excel4_macro_numeric_return_feeds_later_arguments() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::UnresolvedValue {
                name: "count".to_string(),
                expression: "ExecuteExcel4Macro(\"1+2\")".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "ExecuteExcel4Macro(\"1+2\")".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "CreateThread(0, 0, count, 0, 0, 0)".to_string(),
            },
        },
    ];

    let records = pcode_operations_to_vba_trace_records(&operations);

    assert_eq!(records[0].status, TraceStatus::HostAction);
    assert_eq!(records[1].text, "count -> 3");
    assert_eq!(records[2].winrt_calls[0].args[2], "lpStartAddress=0x3");
}

#[test]
fn assigned_execute_excel4_macro_string_return_feeds_later_actions() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::UnresolvedValue {
                name: "cmd".to_string(),
                expression: "ExecuteExcel4Macro(\"CHAR(65)&CHAR(66)\")".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "ExecuteExcel4Macro(\"CHAR(65)&CHAR(66)\")".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "Shell(cmd)".to_string(),
            },
        },
    ];

    let records = pcode_operations_to_vba_trace_records(&operations);

    assert_eq!(records[0].status, TraceStatus::HostAction);
    assert_eq!(records[1].text, "cmd -> \"AB\"");
    assert_eq!(records[2].text, "Shell(\"AB\")");
}

#[test]
fn scalar_state_feeds_simple_winrt_argument_expressions() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::SetScalar {
                name: "offset".to_string(),
                value: PcodeRuntimeScalar::Number(20.0),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::UnresolvedValue {
                name: "ptr".to_string(),
                expression: "VirtualAlloc(0, 64, 12288, 64)".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "VirtualAlloc(0, 64, 12288, 64)".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 3,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "RtlMoveMemory((ptr + offset), BYTES[2](41 42), 2)".to_string(),
            },
        },
    ];

    let records = pcode_operations_to_vba_trace_records(&operations);

    let copy = records
        .iter()
        .flat_map(|record| record.winrt_calls.iter())
        .find(|call| call.procedure == "RtlMoveMemory")
        .expect("RtlMoveMemory WINRT call");
    assert_eq!(copy.args[0], "Destination=0x1014");
    assert_eq!(copy.rendered_return_value, "void");
}

#[test]
fn byte_array_state_feeds_winrt_copy_arguments() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::UnresolvedValue {
                name: "ptr".to_string(),
                expression: "VirtualAlloc(0, 32, 4096, 64)".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::SetBytes {
                name: "payload".to_string(),
                bytes: vec![0x41, 0x42],
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "VirtualAlloc(0, 32, 4096, 64)".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 3,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "RtlMoveMemory(ptr, payload, 2)".to_string(),
            },
        },
    ];

    let records = pcode_operations_to_vba_trace_records(&operations);

    assert_eq!(records[0].text, "payload -> BYTES[2](41 42)");
    assert_eq!(records[2].text, "ptr -> 4096");
    assert_eq!(records[3].text, "RtlMoveMemory(4096, BYTES[2](41 42), 2)");
    let copy = records[3]
        .winrt_calls
        .iter()
        .find(|call| call.procedure == "RtlMoveMemory")
        .expect("RtlMoveMemory WINRT call");
    assert_eq!(copy.args[1], "Source=BYTES[2](41 42)");
}

#[test]
fn attaches_winrt_calls_for_bare_file_api_host_actions() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::UnresolvedValue {
                name: "ret".to_string(),
                expression: "GetTempPath(260, strTempPath)".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "GetTempPath(260, strTempPath)".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "GetTempFileName(Left(strTempPath, ret), \"bk_\", 0, strTempFileName)"
                    .to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::CallEvaluation {
                text: "Left(strTempPath, ret)".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 3,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "CreateFile(strTempFileName, 1073741824, 0, 0, 2, 0, 0)".to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 4,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "WriteFile(hFile, BYTES[1](41), 1, NumberofBytesWritten, 0)".to_string(),
            },
        },
    ];

    let records = pcode_operations_to_vba_trace_records(&operations);

    let temp_path = records
        .iter()
        .find(|record| {
            record
                .winrt_calls
                .first()
                .is_some_and(|call| call.procedure == "GetTempPath")
        })
        .expect("GetTempPath WINRT call");
    assert_eq!(temp_path.status, TraceStatus::HostAction);
    assert!(
        records
            .iter()
            .any(|record| record.text == "strTempPath -> \"C:\\\\Windows\\\\Temp\\\\\"")
    );
    assert!(records.iter().any(|record| record.text == "ret -> 16"));

    let temp_file = records
        .iter()
        .find(|record| {
            record
                .winrt_calls
                .first()
                .is_some_and(|call| call.procedure == "GetTempFileName")
        })
        .expect("GetTempFileName WINRT call");
    assert_eq!(
        temp_file.winrt_calls[0].args[0],
        "lpPathName=\"C:\\\\Windows\\\\Temp\\\\\""
    );
    assert!(records.iter().any(|record| {
        record.text == "strTempFileName -> \"C:\\\\Windows\\\\Temp\\\\bk_0000.tmp\""
    }));
    assert!(
        !records
            .iter()
            .any(|record| record.text == "Left(strTempPath, ret)")
    );
    assert!(records.iter().any(|record| {
        record
            .winrt_calls
            .first()
            .is_some_and(|call| call.rendered_return_value == "0x1")
    }));
    assert!(records.iter().any(|record| {
        record.winrt_calls.first().is_some_and(|call| {
            call.procedure == "WriteFile" && call.rendered_return_value == "TRUE"
        })
    }));
}

#[test]
fn rendered_host_actions_keep_quoted_literals_in_trace_form() {
    let operations = vec![PcodeRuntimeOperation {
        module: "Module1".to_string(),
        line: 1,
        procedure: Some("AutoOpen".to_string()),
        kind: PcodeRuntimeOperationKind::HostAction {
            text: "Shell(\"regedit /s c:\\\\nec.reg\", vbHide)".to_string(),
        },
    }];

    let records = pcode_operations_to_vba_trace_records(&operations);

    assert_eq!(
        records[0].text,
        "Shell(\"regedit /s c:\\\\nec.reg\", vbHide)"
    );
}

#[test]
fn rendered_host_actions_expand_known_percent_environment_variables() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::SetString {
                name: "cmd".to_string(),
                value: "cmd /c copy %TMP%\\oup.dat %LOCALAPPDATA%\\Microsoft\\Office\\oup.vbs"
                    .to_string(),
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "Shell(cmd, vbHide)".to_string(),
            },
        },
    ];

    let records = pcode_operations_to_vba_trace_records(&operations);

    assert_eq!(
        records[1].text,
        "Shell(\"cmd /c copy C:\\\\Users\\\\Public\\\\Temp\\\\oup.dat C:\\\\Users\\\\Public\\\\AppData\\\\Local\\\\Microsoft\\\\Office\\\\oup.vbs\", vbHide)"
    );
}

#[test]
fn rendered_host_actions_expand_known_percent_environment_variables_in_literals() {
    let operations = vec![PcodeRuntimeOperation {
        module: "Module1".to_string(),
        line: 1,
        procedure: Some("AutoOpen".to_string()),
        kind: PcodeRuntimeOperationKind::HostAction {
            text: "Shell(\"%COMSPEC% /c %UNKNOWN%\", vbHide)".to_string(),
        },
    }];

    let records = pcode_operations_to_vba_trace_records(&operations);

    assert_eq!(
        records[0].text,
        "Shell(\"C:\\\\Windows\\\\System32\\\\cmd.exe /c %UNKNOWN%\", vbHide)"
    );
}

#[test]
fn forwards_rendered_bytes_arguments_through_shared_host_action_bridge() {
    let operations = vec![
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 1,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::SetBytes {
                name: "payload".to_string(),
                bytes: vec![0x41, 0x42, 0xff],
            },
        },
        PcodeRuntimeOperation {
            module: "Module1".to_string(),
            line: 2,
            procedure: Some("AutoOpen".to_string()),
            kind: PcodeRuntimeOperationKind::HostAction {
                text: "RtlMoveMemory(4096, payload, 3)".to_string(),
            },
        },
    ];

    let records = pcode_operations_to_vba_trace_records(&operations);

    assert_eq!(
        records[1].text,
        "RtlMoveMemory(4096, BYTES[3](41 42 FF), 3)"
    );
    assert_eq!(records[1].winrt_calls.len(), 1);
    assert_eq!(
        records[1].winrt_calls[0].args[1],
        "Source=BYTES[3](41 42 FF)"
    );
}

#[test]
fn maps_unresolved_pcode_values_to_shared_trace_status() {
    let record = pcode_operation_to_vba_trace_record(&PcodeRuntimeOperation {
        module: "Module1".to_string(),
        line: 5,
        procedure: Some("AutoOpen".to_string()),
        kind: PcodeRuntimeOperationKind::UnresolvedValue {
            name: "payload".to_string(),
            expression: "Helper()".to_string(),
        },
    });

    assert_eq!(record.status, TraceStatus::UnresolvedValue);
    assert_eq!(record.text, "payload <- Helper(); using symbolic name");
    assert!(record.winrt_calls.is_empty());
}
