use std::collections::BTreeSet;

use super::*;
use crate::array_state::PcodeRuntimeArray;
use crate::runtime_assignment::{PcodeAssignmentRuntimeContext, process_pcode_value_assignment};
use crate::runtime_indexed_object::{
    process_indexed_object_assignment, process_indexed_value_assignment,
};
use crate::runtime_state::PcodeRuntimeState;

const ARRAY: u16 = 0x200;
const COPY: u16 = 0x202;
const INDEX: u16 = 0x204;
const ITEM: u16 = 0x206;
const WRITE: u16 = 0x208;
const CREATE: u16 = 0x20a;

fn names() -> PcodeNameMap {
    PcodeNameMap::new()
        .with_identifier(ARRAY, "values")
        .with_identifier(COPY, "copied")
        .with_identifier(INDEX, "i")
        .with_identifier(ITEM, "item")
        .with_identifier(WRITE, "WriteFile")
        .with_identifier(CREATE, "CreateObject")
}

fn integer(value: i64) -> PcodeLiftedExpr {
    PcodeLiftedExpr::Integer { value }
}

fn state() -> PcodeRuntimeState {
    let mut state = PcodeRuntimeState::default();
    state.array_states.insert(
        ARRAY,
        PcodeRuntimeArray::Bounded {
            bounds: vec![(0, 2)],
            values: BTreeMap::new(),
            element_type: None,
        },
    );
    state.indexed_object_states.insert(
        ARRAY,
        BTreeMap::from([(vec![0], "Example.OldWidget".into())]),
    );
    state
        .scalar_states
        .insert(INDEX, PcodeRuntimeScalar::Number(0.0));
    state
}

fn object_store() -> PcodeLiftedStatement {
    PcodeLiftedStatement::IndexedSet {
        id: ARRAY,
        args: vec![PcodeLiftedExpr::Id { id: INDEX }],
        value: PcodeLiftedExpr::Call {
            id: CREATE,
            args: vec![PcodeLiftedExpr::String {
                text: "Example.NewWidget".into(),
            }],
        },
    }
}

fn copy(state: &mut PcodeRuntimeState, target: u16, source: u16) {
    process_pcode_value_assignment(
        &mut PcodeAssignmentRuntimeContext {
            operations: &mut Vec::new(),
            module_name: "Arrays",
            line_index: 0,
            active_procedure: None,
            state,
            string_function_summaries: &BTreeMap::new(),
            names: &names(),
        },
        &BTreeMap::new(),
        &BTreeSet::new(),
        target,
        &PcodeLiftedExpr::Id { id: source },
    );
}

fn replay(
    kind: &str,
    state: &mut PcodeRuntimeState,
    mut body: Vec<PcodeLiftedStatement>,
    increment: bool,
) -> (bool, Vec<PcodeRuntimeOperation>) {
    // Only the emulator sees this symbolic call; no host API or fixture macro runs.
    body.push(PcodeLiftedStatement::Call {
        flags: 0,
        id: WRITE,
        args: vec![integer(0); 5],
    });
    if kind != "For" && increment {
        body.push(PcodeLiftedStatement::Assign {
            assignment: PcodeAssignmentKind::St,
            target: INDEX,
            value: PcodeLiftedExpr::Binary {
                op: PcodeBinaryOp::Add,
                left: Box::new(PcodeLiftedExpr::Id { id: INDEX }),
                right: Box::new(integer(1)),
            },
        });
    }
    let condition = PcodeLiftedExpr::Binary {
        op: PcodeBinaryOp::Lt,
        left: Box::new(PcodeLiftedExpr::Id { id: INDEX }),
        right: Box::new(integer(2)),
    };
    let end_line = body.len() + 1;
    let mut lines: Vec<_> = body
        .into_iter()
        .enumerate()
        .map(|(index, statement)| PcodeLiftedLine {
            index: index + 1,
            statements: vec![statement],
        })
        .collect();
    lines.push(PcodeLiftedLine {
        index: end_line,
        statements: vec![PcodeLiftedStatement::Conditional {
            name: "LoopWhile",
            condition: condition.clone(),
        }],
    });
    let range = PcodeLoopRange {
        kind: match kind {
            "For" => PcodeLoopKind::For,
            "While" => PcodeLoopKind::While,
            _ => PcodeLoopKind::Do,
        },
        start_line: 0,
        end_line,
        exit_line: Some(end_line + 1),
    };
    let mut operations = Vec::new();
    let names = names();
    let replayed = match kind {
        "For" => replay_pcode_simple_for_loop(
            &mut operations,
            "Arrays",
            None,
            &lines,
            &range,
            INDEX,
            &[integer(0), integer(1)],
            state,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        "While" => replay_pcode_simple_while_loop(
            &mut operations,
            "Arrays",
            None,
            &lines,
            &range,
            &condition,
            state,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
        _ => replay_pcode_simple_do_loop(
            &mut operations,
            "Arrays",
            None,
            &lines,
            &range,
            (kind == "DoWhile").then_some(("DoWhile", &condition)),
            state,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &names,
        ),
    };
    (replayed, operations)
}

#[test]
fn args_set_replay_updates_each_iteration_and_copies_object_arrays() {
    for kind in ["For", "While", "DoWhile", "Do"] {
        let mut state = state();
        let body = vec![
            object_store(),
            PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::St,
                target: COPY,
                value: PcodeLiftedExpr::Id { id: ARRAY },
            },
            PcodeLiftedStatement::Assign {
                assignment: PcodeAssignmentKind::Set,
                target: ITEM,
                value: PcodeLiftedExpr::Call {
                    id: COPY,
                    args: vec![PcodeLiftedExpr::Id { id: INDEX }],
                },
            },
        ];
        let (replayed, operations) = replay(kind, &mut state, body, true);
        assert!(replayed, "{kind}");
        for id in [ARRAY, COPY] {
            for index in [0, 1] {
                assert_eq!(
                    state
                        .indexed_object_states
                        .get(&id)
                        .and_then(|slots| slots.get(&vec![index]))
                        .map(String::as_str),
                    Some("Example.NewWidget"),
                    "{kind} {id:x}[{index}]: {operations:#?}"
                );
            }
        }
        assert_eq!(state.object_states[&ITEM], "Example.NewWidget");
        assert!(
            operations.iter().any(|operation| matches!(&operation.kind,
                PcodeRuntimeOperationKind::SetObjectFromCall { name, .. } if name == "values(1)"
            )),
            "{kind}: {operations:#?}"
        );
    }
}

#[test]
fn args_set_replay_invalidates_objects_overwritten_by_scalar_or_unknown_values() {
    for value in [integer(73), PcodeLiftedExpr::Unknown] {
        for kind in ["For", "While", "DoWhile", "Do"] {
            let mut state = state();
            let body = vec![
                object_store(),
                PcodeLiftedStatement::IndexedMemberAssign {
                    id: ARRAY,
                    args: vec![PcodeLiftedExpr::Id { id: INDEX }],
                    value: value.clone(),
                },
            ];
            assert!(replay(kind, &mut state, body, true).0);
            assert!(state.indexed_object_states[&ARRAY].is_empty(), "{kind}");
            for index in [0, 1] {
                let expected = matches!(value, PcodeLiftedExpr::Integer { .. })
                    .then_some(PcodeRuntimeScalar::Number(73.0));
                assert_eq!(state.array_states[&ARRAY].get(&[index]), expected.as_ref());
            }
        }
    }
}

#[test]
fn args_set_failed_replay_rolls_back_all_object_and_array_changes() {
    for kind in ["While", "DoWhile", "Do"] {
        for unknown_condition in [false, true] {
            let mut state = state();
            let before = state.clone();
            let mut body = vec![object_store()];
            if unknown_condition {
                body.push(PcodeLiftedStatement::Assign {
                    assignment: PcodeAssignmentKind::St,
                    target: INDEX,
                    value: PcodeLiftedExpr::Unknown,
                });
            }
            let (replayed, operations) = replay(kind, &mut state, body, false);
            assert!(!replayed, "{kind}");
            assert!(operations.is_empty());
            assert_eq!(state.array_states, before.array_states);
            assert_eq!(state.indexed_object_states, before.indexed_object_states);
            assert_eq!(state.scalar_states, before.scalar_states);
            assert_eq!(state.object_states, before.object_states);
        }
    }
}

#[test]
fn args_set_in_a_skipped_loop_branch_does_not_overwrite_objects() {
    let mut state = state();
    let before = state.indexed_object_states.clone();
    let lines = [
        PcodeLiftedLine {
            index: 1,
            statements: vec![PcodeLiftedStatement::Conditional {
                name: "IfBlock",
                condition: integer(0),
            }],
        },
        PcodeLiftedLine {
            index: 2,
            statements: vec![object_store()],
        },
        PcodeLiftedLine {
            index: 3,
            statements: vec![PcodeLiftedStatement::Opcode { name: "EndIfBlock" }],
        },
    ];
    let mut operations = Vec::new();
    replay_pcode_loop_body_once(
        &mut operations,
        "Arrays",
        None,
        &lines.iter().collect::<Vec<_>>(),
        &mut state,
        &BTreeMap::new(),
        &BTreeMap::from([(1, 3)]),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &names(),
    );
    assert_eq!(state.indexed_object_states, before);
    assert!(operations.is_empty());
}

#[test]
fn unknown_array_bounds_keep_mixed_scalar_and_object_writes() {
    for object_first in [false, true] {
        let mut state = PcodeRuntimeState::default();
        let mut operations = Vec::new();
        state.object_states.insert(ITEM, "Example.Widget".into());
        for write_object in [object_first, !object_first] {
            if write_object {
                process_indexed_object_assignment(
                    &mut PcodeAssignmentRuntimeContext {
                        operations: &mut operations,
                        module_name: "Arrays",
                        line_index: 0,
                        active_procedure: None,
                        state: &mut state,
                        string_function_summaries: &BTreeMap::new(),
                        names: &names(),
                    },
                    ARRAY,
                    &[integer(1)],
                    &PcodeLiftedExpr::Id { id: ITEM },
                );
            } else {
                process_indexed_value_assignment(
                    &mut state,
                    ARRAY,
                    &[integer(0)],
                    &integer(73),
                    &names(),
                );
            }
        }
        process_indexed_value_assignment(&mut state, ARRAY, &[integer(2)], &integer(91), &names());
        let array = &state.array_states[&ARRAY];
        assert_eq!(array.bounds(), None);
        assert_eq!(array.get(&[0]), Some(&PcodeRuntimeScalar::Number(73.0)));
        assert_eq!(array.get(&[1]), None);
        assert_eq!(array.get(&[2]), Some(&PcodeRuntimeScalar::Number(91.0)));
        assert_eq!(array.get(&[3]), None);
        assert_eq!(array.known_values(), None);
        assert_eq!(
            state.indexed_object_states[&ARRAY][&vec![1]],
            "Example.Widget"
        );
        assert!(operations.iter().any(|operation| matches!(&operation.kind,
            PcodeRuntimeOperationKind::SetObjectFromCall { name, object_type, .. }
                if name == "values(1)" && object_type == "Example.Widget"
        )));
    }
}

#[test]
fn complete_arrays_do_not_grow_or_lose_bounds_on_out_of_range_writes() {
    let values = vec![
        PcodeRuntimeScalar::Number(73.0),
        PcodeRuntimeScalar::Number(91.0),
    ];
    for mut array in [
        PcodeRuntimeArray::from(values.clone()),
        PcodeRuntimeArray::typed(values.clone(), "Long"),
    ] {
        for index in [vec![2], vec![-1], vec![0, 1], vec![1_048_576]] {
            assert!(!array.set(index, PcodeRuntimeScalar::Number(19.0)));
            assert_eq!(array.bounds(), Some(vec![(0, 1)]));
            assert_eq!(array.known_values(), Some(values.clone()));
        }
        assert!(array.set(vec![1], PcodeRuntimeScalar::Number(19.0)));
        assert_eq!(array.get(&[1]), Some(&PcodeRuntimeScalar::Number(19.0)));
        assert_eq!(array.bounds(), Some(vec![(0, 1)]));
    }
}

#[test]
fn array_copy_and_self_assignment_keep_mixed_slots_and_discard_old_destination() {
    let mut state = state();
    state
        .array_states
        .get_mut(&ARRAY)
        .unwrap()
        .set(vec![1], PcodeRuntimeScalar::Number(73.0));
    state.indexed_object_states.insert(
        COPY,
        BTreeMap::from([(vec![2], "Example.StaleWidget".into())]),
    );
    copy(&mut state, ARRAY, ARRAY);
    copy(&mut state, COPY, ARRAY);
    assert_eq!(state.array_states[&ARRAY], state.array_states[&COPY]);
    assert_eq!(
        state.indexed_object_states[&ARRAY],
        state.indexed_object_states[&COPY]
    );
    process_indexed_value_assignment(&mut state, COPY, &[integer(0)], &integer(91), &names());
    assert!(state.indexed_object_states[&COPY].is_empty());
    assert_eq!(
        state.indexed_object_states[&ARRAY][&vec![0]],
        "Example.OldWidget"
    );
    state.clear_value(ARRAY);
    assert_eq!(
        state.array_states[&COPY].get(&[1]),
        Some(&PcodeRuntimeScalar::Number(73.0))
    );
}

#[test]
fn array_copy_preserves_object_slots_even_when_bounds_are_unknown() {
    let mut state = PcodeRuntimeState::default();
    state.object_states.insert(ITEM, "Example.Widget".into());
    process_indexed_object_assignment(
        &mut PcodeAssignmentRuntimeContext {
            operations: &mut Vec::new(),
            module_name: "Arrays",
            line_index: 0,
            active_procedure: None,
            state: &mut state,
            string_function_summaries: &BTreeMap::new(),
            names: &names(),
        },
        ARRAY,
        &[integer(-1), integer(2)],
        &PcodeLiftedExpr::Id { id: ITEM },
    );
    copy(&mut state, COPY, ARRAY);
    assert_eq!(state.array_states[&COPY].bounds(), None);
    assert_eq!(
        state.indexed_object_states[&COPY][&vec![-1, 2]],
        "Example.Widget"
    );
    state.clear_value(ARRAY);
    assert_eq!(
        state.indexed_object_states[&COPY][&vec![-1, 2]],
        "Example.Widget"
    );
}
