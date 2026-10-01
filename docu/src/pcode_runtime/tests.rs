use vba_macro::TraceStatus;
use vba_pcode::{PcodeRuntimeOperation, PcodeRuntimeOperationKind, PcodeRuntimeScalar};

use super::{
    pcode_operation_to_vba_trace_record, pcode_operations_to_standalone_trace_text,
    pcode_operations_to_vba_trace_records,
};

#[test]
fn unified_trace_keeps_decode_warnings_without_a_matching_entrypoint() {
    use super::{PcodeProjectTraceOptions, push_vba_pcode_project_trace};
    use crate::inline_xlm::InlineXlmEvaluator;
    use crate::pcode_bridge::tests::module_with_unknown_pcode;
    use crate::runtime::DocumentRuntime;
    use crate::trace_model::{Trace, TraceStatus as DocTraceStatus};
    use docu_core::vba::VbaProject;

    let project = VbaProject {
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
        modules: vec![module_with_unknown_pcode()],
    };
    let runtime = DocumentRuntime::from_bytes("example", b"example").unwrap();
    for strict in [false, true] {
        let mut trace = Trace::document();
        let result = push_vba_pcode_project_trace(
            &mut trace,
            &project,
            0,
            "DOC:embedded/example",
            &runtime,
            &mut InlineXlmEvaluator::new(),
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
