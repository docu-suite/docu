use std::f64::consts::PI;

use docu_core::excel::{CellRef, Value};

use super::display_utils::format_number;
use super::result_utils::{
    excel_div_zero_error, excel_num_error, number_result, partial_text_result,
};
use super::{EvalResult, EvalStatus, Interpreter, binder};
use crate::parser::Expr;

impl Interpreter {
    pub(super) fn radians_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let degrees = match self.eval_bound_number_arg_or_error(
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
        let value = degrees.to_radians();
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn sqrt_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let arg = match self.eval_bound_number_arg_or_default(
            current,
            args,
            binding,
            0,
            0.0,
            interactive,
        ) {
            Some(value) => value,
            None => return partial_text_result(original_text),
        };
        number_result(arg.sqrt().floor())
    }

    pub(super) fn sqrtpi_handler(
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
        let result = (number * PI).sqrt();
        if !result.is_finite() {
            return excel_num_error();
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result),
            format_number(result),
        )
    }

    pub(super) fn unary_math_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        operation: fn(f64) -> f64,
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
        let result = operation(number);
        if !result.is_finite() {
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Error("#NUM!".to_string()),
                "#NUM!",
            );
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result),
            format_number(result),
        )
    }

    pub(super) fn log_handler(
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
        let base = match self.eval_bound_optional_number_arg_or_error(
            current,
            args,
            binding,
            1,
            10.0,
            interactive,
            original_text,
        ) {
            Ok(value) => value,
            Err(result) => return result,
        };
        if number <= 0.0 || base <= 0.0 || (base - 1.0).abs() <= f64::EPSILON {
            return excel_num_error();
        }
        let result = number.log(base);
        if !result.is_finite() {
            return excel_num_error();
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result),
            format_number(result),
        )
    }

    pub(super) fn atan2_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let x = match self.eval_bound_number_arg_or_error(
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
        let y = match self.eval_bound_number_arg_or_error(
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
        if x == 0.0 && y == 0.0 {
            return excel_div_zero_error();
        }
        let result = y.atan2(x);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result),
            format_number(result),
        )
    }

    pub(super) fn power_handler(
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
        let power = match self.eval_bound_number_arg_or_error(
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
        let result = number.powf(power);
        if !result.is_finite() {
            return excel_num_error();
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result),
            format_number(result),
        )
    }
}
