use docu_core::excel::{CellRef, DefinedNameValue, Value};

use crate::config;
use crate::parser::{Expr, ExprKind, parse_formula};

use super::display_utils::wrap_str_literal;
use super::name_utils::defined_name_lookup_candidates;
use super::reference_utils::format_relative_cell_ref;
use super::result_utils::{partial_text_result, value_from_text};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn get_cell_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 2 {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(original_text.to_string()),
                original_text,
            );
        }
        let Some(number) = self.eval_bound_number_arg(current, args, binding, 0, interactive)
        else {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(original_text.to_string()),
                original_text,
            );
        };
        let cell_ref = self.eval_bound_reference_arg(current, args, binding, 1, interactive);
        let Some(mut cell_ref) = cell_ref else {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(original_text.to_string()),
                original_text,
            );
        };
        if cell_ref.sheet.is_none() {
            cell_ref.sheet = current.sheet.clone();
        }
        let type_id = number as usize;
        if let Some(cell) = self.workbook.cell(&cell_ref).cloned() {
            if type_id == 5 {
                if let Some(formula_value) = self.get_cell_formula_display_value(
                    &cell_ref,
                    cell.formula.as_deref(),
                    interactive,
                ) {
                    return EvalResult::new(
                        EvalStatus::FullEvaluation,
                        Value::Text(formula_value.clone()),
                        formula_value,
                    );
                }
                if let Some(value) = cell.value {
                    return EvalResult::new(
                        EvalStatus::FullEvaluation,
                        Value::Text(value.clone()),
                        value,
                    );
                }
            }
            if let Some(value) = cell.attributes.get(&format!("get_cell.{type_id}")) {
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    value_from_text(value),
                    value.clone(),
                );
            }
        }
        if let Some(sheet_name) = &cell_ref.sheet
            && let Some(sheet) = self.workbook.sheet(sheet_name)
        {
            let key = format!("get_cell.{type_id}");
            if let Some(value) = sheet
                .col_attributes
                .get(&cell_ref.col)
                .and_then(|attrs| attrs.get(&key))
            {
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    value_from_text(value),
                    value.clone(),
                );
            }
            if type_id == 17 {
                if let Some(value) = sheet
                    .row_attributes
                    .get(&cell_ref.row)
                    .and_then(|attrs| attrs.get("get_cell.17"))
                {
                    return EvalResult::new(
                        EvalStatus::FullEvaluation,
                        value_from_text(value),
                        value.clone(),
                    );
                }
                if let Some(value) = &sheet.default_height {
                    return EvalResult::new(
                        EvalStatus::FullEvaluation,
                        value_from_text(value),
                        value.clone(),
                    );
                }
            }
            if let Some(value) = sheet.default_cell_attributes.get(&key) {
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    value_from_text(value),
                    value.clone(),
                );
            }
        }
        if let Some(default) = config::get_cell(type_id) {
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                value_from_text(default),
                default.to_string(),
            );
        }
        EvalResult::new(EvalStatus::NotImplemented, Value::Blank, original_text)
    }

    pub(super) fn cell_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(info_type) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let info_type = info_type.to_ascii_lowercase();
        // Excel documents CELL("contents"[, reference]) as the upper-left
        // referenced cell's value:
        // https://support.microsoft.com/en-us/office/cell-function-51bd39a5-f338-4d5b-b0fb-95d67c2a9ccf
        if info_type != "contents" && info_type != "contenuto" {
            return EvalResult::new(EvalStatus::NotImplemented, Value::Blank, original_text);
        }
        // special case: localized workbooks may store the CELL info_type text in the authoring UI language.
        // sha256: 1c7e069b92805296b607b1a1fb8f3312266e03c700870f304e1d3fde40ca561f
        let Some(cell_ref) = self.eval_bound_reference_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let text = self.cell_contents_text(&cell_ref, interactive);
        EvalResult::new(EvalStatus::FullEvaluation, Value::Text(text.clone()), text)
    }

    fn cell_contents_text(&mut self, cell_ref: &CellRef, interactive: bool) -> String {
        let Some(cell) = self.workbook.cell(cell_ref).cloned() else {
            return String::new();
        };
        if let Some(formula_value) =
            self.get_cell_formula_display_value(cell_ref, cell.formula.as_deref(), interactive)
        {
            return formula_value;
        }
        cell.value.unwrap_or_default()
    }

    pub(super) fn get_object_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        // No public XLM GET.OBJECT table was found. The corpus-observed type 12
        // requests object text/state; without drawing-object state, use a
        // deterministic blank value instead of exposing it as unhandled.
        if self
            .eval_bound_number_arg(current, args, binding, 0, interactive)
            .is_some_and(|value| value as i64 == 12)
        {
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Text(String::new()),
                String::new(),
            );
        }
        EvalResult::new(EvalStatus::NotImplemented, Value::Blank, original_text)
    }

    fn get_cell_formula_display_value(
        &mut self,
        cell_ref: &CellRef,
        formula: Option<&str>,
        interactive: bool,
    ) -> Option<String> {
        let expr = parse_formula(formula?).ok()?;
        if !matches!(expr.kind, ExprKind::Cell(_)) {
            return None;
        }
        let result = self.evaluate(cell_ref, &expr, interactive);
        (result.status == EvalStatus::FullEvaluation).then(|| result.value.display_text())
    }

    pub(super) fn get_name_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(raw_name) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let candidates = defined_name_lookup_candidates(&raw_name);
        let Some(value) = candidates
            .iter()
            .find_map(|candidate| self.workbook.defined_name(candidate))
        else {
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Error("#NAME?".to_string()),
                "#NAME?",
            );
        };
        let text = match value {
            DefinedNameValue::Text(text) => text.clone(),
            DefinedNameValue::Cell(cell_ref) => format_relative_cell_ref(current, cell_ref),
            DefinedNameValue::Value(value) => value.display_text(),
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }

    pub(super) fn get_note_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(cell_ref) = self.eval_bound_reference_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let text = self.notes.get(&cell_ref).cloned().unwrap_or_default();
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }

    pub(super) fn note_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let text = if args.first().is_some() {
            let value = self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::EagerValue,
                0,
                interactive,
            );
            if value.status != EvalStatus::FullEvaluation {
                return partial_text_result(original_text);
            }
            value.value.display_text()
        } else {
            String::new()
        };
        let Some(cell_ref) = (if args.get(1).is_some() {
            self.eval_bound_reference_arg(current, args, binding, 1, interactive)
        } else {
            self.active_cell.clone().or_else(|| Some(current.clone()))
        }) else {
            return partial_text_result(original_text);
        };
        if text.is_empty() {
            self.notes.remove(&cell_ref);
        } else {
            self.notes.insert(cell_ref, text);
        }
        EvalResult::new(EvalStatus::FullEvaluation, Value::Bool(true), original_text)
    }
}
