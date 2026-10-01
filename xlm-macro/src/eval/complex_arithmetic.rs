use super::complex_value::{
    ComplexValue, complex_power, complex_suffixes_compatible, complex_text_result,
};
use docu_core::excel::CellRef;

use crate::parser::Expr;

use super::result_utils::{excel_num_error, excel_value_error, partial_text_result};
use super::{EvalResult, Interpreter, binder};

impl Interpreter {
    pub(super) fn impower_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(value) =
            self.eval_complex_arg(current, args, binding, 0, interactive, original_text)
        else {
            return partial_text_result(original_text);
        };
        let value = match value {
            Ok(value) => value,
            Err(error) => return error,
        };
        let power = match self.eval_bound_finite_number_arg_or_error(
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
        match complex_power(value, power) {
            Some(value) => complex_text_result(value),
            None => excel_num_error(),
        }
    }

    pub(super) fn imsum_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) =
            self.eval_complex_args(current, args, binding, interactive, original_text)
        else {
            return partial_text_result(original_text);
        };
        let values = match values {
            Ok(values) => values,
            Err(error) => return error,
        };
        let suffix = values.first().map(|value| value.suffix).unwrap_or('i');
        let mut real = 0.0;
        let mut imaginary = 0.0;
        for value in values {
            real += value.real;
            imaginary += value.imaginary;
        }
        complex_text_result(ComplexValue::new(real, imaginary, suffix))
    }

    pub(super) fn imsub_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(left) =
            self.eval_complex_arg(current, args, binding, 0, interactive, original_text)
        else {
            return partial_text_result(original_text);
        };
        let left = match left {
            Ok(left) => left,
            Err(error) => return error,
        };
        let Some(right) =
            self.eval_complex_arg(current, args, binding, 1, interactive, original_text)
        else {
            return partial_text_result(original_text);
        };
        let right = match right {
            Ok(right) => right,
            Err(error) => return error,
        };
        if !complex_suffixes_compatible(left, right) {
            return excel_value_error();
        }
        complex_text_result(ComplexValue::new(
            left.real - right.real,
            left.imaginary - right.imaginary,
            left.suffix,
        ))
    }

    pub(super) fn improduct_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) =
            self.eval_complex_args(current, args, binding, interactive, original_text)
        else {
            return partial_text_result(original_text);
        };
        let values = match values {
            Ok(values) => values,
            Err(error) => return error,
        };
        let suffix = values.first().map(|value| value.suffix).unwrap_or('i');
        let mut real = 1.0;
        let mut imaginary = 0.0;
        for value in values {
            let next_real = real * value.real - imaginary * value.imaginary;
            let next_imaginary = real * value.imaginary + imaginary * value.real;
            real = next_real;
            imaginary = next_imaginary;
        }
        complex_text_result(ComplexValue::new(real, imaginary, suffix))
    }

    pub(super) fn imdiv_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(left) =
            self.eval_complex_arg(current, args, binding, 0, interactive, original_text)
        else {
            return partial_text_result(original_text);
        };
        let left = match left {
            Ok(left) => left,
            Err(error) => return error,
        };
        let Some(right) =
            self.eval_complex_arg(current, args, binding, 1, interactive, original_text)
        else {
            return partial_text_result(original_text);
        };
        let right = match right {
            Ok(right) => right,
            Err(error) => return error,
        };
        if !complex_suffixes_compatible(left, right) {
            return excel_value_error();
        }
        let denominator = right.real * right.real + right.imaginary * right.imaginary;
        if denominator == 0.0 {
            return excel_num_error();
        }
        let real = (left.real * right.real + left.imaginary * right.imaginary) / denominator;
        let imaginary = (left.imaginary * right.real - left.real * right.imaginary) / denominator;
        complex_text_result(ComplexValue::new(real, imaginary, left.suffix))
    }

    fn eval_complex_args(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> Option<Result<Vec<ComplexValue>, EvalResult>> {
        let mut values = Vec::new();
        let mut suffix = None;
        for index in 0..args.len() {
            let value =
                self.eval_complex_arg(current, args, binding, index, interactive, original_text)?;
            let value = match value {
                Ok(value) => value,
                Err(error) => return Some(Err(error)),
            };
            if let Some(expected) = suffix {
                if value.imaginary != 0.0 && value.suffix != expected {
                    return Some(Err(excel_value_error()));
                }
            } else if value.imaginary != 0.0 {
                suffix = Some(value.suffix);
            }
            values.push(value);
        }
        Some(Ok(values))
    }
}
