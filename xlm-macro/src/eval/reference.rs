use docu_core::excel::{CellRef, Value, format_cell_ref, parse_cell_addr};

use crate::parser::{Expr, ExprKind};

use super::arguments_reference::BoundReferenceOrValue;
use super::display_utils::unwrap_str_literal;
use super::reference_address::{sheet_name_from_value, workbook_sheet_index};
use super::result_utils::{excel_value_error, number_result, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn caller_handler(&mut self, current: &CellRef) -> EvalResult {
        // No useful public XLM CALLER reference was found; keep this to the
        // current macro cell until a caller-stack fixture/oracle justifies more.
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Cell(current.clone()),
            format_cell_ref(current),
        )
    }

    pub(super) fn sheet_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() > 1 {
            return partial_text_result(original_text);
        }
        let sheet_name = if args.is_empty() {
            current.sheet.clone()
        } else if let ExprKind::Range { start, end, .. } = &args[0].kind {
            start
                .resolve(current)
                .and_then(|cell_ref| cell_ref.sheet)
                .or_else(|| end.resolve(current).and_then(|cell_ref| cell_ref.sheet))
                .or_else(|| current.sheet.clone())
        } else {
            match self.eval_bound_reference_or_value_arg(current, args, binding, 0, interactive) {
                BoundReferenceOrValue::Reference(cell_ref) => {
                    cell_ref.sheet.or_else(|| current.sheet.clone())
                }
                BoundReferenceOrValue::Value(evaluated) => {
                    if evaluated.status != EvalStatus::FullEvaluation {
                        return partial_text_result(original_text);
                    }
                    sheet_name_from_value(current, &evaluated.value)
                }
                BoundReferenceOrValue::Missing => {
                    return partial_text_result(original_text);
                }
            }
        };
        let Some(sheet_name) = sheet_name else {
            return excel_value_error();
        };
        let Some(index) = workbook_sheet_index(&self.workbook, &sheet_name) else {
            return excel_value_error();
        };
        number_result(index as f64)
    }

    pub(super) fn get_formula_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.is_empty() {
            return partial_text_result(original_text);
        }
        let Some(cell_ref) = self.eval_bound_reference_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let text = self
            .workbook
            .cell(&cell_ref)
            .and_then(|cell| cell.formula.clone().or_else(|| cell.value.clone()))
            .unwrap_or_default();
        EvalResult::new(EvalStatus::FullEvaluation, Value::Text(text.clone()), text)
    }

    pub(super) fn on_time_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        _original_text: &str,
    ) -> EvalResult {
        if args.len() >= 2 {
            let time = self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::EagerValue,
                0,
                interactive,
            );
            if let Some(next_ref) = self.on_time_target(current, args, binding, interactive) {
                let text = format!("ON.TIME({},{})", time.text, next_ref);
                return EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), text)
                    .with_next(self.get_formula_cell(
                        next_ref.sheet.as_deref().unwrap_or_default(),
                        &next_ref.col,
                        next_ref.row,
                    ));
            }
            let mut texts = vec![time.text];
            texts.extend(self.side_effect_argument_texts(current, &args[1..], interactive));
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                format!("ON.TIME({})", texts.join(",")),
            );
        }
        let texts = self.side_effect_argument_texts(current, args, interactive);
        EvalResult::new(
            EvalStatus::PartialEvaluation,
            Value::Number(0.0),
            format!("ON.TIME({})", texts.join(",")),
        )
    }

    fn on_time_target(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> Option<CellRef> {
        match self.eval_bound_reference_or_value_arg(current, args, binding, 1, interactive) {
            BoundReferenceOrValue::Reference(cell_ref) => Some(cell_ref),
            BoundReferenceOrValue::Value(evaluated) => {
                if evaluated.status != EvalStatus::FullEvaluation {
                    return None;
                }
                let target = unwrap_str_literal(&evaluated.value.display_text());
                parse_cell_addr(&target)
                    .or_else(|| self.reference_from_defined_name(current, &target))
            }
            BoundReferenceOrValue::Missing => None,
        }
    }
}
