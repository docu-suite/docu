use super::*;

#[test]
fn compiled_cache_declarations_use_the_verified_generation_and_platform_layout() {
    for (generation, is_64bit, format) in [(7, false, 1), (7, true, 3), (5, false, 1)] {
        let mut bytes = vec![0; 128];
        bytes[..4].copy_from_slice(&[1, 0x16, format, 0]);
        bytes[0x11..0x15].copy_from_slice(&32u32.to_le_bytes());
        let length_at = if is_64bit {
            bytes[42..44].copy_from_slice(&[1, 1]);
            44
        } else {
            42
        };
        bytes[length_at..length_at + 4].copy_from_slice(&2u32.to_le_bytes());
        bytes[length_at + 4..length_at + 6].copy_from_slice(&[17, 29]);
        let mut input = PcodeModuleInput {
            module_name: "Example",
            module_kind: "module",
            stream_name: "Example",
            codepage: None,
            version: Some(0x97),
            vba_version: Some(generation),
            big_endian: false,
            is_64bit,
            line_count: Some(0),
            pcode_start: Some(bytes.len()),
            lines: &[],
            compiled: &bytes,
        };
        let model = PcodeModule::decode(input.clone()).unwrap();
        if generation == 5 {
            assert!(model.declaration_context.indirect_table.is_empty());
        } else {
            assert_eq!(model.declaration_context.indirect_table, [17, 29]);
        }
        input.version = Some(u16::MAX);
        assert!(PcodeModule::decode(input).is_err());
    }
}

#[test]
fn object_type_candidates_follow_compiled_object_table_rows() {
    let context = PcodeDeclarationContext {
        declaration_table: Vec::new(),
        indirect_table: Vec::new(),
        object_table: object_table_rows(&[(0x0000, 0x0238), (0x000a, 0x022c)]),
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x0238, "Collection")
        .with_identifier(0x022c, "Class1");

    assert_eq!(
        context.object_type_name_candidates(0x0000, &names, false),
        vec!["Collection".to_string(), "Class1".to_string()]
    );
    assert_eq!(
        context.object_type_name_candidates(0x0008, &names, false),
        vec!["Class1".to_string()]
    );
}

#[test]
fn object_type_candidates_handle_multi_entry_form_class_groups() {
    let context = PcodeDeclarationContext {
        declaration_table: Vec::new(),
        indirect_table: Vec::new(),
        object_table: object_table_rows(&[
            (0x001e, 0x023e),
            (0x0028, 0x0246),
            (0x0032, 0x0254),
            (0x0046, 0x026c),
            (0x0050, 0x0270),
        ]),
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x023e, "Control")
        .with_identifier(0x0246, "Collection")
        .with_identifier(0x0254, "Class1")
        .with_identifier(0x026c, "UserForm")
        .with_identifier(0x0270, "clsControlHandler");

    assert_eq!(
        context.object_type_name_candidates(0x0020, &names, false),
        vec!["Collection".to_string(), "Class1".to_string()]
    );
    assert_eq!(
        context.object_type_name_candidates(0x0028, &names, false),
        vec!["Collection".to_string(), "Class1".to_string()]
    );
    assert_eq!(
        context.object_type_name_candidates(0x0040, &names, false),
        vec!["UserForm".to_string(), "clsControlHandler".to_string()]
    );
}

#[test]
fn object_refs_use_vba7_64bit_half_row_offsets() {
    let context = PcodeDeclarationContext {
        declaration_table: Vec::new(),
        indirect_table: Vec::new(),
        object_table: object_table_rows(&[(0x0000, 0x0230), (0x000a, 0x0234)]),
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x0230, "Collection")
        .with_identifier(0x0234, "Class1");

    assert_eq!(
        context.object_ref_type_name(0x0000, &names, false, true),
        Some("Collection".to_string())
    );
    assert_eq!(
        context.object_ref_type_name(0x0008, &names, false, true),
        Some("Class1".to_string())
    );
}

#[test]
fn object_refs_restore_public_form_class_constructor_types() {
    let context = PcodeDeclarationContext {
        declaration_table: Vec::new(),
        indirect_table: Vec::new(),
        object_table: object_table_rows(&[
            (0x001e, 0x023e),
            (0x0028, 0x0246),
            (0x0032, 0x0254),
            (0x0046, 0x026c),
            (0x0050, 0x0270),
        ]),
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x023e, "Control")
        .with_identifier(0x0246, "Collection")
        .with_identifier(0x0254, "Class1")
        .with_identifier(0x026c, "UserForm")
        .with_identifier(0x0270, "clsControlHandler");

    assert_eq!(
        context.object_ref_type_name(0x0020, &names, false, true),
        Some("Collection".to_string())
    );
    assert_eq!(
        context.object_ref_type_name(0x0028, &names, false, true),
        Some("Class1".to_string())
    );
    assert_eq!(
        context.object_ref_type_name(0x0040, &names, false, true),
        Some("clsControlHandler".to_string())
    );
}

#[test]
fn object_ref_type_names_do_not_use_internal_me_sentinel() {
    let context = PcodeDeclarationContext {
        declaration_table: Vec::new(),
        indirect_table: Vec::new(),
        object_table: object_table_rows(&[(0x0000, 0xffff)]),
    };
    let names = PcodeNameMap::from_project_identifiers(&[], Some(6), false);

    assert_eq!(
        context.object_ref_type_name(0x0000, &names, false, false),
        None
    );
}

#[test]
fn variable_definitions_render_vba7_64bit_object_as_clauses() {
    let mut indirect_table = vec![0; 0x40];
    indirect_table[0] = 0x20;
    indirect_table[2..4].copy_from_slice(&0x0232u16.to_le_bytes());
    indirect_table[16..20].copy_from_slice(&0x0030u32.to_le_bytes());
    indirect_table[0x30..0x38].copy_from_slice(&[0x1d, 0x00, 0x08, 0x00, 0x25, 0x00, 0x00, 0x00]);
    let context = PcodeDeclarationContext {
        declaration_table: Vec::new(),
        indirect_table,
        object_table: object_table_rows(&[(0x0000, 0x0230), (0x000a, 0x0234)]),
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x0230, "Collection")
        .with_identifier(0x0232, "item")
        .with_identifier(0x0234, "Class1");

    assert_eq!(
        context.render_variable_definition(0, &names, false, true),
        Some("item As Class1".to_string())
    );
}

#[test]
fn variable_definitions_normalize_odd_declaration_name_ids() {
    let mut indirect_table = vec![0; 0x20];
    indirect_table[0] = 0x20;
    indirect_table[2..4].copy_from_slice(&0x06cbu16.to_le_bytes());
    let context = PcodeDeclarationContext {
        declaration_table: Vec::new(),
        indirect_table,
        object_table: Vec::new(),
    };
    let names = PcodeNameMap::new().with_identifier(0x06ca, "wsAttuale");

    assert_eq!(
        context.render_variable_definition(0, &names, false, false),
        Some("wsAttuale".to_string())
    );
}

#[test]
fn redim_as_type_refs_render_scalar_descriptor_types() {
    let mut indirect_table = vec![0; 0x40];
    indirect_table[0x08..0x0c].copy_from_slice(&[0x01, 0x00, 0x00, 0x00]);
    indirect_table[0x0c] = 0x04;
    indirect_table[0x20..0x24].copy_from_slice(&[0x1b, 0x08, 0x08, 0x00]);
    let context = PcodeDeclarationContext {
        declaration_table: Vec::new(),
        indirect_table,
        object_table: Vec::new(),
    };

    assert_eq!(
        context.redim_as_type_name(0x20, &PcodeNameMap::default(), false, false),
        Some("Single".to_string())
    );
}

#[test]
fn type_definitions_render_names_from_declaration_table() {
    let mut indirect_table = vec![0; 0x20];
    indirect_table[0x18..0x1c].copy_from_slice(&[0x06, 0x00, 0x2c, 0x02]);
    let context = PcodeDeclarationContext {
        declaration_table: Vec::new(),
        indirect_table,
        object_table: Vec::new(),
    };
    let names = PcodeNameMap::new().with_identifier(0x022c, "PROCESS_INFORMATION");

    assert_eq!(
        context.type_definition_name(0x18, &names, false),
        Some("PROCESS_INFORMATION".to_string())
    );
}

#[test]
fn context_ir_renders_declaration_table_names_when_available() {
    let mut indirect_table = vec![0; 0x80];
    indirect_table[0x00] = 0x20;
    indirect_table[0x02..0x04].copy_from_slice(&0x0232u16.to_le_bytes());
    indirect_table[0x18..0x1c].copy_from_slice(&[0x06, 0x00, 0x34, 0x02]);
    indirect_table[0x40..0x44].copy_from_slice(&[0x06, 0x00, 0x36, 0x02]);
    let module = PcodeModule {
        module_name: "Module1".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "Module1".to_string(),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(3),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext {
            declaration_table: Vec::new(),
            indirect_table,
            object_table: Vec::new(),
        },
        lines: vec![
            test_pcode_line(
                1,
                vec![PcodeInstructionKind::DwordArg {
                    opcode: 0x00f5,
                    op_type: 0,
                    name: "VarDefn",
                    value: 0,
                }],
            ),
            test_pcode_line(
                2,
                vec![PcodeInstructionKind::DwordArg {
                    opcode: 0x00f3,
                    op_type: 0,
                    name: "Type",
                    value: 0x18,
                }],
            ),
            test_pcode_line(
                3,
                vec![PcodeInstructionKind::DwordArg {
                    opcode: 0x0074,
                    op_type: 0,
                    name: "EventDecl",
                    value: 0x40,
                }],
            ),
        ],
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x0232, "item")
        .with_identifier(0x0234, "PROCESS_INFORMATION")
        .with_identifier(0x0236, "Changed");

    let ir = module.render_lifted_ir_with_context(&names);

    assert!(ir.contains("item"));
    assert!(ir.contains("Type PROCESS_INFORMATION"));
    assert!(ir.contains("Event Changed"));
    assert!(!ir.contains("VarDefn value=0x0000"));
    assert!(!ir.contains("EventDecl value=0x0040"));
}

#[test]
fn compiled_procedure_contexts_resolve_funcdefn_names() {
    let mut indirect_table = vec![0; 0x80];
    indirect_table[0x00..0x02].copy_from_slice(&0x1000u16.to_le_bytes());
    indirect_table[0x02..0x04].copy_from_slice(&0x0232u16.to_le_bytes());
    let module = PcodeModule {
        module_name: "NewMacros".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "NewMacros".to_string(),
        version: Some(163),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: false,
        line_count: Some(2),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext {
            declaration_table: Vec::new(),
            indirect_table,
            object_table: Vec::new(),
        },
        lines: vec![
            test_pcode_line(1, vec![PcodeInstructionKind::FuncDefn { operand: 0 }]),
            test_pcode_line(2, vec![PcodeInstructionKind::EndSub]),
        ],
    };
    let names = PcodeNameMap::new().with_identifier(0x0232, "Auto_Open");

    assert_eq!(
        module.compiled_procedure_contexts(&names),
        vec![PcodeOwnedProcedureContext {
            name: "Auto_Open".to_string(),
            kind: "sub",
            parameters: Vec::new(),
        }]
    );
}

#[test]
fn compiled_procedure_contexts_are_all_or_nothing() {
    let mut indirect_table = vec![0; 0x80];
    indirect_table[0x00..0x02].copy_from_slice(&0x1000u16.to_le_bytes());
    indirect_table[0x02..0x04].copy_from_slice(&0x0232u16.to_le_bytes());
    let module = PcodeModule {
        module_name: "NewMacros".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "NewMacros".to_string(),
        version: Some(163),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: false,
        line_count: Some(3),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext {
            declaration_table: Vec::new(),
            indirect_table,
            object_table: Vec::new(),
        },
        lines: vec![
            test_pcode_line(1, vec![PcodeInstructionKind::FuncDefn { operand: 0 }]),
            test_pcode_line(2, vec![PcodeInstructionKind::EndSub]),
            test_pcode_line(3, vec![PcodeInstructionKind::FuncDefn { operand: 0x40 }]),
        ],
    };
    let names = PcodeNameMap::new().with_identifier(0x0232, "Auto_Open");

    assert!(module.compiled_procedure_contexts(&names).is_empty());
}

#[test]
fn context_ir_resolves_typeof_object_table_names() {
    let module = PcodeModule {
        module_name: "Module1".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "Module1".to_string(),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(1),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext {
            declaration_table: Vec::new(),
            indirect_table: Vec::new(),
            object_table: object_table_rows(&[(0x0000, 0x0230), (0x000a, 0x0234)]),
        },
        lines: vec![
            test_pcode_line(
                1,
                vec![
                    PcodeInstructionKind::Ld { id: 0x0236 },
                    PcodeInstructionKind::DwordArg {
                        opcode: 0x009d,
                        op_type: 0,
                        name: "TypeOf",
                        value: 0x0008_0000,
                    },
                ],
            ),
            test_pcode_line(
                2,
                vec![
                    PcodeInstructionKind::Ld { id: 0x0236 },
                    PcodeInstructionKind::DwordArg {
                        opcode: 0x009d,
                        op_type: 0,
                        name: "TypeOf",
                        value: 0x0008_0000,
                    },
                    test_simple_instruction("If"),
                ],
            ),
        ],
    };
    let names = PcodeNameMap::new()
        .with_identifier(0x0234, "Class1")
        .with_identifier(0x0236, "target");

    let ir = module.render_lifted_ir_with_context(&names);

    assert!(ir.contains("TypeOf target Is Class1"));
    assert!(ir.contains("If TypeOf target Is Class1"));
    assert!(!ir.contains("If <unknown>"));
    assert!(!ir.contains("type_ref=0x00080000"));
}

#[test]
fn context_ir_keeps_raw_declaration_offsets_when_unresolved() {
    let module = PcodeModule {
        module_name: "Module1".to_string(),
        module_kind: "procedural".to_string(),
        stream_name: "Module1".to_string(),
        version: Some(175),
        vba_version: Some(7),
        big_endian: false,
        is_64bit: true,
        line_count: Some(1),
        pcode_start: Some(0),
        compiled_size: 0,
        body_size: 0,
        diagnostics: Vec::new(),
        declaration_context: PcodeDeclarationContext::default(),
        lines: vec![test_pcode_line(
            1,
            vec![PcodeInstructionKind::DwordArg {
                opcode: 0x00f5,
                op_type: 0,
                name: "VarDefn",
                value: 0x40,
            }],
        )],
    };

    let ir = module.render_lifted_ir_with_context(&PcodeNameMap::default());

    assert!(ir.contains("VarDefn value=0x0040"));
}

fn object_table_rows(rows: &[(usize, u16)]) -> Vec<u8> {
    let len = rows
        .iter()
        .map(|(offset, _)| offset + 10)
        .max()
        .unwrap_or(0);
    let mut table = vec![0; len];
    for &(offset, name_id) in rows {
        table[offset + 6..offset + 8].copy_from_slice(&name_id.to_le_bytes());
    }
    table
}
