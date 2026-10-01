use std::collections::BTreeMap;

use crate::array_state::{PcodeArrayBounds, PcodeRuntimeArray, array_contains};
use crate::model::{
    PcodeInstructionKind, PcodeLiftedExpr, PcodeLiftedStatement, PcodeModule,
    redim_preserves_values,
};
use crate::name_map::PcodeNameMap;
use crate::rendering::render_identifier;
use crate::runtime_model::PcodeRuntimeOperationKind;
use crate::runtime_state::PcodeRuntimeState;
use crate::value_array::evaluate_pcode_array_indices;

impl PcodeModule {
    pub(crate) fn pcode_array_bounds(
        &self,
        operands: &[PcodeLiftedExpr],
        state: &PcodeRuntimeState,
        names: &PcodeNameMap,
    ) -> Option<PcodeArrayBounds> {
        // special case: Option Base 1 is an Option record with op_type 1;
        // OptionBase in an array declaration pushes that module's lower bound.
        // sha256: b1118a8b5f1c40e9455a209b445c37761b2759833ec8ee57bb691ace90bc9ebb
        let option_base = i32::from(self.lines.iter().flat_map(|line| &line.instructions).any(
            |instruction| {
                matches!(
                    instruction.kind,
                    PcodeInstructionKind::Simple {
                        name: "Option",
                        op_type: 1,
                        ..
                    }
                )
            },
        ));
        array_bounds(operands, option_base, state, names)
    }

    pub(crate) fn process_redim(
        &self,
        statement: &PcodeLiftedStatement,
        state: &mut PcodeRuntimeState,
        names: &PcodeNameMap,
    ) -> Option<PcodeRuntimeOperationKind> {
        let PcodeLiftedStatement::FixedAndStackOperands {
            name,
            op_type,
            fixed_operands,
            stack_operands,
        } = statement
        else {
            return None;
        };
        let &id = fixed_operands.first()?;
        let preserve = redim_preserves_values(*op_type);
        // [VBA] ReDim cannot replace storage declared with fixed dimensions.
        // https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/dim-statement
        if state.fixed_array_declarations.contains_key(&id) {
            return Some(PcodeRuntimeOperationKind::CallEvaluation {
                text: format!(
                    "ReDim{} {}: fixed-size array cannot be resized; existing array unchanged (runtime error)",
                    if preserve { " Preserve" } else { "" },
                    render_identifier(id, names),
                ),
            });
        }
        let dimensions = fixed_operands.get(1).copied().unwrap_or(0);
        let bounds = (stack_operands.len() == usize::from(dimensions) * 2)
            .then(|| self.pcode_array_bounds(stack_operands, state, names))
            .flatten();
        let Some(bounds) = bounds else {
            state.clear_value(id);
            return preserve.then(|| PcodeRuntimeOperationKind::UnresolvedValue {
                name: render_identifier(id, names),
                expression: "ReDim Preserve with unresolved bounds".into(),
            });
        };
        let element_type = if *name == "RedimAs" {
            fixed_operands.get(2).and_then(|type_ref| {
                self.declaration_context.redim_as_type_name(
                    *type_ref,
                    names,
                    self.big_endian,
                    self.is_64bit,
                )
            })
        } else {
            state
                .array_states
                .get(&id)
                .and_then(|array| array.element_type().map(str::to_owned))
        };

        // [VBA] Preserve may change only the final upper bound. Invalid changes
        // raise an error without replacing the original array. Removed elements
        // must not reappear if a later ReDim grows the array again.
        // https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/redim-statement
        let previous = state.array_states.get(&id);
        if preserve && previous.is_some_and(|array| array.bounds().is_none()) {
            state.clear_value(id);
            return Some(PcodeRuntimeOperationKind::UnresolvedValue {
                name: render_identifier(id, names),
                expression: "ReDim Preserve with unresolved previous bounds".into(),
            });
        }
        let invalid = bounds.iter().any(|(lower, upper)| lower > upper)
            || preserve
                && previous.is_some_and(|array| {
                    let Some(old) = array.bounds() else {
                        return false;
                    };
                    old.len() != bounds.len()
                        || old.iter().zip(&bounds).enumerate().any(
                            |(dimension, (previous, new))| {
                                previous.0 != new.0
                                    || dimension + 1 < old.len() && previous.1 != new.1
                            },
                        )
                });
        let changed_type = preserve
            && matches!((previous.and_then(PcodeRuntimeArray::element_type), element_type.as_deref()),
                (Some(old), Some(new)) if old != new
            );
        if invalid || changed_type {
            return Some(PcodeRuntimeOperationKind::CallEvaluation {
                text: format!(
                    "ReDim{} {}: invalid bounds or element type; existing array unchanged (runtime error)",
                    if preserve { " Preserve" } else { "" },
                    render_identifier(id, names)
                ),
            });
        }
        let unresolved_type =
            element_type.is_none() || previous.is_some_and(|array| array.element_type().is_none());
        if preserve && *name == "RedimAs" && unresolved_type {
            state.clear_value(id);
            return Some(PcodeRuntimeOperationKind::UnresolvedValue {
                name: render_identifier(id, names),
                expression: "ReDim Preserve with unresolved element type".into(),
            });
        }
        let array = if preserve {
            previous.map(|array| array.resized(bounds.clone(), element_type.clone()))
        } else {
            None
        }
        .unwrap_or_else(|| PcodeRuntimeArray::Bounded {
            bounds: bounds.clone(),
            values: BTreeMap::new(),
            element_type,
        });
        let objects = if preserve && previous.is_some() {
            state.indexed_object_states.remove(&id).map(|mut values| {
                values.retain(|indices, _| array_contains(&bounds, indices));
                values
            })
        } else {
            None
        };
        state.clear_value(id);
        state.array_states.insert(id, array);
        if let Some(objects) = objects {
            state.indexed_object_states.insert(id, objects);
        }
        None
    }
}

fn array_bounds(
    operands: &[PcodeLiftedExpr],
    option_base: i32,
    state: &PcodeRuntimeState,
    names: &PcodeNameMap,
) -> Option<PcodeArrayBounds> {
    if !(2..=120).contains(&operands.len()) || !operands.len().is_multiple_of(2) {
        return None;
    }
    operands
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let evaluate = |expr: &PcodeLiftedExpr| {
                evaluate_pcode_array_indices(
                    std::slice::from_ref(expr),
                    &state.string_states,
                    &state.scalar_states,
                    &state.array_states,
                    names,
                )
                .and_then(|values| values.first().copied())
            };
            let lower = if matches!(pair[0], PcodeLiftedExpr::DefaultArg) {
                option_base
            } else {
                evaluate(&pair[0])?
            };
            Some((lower, evaluate(&pair[1])?))
        })
        .collect()
}
