use docu_core::excel::{CellRef, Value, format_cell_ref, parse_cell_addr};

use crate::parser::{Expr, ExprKind};

use super::arguments_reference::BoundReferenceOrValue;
use super::byte_string::display_text_or_bytes;
use super::display_utils::wrap_str_literal;
use super::reference_address::{apply_r1c1_offset, first_selection_ref};
use super::reference_utils::format_relative_cell_ref;
use super::result_utils::partial_text_result;
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn active_cell_handler(&mut self, current: &CellRef) -> EvalResult {
        let cell_ref = self.active_cell.clone().unwrap_or_else(|| current.clone());
        if self.active_cell.is_some() {
            if let Some(value) = self.evaluated_values.get(&cell_ref).cloned() {
                let text = match &value {
                    Value::BinaryString { text, bytes } => display_text_or_bytes(text, Some(bytes)),
                    other => wrap_str_literal(&other.display_text(), false),
                };
                return EvalResult::new(EvalStatus::FullEvaluation, value, text);
            }
        }
        let cell_value = self
            .workbook
            .cell(&cell_ref)
            .and_then(|cell| cell.value.as_ref());
        let text = match (self.active_cell.is_some(), cell_value) {
            (_, Some(value)) => wrap_str_literal(value, true),
            // special case: active-selection string tests must see selected blank cells as empty text so row-walking loops can terminate.
            // sha256: 029f0061ac3fb82a63d4a0887b79a8654f110156dd45df066b1bf32c75c22c54
            // sha256: a5ed5b6a208be1397880f5e7922a6b5f58afe0ae38eeb65d344c6e1e50ed5867
            (true, None) => r#""""#.to_string(),
            (false, None) => format_cell_ref(&cell_ref),
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Cell(cell_ref.clone()),
            text,
        )
    }

    pub(super) fn selection_handler(&mut self, current: &CellRef) -> EvalResult {
        let cell_ref = self.active_cell.clone().unwrap_or_else(|| current.clone());
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Cell(cell_ref.clone()),
            format_relative_cell_ref(current, &cell_ref),
        )
    }

    pub(super) fn workbook_select_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.is_empty() {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(original_text.to_string()),
                original_text,
            );
        }
        let Some(sheet_name) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if sheet_name.is_empty() {
            return partial_text_result(original_text);
        }
        self.active_sheet = Some(sheet_name.clone());
        if self.active_cell.is_none() {
            self.active_cell = Some(CellRef::new(Some(sheet_name), "A", 1));
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(0.0),
            original_text,
        )
    }

    pub(super) fn select_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() >= 2 {
            if let Some(cell_ref) = self.selection_arg_cell(current, args, binding, 1, interactive)
            {
                self.active_cell = Some(cell_ref);
            }
        } else if let Some(arg) = args.first() {
            match &arg.kind {
                ExprKind::Range {
                    selected: Some(selected),
                    ..
                } => {
                    self.active_cell = self.selection_cell(selected.resolve(current), current);
                }
                _ => {
                    self.active_cell =
                        self.selection_arg_cell(current, args, binding, 0, interactive);
                }
            }
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(0.0),
            original_text,
        )
    }

    fn selection_arg_cell(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> Option<CellRef> {
        let arg = args.get(index)?;
        match &arg.kind {
            ExprKind::Range {
                selected: Some(selected),
                ..
            } => self.selection_cell(selected.resolve(current), current),
            ExprKind::Empty => None,
            _ => match self.eval_nth_bound_reference_or_value_arg(
                current,
                args,
                binding,
                index,
                index,
                interactive,
            ) {
                BoundReferenceOrValue::Reference(cell_ref) => {
                    self.selection_cell(Some(cell_ref), current)
                }
                BoundReferenceOrValue::Value(evaluated) => self.selection_cell_from_text(
                    &evaluated.text_unwrapped(),
                    self.active_cell.as_ref().unwrap_or(current),
                    current,
                ),
                BoundReferenceOrValue::Missing => None,
            },
        }
    }

    fn selection_cell(&self, cell_ref: Option<CellRef>, current: &CellRef) -> Option<CellRef> {
        let mut cell_ref = cell_ref?;
        if cell_ref.sheet.is_none() {
            cell_ref.sheet = self.active_sheet.clone().or_else(|| current.sheet.clone());
        }
        Some(cell_ref)
    }

    fn selection_cell_from_text(
        &self,
        text: &str,
        base: &CellRef,
        current: &CellRef,
    ) -> Option<CellRef> {
        let reference = first_selection_ref(text);
        let cell_ref = parse_cell_addr(&reference)
            .or_else(|| {
                apply_r1c1_offset(base, &reference).and_then(|local| parse_cell_addr(&local))
            })
            .or_else(|| self.reference_from_defined_name(current, &reference));
        self.selection_cell(cell_ref, current)
    }
}
