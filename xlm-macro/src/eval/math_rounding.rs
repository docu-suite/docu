use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::display_utils::format_number;
use super::result_utils::{excel_num_error, number_result, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn round_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        up: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(number) =
            self.eval_bound_number_arg_or_default(current, args, binding, 0, 0.0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let value = if up {
            number.ceil()
        } else {
            let Some(digits) =
                self.eval_bound_number_arg_or_default(current, args, binding, 1, 0.0, interactive)
            else {
                return partial_text_result(original_text);
            };
            let factor = 10f64.powi(digits as i32);
            (number * factor).round() / factor
        };
        number_result(value)
    }

    pub(super) fn rounddown_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let number = match self.eval_bound_number_arg_or_error(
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
        let digits = match self.eval_bound_number_arg_or_error(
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
        let factor = 10f64.powi(digits.trunc() as i32);
        let result = if number < 0.0 {
            (number * factor).ceil() / factor
        } else {
            (number * factor).floor() / factor
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result),
            format_number(result),
        )
    }

    pub(super) fn int_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(number) =
            self.eval_bound_number_arg_or_default(current, args, binding, 0, 0.0, interactive)
        else {
            return partial_text_result(original_text);
        };
        number_result(number.trunc())
    }

    pub(super) fn trunc_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(arg) =
            self.eval_bound_number_arg_or_default(current, args, binding, 0, 0.0, interactive)
        else {
            return partial_text_result(original_text);
        };
        number_result(arg.trunc())
    }

    pub(super) fn quotient_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(numerator) =
            self.eval_bound_number_arg_or_default(current, args, binding, 0, 0.0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(denominator) =
            self.eval_bound_number_arg_or_default(current, args, binding, 1, 1.0, interactive)
        else {
            return partial_text_result(original_text);
        };
        number_result((numerator / denominator).trunc())
    }

    pub(super) fn ceiling_precise_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let number = match self.eval_bound_number_arg_or_error(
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
        let significance = match self.eval_bound_number_arg_or_default(
            current,
            args,
            binding,
            1,
            1.0,
            interactive,
        ) {
            Some(value) => value,
            None => return partial_text_result(original_text),
        };
        let mut significance = significance.abs();
        if significance == 0.0 {
            significance = 1.0;
        }
        let value = if number < 0.0 {
            -((-number / significance).floor() * significance)
        } else {
            (number / significance).ceil() * significance
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn floor_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(numbers) = self.eval_bound_numeric_args(current, args, binding, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(number) = numbers.first().copied() else {
            return partial_text_result(original_text);
        };
        let significance = numbers.get(1).copied().unwrap_or(1.0);
        if significance == 0.0 {
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), "0");
        }
        if number.signum() != significance.signum() {
            return excel_num_error();
        }
        let significance = significance.abs();
        let result = if number < 0.0 {
            -((-number / significance).ceil() * significance)
        } else {
            (number / significance).floor() * significance
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result),
            format_number(result),
        )
    }

    pub(super) fn mround_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let number = match self.eval_bound_number_arg_or_error(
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
        let multiple = match self.eval_bound_number_arg_or_error(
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
        if multiple == 0.0 {
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), "0");
        }
        if number.signum() != multiple.signum() {
            return excel_num_error();
        }
        let result = (number / multiple).round() * multiple;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result),
            format_number(result),
        )
    }

    pub(super) fn parity_round_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        odd: bool,
    ) -> EvalResult {
        let number = match self.eval_bound_number_arg_or_error(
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
        let sign = if number < 0.0 { -1.0 } else { 1.0 };
        let mut value = number.abs().ceil();
        if odd {
            if value as i64 % 2 == 0 {
                value += 1.0;
            }
        } else if value as i64 % 2 != 0 {
            value += 1.0;
        }
        let value = value * sign;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }
}
