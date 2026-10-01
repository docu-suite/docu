use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::display_utils::unwrap_str_literal;
use super::result_utils::{excel_value_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn randbetween_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(low) =
            self.eval_bound_number_arg_or_default(current, args, binding, 0, 0.0, interactive)
        else {
            return EvalResult::new(EvalStatus::PartialEvaluation, Value::Number(0.0), "0");
        };
        let Some(high) =
            self.eval_bound_number_arg_or_default(current, args, binding, 1, low, interactive)
        else {
            return EvalResult::new(EvalStatus::PartialEvaluation, Value::Number(0.0), "0");
        };
        let value = self.environment.rand_between(low as i64, high as i64);
        self.env_result(original_text, value)
    }

    pub(super) fn dialog_box_handler(&mut self, original_text: &str) -> EvalResult {
        let value = self.environment.dialog_box();
        self.env_result(original_text, value)
    }

    pub(super) fn input_handler(&mut self, original_text: &str) -> EvalResult {
        let value = self.environment.input();
        self.env_result(original_text, value)
    }

    pub(super) fn open_dialog_handler(&mut self, original_text: &str) -> EvalResult {
        let value = self.environment.open_dialog();
        self.env_result(original_text, value)
    }

    pub(super) fn save_dialog_handler(&mut self, original_text: &str) -> EvalResult {
        let value = self.environment.save_dialog();
        self.env_result(original_text, value)
    }

    pub(super) fn show_dialog_handler(&mut self, original_text: &str) -> EvalResult {
        let value = self.environment.show_dialog();
        self.env_result(original_text, value)
    }

    pub(super) fn get_workspace_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if let Some(value) = self
            .eval_bound_number_arg(current, args, binding, 0, interactive)
            .and_then(|n| self.environment.get_workspace(n as usize))
        {
            return self.env_result(original_text, value);
        }
        EvalResult::new(
            EvalStatus::PartialEvaluation,
            Value::Text(original_text.to_string()),
            original_text,
        )
    }

    pub(super) fn info_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 1 {
            return partial_text_result(original_text);
        }
        let Some(info_type) = self.eval_bound_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let info_type = unwrap_str_literal(&info_type);
        self.environment
            .info(&info_type)
            .map_or_else(excel_value_error, |value| {
                self.env_result(original_text, value)
            })
    }

    pub(super) fn documents_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let number = self
            .eval_bound_number_arg(current, args, binding, 0, interactive)
            .unwrap_or(1.0) as usize;
        self.env_result(original_text, self.environment.documents(number))
    }

    pub(super) fn get_window_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if let Some(number) = self.eval_bound_number_arg(current, args, binding, 0, interactive) {
            let workbook = self.workbook.name().to_string();
            let sheet = current.sheet.clone().unwrap_or_default();
            if let Some(value) = self
                .environment
                .get_window(&workbook, &sheet, number as usize)
            {
                return self.env_result(original_text, value);
            }
        }
        EvalResult::new(
            EvalStatus::PartialEvaluation,
            Value::Text(original_text.to_string()),
            original_text,
        )
    }

    pub(super) fn get_document_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if let Some(number) = self.eval_bound_number_arg(current, args, binding, 0, interactive) {
            let workbook = self.workbook.name().to_string();
            let sheet = current.sheet.clone().unwrap_or_default();
            if let Some(value) = self
                .environment
                .get_document(&workbook, &sheet, number as usize)
            {
                return self.env_result(original_text, value);
            }
        }
        EvalResult::new(EvalStatus::PartialEvaluation, Value::Blank, "")
    }

    pub(super) fn get_workbook_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if let Some(number) = self.eval_bound_number_arg(current, args, binding, 0, interactive) {
            let workbook = self.workbook.name().to_string();
            if let Some(value) = self.environment.get_workbook(&workbook, number as usize) {
                return self.env_result(original_text, value);
            }
        }
        EvalResult::new(
            EvalStatus::PartialEvaluation,
            Value::Text(original_text.to_string()),
            original_text,
        )
    }

    pub(super) fn windows_handler(&mut self, original_text: &str) -> EvalResult {
        let workbook = self.workbook.name().to_string();
        let value = self.environment.windows(&workbook);
        self.env_result(original_text, value)
    }

    pub(super) fn directory_handler(&mut self, original_text: &str) -> EvalResult {
        let value = self.environment.directory();
        self.env_result(original_text, value)
    }
}
