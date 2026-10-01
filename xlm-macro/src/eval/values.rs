use docu_core::excel::{CellRef, DefinedNameValue, RangeRef, Value, parse_cell_addr};

use crate::parser::{ParsedCellRef, parse_formula};

use super::byte_string::display_text_or_bytes;
use super::display_utils::wrap_str_literal;
use super::formula_source::{
    format_formula_source_parts, formula_source_parts_value_text,
    should_use_cached_value_for_literal_formula, should_use_cached_value_for_partial_formula,
};
use super::name_utils::runtime_defined_name_key;
use super::{EvalResult, EvalStatus, Interpreter};

impl Interpreter {
    pub(super) fn evaluate_cell(
        &mut self,
        current: &CellRef,
        parsed: &ParsedCellRef,
        interactive: bool,
    ) -> EvalResult {
        let Some(cell_ref) = parsed.resolve(current) else {
            self.record_unresolved_value(
                format!("cell-reference:{current}:{parsed:?}"),
                format!("cell-reference: {parsed:?} could not resolve relative to {current}; using blank partial value"),
            );
            return EvalResult::new(EvalStatus::PartialEvaluation, Value::Blank, "");
        };
        let Some(cell) = self.workbook.cell(&cell_ref).cloned() else {
            let key = (
                cell_ref.sheet.clone().unwrap_or_default(),
                cell_ref.local_addr(),
            );
            if self.cell_with_unsuccessful_set.contains(&key) && interactive {
                return EvalResult::new(
                    EvalStatus::PartialEvaluation,
                    Value::Blank,
                    cell_ref.local_addr(),
                );
            }
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Blank, "");
        };

        if cell.formula.is_some()
            && !cell.is_set
            && let Some(value) = self.evaluated_values.get(&cell_ref).cloned()
        {
            let text = match &value {
                Value::Text(text) => wrap_str_literal(text, true),
                Value::BinaryString { text, bytes } => display_text_or_bytes(text, Some(bytes)),
                other => other.display_text(),
            };
            return EvalResult::new(EvalStatus::FullEvaluation, value, text);
        }

        if let Some(value) = cell.value {
            if cell.is_set {
                if let Some(parts) = cell.formula_source_parts {
                    let text = formula_source_parts_value_text(&parts);
                    let source = format_formula_source_parts(&parts, "&");
                    return EvalResult::new(
                        EvalStatus::PartialEvaluation,
                        Value::Text(text.clone()),
                        wrap_str_literal(&text, true),
                    )
                    .with_formula_source_parts(source, parts);
                }
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    Value::Text(value.clone()),
                    wrap_str_literal(&value, true),
                );
            }
            if let Some(formula) = cell.formula.clone()
                && value != formula
            {
                if let Ok(expr) = parse_formula(&formula) {
                    let result = self.evaluate(&cell_ref, &expr, false);
                    if should_use_cached_value_for_literal_formula(&expr, &value, &result) {
                        return EvalResult::new(
                            EvalStatus::FullEvaluation,
                            Value::Text(value.clone()),
                            wrap_str_literal(&value, true),
                        );
                    }
                    if result.status == EvalStatus::FullEvaluation {
                        return result;
                    }
                    if should_use_cached_value_for_partial_formula(&formula, &result.text) {
                        return EvalResult::new(
                            EvalStatus::FullEvaluation,
                            Value::Text(value.clone()),
                            wrap_str_literal(&value, true),
                        );
                    }
                    return result;
                } else {
                    return EvalResult::new(
                        EvalStatus::FullEvaluation,
                        Value::Text(formula.clone()),
                        wrap_str_literal(&formula, false),
                    );
                }
            }
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Text(value.clone()),
                wrap_str_literal(&value, true),
            );
        }

        if let Some(formula) = cell.formula.clone() {
            if let Ok(expr) = parse_formula(&formula) {
                return self.evaluate(&cell_ref, &expr, false);
            }
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Text(formula.clone()),
                wrap_str_literal(&formula, false),
            );
        }

        // Excel cell references to existing empty cells evaluate as blank values.
        EvalResult::new(EvalStatus::FullEvaluation, Value::Blank, "")
    }

    pub(super) fn evaluate_range(
        &mut self,
        current: &CellRef,
        start: &ParsedCellRef,
        end: &ParsedCellRef,
        selected: Option<ParsedCellRef>,
        text: &str,
    ) -> EvalResult {
        let Some(mut start_ref) = start.resolve(current) else {
            self.record_unresolved_value(
                format!("range-start:{current}:{start:?}"),
                format!("range-reference: start {start:?} could not resolve relative to {current}; using symbolic range text"),
            );
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(text.to_string()),
                text,
            );
        };
        let Some(mut end_ref) = end.resolve(current) else {
            self.record_unresolved_value(
                format!("range-end:{current}:{end:?}"),
                format!("range-reference: end {end:?} could not resolve relative to {current}; using symbolic range text"),
            );
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(text.to_string()),
                text,
            );
        };
        if end_ref.sheet.is_none() {
            end_ref.sheet = start_ref.sheet.clone();
        }
        if start_ref.sheet.is_none() {
            start_ref.sheet = current.sheet.clone();
        }
        let selected_ref = selected.and_then(|cell| cell.resolve(current));
        let range = RangeRef {
            start: start_ref,
            end: end_ref,
            selected: selected_ref,
        };
        self.selected_range = Some(range.clone());
        EvalResult::new(EvalStatus::FullEvaluation, Value::Range(range), text)
    }

    pub(super) fn evaluate_defined_name(
        &mut self,
        current: &CellRef,
        name: &str,
        interactive: bool,
    ) -> EvalResult {
        let lname = runtime_defined_name_key(name);
        let Some(value) = self.workbook.defined_name(&lname).cloned() else {
            self.record_unresolved_value(
                format!("defined-name-cell:{}", current.local_addr()),
                format!(
                    "defined-name: {name} is not defined; using symbolic name (further undefined names in this cell are suppressed)"
                ),
            );
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Text(name.to_string()),
                name,
            );
        };
        match value {
            DefinedNameValue::Cell(cell_ref) => {
                let parsed = ParsedCellRef::A1(cell_ref);
                self.evaluate_cell(current, &parsed, interactive)
            }
            DefinedNameValue::Value(value) => {
                let text = value.display_text();
                EvalResult::new(EvalStatus::FullEvaluation, value, text)
            }
            DefinedNameValue::Text(text) => {
                if let Some(cell_ref) = parse_cell_addr(&text) {
                    let parsed = ParsedCellRef::A1(cell_ref);
                    return self.evaluate_cell(current, &parsed, interactive);
                }
                let formula = if text.starts_with('=') {
                    text.clone()
                } else {
                    format!("={text}")
                };
                if let Ok(expr) = parse_formula(&formula) {
                    return self.evaluate_reparsed_formula_expr(current, &expr, interactive);
                }
                EvalResult::new(EvalStatus::FullEvaluation, Value::Text(text.clone()), text)
            }
        }
    }

    pub(super) fn assign_function_return_to_name(&mut self, label: String) {
        if let Some(frame) = self.function_call_stack.last_mut() {
            let return_cell = frame.return_cell.clone();
            frame.return_defined_name = Some(label);
            if let Some(effect) = self.pending_side_effects.iter_mut().rev().find(|effect| {
                effect
                    .function_call_stack
                    .last()
                    .is_some_and(|pending_frame| pending_frame.return_cell == return_cell)
            }) && let Some(pending_frame) = effect.function_call_stack.last_mut()
            {
                pending_frame.return_defined_name = frame.return_defined_name.clone();
            }
        }
    }
}
