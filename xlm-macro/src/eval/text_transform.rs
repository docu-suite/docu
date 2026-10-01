use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::display_utils::wrap_str_literal;
use super::result_utils::{excel_value_error, partial_text_result};
use super::text_format::{excel_proper_case, excel_trim_spaces, substitute_instance};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn trim_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(arg) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let text = excel_trim_spaces(&arg);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }

    pub(super) fn upper_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(arg) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let text = arg.to_uppercase();
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }

    pub(super) fn lower_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(arg) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let text = arg.to_lowercase();
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }

    pub(super) fn clean_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(arg) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let text = arg
            .chars()
            .filter(|ch| !matches!(*ch as u32, 0..=31))
            .collect::<String>();
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }

    pub(super) fn rept_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let text = match self.eval_bound_string_function_text_arg_or_error(
            current,
            args,
            binding,
            0,
            interactive,
            original_text,
        ) {
            Ok(text) => text,
            Err(result) => return result,
        };
        let count = match self.eval_bound_number_arg_or_error(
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
        if count < 0.0 || count.is_nan() {
            return excel_value_error();
        }
        let value = text.repeat(count.trunc() as usize);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(value.clone()),
            wrap_str_literal(&value, false),
        )
    }

    pub(super) fn proper_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(arg) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let text = excel_proper_case(&arg);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }

    pub(super) fn substitute_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let source = match self.eval_bound_string_function_text_arg_or_error(
            current,
            args,
            binding,
            0,
            interactive,
            original_text,
        ) {
            Ok(source) => source,
            Err(result) => return result,
        };
        let Some(old_text) =
            self.eval_bound_string_function_text_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(new_text) =
            self.eval_bound_string_function_text_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };

        if old_text.is_empty() {
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Text(source.clone()),
                wrap_str_literal(&source, false),
            );
        }
        let value = if args.len() > 3 {
            let instance_num = match self.eval_bound_number_arg_or_error(
                current,
                args,
                binding,
                3,
                interactive,
                original_text,
            ) {
                Ok(value) => value,
                Err(result) => return result,
            };
            let instance_num = instance_num.trunc();
            if instance_num < 1.0 {
                return excel_value_error();
            }
            substitute_instance(&source, &old_text, &new_text, instance_num as usize)
        } else {
            source.replace(&old_text, &new_text)
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(value.clone()),
            wrap_str_literal(&value, false),
        )
    }
}
