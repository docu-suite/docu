use docu_core::excel::{CellRef, DefinedNameValue, Value};

use crate::parser::{Expr, ExprKind, parse_formula};

use super::coercion;
use super::display_utils::unwrap_str_literal;
use super::expr_utils::{arg_type_accepts_reference, expr_references_name};
use super::formula_source::{set_name_display_value, should_store_formula_text_definition};
use super::name_utils::{defined_name_lookup_candidates, runtime_defined_name_key};
use super::reference_utils::format_relative_cell_ref;
use super::result_utils::partial_text_result;
use super::types::MacroCallArgument;
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn delete_name_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let label = if args.is_empty() {
            String::new()
        } else {
            let Some(label) =
                self.eval_bound_defined_name_label_arg(current, args, binding, 0, interactive)
            else {
                return partial_text_result(original_text);
            };
            label
        };
        for candidate in defined_name_lookup_candidates(&label) {
            self.workbook.remove_defined_name(&candidate);
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(0.0),
            format!("DELETE.NAME({label})"),
        )
    }

    pub(super) fn set_name_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        name: &str,
    ) -> EvalResult {
        if args.len() < 2 {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                format!("{name}()"),
            );
        }
        let Some(label) =
            self.eval_bound_defined_name_label_arg(current, args, binding, 0, interactive)
        else {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                format!("{name}()"),
            );
        };
        let direct_cell_ref = args
            .get(1)
            .and_then(|arg| self.reference_from_expr(current, arg));
        let value = if let Some(cell_ref) = direct_cell_ref.as_ref() {
            EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Cell(cell_ref.clone()),
                format_relative_cell_ref(current, cell_ref),
            )
        } else {
            self.preserve_nested_macro_call_stack += 1;
            let value = self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::EagerValue,
                1,
                interactive,
            );
            self.preserve_nested_macro_call_stack =
                self.preserve_nested_macro_call_stack.saturating_sub(1);
            value
        };
        let display_value = direct_cell_ref
            .as_ref()
            .map(|cell_ref| format_relative_cell_ref(current, cell_ref))
            .unwrap_or_else(|| set_name_display_value(&value));
        let status = if direct_cell_ref.is_some() {
            EvalStatus::FullEvaluation
        } else {
            value.status
        };
        if value.has_next_cell() && direct_cell_ref.is_none() {
            self.assign_function_return_to_name(label.clone());
        } else {
            let name_value = match (&value.value, direct_cell_ref) {
                (_, Some(cell_ref)) => DefinedNameValue::Cell(cell_ref),
                (Value::Cell(cell_ref), _) => DefinedNameValue::Cell(cell_ref.clone()),
                _ if value.status != EvalStatus::FullEvaluation
                    && args
                        .get(1)
                        .is_some_and(|expr| expr_references_name(expr, &label)) =>
                {
                    // special case: partial SET.NAME assignments that reference
                    // their own label must not become re-evaluable name formulas.
                    // sha256: b6841194305eaa993aa2c540f9c4cf13f23358bb7e00fd960d881b0c11ca85ce
                    DefinedNameValue::Value(value.value.clone())
                }
                _ if value.status != EvalStatus::FullEvaluation => {
                    let text = value
                        .formula_source()
                        .map(str::to_string)
                        .unwrap_or_else(|| value.text.clone());
                    let formula = if text.trim_start().starts_with('=') {
                        text
                    } else {
                        format!("={text}")
                    };
                    DefinedNameValue::Text(formula)
                }
                (Value::Text(text), _) | (Value::BinaryString { text, .. }, _)
                    if should_store_formula_text_definition(text, args.get(1)) =>
                {
                    DefinedNameValue::Text(text.clone())
                }
                _ => DefinedNameValue::Value(value.value.clone()),
            };
            self.workbook.insert_defined_name(label.clone(), name_value);
        }
        EvalResult::new(
            status,
            Value::Bool(true),
            format!("{name}({label},{display_value})"),
        )
    }

    pub(super) fn argument_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let label = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::MacroCallArgument,
            0,
            interactive,
        );
        let label = unwrap_str_literal(&label.value.display_text());
        if label.trim().is_empty() {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(original_text.to_string()),
                original_text,
            );
        }

        let arg_type = self
            .eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::MacroCallArgument,
                1,
                interactive,
            )
            .value;
        let arg_type = coercion::coerce_number(&arg_type).map(|value| value as u32);
        let Some(call_arg) = self.pop_macro_call_argument() else {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(original_text.to_string()),
                original_text,
            );
        };

        let value_result =
            self.evaluate_macro_call_argument(current, call_arg, arg_type, interactive);

        let lname = runtime_defined_name_key(&label);
        let name_value = match &value_result.value {
            Value::Cell(cell_ref) => DefinedNameValue::Cell(cell_ref.clone()),
            _ if value_result.status != EvalStatus::FullEvaluation => DefinedNameValue::Text(
                value_result
                    .formula_source()
                    .map(str::to_string)
                    .unwrap_or_else(|| value_result.text.clone()),
            ),
            _ => DefinedNameValue::Value(value_result.value.clone()),
        };
        self.workbook.insert_defined_name(lname.clone(), name_value);

        EvalResult::new(
            value_result.status,
            Value::Number(0.0),
            format!("ARGUMENT({lname},{})", value_result.text_unwrapped()),
        )
    }

    fn evaluate_macro_call_argument(
        &mut self,
        current: &CellRef,
        call_arg: MacroCallArgument,
        arg_type: Option<u32>,
        interactive: bool,
    ) -> EvalResult {
        // XLM ARGUMENT type code 8 declares a reference argument. Preserve the
        // caller's reference so helpers such as ABSREF can walk payload tables.
        if call_arg.mode == binder::ArgumentMode::MacroCallArgument
            && arg_type_accepts_reference(arg_type)
            && let Some(reference) = call_arg.reference
        {
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Cell(reference.clone()),
                format_relative_cell_ref(current, &reference),
            );
        }
        self.evaluate(&call_arg.caller, &call_arg.expr, interactive)
    }

    pub(super) fn evaluate_text_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let text = if let Some(text) = self.evaluate_text_source(current, args.first()) {
            text
        } else {
            let arg = self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::EagerValue,
                0,
                interactive,
            );
            if arg.status != EvalStatus::FullEvaluation {
                return EvalResult::new(
                    EvalStatus::PartialEvaluation,
                    Value::Text(original_text.to_string()),
                    original_text,
                );
            }
            arg.text_unwrapped()
        };
        let formula = if text.trim_start().starts_with('=') {
            text
        } else {
            format!("={text}")
        };
        if let Ok(expr) = parse_formula(&formula) {
            if let Some(cell_ref) = self.reference_from_expr(current, &expr) {
                // special case: evaluated text can produce a callable macro-cell
                // reference instead of the target cell's current value.
                // sha256: 183c5aea9df8593655fd87a3d3b1a0492f9e0402e25cfac92c2fbe717ea60dab
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    Value::Cell(cell_ref.clone()),
                    format_relative_cell_ref(current, &cell_ref),
                );
            }
            self.evaluate_reparsed_formula_expr(current, &expr, interactive)
        } else {
            EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(original_text.to_string()),
                original_text,
            )
        }
    }

    fn evaluate_text_source(&self, current: &CellRef, arg: Option<&Expr>) -> Option<String> {
        let arg = arg?;
        match &arg.kind {
            ExprKind::Text(text) => Some(text.clone()),
            ExprKind::Name(name) | ExprKind::DefinedName { name, .. } => {
                let value = self.workbook.defined_name(&name.to_ascii_lowercase())?;
                match value {
                    DefinedNameValue::Text(text) => Some(text.clone()),
                    DefinedNameValue::Value(Value::Text(text)) => Some(text.clone()),
                    DefinedNameValue::Value(Value::BinaryString { text, .. }) => Some(text.clone()),
                    DefinedNameValue::Cell(cell_ref) => {
                        Some(format_relative_cell_ref(current, cell_ref))
                    }
                    DefinedNameValue::Value(Value::Cell(cell_ref)) => {
                        Some(format_relative_cell_ref(current, cell_ref))
                    }
                    DefinedNameValue::Value(value) => Some(value.display_text()),
                }
            }
            _ => None,
        }
    }
}
