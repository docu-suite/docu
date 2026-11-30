use super::*;
use crate::lifter::lift_line;

const BLOCK: usize = 0x90;
const DATA: usize = BLOCK + 14;
const DIRECTORY: usize = DATA + 128 + 204;
const BODY: usize = DIRECTORY + 16 + 24;

fn put_word(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

fn put_dword(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

fn example_function() -> Vec<u8> {
    let mut cache = vec![0; BODY];
    cache[..4].copy_from_slice(&[1, 0x16, 1, 0]);
    put_word(&mut cache, 0x69, 0x0101);
    put_dword(&mut cache, 0x6b, 8);
    put_dword(&mut cache, 0x77 + 4, (DIRECTORY - 0x58) as u32);
    put_dword(&mut cache, 0x77 + 8, BLOCK as u32);
    put_word(&mut cache, BLOCK + 8, 0x0101);
    put_dword(&mut cache, BLOCK + 10, 128);
    put_word(&mut cache, DATA, 0x122b);
    put_word(&mut cache, DATA + 2, 0x200);
    put_dword(&mut cache, DATA + 36, 64);
    put_dword(&mut cache, DATA + 40, 0xffff0008);
    put_word(&mut cache, DATA + 44, u16::MAX);
    for (row, flags, id, typ, next, qualifier) in [
        (64, 0x8349, 0x202, 0xffff000c, 96, 0x84),
        (96, 0x8369, 0x204, 0xffff0102, u32::MAX, 0x380),
    ] {
        put_word(&mut cache, DATA + row, flags);
        put_word(&mut cache, DATA + row + 2, id);
        put_dword(&mut cache, DATA + row + 12, typ);
        put_dword(&mut cache, DATA + row + 20, next);
        put_word(&mut cache, DATA + row + 24, qualifier);
    }
    put_dword(&mut cache, DIRECTORY, 0x0001cafe);
    put_word(&mut cache, DIRECTORY + 4, 2);
    put_word(&mut cache, DIRECTORY + 10, 6);
    put_word(&mut cache, DIRECTORY + 22, 2);
    put_dword(&mut cache, DIRECTORY + 26, 6);
    cache.extend([0x8f, 8, 0, 0, 0, 0, 0x66, 0]);
    cache
}

fn decode(bytes: &[u8]) -> PcodeModule {
    PcodeModule::decode(PcodeModuleInput {
        module_name: "Example",
        module_kind: "procedural",
        stream_name: "Example",
        codepage: Some(1252),
        version: Some(0x5e),
        vba_version: Some(5),
        big_endian: false,
        is_64bit: false,
        line_count: Some(2),
        pcode_start: Some(BODY),
        compiled: bytes,
        lines: &[
            PcodeLineInput {
                index: 0,
                flags: 0,
                length: 6,
                offset: Some(BODY),
            },
            PcodeLineInput {
                index: 1,
                flags: 0,
                length: 2,
                offset: Some(BODY + 6),
            },
        ],
    })
    .unwrap()
}

fn names() -> PcodeNameMap {
    PcodeNameMap::from_project_identifier_table(
        &["Example".into(), "Item".into(), "Count".into()],
        Some(0x100),
        Some(5),
        false,
    )
}

#[test]
fn excel97_signatures_use_descriptors_and_matching_end_instructions() {
    let mut bytes = example_function();
    let model = decode(&bytes);
    model.validate_decoding().unwrap();
    let labels = [PcodeProcedureName {
        name: "Wrong",
        kind: "sub",
    }];
    let trace = model.render_decompiled_trace_with_context(&labels, &names());
    assert!(trace.contains("Function Example(ByVal Item, Optional Count As Integer) As String"));
    assert!(trace.contains("End Function"));
    assert!(!trace.contains("Wrong"));
    let ctx = model.compiled_procedure_contexts(&names());
    assert_eq!(ctx[0].parameters[1].typ.as_deref(), Some("Integer"));

    put_word(&mut bytes, DATA, 0x120b);
    put_dword(&mut bytes, DATA + 36, u32::MAX);
    put_dword(&mut bytes, DATA + 40, u32::MAX);
    bytes[BODY + 1] = 4;
    bytes[BODY + 6] = 0x6c;
    let trace = decode(&bytes).render_decompiled_trace_with_context(&[], &names());
    assert!(trace.contains("Sub Example()"));
    assert!(trace.contains("End Sub"));
}

#[test]
fn excel97_rejects_bad_pointers_parameter_chains_and_unpaired_boundaries() {
    for (at, value) in [
        (0x77 + 4, u32::MAX),
        (0x77 + 8, u32::MAX),
        (BLOCK + 10, 129),
        (DATA + 64 + 20, 64),
        (DATA + 64 + 20, 127),
        (DATA + 64 + 24, 0x7654),
        (BODY + 2, u32::MAX),
    ] {
        let mut bytes = example_function();
        put_dword(&mut bytes, at, value);
        assert!(
            decode(&bytes)
                .compiled_procedure_contexts(&names())
                .is_empty(),
            "offset {at}"
        );
    }
    let mut bytes = example_function();
    bytes[BODY + 6] = 0x6c;
    assert!(
        decode(&bytes)
            .compiled_procedure_contexts(&names())
            .is_empty()
    );
    bytes[BODY + 6] = 0x1d;
    assert!(
        decode(&bytes)
            .compiled_procedure_contexts(&names())
            .is_empty()
    );
}

#[test]
fn excel97_nested_calls_preserve_the_receiver_and_outer_named_argument() {
    use PcodeInstructionKind::*;
    let names = names()
        .with_member(0x210, "Inside")
        .with_member(0x212, "Outside");
    let line = test_pcode_line(
        0,
        vec![
            Ld { id: 0x204 },
            Named {
                opcode: 0xd4,
                op_type: 0,
                name: "ParamNamed",
                id: 0x108,
            },
            Ld { id: 0x202 },
            ArgsMemLdWith { id: 0x210, argc: 1 },
            ArgsMemLd { id: 0x212, argc: 1 },
            St { id: 0x200 },
        ],
    );
    let line = lift_line(&line, Some(5));
    assert_eq!(line.statements.len(), 1);
    assert_eq!(
        render_lifted_statement_with_names(&line.statements[0], &names),
        "Example = .Inside(Item).Outside(Name: Count)"
    );
    let statement = test_pcode_line(
        1,
        vec![ArgsMemCallWith {
            flags: 0x40,
            id: 0x210,
            argc: 0,
        }],
    );
    let statement = lift_line(&statement, Some(5));
    assert_eq!(
        render_lifted_statement_with_names(&statement.statements[0], &names),
        ".Inside"
    );
    for (id, name) in [
        (0xde, "Left"),
        (0xfc, "Mid"),
        (0x14a, "Select"),
        (0x134, "Random"),
        (0x158, "Step"),
        (0xae, "Format"),
        (0x166, "Text"),
        (0x16e, "Type"),
    ] {
        assert_eq!(names.render_identifier_name(id), name);
    }
    assert_eq!(
        PcodeNameMap::from_project_identifiers(&[], Some(7), false).render_identifier_name(0x134),
        "Randomize"
    );
}
