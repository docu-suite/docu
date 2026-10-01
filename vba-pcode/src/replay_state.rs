use std::collections::BTreeMap;

use crate::array_state::PcodeArrayStates;
use crate::host_api::normalize_pcode_native_procedure_name;
use crate::input::PcodeProcedureName;
use crate::model::{PcodeLiftedExpr, PcodeNativeBinding};
use crate::name_map::PcodeNameMap;
use crate::native_return::{
    PcodeExecuteExcel4MacroReturn, evaluate_pcode_execute_excel4_macro_return,
    pcode_known_native_return_value,
};
use crate::rendering::render_identifier;
use crate::runtime::push_pcode_runtime_operation;
use crate::runtime_model::{PcodeRuntimeOperation, PcodeRuntimeOperationKind, PcodeRuntimeScalar};
use crate::value_state::{
    PcodeStringState, pcode_runtime_call_expr_args, pcode_runtime_call_expr_callee,
    set_pcode_string_state,
};
use crate::{
    PcodeStringFunctionSummary, emit_pcode_assigned_side_effect_host_action,
    evaluate_pcode_runtime_scalar_expr, evaluate_pcode_runtime_scalar_expr_with_arrays,
    evaluate_pcode_runtime_string_expr, evaluate_pcode_runtime_string_expr_with_arrays,
    evaluate_pcode_scalar_function_call, evaluate_pcode_string_function_call,
    pcode_declared_native_call_name, push_pcode_preview_expr_host_actions,
    render_pcode_native_assignment_call,
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn replay_pcode_runtime_assignment(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    line_index: usize,
    procedure: Option<PcodeProcedureName<'_>>,
    target: u16,
    value: &PcodeLiftedExpr,
    string_states: &mut BTreeMap<u16, PcodeStringState>,
    scalar_states: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &mut PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    emitted_string_values: &mut BTreeMap<u16, String>,
    emitted_byte_values: &mut BTreeMap<u16, Vec<u8>>,
    emitted_scalar_values: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    emitted_unresolved_values: &mut BTreeMap<u16, String>,
    pending_unresolved_values: &mut BTreeMap<u16, String>,
    native_bindings: &BTreeMap<String, PcodeNativeBinding>,
    names: &PcodeNameMap,
) {
    if let Some(callee) = pcode_runtime_call_expr_callee(value, names) {
        let rendered_callee = pcode_declared_native_call_name(&callee, value, native_bindings)
            .unwrap_or_else(|| callee.clone());
        let rendered_call = render_pcode_native_assignment_call(
            &rendered_callee,
            value,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        );
        if let Some(updates) = apply_pcode_known_native_assignment(
            &callee,
            line_index,
            &target,
            value,
            string_states,
            scalar_states,
            array_states,
            emitted_string_values,
            emitted_byte_values,
            emitted_scalar_values,
            emitted_unresolved_values,
            pending_unresolved_values,
            names,
        ) {
            push_pcode_runtime_operation(
                operations,
                module_name,
                line_index,
                procedure,
                PcodeRuntimeOperationKind::HostAction {
                    text: rendered_call,
                },
            );
            for update in updates {
                push_pcode_runtime_operation(
                    operations,
                    module_name,
                    line_index,
                    procedure,
                    update,
                );
            }
            return;
        }
        let preview_string_states = string_states.clone();
        let preview_scalar_states = scalar_states.clone();
        let preview_array_states = array_states.clone();
        if emit_pcode_assigned_side_effect_host_action(
            operations,
            module_name,
            line_index,
            procedure,
            &target,
            value,
            &rendered_callee,
            &rendered_call,
            &preview_string_states,
            &preview_scalar_states,
            &preview_array_states,
            string_function_summaries,
            string_states,
            scalar_states,
            array_states,
            emitted_string_values,
            emitted_byte_values,
            emitted_scalar_values,
            emitted_unresolved_values,
            pending_unresolved_values,
            names,
        ) {
            return;
        }
    }

    if let Some(value) = evaluate_pcode_runtime_string_expr_with_arrays(
        value,
        string_states,
        scalar_states,
        array_states,
        names,
    )
    .or_else(|| {
        evaluate_pcode_string_function_call(
            value,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        )
    }) {
        set_pcode_string_state(string_states, target, value, line_index);
        array_states.remove(&target);
        scalar_states.remove(&target);
        emitted_scalar_values.remove(&target);
        emitted_byte_values.remove(&target);
        emitted_unresolved_values.remove(&target);
        pending_unresolved_values.remove(&target);
    } else if let Some(value) = evaluate_pcode_runtime_scalar_expr_with_arrays(
        value,
        string_states,
        scalar_states,
        array_states,
        names,
    )
    .or_else(|| {
        evaluate_pcode_scalar_function_call(
            value,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        )
    }) {
        array_states.remove(&target);
        scalar_states.insert(target, value);
        string_states.remove(&target);
        emitted_scalar_values.remove(&target);
        emitted_unresolved_values.remove(&target);
        pending_unresolved_values.remove(&target);
        emitted_byte_values.remove(&target);
    } else {
        string_states.remove(&target);
        array_states.remove(&target);
        scalar_states.remove(&target);
        emitted_string_values.remove(&target);
        emitted_scalar_values.remove(&target);
    }

    push_pcode_preview_expr_host_actions(
        operations,
        module_name,
        line_index,
        procedure,
        value,
        string_states,
        scalar_states,
        array_states,
        &BTreeMap::new(),
        string_function_summaries,
        emitted_string_values,
        emitted_byte_values,
        emitted_scalar_values,
        pending_unresolved_values,
        emitted_unresolved_values,
        native_bindings,
        names,
    );
}

pub(crate) fn seed_pcode_variable_initializer_state(
    id: u16,
    initializer: &[PcodeLiftedExpr],
    line_index: usize,
    string_states: &mut BTreeMap<u16, PcodeStringState>,
    scalar_states: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &mut PcodeArrayStates,
    names: &PcodeNameMap,
) {
    let [value] = initializer else {
        return;
    };
    if let Some(value) =
        evaluate_pcode_runtime_string_expr(value, string_states, scalar_states, names)
    {
        set_pcode_string_state(string_states, id, value, line_index);
        scalar_states.remove(&id);
        array_states.remove(&id);
        return;
    }
    if let Some(value) =
        evaluate_pcode_runtime_scalar_expr(value, string_states, scalar_states, names)
    {
        scalar_states.insert(id, value);
        string_states.remove(&id);
        array_states.remove(&id);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_pcode_known_native_assignment(
    callee: &str,
    line_index: usize,
    target: &u16,
    expr: &PcodeLiftedExpr,
    string_states: &mut BTreeMap<u16, PcodeStringState>,
    scalar_states: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &mut PcodeArrayStates,
    emitted_string_values: &mut BTreeMap<u16, String>,
    emitted_byte_values: &mut BTreeMap<u16, Vec<u8>>,
    emitted_scalar_values: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    emitted_unresolved_values: &mut BTreeMap<u16, String>,
    pending_unresolved_values: &mut BTreeMap<u16, String>,
    names: &PcodeNameMap,
) -> Option<Vec<PcodeRuntimeOperationKind>> {
    let Some(args) = pcode_runtime_call_expr_args(expr) else {
        return None;
    };
    let normalized = normalize_pcode_native_procedure_name(callee);
    match normalized.as_str() {
        "executeexcel4macro" if args.len() == 1 => {
            let formula = evaluate_pcode_runtime_string_expr_with_arrays(
                &args[0],
                string_states,
                scalar_states,
                array_states,
                names,
            )?;
            let result = evaluate_pcode_execute_excel4_macro_return(&formula)?;
            match result {
                PcodeExecuteExcel4MacroReturn::Scalar(value) => {
                    set_pcode_runtime_scalar_state(scalar_states, *target, value.clone());
                    clear_pcode_runtime_non_scalar_state(
                        *target,
                        string_states,
                        array_states,
                        emitted_string_values,
                        emitted_byte_values,
                        emitted_unresolved_values,
                        pending_unresolved_values,
                    );
                    emitted_scalar_values.remove(target);
                    Some(vec![PcodeRuntimeOperationKind::SetScalar {
                        name: render_identifier(*target, names),
                        value,
                    }])
                }
                PcodeExecuteExcel4MacroReturn::String(value) => {
                    set_pcode_string_state(string_states, *target, value.clone(), line_index);
                    scalar_states.remove(target);
                    array_states.remove(target);
                    emitted_string_values.remove(target);
                    emitted_scalar_values.remove(target);
                    emitted_byte_values.remove(target);
                    emitted_unresolved_values.remove(target);
                    pending_unresolved_values.remove(target);
                    Some(vec![PcodeRuntimeOperationKind::SetString {
                        name: render_identifier(*target, names),
                        value,
                    }])
                }
            }
        }
        "gettemppath" | "gettemppatha" | "gettemppathw" if args.len() == 2 => {
            let Some(buffer_id) = pcode_expr_identifier_id(&args[1]) else {
                return None;
            };
            let value = deterministic_pcode_temp_path();
            set_pcode_string_state(string_states, buffer_id, value.clone(), line_index);
            let return_value = PcodeRuntimeScalar::Number(value.chars().count() as f64);
            set_pcode_runtime_scalar_state(scalar_states, *target, return_value.clone());
            clear_pcode_runtime_non_scalar_state(
                *target,
                string_states,
                array_states,
                emitted_string_values,
                emitted_byte_values,
                emitted_unresolved_values,
                pending_unresolved_values,
            );
            emitted_scalar_values.remove(target);
            Some(vec![
                PcodeRuntimeOperationKind::SetString {
                    name: render_identifier(buffer_id, names),
                    value,
                },
                PcodeRuntimeOperationKind::SetScalar {
                    name: render_identifier(*target, names),
                    value: return_value,
                },
            ])
        }
        "gettempfilename" | "gettempfilenamea" | "gettempfilenamew" if args.len() == 4 => {
            let Some(output_id) = pcode_expr_identifier_id(&args[3]) else {
                return None;
            };
            let path = evaluate_pcode_runtime_string_expr_with_arrays(
                &args[0],
                string_states,
                scalar_states,
                array_states,
                names,
            )
            .unwrap_or_else(deterministic_pcode_temp_path);
            let prefix = evaluate_pcode_runtime_string_expr_with_arrays(
                &args[1],
                string_states,
                scalar_states,
                array_states,
                names,
            )
            .unwrap_or_else(|| "tmp".to_string());
            let temp_name = format!(
                "{}{}0000.tmp",
                ensure_pcode_trailing_backslash(&path),
                prefix
            );
            set_pcode_string_state(string_states, output_id, temp_name.clone(), line_index);
            let return_value = PcodeRuntimeScalar::Number(1.0);
            set_pcode_runtime_scalar_state(scalar_states, *target, return_value.clone());
            clear_pcode_runtime_non_scalar_state(
                *target,
                string_states,
                array_states,
                emitted_string_values,
                emitted_byte_values,
                emitted_unresolved_values,
                pending_unresolved_values,
            );
            emitted_scalar_values.remove(target);
            Some(vec![
                PcodeRuntimeOperationKind::SetString {
                    name: render_identifier(output_id, names),
                    value: temp_name,
                },
                PcodeRuntimeOperationKind::SetScalar {
                    name: render_identifier(*target, names),
                    value: return_value,
                },
            ])
        }
        "createfile" | "createfilea" | "createfilew" if args.len() >= 1 => {
            let return_value = PcodeRuntimeScalar::Number(1.0);
            set_pcode_runtime_scalar_state(scalar_states, *target, return_value.clone());
            clear_pcode_runtime_non_scalar_state(
                *target,
                string_states,
                array_states,
                emitted_string_values,
                emitted_byte_values,
                emitted_unresolved_values,
                pending_unresolved_values,
            );
            emitted_scalar_values.remove(target);
            Some(vec![PcodeRuntimeOperationKind::SetScalar {
                name: render_identifier(*target, names),
                value: return_value,
            }])
        }
        "writefile" if args.len() == 5 => {
            let return_value = PcodeRuntimeScalar::Number(1.0);
            set_pcode_runtime_scalar_state(scalar_states, *target, return_value.clone());
            clear_pcode_runtime_non_scalar_state(
                *target,
                string_states,
                array_states,
                emitted_string_values,
                emitted_byte_values,
                emitted_unresolved_values,
                pending_unresolved_values,
            );
            emitted_scalar_values.remove(target);
            Some(vec![PcodeRuntimeOperationKind::SetScalar {
                name: render_identifier(*target, names),
                value: return_value,
            }])
        }
        _ => {
            let return_value = pcode_known_native_return_value(&normalized, args.len())?;
            set_pcode_runtime_scalar_state(scalar_states, *target, return_value.clone());
            clear_pcode_runtime_non_scalar_state(
                *target,
                string_states,
                array_states,
                emitted_string_values,
                emitted_byte_values,
                emitted_unresolved_values,
                pending_unresolved_values,
            );
            emitted_scalar_values.remove(target);
            Some(vec![PcodeRuntimeOperationKind::SetScalar {
                name: render_identifier(*target, names),
                value: return_value,
            }])
        }
    }
}

pub(crate) fn pcode_expr_identifier_id(expr: &PcodeLiftedExpr) -> Option<u16> {
    match expr {
        PcodeLiftedExpr::Id { id } => Some(*id),
        PcodeLiftedExpr::ByVal { value } | PcodeLiftedExpr::NamedArg { value, .. } => {
            pcode_expr_identifier_id(value)
        }
        _ => None,
    }
}

pub(crate) fn set_pcode_runtime_scalar_state(
    scalar_states: &mut BTreeMap<u16, PcodeRuntimeScalar>,
    id: u16,
    value: PcodeRuntimeScalar,
) {
    scalar_states.insert(id, value);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn clear_pcode_runtime_non_scalar_state(
    id: u16,
    string_states: &mut BTreeMap<u16, PcodeStringState>,
    array_states: &mut PcodeArrayStates,
    emitted_string_values: &mut BTreeMap<u16, String>,
    emitted_byte_values: &mut BTreeMap<u16, Vec<u8>>,
    emitted_unresolved_values: &mut BTreeMap<u16, String>,
    pending_unresolved_values: &mut BTreeMap<u16, String>,
) {
    string_states.remove(&id);
    array_states.remove(&id);
    emitted_string_values.remove(&id);
    emitted_byte_values.remove(&id);
    emitted_unresolved_values.remove(&id);
    pending_unresolved_values.remove(&id);
}

pub(crate) fn deterministic_pcode_temp_path() -> String {
    "C:\\Windows\\Temp\\".to_string()
}

pub(crate) fn ensure_pcode_trailing_backslash(path: &str) -> String {
    if path.ends_with('\\') || path.ends_with('/') {
        path.to_string()
    } else {
        format!("{path}\\")
    }
}
