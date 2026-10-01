use docu_core::excel::{
    CellRef, Value, column_to_index, index_to_column, parse_a1_cell_addr, parse_a1_range_addr,
    parse_cell_addr, parse_r1c1_cell_addr, parse_r1c1_range_addr, parse_range_addr,
};

use crate::parser::{Expr, ParsedCellRef};

use super::display_utils::wrap_str_literal;
use super::reference_address::{
    address_a1_local, address_r1c1_local, address_sheet_prefix, apply_r1c1_offset,
    format_r1c1_relative_offset,
};
use super::reference_utils::format_relative_cell_ref;
use super::result_utils::{excel_ref_error, excel_value_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn absref_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if let Some(base) = self.eval_bound_reference_arg(current, args, binding, 1, interactive) {
            let Some(offset_text) =
                self.eval_bound_text_arg(current, args, binding, 0, interactive)
            else {
                return partial_text_result(original_text);
            };
            if let Some(result) = apply_r1c1_offset(&base, &offset_text) {
                if let Some(cell_ref) = parse_cell_addr(&result) {
                    return EvalResult::new(
                        EvalStatus::FullEvaluation,
                        Value::Cell(cell_ref),
                        result,
                    );
                }
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    Value::Text(result.clone()),
                    result,
                );
            }
        }
        EvalResult::new(
            EvalStatus::PartialEvaluation,
            Value::Text(original_text.to_string()),
            original_text,
        )
    }

    pub(super) fn relref_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(target) =
            self.eval_nth_bound_reference_arg(current, args, binding, 0, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(base) =
            self.eval_nth_bound_reference_arg(current, args, binding, 1, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        if target.sheet != base.sheet {
            return partial_text_result(original_text);
        }
        let Some(text) = format_r1c1_relative_offset(&base, &target) else {
            return partial_text_result(original_text);
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }

    pub(super) fn deref_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(reference) = self.eval_bound_reference_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        self.evaluate_cell(current, &ParsedCellRef::A1(reference), interactive)
    }

    pub(super) fn reftext_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let reference = self.eval_bound_arg(
            current,
            args,
            binding,
            binder::ArgumentMode::Reference,
            0,
            interactive,
        );
        let text = match &reference.value {
            Value::Cell(cell_ref) => format_relative_cell_ref(current, cell_ref),
            Value::Range(range) => {
                let start = format_relative_cell_ref(current, &range.start);
                let end = format_relative_cell_ref(current, &range.end);
                format!("{start}:{end}")
            }
            _ => return partial_text_result(original_text),
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }

    pub(super) fn textref_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(text) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if let Some(mut cell_ref) = parse_cell_addr(&text) {
            if cell_ref.sheet.is_none() {
                cell_ref.sheet = current.sheet.clone();
            }
            let display = format_relative_cell_ref(current, &cell_ref);
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Cell(cell_ref), display);
        }

        if let Some(mut range) = parse_range_addr(&text) {
            if range.start.sheet.is_none() {
                range.start.sheet = current.sheet.clone();
            }
            if range.end.sheet.is_none() {
                range.end.sheet = range.start.sheet.clone();
            }
            let start = format_relative_cell_ref(current, &range.start);
            let end = format_relative_cell_ref(current, &range.end);
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Range(range),
                format!("{start}:{end}"),
            );
        }

        partial_text_result(original_text)
    }

    pub(super) fn address_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let row_num = match self.eval_bound_number_arg_or_error(
            current,
            args,
            binding,
            0,
            interactive,
            original_text,
        ) {
            Ok(value) => value,
            Err(result) => return result,
        };
        let col_num = match self.eval_bound_number_arg_or_error(
            current,
            args,
            binding,
            1,
            interactive,
            original_text,
        ) {
            Ok(value) => value,
            Err(result) => return result,
        };
        let row_num = row_num.trunc() as u32;
        let col_num = col_num.trunc() as u32;
        let Some(col_name) = index_to_column(col_num) else {
            return excel_value_error();
        };
        if row_num == 0 {
            return excel_value_error();
        }
        // Microsoft documents ADDRESS(row_num,column_num,[abs_num],[a1],[sheet_text])
        // with abs_num 1..4 selecting absolute/relative row/column output.
        let abs_num = args
            .get(2)
            .and_then(|_| self.eval_bound_number_arg(current, args, binding, 2, interactive))
            .unwrap_or(1.0)
            .trunc() as i32;
        let a1_style = args
            .get(3)
            .and_then(|_| self.eval_bound_bool_arg(current, args, binding, 3, interactive))
            .unwrap_or(true);
        let sheet = args
            .get(4)
            .and_then(|_| self.eval_bound_text_arg(current, args, binding, 4, interactive));
        let local = if a1_style {
            address_a1_local(&col_name, row_num, abs_num)
        } else {
            address_r1c1_local(row_num, col_num, abs_num)
        };
        let Some(local) = local else {
            return excel_value_error();
        };
        let value = match sheet {
            Some(sheet) if !sheet.is_empty() => {
                format!("{}!{local}", address_sheet_prefix(&sheet))
            }
            _ => local,
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(value.clone()),
            value,
        )
    }

    pub(super) fn indirect_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if let Some(reference_text) =
            self.eval_bound_text_arg(current, args, binding, 0, interactive)
        {
            let a1_style = args
                .get(1)
                .and_then(|_| self.eval_bound_bool_arg(current, args, binding, 1, interactive))
                .unwrap_or(true);
            let parse_cell = if a1_style {
                parse_a1_cell_addr
            } else {
                parse_r1c1_cell_addr
            };
            let parse_range = if a1_style {
                parse_a1_range_addr
            } else {
                parse_r1c1_range_addr
            };
            if let Some(mut cell_ref) = parse_cell(&reference_text) {
                if cell_ref.sheet.is_none() {
                    cell_ref.sheet = current.sheet.clone();
                }
                return self.indirect_cell_result(&cell_ref);
            }
            if let Some(mut range) = parse_range(&reference_text) {
                if range.start.sheet.is_none() {
                    range.start.sheet = current.sheet.clone();
                }
                if range.end.sheet.is_none() {
                    range.end.sheet = range.start.sheet.clone();
                }
                let start = format_relative_cell_ref(current, &range.start);
                let end = format_relative_cell_ref(current, &range.end);
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    Value::Range(range),
                    format!("{start}:{end}"),
                );
            }
            if let Some(cell_ref) = self.reference_from_defined_name(current, &reference_text) {
                return self.indirect_cell_result(&cell_ref);
            }
            return excel_ref_error();
        }
        EvalResult::new(
            EvalStatus::PartialEvaluation,
            Value::Text(original_text.to_string()),
            original_text,
        )
    }

    fn indirect_cell_result(&self, cell_ref: &CellRef) -> EvalResult {
        let value = self
            .workbook
            .cell(cell_ref)
            .and_then(|cell| cell.value.clone())
            .unwrap_or_default();
        let typed_value = if value.is_empty() {
            Value::Blank
        } else {
            Value::Text(value.clone())
        };
        EvalResult::new(EvalStatus::FullEvaluation, typed_value, value)
    }

    pub(super) fn offset_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 3 {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(original_text.to_string()),
                original_text,
            );
        }
        let base = self.eval_bound_reference_arg(current, args, binding, 0, interactive);
        let row_offset = self.eval_bound_number_arg(current, args, binding, 1, interactive);
        let col_offset = self.eval_bound_number_arg(current, args, binding, 2, interactive);
        if let (Some(base), Some(row_offset), Some(col_offset)) = (base, row_offset, col_offset) {
            if let Some(col_index) = column_to_index(&base.col) {
                let row = (base.row as i32 + row_offset as i32).max(1) as u32;
                let col = (col_index as i32 + col_offset as i32).max(1) as u32;
                if let Some(col) = index_to_column(col) {
                    let cell_ref = CellRef::new(base.sheet.clone(), col, row);
                    let next = self.get_formula_cell(
                        cell_ref.sheet.as_deref().unwrap_or_default(),
                        &cell_ref.col,
                        cell_ref.row,
                    );
                    return EvalResult::new(
                        EvalStatus::FullEvaluation,
                        Value::Cell(cell_ref),
                        original_text,
                    )
                    .with_next(next);
                }
            }
        }
        EvalResult::new(
            EvalStatus::PartialEvaluation,
            Value::Text(original_text.to_string()),
            original_text,
        )
    }
}
