use std::collections::{BTreeMap, BTreeSet};

use crate::array_state::PcodeArrayStates;
use crate::model::{PcodeLiftedExpr, PcodeLiftedStatement};
use crate::runtime_model::PcodeRuntimeScalar;
use crate::value_state::PcodeStringState;

pub(crate) fn pcode_array_reset_targets(statement: &PcodeLiftedStatement) -> Option<Vec<u16>> {
    match statement {
        PcodeLiftedStatement::ValueOperands {
            name: "Erase",
            operands,
            ..
        } => Some(
            operands
                .iter()
                .filter_map(|operand| match operand {
                    PcodeLiftedExpr::Id { id } => Some(*id),
                    _ => None,
                })
                .collect(),
        ),
        PcodeLiftedStatement::FixedAndStackOperands {
            name: "Redim" | "RedimAs",
            fixed_operands,
            ..
        } => Some(fixed_operands.first().copied().into_iter().collect()),
        _ => None,
    }
}

#[derive(Clone, Default)]
pub(crate) struct PcodeRuntimeState {
    pub(crate) replay_values: BTreeSet<u16>,
    pub(crate) string_states: BTreeMap<u16, PcodeStringState>,
    pub(crate) scalar_states: BTreeMap<u16, PcodeRuntimeScalar>,
    pub(crate) array_states: PcodeArrayStates,
    pub(crate) fixed_array_declarations: PcodeArrayStates,
    pub(crate) object_states: BTreeMap<u16, String>,
    pub(crate) indexed_object_states: BTreeMap<u16, BTreeMap<Vec<i32>, String>>,
    pub(crate) emitted_string_values: BTreeMap<u16, String>,
    pub(crate) emitted_byte_values: BTreeMap<u16, Vec<u8>>,
    pub(crate) emitted_scalar_values: BTreeMap<u16, PcodeRuntimeScalar>,
    pub(crate) emitted_unresolved_values: BTreeMap<u16, String>,
    pub(crate) pending_unresolved_values: BTreeMap<u16, String>,
    pub(crate) with_targets: Vec<String>,
}

impl PcodeRuntimeState {
    pub(crate) fn clear_procedure(&mut self) {
        self.replay_values.clear();
        self.string_states.clear();
        self.scalar_states.clear();
        self.array_states.clear();
        self.fixed_array_declarations.clear();
        self.object_states.clear();
        self.indexed_object_states.clear();
        self.emitted_string_values.clear();
        self.emitted_byte_values.clear();
        self.emitted_scalar_values.clear();
        self.emitted_unresolved_values.clear();
        self.pending_unresolved_values.clear();
        self.with_targets.clear();
    }

    pub(crate) fn clear_value(&mut self, id: u16) {
        self.string_states.remove(&id);
        self.scalar_states.remove(&id);
        self.array_states.remove(&id);
        self.object_states.remove(&id);
        self.indexed_object_states.remove(&id);
        self.emitted_string_values.remove(&id);
        self.emitted_byte_values.remove(&id);
        self.emitted_scalar_values.remove(&id);
        self.emitted_unresolved_values.remove(&id);
        self.pending_unresolved_values.remove(&id);
    }

    pub(crate) fn join_branch(&mut self, other: &Self) {
        self.replay_values.extend(&other.replay_values);
        for id in self
            .scalar_states
            .keys()
            .chain(other.scalar_states.keys())
            .chain(self.string_states.keys())
            .chain(other.string_states.keys())
        {
            if self.scalar_states.get(id) != other.scalar_states.get(id)
                || self.string_states.get(id).map(|s| &s.value)
                    != other.string_states.get(id).map(|s| &s.value)
            {
                self.replay_values.insert(*id);
            }
        }
        self.string_states.retain(|k, v| {
            other
                .string_states
                .get(k)
                .is_some_and(|s| s.value == v.value)
        });
        self.scalar_states
            .retain(|k, v| other.scalar_states.get(k) == Some(v));
        self.array_states
            .retain(|k, v| other.array_states.get(k) == Some(v));
        self.object_states
            .retain(|k, v| other.object_states.get(k) == Some(v));
        self.indexed_object_states
            .retain(|k, v| other.indexed_object_states.get(k) == Some(v));
        self.pending_unresolved_values
            .retain(|k, v| other.pending_unresolved_values.get(k) == Some(v));
        self.emitted_scalar_values
            .retain(|k, v| other.emitted_scalar_values.get(k) == Some(v));
        self.emitted_string_values
            .retain(|k, v| other.emitted_string_values.get(k) == Some(v));
        self.emitted_byte_values
            .retain(|k, v| other.emitted_byte_values.get(k) == Some(v));
        self.emitted_unresolved_values
            .retain(|k, v| other.emitted_unresolved_values.get(k) == Some(v));
    }

    pub(crate) fn erase_array(&mut self, id: u16) {
        // [VBA] Erase frees dynamic arrays, but retains fixed-array bounds and
        // element type. Keep reset elements unknown rather than retaining stale values.
        // https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/erase-statement
        self.clear_value(id);
        if let Some(declaration) = self.fixed_array_declarations.get(&id) {
            self.array_states.insert(id, declaration.clone());
        }
    }
}
