use super::*;
use crate::value_state::set_pcode_string_state;

#[test]
fn pcode_preview_renders_createobject_identity_for_member_actions() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "CreateObject")
        .with_identifier(0x0202, "obj");
    let create_object = PcodeLiftedExpr::Call {
        id: 0x0200,
        args: vec![PcodeLiftedExpr::String {
            text: "ADODB.Stream".to_string(),
        }],
    };
    let mut object_states = BTreeMap::new();
    object_states.insert(
        0x0202,
        pcode_create_object_prog_id(&create_object, &BTreeMap::new(), &BTreeMap::new(), &names)
            .expect("expected literal CreateObject ProgID"),
    );

    assert_eq!(
        render_pcode_preview_targeted_member(
            "SaveToFile",
            &PcodeLiftedExpr::Id { id: 0x0202 },
            &[
                PcodeLiftedExpr::String {
                    text: "C:\\out.bin".to_string(),
                },
                PcodeLiftedExpr::Integer { value: 2 },
            ],
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &object_states,
            &BTreeMap::new(),
            &names,
        ),
        "obj[ADODB.Stream].SaveToFile(\"C:\\\\out.bin\", 2)"
    );
}

#[test]
fn pcode_runtime_uses_alternate_project_identifier_for_createobject() {
    let mut identifiers = vec![String::new(); 0x14];
    identifiers[0x0f] = "XML".to_string();
    identifiers[0x13] = "CreateObject".to_string();
    let names = PcodeNameMap::from_project_identifiers(&identifiers, Some(7), false);
    assert_eq!(names.identifier(0x0226), Some("XML"));
    assert!(
        names.project_identifier_bias_alternate_matches(0x0226, |candidate| {
            candidate.eq_ignore_ascii_case("CreateObject")
        })
    );

    let wrapper = PcodeLiftedExpr::Call {
        id: 0x0226,
        args: vec![PcodeLiftedExpr::String {
            text: "Scripting.FileSystemObject".to_string(),
        }],
    };
    assert_eq!(
        pcode_create_object_prog_id(&wrapper, &BTreeMap::new(), &BTreeMap::new(), &names,),
        Some("Scripting.FileSystemObject".to_string())
    );

    let unknown_wrapper = PcodeLiftedExpr::Call {
        id: 0x0226,
        args: vec![PcodeLiftedExpr::String {
            text: "Malware.PrivateHelper".to_string(),
        }],
    };
    assert_eq!(
        pcode_create_object_prog_id(&unknown_wrapper, &BTreeMap::new(), &BTreeMap::new(), &names,),
        None
    );

    let helper_names = PcodeNameMap::new().with_identifier(0x0200, "XML");
    let helper = PcodeLiftedExpr::Call {
        id: 0x0200,
        args: vec![PcodeLiftedExpr::String {
            text: "Scripting.FileSystemObject".to_string(),
        }],
    };
    assert_eq!(
        pcode_create_object_prog_id(&helper, &BTreeMap::new(), &BTreeMap::new(), &helper_names,),
        None
    );
}

#[test]
fn pcode_runtime_uses_alternate_project_identifier_for_member_methods() {
    let mut identifiers = vec![String::new(); 0x20];
    identifiers[0x11] = "Str".to_string();
    identifiers[0x15] = "CreateTextFile".to_string();
    identifiers[0x1b] = "objConfig".to_string();
    identifiers[0x1f] = "Create".to_string();
    let names = PcodeNameMap::from_project_identifiers(&identifiers, Some(7), false);

    assert_eq!(
        pcode_normalize_object_returning_member(
            "Scripting.FileSystemObject",
            0x022a,
            "Str",
            &[PcodeLiftedExpr::String {
                text: "C:\\out.txt".to_string(),
            }],
            &names,
        ),
        Some("CreateTextFile".to_string())
    );
    assert_eq!(
        pcode_normalize_object_returning_member(
            "Scripting.FileSystemObject",
            0x022a,
            "Str",
            &[],
            &names,
        ),
        None
    );
    assert_eq!(
        pcode_normalize_object_returning_member(
            "Scripting.FileSystemObject",
            0x0200,
            "Str",
            &[PcodeLiftedExpr::String {
                text: "C:\\out.txt".to_string(),
            }],
            &names,
        ),
        None
    );

    assert_eq!(
        normalize_pcode_targeted_member_for_rendering(
            "objStartup[WMI.Win32_Process]",
            0x023e,
            "objConfig",
            &[
                PcodeLiftedExpr::String {
                    text: "cmd".to_string(),
                },
                PcodeLiftedExpr::Null,
                PcodeLiftedExpr::Id { id: 0x0300 },
                PcodeLiftedExpr::Id { id: 0x0302 },
            ],
            &names,
        ),
        Cow::Borrowed("Create")
    );
    assert_eq!(
        normalize_pcode_targeted_member_for_rendering(
            "objStartup[WMI.Win32_Process]",
            0x0200,
            "objConfig",
            &[
                PcodeLiftedExpr::String {
                    text: "cmd".to_string(),
                },
                PcodeLiftedExpr::Null,
                PcodeLiftedExpr::Id { id: 0x0300 },
                PcodeLiftedExpr::Id { id: 0x0302 },
            ],
            &names,
        ),
        Cow::Borrowed("objConfig")
    );
}

#[test]
fn pcode_runtime_tracks_getobject_as_external_com_object() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "GetObject")
        .with_identifier(0x0202, "obj");
    let get_object = PcodeLiftedExpr::Call {
        id: 0x0200,
        args: vec![PcodeLiftedExpr::String {
            text: "winmgmts:".to_string(),
        }],
    };
    assert_eq!(
        pcode_get_object_source(
            &get_object,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        Some("GetObject(\"winmgmts:\")".to_string())
    );

    let mut object_states = BTreeMap::new();
    object_states.insert(0x0202, "External.COM.Object".to_string());
    let rendered = render_pcode_preview_targeted_member(
        "Run!",
        &PcodeLiftedExpr::Id { id: 0x0202 },
        &[PcodeLiftedExpr::String {
            text: "calc".to_string(),
        }],
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &object_states,
        &BTreeMap::new(),
        &names,
    );
    assert_eq!(rendered, "obj[External.COM.Object].Run!(\"calc\")");
    assert!(matches!(
        pcode_call_operation("Run!", 1, rendered),
        PcodeRuntimeOperationKind::HostAction { .. }
    ));
    assert!(matches!(
        pcode_call_operation("Run!", 1, "Run!(\"calc\")".to_string()),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));

    let inline_get_object = render_pcode_preview_targeted_member(
        "ExecQuery",
        &PcodeLiftedExpr::Call {
            id: 0x0200,
            args: vec![PcodeLiftedExpr::String {
                text: "winmgmts:{impersonationLevel=impersonate}".to_string(),
            }],
        },
        &[PcodeLiftedExpr::String {
            text: "Select * from Win32_PingStatus".to_string(),
        }],
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &names,
    );
    assert_eq!(
        inline_get_object,
        "GetObject(\"winmgmts:{impersonationLevel=impersonate}\").ExecQuery(\"Select * from Win32_PingStatus\")"
    );
    assert_eq!(
        render_pcode_native_assignment_call(
            "ExecQuery",
            &PcodeLiftedExpr::TargetedMemberCall {
                id: 0x0204,
                target: Box::new(PcodeLiftedExpr::Call {
                    id: 0x0200,
                    args: vec![PcodeLiftedExpr::String {
                        text: "winmgmts:{impersonationLevel=impersonate}".to_string(),
                    }],
                }),
                args: vec![PcodeLiftedExpr::String {
                    text: "Select * from Win32_PingStatus".to_string(),
                }],
            },
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        inline_get_object
    );

    let mut string_states = BTreeMap::new();
    set_pcode_string_state(
        &mut string_states,
        0x0300,
        "location.microsoft.com".to_string(),
        243,
    );
    let concatenated_query = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Concat,
        left: Box::new(PcodeLiftedExpr::Binary {
            op: PcodeBinaryOp::Concat,
            left: Box::new(PcodeLiftedExpr::String {
                text: "Select * from Win32_PingStatus Where Address = '".to_string(),
            }),
            right: Box::new(PcodeLiftedExpr::Id { id: 0x0300 }),
        }),
        right: Box::new(PcodeLiftedExpr::String {
            text: "'".to_string(),
        }),
    };
    let inline_get_object_query = render_pcode_preview_targeted_member(
        "ExecQuery",
        &PcodeLiftedExpr::Call {
            id: 0x0200,
            args: vec![PcodeLiftedExpr::String {
                text: "winmgmts:{impersonationLevel=impersonate}".to_string(),
            }],
        },
        &[concatenated_query.clone()],
        &string_states,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &names,
    );
    assert_eq!(
        inline_get_object_query,
        "GetObject(\"winmgmts:{impersonationLevel=impersonate}\").ExecQuery(\"Select * from Win32_PingStatus Where Address = \\'location.microsoft.com\\'\")"
    );
    assert_eq!(
        render_pcode_native_assignment_call(
            "ExecQuery",
            &PcodeLiftedExpr::TargetedMemberCall {
                id: 0x0204,
                target: Box::new(PcodeLiftedExpr::Call {
                    id: 0x0200,
                    args: vec![PcodeLiftedExpr::String {
                        text: "winmgmts:{impersonationLevel=impersonate}".to_string(),
                    }],
                }),
                args: vec![concatenated_query],
            },
            &string_states,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "GetObject(\"winmgmts:{impersonationLevel=impersonate}\").ExecQuery(\"Select * from Win32_PingStatus Where Address = \\'location.microsoft.com\\'\")"
    );
}

#[test]
fn pcode_host_object_binding_keeps_store_kind_and_scalar_terminals_separate() {
    assert!(!pcode_assignment_allows_object_state(
        PcodeAssignmentKind::St
    ));
    assert!(pcode_assignment_allows_object_state(
        PcodeAssignmentKind::Set
    ));
    assert!(pcode_assignment_allows_object_state(
        PcodeAssignmentKind::SetOrSt
    ));

    assert_eq!(
        pcode_known_host_object_expr_type("activedocument.vbproject.vbcomponents(1).codemodule"),
        Some("VBE.CodeModule")
    );
    assert_eq!(
        pcode_known_host_object_expr_type("activesheet.cells.find(\"x\")"),
        Some("Excel.Range")
    );
    assert_eq!(
        pcode_known_host_object_expr_type("range(\"a1\").value"),
        None
    );
    assert_eq!(
        pcode_known_host_object_expr_type("worksheets(\"sheet1\").range(\"a1\").text"),
        None
    );
    assert_eq!(
        pcode_known_host_object_expr_type("application.match(value, range(\"a:a\"), 0)"),
        None
    );
}

#[test]
fn pcode_declared_object_types_seed_receiver_state_without_local_guessing() {
    assert_eq!(
        pcode_module_me_object_type("ThisDocument"),
        Some("Word.Document")
    );
    assert_eq!(
        pcode_module_me_object_type("ThisWorkbook"),
        Some("Excel.Workbook")
    );
    assert_eq!(pcode_module_me_object_type("UserForm1"), None);

    assert_eq!(
        pcode_declared_host_object_type("Workbook"),
        Some("Excel.Workbook")
    );
    assert_eq!(
        pcode_declared_host_object_type("VBIDE.VBProject"),
        Some("VBE.VBProject")
    );
    assert_eq!(pcode_declared_host_object_type("String"), None);
    assert_eq!(pcode_declared_host_object_type("Object"), None);

    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "wb")
        .with_identifier(0x0202, "text")
        .with_member(0x0300, "VBProject")
        .with_member(0x0302, "References")
        .with_member(0x0304, "AddFromGuid")
        .with_member(0x0306, "Delete");
    let context = PcodeProcedureContext {
        name: "xx_workbookOpen",
        kind: "sub",
        parameters: vec![
            PcodeProcedureParameter {
                name: "wb",
                typ: Some("Workbook"),
            },
            PcodeProcedureParameter {
                name: "text",
                typ: Some("String"),
            },
        ],
    };
    let mut object_states = BTreeMap::new();
    seed_pcode_declared_parameter_object_states(&context, &names, &mut object_states);
    assert_eq!(
        object_states.get(&0x0200).map(String::as_str),
        Some("Excel.Workbook")
    );
    assert!(!object_states.contains_key(&0x0202));

    object_states.insert(0xffff, "Word.Document".to_string());
    let me_close = render_pcode_preview_targeted_member(
        "Close",
        &PcodeLiftedExpr::Id { id: 0xffff },
        &[],
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &object_states,
        &BTreeMap::new(),
        &names,
    );
    assert_eq!(me_close, "Me[Word.Document].Close");
    assert!(matches!(
        pcode_call_operation("Close", 0, me_close),
        PcodeRuntimeOperationKind::HostAction { .. }
    ));
    object_states.remove(&0xffff);
    let untyped_me_close = render_pcode_preview_targeted_member(
        "Close",
        &PcodeLiftedExpr::Id { id: 0xffff },
        &[],
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &object_states,
        &BTreeMap::new(),
        &names,
    );
    assert_eq!(untyped_me_close, "Me.Close");
    assert!(matches!(
        pcode_call_operation("Close", 0, untyped_me_close),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));

    let action = render_pcode_preview_targeted_member(
        "AddFromGuid",
        &PcodeLiftedExpr::MemberAccess {
            id: 0x0302,
            target: Box::new(PcodeLiftedExpr::MemberAccess {
                id: 0x0300,
                target: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
            }),
        },
        &[PcodeLiftedExpr::String {
            text: "{0002E157-0000-0000-C000-000000000046}".to_string(),
        }],
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &object_states,
        &BTreeMap::new(),
        &names,
    );
    assert_eq!(
        action,
        "wb[Excel.Workbook].VBProject.References.AddFromGuid(\"{0002E157-0000-0000-C000-000000000046}\")"
    );
    assert!(matches!(
        pcode_call_operation("AddFromGuid", 1, action),
        PcodeRuntimeOperationKind::HostAction { .. }
    ));

    let local_call = render_pcode_preview_targeted_member(
        "Delete",
        &PcodeLiftedExpr::Id { id: 0x0202 },
        &[],
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &object_states,
        &BTreeMap::new(),
        &names,
    );
    assert!(matches!(
        pcode_call_operation("Delete", 0, local_call),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));
}

#[test]
fn pcode_runtime_tracks_wmi_moniker_objects_and_process_create() {
    let unresolved_get_wmi = PcodeLiftedExpr::Call {
        id: 0x4444,
        args: vec![PcodeLiftedExpr::String {
            text: "WinMgmts:".to_string(),
        }],
    };
    assert_eq!(
        pcode_wmi_moniker_object_call(
            &unresolved_get_wmi,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &PcodeNameMap::new(),
        ),
        Some((
            "WMI.Service".to_string(),
            "GetObject(\"WinMgmts:\")".to_string()
        ))
    );

    let targeted_wmi_arg = PcodeLiftedExpr::TargetedMemberCall {
        id: 0x4444,
        target: Box::new(PcodeLiftedExpr::Id { id: 0x0202 }),
        args: vec![PcodeLiftedExpr::String {
            text: "WinMgmts:".to_string(),
        }],
    };
    assert_eq!(
        pcode_wmi_moniker_object_call(
            &targeted_wmi_arg,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &PcodeNameMap::new(),
        ),
        None
    );

    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "CreateTextFile")
        .with_identifier(0x0202, "objStartup")
        .with_identifier(0x0204, "cmd")
        .with_identifier(0x0206, "HIDDEN_WINDOW")
        .with_identifier(0x0208, "SpawnInstance_")
        .with_member(0x0210, "Get")
        .with_member(0x0212, "objConfig")
        .with_project_identifier_bias_alternate(0x0212, "Create");
    let get_wmi_process = PcodeLiftedExpr::Call {
        id: 0x0200,
        args: vec![PcodeLiftedExpr::String {
            text: "winmgmts:\\\\.\\root\\cimv2:Win32_Process".to_string(),
        }],
    };
    assert_eq!(
        pcode_wmi_moniker_object_call(
            &get_wmi_process,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        Some((
            "WMI.Win32_Process".to_string(),
            "GetObject(\"winmgmts:\\\\\\\\.\\\\root\\\\cimv2:Win32_Process\")".to_string()
        ))
    );

    let mut object_states = BTreeMap::new();
    object_states.insert(0x0202, "WMI.Win32_Process".to_string());
    let create = PcodeLiftedExpr::TargetedMemberCall {
        id: 0x0212,
        target: Box::new(PcodeLiftedExpr::Id { id: 0x0202 }),
        args: vec![
            PcodeLiftedExpr::Id { id: 0x0204 },
            PcodeLiftedExpr::Null,
            PcodeLiftedExpr::Id { id: 0x0206 },
            PcodeLiftedExpr::Id { id: 0x0208 },
        ],
    };
    let rendered = render_pcode_preview_expr(
        &create,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &names,
    );
    assert_eq!(
        rendered,
        "objStartup.objConfig(cmd, null, HIDDEN_WINDOW, SpawnInstance_)"
    );
    let rendered = render_pcode_preview_targeted_member_with_with_target(
        "objConfig",
        0x0212,
        match &create {
            PcodeLiftedExpr::TargetedMemberCall { target, .. } => target,
            _ => unreachable!(),
        },
        None,
        match &create {
            PcodeLiftedExpr::TargetedMemberCall { args, .. } => args,
            _ => unreachable!(),
        },
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &object_states,
        &BTreeMap::new(),
        &names,
    );
    assert_eq!(
        rendered,
        "objStartup[WMI.Win32_Process].Create(cmd, Null, HIDDEN_WINDOW, SpawnInstance_)"
    );
    assert!(matches!(
        pcode_call_operation("objConfig", 4, rendered),
        PcodeRuntimeOperationKind::HostAction { .. }
    ));

    object_states.insert(0x0202, "Custom.ProjectObject".to_string());
    let rendered = render_pcode_preview_targeted_member_with_with_target(
        "objConfig",
        0x0212,
        match &create {
            PcodeLiftedExpr::TargetedMemberCall { target, .. } => target,
            _ => unreachable!(),
        },
        None,
        match &create {
            PcodeLiftedExpr::TargetedMemberCall { args, .. } => args,
            _ => unreachable!(),
        },
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &object_states,
        &BTreeMap::new(),
        &names,
    );
    assert_eq!(
        rendered,
        "objStartup[Custom.ProjectObject].objConfig(cmd, Null, HIDDEN_WINDOW, SpawnInstance_)"
    );
    assert!(matches!(
        pcode_call_operation("objConfig", 4, rendered),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));

    let rendered = render_pcode_preview_targeted_member(
        "Write",
        &PcodeLiftedExpr::Id { id: 0x0202 },
        &[PcodeLiftedExpr::String {
            text: "payload".to_string(),
        }],
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::from([(0x0202, "Scripting.TextStream".to_string())]),
        &BTreeMap::new(),
        &PcodeNameMap::new().with_identifier(0x0202, "FileText"),
    );
    assert_eq!(
        rendered,
        "FileText[Scripting.TextStream].Write(\"payload\")"
    );
}

#[test]
fn pcode_runtime_tracks_wmi_get_returned_classes() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "svc")
        .with_member(0x0202, "Get");
    let mut object_states = BTreeMap::new();
    object_states.insert(0x0200, "WMI.Service".to_string());
    let get_class = PcodeLiftedExpr::TargetedMemberCall {
        id: 0x0202,
        target: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
        args: vec![PcodeLiftedExpr::String {
            text: "Win32_ProcessStartup".to_string(),
        }],
    };

    assert_eq!(
        pcode_object_returning_member_call(
            &get_class,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &object_states,
            &BTreeMap::new(),
            &names,
        ),
        Some((
            "WMI.Win32_ProcessStartup".to_string(),
            "svc[WMI.Service].Get(\"Win32_ProcessStartup\")".to_string()
        ))
    );
}

#[test]
fn pcode_runtime_tracks_known_object_returning_member_calls() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "Fso")
        .with_member(0x0202, "OpenTextFile");
    let mut object_states = BTreeMap::new();
    object_states.insert(0x0200, "scRiPTinG.fiLEsysTeMoBjEcT".to_string());
    let expr = PcodeLiftedExpr::TargetedMemberCall {
        id: 0x0202,
        target: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
        args: vec![
            PcodeLiftedExpr::String {
                text: "C:\\data.txt".to_string(),
            },
            PcodeLiftedExpr::Integer { value: 1 },
            PcodeLiftedExpr::Boolean { value: false },
            PcodeLiftedExpr::Integer { value: -1 },
        ],
    };

    assert_eq!(
        pcode_object_returning_member_call(
            &expr,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &object_states,
            &BTreeMap::new(),
            &names,
        ),
        Some((
            "Scripting.TextStream".to_string(),
            "Fso[scRiPTinG.fiLEsysTeMoBjEcT].OpenTextFile(\"C:\\\\data.txt\", 1, false, -1)"
                .to_string()
        ))
    );

    let str_member_names = PcodeNameMap::new()
        .with_identifier(0x0200, "Persist")
        .with_member(0x0202, "Str")
        .with_project_identifier_bias_alternate(0x0202, "CreateTextFile");
    let str_expr = PcodeLiftedExpr::TargetedMemberCall {
        id: 0x0202,
        target: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
        args: vec![
            PcodeLiftedExpr::String {
                text: "C:\\Users\\Public\\UL.ps1".to_string(),
            },
            PcodeLiftedExpr::Boolean { value: true },
            PcodeLiftedExpr::Boolean { value: true },
        ],
    };
    assert_eq!(
            pcode_object_returning_member_call(
                &str_expr,
                &BTreeMap::new(),
                &BTreeMap::new(),
                &BTreeMap::new(),
                &object_states,
                &BTreeMap::new(),
                &str_member_names,
            ),
            Some((
                "Scripting.TextStream".to_string(),
                "Persist[scRiPTinG.fiLEsysTeMoBjEcT].CreateTextFile(\"C:\\\\Users\\\\Public\\\\UL.ps1\", true, true)".to_string()
            ))
        );

    let operation = PcodeRuntimeOperation {
        module: "M".to_string(),
        line: 1,
        procedure: None,
        kind: PcodeRuntimeOperationKind::SetObjectFromCall {
            name: "FileText".to_string(),
            object_type: "Scripting.TextStream".to_string(),
            source: "Fso[Scripting.FileSystemObject].OpenTextFile(path, 1)".to_string(),
        },
    };
    assert_eq!(
        operation.trace_record().text,
        "FileText[Scripting.TextStream] -> Fso[Scripting.FileSystemObject].OpenTextFile(path, 1)"
    );
}

#[test]
fn pcode_runtime_tracks_outlook_mail_item_createitem_constant() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0200, "objOL")
        .with_identifier(0x0202, "olMailItem")
        .with_member(0x0204, "CreateItem");
    let mut object_states = BTreeMap::new();
    object_states.insert(0x0200, "Outlook.Application".to_string());
    let expr = PcodeLiftedExpr::TargetedMemberCall {
        id: 0x0204,
        target: Box::new(PcodeLiftedExpr::Id { id: 0x0200 }),
        args: vec![PcodeLiftedExpr::Id { id: 0x0202 }],
    };

    assert_eq!(
        pcode_object_returning_member_call(
            &expr,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &object_states,
            &BTreeMap::new(),
            &names,
        ),
        Some((
            "Outlook.MailItem".to_string(),
            "objOL[Outlook.Application].CreateItem(olMailItem)".to_string()
        ))
    );
}

#[test]
fn pcode_runtime_uses_active_with_receiver_for_member_targets() {
    let names = PcodeNameMap::new()
        .with_member(0x0200, "Attachments")
        .with_member(0x0202, "Add")
        .with_identifier(0x0300, "Attachment");
    let rendered = render_pcode_preview_targeted_member_with_with_target(
        "Add",
        0x0202,
        &PcodeLiftedExpr::WithMember { id: 0x0200 },
        Some("itmNewMail[Outlook.MailItem]"),
        &[PcodeLiftedExpr::Id { id: 0x0300 }],
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &names,
    );

    assert_eq!(
        rendered,
        "itmNewMail[Outlook.MailItem].Attachments.Add(Attachment)"
    );
    assert!(matches!(
        pcode_call_operation("Add", 1, rendered),
        PcodeRuntimeOperationKind::HostAction { .. }
    ));
    assert!(matches!(
        pcode_call_operation("Add", 1, "Attachments.Add(Attachment)".to_string()),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));
}

#[test]
fn pcode_classifies_receiver_qualified_adodb_stream_writes_as_host_actions() {
    assert!(matches!(
        pcode_call_operation(
            "WriteText",
            2,
            "obj[ADODB.Stream].WriteText(\"payload\", 1)".to_string()
        ),
        PcodeRuntimeOperationKind::HostAction { .. }
    ));
    assert!(matches!(
        pcode_call_operation("WriteText", 2, "WriteText(\"payload\", 1)".to_string()),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));
}

#[test]
fn pcode_classifies_receiver_qualified_office_mutations_as_host_actions() {
    for (callee, arg_count, text) in [
        (
            "RunAutoMacros",
            1,
            "Workbooks.Add(Template: \"Bolla\").RunAutoMacros(<omitted>)",
        ),
        (
            "AutoFilter",
            2,
            "Selection.AutoFilter(Field: 24, Criteria1: \"S\")",
        ),
        (
            "AdvancedFilter",
            4,
            "wsOrigine[Excel.Worksheet].Columns(\"A:AZ\").AdvancedFilter(<omitted>, <omitted>, <omitted>, <omitted>)",
        ),
        ("Solid", 0, "ShapeRange.Fill.Solid"),
        ("ZOrder", 1, "ShapeRange.ZOrder(msoBringToFront)"),
        (
            "FollowHyperlink",
            1,
            "ActiveWorkbook.FollowHyperlink(Address: \"https://example.test/\")",
        ),
        ("ScreenRefresh", 0, "Application.ScreenRefresh"),
        (
            "GetOpenFilename",
            4,
            "Application.GetOpenFilename(\"*.xls\", 1, \"Open\", \"Open\")",
        ),
        (
            "GetSaveAsFilename",
            2,
            "Application.GetSaveAsFilename(InitialFilename: \"out.xls\", FileFilter: \"*.xls\")",
        ),
        ("Collapse", 0, "Selection.Collapse"),
        ("WholeStory", 0, "Selection.WholeStory"),
        (
            "Goto",
            3,
            "Selection.Goto(What: wdGoToPage, Which: wdGoToRelative, Count: 9)",
        ),
        ("DoVerb", 1, "objOLE[Word.OLEFormat].DoVerb(200)"),
        (
            "AddItem",
            1,
            "Me[MSForms.UserForm].ComboBox_Tipo_Ante.AddItem(\"door\")",
        ),
        ("Hide", 0, "Me[MSForms.UserForm].Hide"),
        (
            "OpenNoRepairDialog",
            3,
            "Documents.OpenNoRepairDialog(FileName: \"stage.docm\", PasswordDocument: \"p\", Visible: false)",
        ),
        ("SetFocus", 0, "Me[MSForms.UserForm].Box_Altezza.SetFocus"),
        (
            "SaveAs",
            2,
            "ACADApp.Documents(X).SaveAs((ACADApp.Path & \"\\\\Template\\\\acad.dwt\"), acR15_Template)",
        ),
        ("Save", 0, "ACADApp.Documents(X).Save"),
        ("Quit", 0, "Application.Quit"),
        ("Copy", 0, "Selection.Copy"),
        ("Delete", 0, "Toolbars(SheetBar).Delete"),
        (
            "Activate",
            0,
            "Cells.Find(What: myData, After: ActiveCell, LookIn: xlFormulas).Activate",
        ),
        ("Open", 0, "obj[ADODB.Stream].Open"),
    ] {
        assert!(
            matches!(
                pcode_call_operation(callee, arg_count, text.to_string()),
                PcodeRuntimeOperationKind::HostAction { .. }
            ),
            "expected host action for {text}"
        );
    }

    assert!(matches!(
        pcode_call_operation("SetFocus", 0, "SetFocus".to_string()),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));
    assert!(matches!(
        pcode_call_operation("AddItem", 1, "AddItem(\"door\")".to_string()),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));
    assert!(matches!(
        pcode_call_operation("Collapse", 0, "Collapse".to_string()),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));
    assert!(matches!(
        pcode_call_operation("Delete", 0, "localObj.Delete".to_string()),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));
    assert!(matches!(
        pcode_call_operation("Open", 1, "helper.Open(\"x\")".to_string()),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));
    assert!(matches!(
        pcode_call_operation("Quit", 0, "Application.Quit".to_string()),
        PcodeRuntimeOperationKind::HostAction { .. }
    ));
    assert!(matches!(
        pcode_call_operation("Activate", 0, "Sheets(Content1).Activate".to_string()),
        PcodeRuntimeOperationKind::HostAction { .. }
    ));
    assert!(matches!(
        pcode_call_operation(
            "Delete",
            0,
            "ActiveWindow.SelectedSheets.Delete".to_string()
        ),
        PcodeRuntimeOperationKind::HostAction { .. }
    ));
    assert!(matches!(
        pcode_call_operation(
            "Delete",
            0,
            "ActiveSheet.LockSheet(\"LG\").Delete".to_string()
        ),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));
    assert!(matches!(
        pcode_call_operation(
            "Add",
            2,
            "Sheets(MergeCells).ThisScen.Add(ScenNo, TIndex)".to_string()
        ),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));
}

#[test]
fn pcode_classifies_inline_com_receiver_calls_as_host_actions() {
    for (callee, arg_count, text) in [
        (
            "InstancesOf",
            1,
            "GetObject(\"WinMgmts:\").InstancesOf(\"Win32_Process\")",
        ),
        (
            "Wait",
            1,
            "CreateObject(\"Excel.Application\").Wait(((Now + TimeValue(\"00:00:01\"))))",
        ),
    ] {
        assert!(
            matches!(
                pcode_call_operation(callee, arg_count, text.to_string()),
                PcodeRuntimeOperationKind::HostAction { .. }
            ),
            "expected host action for {text}"
        );
    }
    assert!(matches!(
        pcode_call_operation(
            "Split",
            2,
            "Split(CreateObject(\"Excel.Application\"), \".\")".to_string()
        ),
        PcodeRuntimeOperationKind::CallEvaluation { .. }
    ));
}
