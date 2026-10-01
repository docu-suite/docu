use super::*;
use crate::runtime_assignment::{PcodeAssignmentRuntimeContext, try_pcode_object_assignment};
use crate::runtime_indexed_object::{
    invalidate_indexed_object, object_reference_type, process_indexed_object_assignment,
};
use crate::runtime_state::PcodeRuntimeState;

fn decode_assignment(bytes: &[u8]) -> PcodeModule {
    PcodeModule::decode(PcodeModuleInput {
        module_name: "DataExtractor",
        module_kind: "procedural",
        stream_name: "DataExtractor",
        codepage: Some(1252),
        version: Some(0x6d),
        vba_version: Some(6),
        big_endian: false,
        is_64bit: false,
        line_count: Some(1),
        pcode_start: Some(0),
        lines: &[PcodeLineInput {
            index: 216,
            flags: 0,
            offset: Some(0),
            length: bytes.len(),
        }],
        compiled: bytes,
    })
    .unwrap()
}

#[test]
fn args_set_decodes_operands_and_lifts_object_before_indices() {
    // Observed ArgsSet bytes from both DataExtractor stores; inert operand loads.
    let module = decode_assignment(&[0x20, 0, 0, 3, 0xac, 0, 1, 0, 0x32, 0, 2, 4, 1, 0]);
    module.validate_decoding().unwrap();
    assert!(
        module
            .render_disassembly()
            .contains("ArgsSet id=0x0402 argc=1")
    );
    assert_eq!(
        module.lift_lines()[0].statements,
        vec![PcodeLiftedStatement::IndexedSet {
            id: 0x0402,
            args: vec![PcodeLiftedExpr::Integer { value: 1 }],
            value: PcodeLiftedExpr::Id { id: 0x0300 },
        }]
    );
    let names = PcodeNameMap::new()
        .with_identifier(0x0402, "items")
        .with_identifier(0x0300, "item");
    assert_eq!(
        render_lifted_statement_with_names(&module.lift_lines()[0].statements[0], &names),
        "Set items(1) = item"
    );
    let multi = decode_assignment(&[
        0x20, 0, 0, 3, 0xac, 0, 1, 0, 0xac, 0, 2, 0, 0x32, 0, 2, 4, 2, 0,
    ]);
    assert_eq!(
        multi.lift_lines()[0].statements,
        vec![PcodeLiftedStatement::IndexedSet {
            id: 0x0402,
            args: vec![
                PcodeLiftedExpr::Integer { value: 1 },
                PcodeLiftedExpr::Integer { value: 2 }
            ],
            value: PcodeLiftedExpr::Id { id: 0x0300 },
        }]
    );
}

#[test]
fn args_set_truncation_is_rejected_by_strict_validation() {
    for length in 2..6 {
        let module = decode_assignment(&[0x32, 0, 2, 4, 1, 0][..length]);
        assert!(matches!(
            module.validate_decoding(),
            Err(PcodeError::UnsupportedInstruction {
                line: 216,
                offset: 0,
                ..
            })
        ));
    }
}

#[test]
fn args_set_runtime_keeps_object_type_on_read_and_invalidates_overwrites() {
    let names = PcodeNameMap::new()
        .with_identifier(0x0402, "items")
        .with_identifier(0x0300, "item")
        .with_identifier(0x0302, "result");
    let mut state = PcodeRuntimeState::default();
    state.object_states.insert(0x0300, "Example.Widget".into());
    let mut operations = Vec::new();
    let summaries = BTreeMap::new();
    let index = [
        PcodeLiftedExpr::Integer { value: -1 },
        PcodeLiftedExpr::Integer { value: 2 },
    ];
    let lookup = PcodeLiftedExpr::Call {
        id: 0x0402,
        args: index.to_vec(),
    };
    {
        let mut context = PcodeAssignmentRuntimeContext {
            operations: &mut operations,
            module_name: "Example",
            line_index: 1,
            active_procedure: None,
            state: &mut state,
            string_function_summaries: &summaries,
            names: &names,
        };
        process_indexed_object_assignment(
            &mut context,
            0x0402,
            &index,
            &PcodeLiftedExpr::Id { id: 0x0300 },
        );
        assert!(try_pcode_object_assignment(
            &mut context,
            PcodeAssignmentKind::Set,
            0x0302,
            &lookup
        ));
        process_indexed_object_assignment(&mut context, 0x0402, &index, &PcodeLiftedExpr::Nothing);
    }
    assert_eq!(
        state.object_states.get(&0x0302).map(String::as_str),
        Some("Example.Widget")
    );
    assert!(matches!(
        &operations[0].kind,
        PcodeRuntimeOperationKind::SetObjectFromCall { name, object_type, source }
            if name == "items(-1, 2)"
                && object_type == "Example.Widget"
                && source == "item"
    ));
    assert!(object_reference_type(&lookup, &state, &names).is_none());
    assert_eq!(
        operations[2].trace_record().text,
        "Set items(-1, 2) = nothing"
    );
    state
        .indexed_object_states
        .entry(0x0402)
        .or_default()
        .insert(vec![-1, 2], "Example.Widget".into());
    invalidate_indexed_object(&mut state, 0x0402, &[PcodeLiftedExpr::Unknown], &names);
    assert!(object_reference_type(&lookup, &state, &names).is_none());
}

#[test]
fn args_set_runtime_reports_unresolved_index_instead_of_dropping_store() {
    let module = decode_assignment(&[0x20, 0, 0, 3, 0x20, 0, 2, 3, 0x32, 0, 2, 4, 1, 0]);
    let names = PcodeNameMap::new()
        .with_identifier(0x0402, "items")
        .with_identifier(0x0300, "item")
        .with_identifier(0x0302, "index");
    let operations =
        module.runtime_operations_with_procedure_contexts_and_call_targets(&[], &[], &names);
    assert_eq!(operations.len(), 1);
    assert_eq!(operations[0].line, 216);
    assert_eq!(
        operations[0].trace_record().status,
        PcodeExecutionTraceStatus::PartialEvaluation
    );
    assert_eq!(operations[0].trace_record().text, "Set items(index) = item");
}
