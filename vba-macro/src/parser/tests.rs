use crate::ast::{
    DeclarationKind, DeclareKind, FileAccessMode, FileLockMode, FileOpenMode, FileStatementKind,
    ParameterMode, SimpleStatementKind,
};

use super::*;

#[test]
fn parses_attributes_options_and_procedures() {
    let module = parse_module(
        "Attribute VB_Name = \"Module1\"\nOption Explicit\nPublic Function AutoOpen(ByVal x As String) As Long\nMsgBox \"x\"\nEnd Function\n",
        &ParseOptions::default(),
    );
    assert_eq!(module.diagnostics, Vec::new());
    assert!(matches!(module.items[0], ModuleItem::Attribute { .. }));
    assert!(matches!(module.items[1], ModuleItem::Option { .. }));
    let ModuleItem::Procedure { procedure } = &module.items[2] else {
        panic!("expected procedure");
    };
    assert_eq!(procedure.name, "AutoOpen");
    assert_eq!(procedure.kind, ProcedureKind::Function);
    assert_eq!(procedure.visibility, Visibility::Public);
    assert!(!procedure.is_static);
    assert_eq!(procedure.return_type.as_deref(), Some("Long"));
    assert_eq!(procedure.parameters[0].name, "x");
    assert_eq!(procedure.parameters[0].mode, Some(ParameterMode::ByVal));
    assert_eq!(procedure.body.len(), 1);
}

#[test]
fn parses_nested_control_blocks() {
    let module = parse_module(
        "Sub A()\nIf x Then\nFor i = 1 To 3\nCall B(i)\nNext i\nElse\nGoTo done\nEnd If\ndone:\nEnd Sub\n",
        &ParseOptions::default(),
    );
    let ModuleItem::Procedure { procedure } = &module.items[0] else {
        panic!("expected procedure");
    };
    assert_eq!(procedure.body.len(), 2);
    let StatementKind::IfBlock {
        condition,
        then_branch,
        else_branch,
        ..
    } = &procedure.body[0].kind
    else {
        panic!("expected if block");
    };
    assert_eq!(condition.source, "x");
    assert!(matches!(
        then_branch[0].kind,
        StatementKind::ForBlock { .. }
    ));
    assert!(matches!(else_branch[0].kind, StatementKind::GoTo { .. }));
    assert!(matches!(
        procedure.body[1].kind,
        StatementKind::Label { .. }
    ));
}

#[test]
fn parses_collection_typeof_and_new_assignment() {
    let module = parse_module(
        "Sub A()\nDim collectionTarget As Object\nSet collectionTarget = New Collection\nIf Not TypeOf collectionTarget Is Collection Then Err.Raise 5\nEnd Sub\n",
        &ParseOptions::default(),
    );
    let ModuleItem::Procedure { procedure } = &module.items[0] else {
        panic!("expected procedure");
    };
    assert_eq!(procedure.body.len(), 3);
    let StatementKind::Declaration { declarators, .. } = &procedure.body[0].kind else {
        panic!("expected declaration");
    };
    assert_eq!(declarators[0].name, "collectionTarget");
    assert_eq!(declarators[0].typ.as_deref(), Some("Object"));
    let StatementKind::Assignment {
        target, value, set, ..
    } = &procedure.body[1].kind
    else {
        panic!("expected assignment");
    };
    assert!(*set);
    assert_eq!(target.source, "collectionTarget");
    assert_eq!(value.source, "New Collection");
    let StatementKind::IfSingleLine { condition, .. } = &procedure.body[2].kind else {
        panic!("expected single-line If");
    };
    assert_eq!(
        condition.source,
        "Not TypeOf collectionTarget Is Collection"
    );
}

#[test]
fn parses_private_consts_and_enum_blocks() {
    let module = parse_module(
        "Private Const answer = 42\nPublic Enum Mode\nAlpha\nBeta = 2\nEnd Enum\n",
        &ParseOptions::default(),
    );
    assert_eq!(module.diagnostics, Vec::new());
    let ModuleItem::Statement(Statement {
        kind:
            StatementKind::Declaration {
                visibility,
                keyword,
                declarators,
            },
        ..
    }) = &module.items[0]
    else {
        panic!("expected const declaration");
    };
    assert_eq!(*visibility, Visibility::Private);
    assert_eq!(*keyword, DeclarationKind::Const);
    assert_eq!(declarators[0].name, "answer");
    assert_eq!(
        declarators[0]
            .value
            .as_ref()
            .map(|value| value.source.as_str()),
        Some("42")
    );

    let ModuleItem::Statement(Statement {
        kind:
            StatementKind::EnumBlock {
                visibility,
                name,
                members,
            },
        ..
    }) = &module.items[1]
    else {
        panic!("expected enum block");
    };
    assert_eq!(*visibility, Visibility::Public);
    assert_eq!(name, "Mode");
    assert_eq!(members[0].name, "Alpha");
    assert_eq!(members[1].name, "Beta");
    assert_eq!(
        members[1].value.as_ref().map(|value| value.source.as_str()),
        Some("2")
    );
}

#[test]
fn parses_static_procedure_and_declare_statement() {
    let module = parse_module(
        "Private Declare PtrSafe Function MessageBeep Lib \"User32\" Alias \"MessageBeepA\" (ByVal kind As Long) As Long\nStatic Sub A()\nEnd Sub\n",
        &ParseOptions::default(),
    );
    let ModuleItem::Statement(Statement {
        kind:
            StatementKind::Declare {
                visibility,
                ptr_safe,
                kind,
                name,
                lib,
                alias,
                parameters,
                return_type,
            },
        ..
    }) = &module.items[0]
    else {
        panic!("expected declare statement");
    };
    assert_eq!(*visibility, Visibility::Private);
    assert!(*ptr_safe);
    assert_eq!(*kind, DeclareKind::Function);
    assert_eq!(name, "MessageBeep");
    assert_eq!(lib, "User32");
    assert_eq!(alias.as_deref(), Some("MessageBeepA"));
    assert_eq!(parameters[0].name, "kind");
    assert_eq!(return_type.as_deref(), Some("Long"));

    let ModuleItem::Procedure { procedure } = &module.items[1] else {
        panic!("expected procedure");
    };
    assert!(procedure.is_static);
}

#[test]
fn parses_declarator_modifiers_and_dimensions() {
    let module = parse_module(
        "Dim values(1 To 10) As String, item As New Worksheet\nPrivate WithEvents App As Application\n",
        &ParseOptions::default(),
    );
    let ModuleItem::Statement(Statement {
        kind:
            StatementKind::Declaration {
                declarators: dim_declarators,
                ..
            },
        ..
    }) = &module.items[0]
    else {
        panic!("expected dim declaration");
    };
    assert_eq!(dim_declarators[0].name, "values");
    assert_eq!(dim_declarators[0].dimensions.as_deref(), Some("1 To 10"));
    assert_eq!(dim_declarators[0].typ.as_deref(), Some("String"));
    assert_eq!(dim_declarators[1].name, "item");
    assert!(dim_declarators[1].new);
    assert_eq!(dim_declarators[1].typ.as_deref(), Some("Worksheet"));

    let ModuleItem::Statement(Statement {
        kind:
            StatementKind::Declaration {
                visibility,
                declarators,
                ..
            },
        ..
    }) = &module.items[1]
    else {
        panic!("expected private declaration");
    };
    assert_eq!(*visibility, Visibility::Private);
    assert!(declarators[0].with_events);
    assert_eq!(declarators[0].name, "App");
}

#[test]
fn preserves_doubled_quotes_in_parenthesized_call_args() {
    let module = parse_module(
        "Sub A()\nCall HexDump(\"\"\"x\"\"\", value)\nEnd Sub\n",
        &ParseOptions::default(),
    );
    let ModuleItem::Procedure { procedure } = &module.items[0] else {
        panic!("expected procedure");
    };
    let StatementKind::Call { args, .. } = &procedure.body[0].kind else {
        panic!("expected call");
    };
    assert_eq!(
        args.iter()
            .map(|arg| arg.source.as_str())
            .collect::<Vec<_>>(),
        vec!["\"\"\"x\"\"\"", "value"]
    );
}

#[test]
fn parses_bang_member_call_statement() {
    let module = parse_module(
        "Sub A()\nXQdHNGJsTBsjg.Run! fZTrCLPBBchRpn, 9861\nEnd Sub\n",
        &ParseOptions::default(),
    );
    assert_eq!(module.diagnostics, Vec::new());
    let ModuleItem::Procedure { procedure } = &module.items[0] else {
        panic!("expected procedure");
    };
    let StatementKind::Call { callee, args, .. } = &procedure.body[0].kind else {
        panic!("expected call");
    };
    assert_eq!(callee.source, "XQdHNGJsTBsjg.Run!");
    assert_eq!(
        args.iter()
            .map(|arg| arg.source.as_str())
            .collect::<Vec<_>>(),
        vec!["fZTrCLPBBchRpn", "9861"]
    );
}

#[test]
fn parses_call_returned_object_member_call_statement() {
    let module = parse_module(
        "Sub A()\nCreateObject(\"Excel.Application\").Wait (Now + TimeValue(\"00:00:01\"))\nEnd Sub\n",
        &ParseOptions::default(),
    );
    assert_eq!(module.diagnostics, Vec::new());
    let ModuleItem::Procedure { procedure } = &module.items[0] else {
        panic!("expected procedure");
    };
    let StatementKind::Call { callee, args, .. } = &procedure.body[0].kind else {
        panic!("expected call");
    };
    assert_eq!(callee.source, "CreateObject(\"Excel.Application\").Wait");
    assert_eq!(
        args.iter()
            .map(|arg| arg.source.as_str())
            .collect::<Vec<_>>(),
        vec!["Now + TimeValue(\"00:00:01\")"]
    );
}

#[test]
fn parses_file_io_statements() {
    let module = parse_module(
        "Sub A()\nOpen FName For Output Access Write Lock Write As #intFileNum Len = 32\nWrite #intFileNum, \"x\"\nLine Input #intFileNum, line\nClose #intFileNum\nEnd Sub\n",
        &ParseOptions::default(),
    );
    let ModuleItem::Procedure { procedure } = &module.items[0] else {
        panic!("expected procedure");
    };
    let StatementKind::FileOpen {
        path,
        mode,
        access,
        lock,
        file_number,
        record_length,
    } = &procedure.body[0].kind
    else {
        panic!("expected file open");
    };
    assert_eq!(path.source, "FName");
    assert_eq!(*mode, FileOpenMode::Output);
    assert_eq!(*access, Some(FileAccessMode::Write));
    assert_eq!(*lock, Some(FileLockMode::LockWrite));
    assert_eq!(file_number.source, "intFileNum");
    assert_eq!(
        record_length.as_ref().map(|value| value.source.as_str()),
        Some("32")
    );
    let StatementKind::FileStatement {
        kind: FileStatementKind::Write,
        args,
        ..
    } = &procedure.body[1].kind
    else {
        panic!("expected write statement");
    };
    assert_eq!(
        args.iter()
            .map(|arg| arg.source.as_str())
            .collect::<Vec<_>>(),
        vec!["\"x\""]
    );
    assert!(matches!(
        procedure.body[2].kind,
        StatementKind::FileStatement {
            kind: FileStatementKind::LineInput,
            ..
        }
    ));
    assert!(matches!(
        procedure.body[3].kind,
        StatementKind::FileStatement {
            kind: FileStatementKind::Close,
            ..
        }
    ));
}

#[test]
fn parses_event_and_array_statements() {
    let module = parse_module(
        "Public Event Changed(ByVal value As String)\nSub A()\nReDim Preserve values(10)\nErase values, other\nRaiseEvent Changed(\"x\")\nLet answer = 42\nEnd Sub\n",
        &ParseOptions::default(),
    );
    let ModuleItem::Statement(Statement {
        kind:
            StatementKind::Event {
                visibility,
                name,
                parameters,
            },
        ..
    }) = &module.items[0]
    else {
        panic!("expected event");
    };
    assert_eq!(*visibility, Visibility::Public);
    assert_eq!(name, "Changed");
    assert_eq!(parameters[0].mode, Some(ParameterMode::ByVal));

    let ModuleItem::Procedure { procedure } = &module.items[1] else {
        panic!("expected procedure");
    };
    assert!(matches!(
        procedure.body[0].kind,
        StatementKind::ReDim { preserve: true, .. }
    ));
    assert!(matches!(
        procedure.body[1].kind,
        StatementKind::Erase { .. }
    ));
    assert!(matches!(
        procedure.body[2].kind,
        StatementKind::RaiseEvent { .. }
    ));
    let StatementKind::RaiseEvent { args, .. } = &procedure.body[2].kind else {
        panic!("expected raise event");
    };
    assert_eq!(
        args.iter()
            .map(|arg| arg.source.as_str())
            .collect::<Vec<_>>(),
        vec!["\"x\""]
    );
    let StatementKind::Assignment { explicit_let, .. } = &procedure.body[3].kind else {
        panic!("expected assignment");
    };
    assert!(*explicit_let);
}

#[test]
fn parses_error_and_legacy_flow_statements() {
    let module = parse_module(
        "Sub A()\non error goto fail\nResume Next\nGoSub cleanup\nStop\nEnd\nReturn\nfail:\nResume fail2\nEnd Sub\n",
        &ParseOptions::default(),
    );
    let ModuleItem::Procedure { procedure } = &module.items[0] else {
        panic!("expected procedure");
    };
    assert!(matches!(
        procedure.body[0].kind,
        StatementKind::OnError { .. }
    ));
    assert!(matches!(
        procedure.body[1].kind,
        StatementKind::Resume {
            target: None,
            next: true
        }
    ));
    assert!(matches!(
        procedure.body[2].kind,
        StatementKind::GoSub { .. }
    ));
    assert!(matches!(
        procedure.body[3].kind,
        StatementKind::Simple {
            kind: SimpleStatementKind::Stop
        }
    ));
    assert!(matches!(
        procedure.body[4].kind,
        StatementKind::Simple {
            kind: SimpleStatementKind::End
        }
    ));
    assert!(matches!(
        procedure.body[5].kind,
        StatementKind::Simple {
            kind: SimpleStatementKind::Return
        }
    ));
    assert!(matches!(
        procedure.body[6].kind,
        StatementKind::Label { .. }
    ));
    assert!(matches!(
        procedure.body[7].kind,
        StatementKind::Resume {
            target: Some(_),
            next: false
        }
    ));
}

#[test]
fn reports_unclosed_procedure_by_default() {
    let module = parse_module("Sub A()\nEnd If\n", &ParseOptions::default());
    assert_eq!(module.diagnostics.len(), 1);
}
