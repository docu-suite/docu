use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::display_utils::wrap_str_literal;
use super::result_utils::{excel_value_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder, format_number};

impl Interpreter {
    pub(super) fn replace_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(source) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(new_text) =
            self.eval_bound_string_function_text_arg(current, args, binding, 3, interactive)
        else {
            return partial_text_result(original_text);
        };
        let start_num = match self.eval_bound_number_arg_or_error(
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
        let num_chars = match self.eval_bound_number_arg_or_error(
            current,
            args,
            binding,
            2,
            interactive,
            original_text,
        ) {
            Ok(value) => value,
            Err(result) => return result,
        };
        if start_num < 1.0 || num_chars < 0.0 {
            return excel_value_error();
        }

        let start = (start_num.trunc() as usize).saturating_sub(1);
        let len = num_chars.trunc() as usize;
        let mut chars = source.chars().collect::<Vec<_>>();
        let replace_start = start.min(chars.len());
        let replace_end = replace_start.saturating_add(len).min(chars.len());
        chars.splice(replace_start..replace_end, new_text.chars());
        let value = chars.into_iter().collect::<String>();
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(value.clone()),
            wrap_str_literal(&value, false),
        )
    }

    pub(super) fn mid_handler(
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
        let start = if args.len() > 1 {
            match self.eval_bound_number_arg_or_error(
                current,
                args,
                binding,
                1,
                interactive,
                original_text,
            ) {
                Ok(value) => value,
                Err(result) => return result,
            }
        } else {
            1.0
        };
        let len = if args.len() > 2 {
            match self.eval_bound_number_arg_or_error(
                current,
                args,
                binding,
                2,
                interactive,
                original_text,
            ) {
                Ok(value) => value,
                Err(result) => return result,
            }
        } else {
            0.0
        };
        let start = (start.max(1.0) as usize).saturating_sub(1);
        let len = len.max(0.0) as usize;
        let value = text.chars().skip(start).take(len).collect::<String>();
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(value.clone()),
            value,
        )
    }

    pub(super) fn left_right_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        left: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(source) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let len = if args.len() > 1 {
            match self.eval_bound_number_arg_or_error(
                current,
                args,
                binding,
                1,
                interactive,
                original_text,
            ) {
                Ok(value) => value,
                Err(result) => return result,
            }
        } else {
            1.0
        };
        let len = len.max(0.0) as usize;
        let value = if left {
            source.chars().take(len).collect::<String>()
        } else {
            let count = source.chars().count();
            source.chars().skip(count.saturating_sub(len)).collect()
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(value.clone()),
            value,
        )
    }

    pub(super) fn len_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let arg = match self.eval_bound_string_function_text_arg_or_error(
            current,
            args,
            binding,
            0,
            interactive,
            original_text,
        ) {
            Ok(arg) => arg,
            Err(result) => return result,
        };
        let len = arg.chars().count() as f64;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(len),
            format_number(len),
        )
    }
}
