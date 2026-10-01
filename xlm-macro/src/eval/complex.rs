use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::coercion;
use super::complex_value::{
    ComplexValue, complex_cos, complex_exp, complex_from_value, complex_ln, complex_log2,
    complex_log10, complex_sin, complex_sqrt, complex_text_result,
};
use super::display_utils::format_number;
use super::result_utils::{
    excel_div_zero_error, excel_num_error, excel_value_error, partial_text_result,
};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn complex_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let real = match self.eval_bound_number_arg_or_error(
            current,
            args,
            binding,
            0,
            interactive,
            original_text,
        ) {
            Ok(real) => real,
            Err(result) => return result,
        };
        let imaginary = match self.eval_bound_number_arg_or_error(
            current,
            args,
            binding,
            1,
            interactive,
            original_text,
        ) {
            Ok(imaginary) => imaginary,
            Err(result) => return result,
        };
        let suffix = if args.len() > 2 {
            let Some(suffix) =
                self.eval_bound_string_function_text_arg(current, args, binding, 2, interactive)
            else {
                return partial_text_result(original_text);
            };
            match suffix.as_str() {
                "i" => 'i',
                "j" => 'j',
                _ => return excel_value_error(),
            }
        } else {
            'i'
        };
        if !real.is_finite() || !imaginary.is_finite() {
            return excel_value_error();
        }
        complex_text_result(ComplexValue::new(real, imaginary, suffix))
    }

    pub(super) fn complex_part_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        real_part: bool,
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
        let number = if real_part {
            value.real
        } else {
            value.imaginary
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(number),
            format_number(number),
        )
    }

    pub(super) fn imabs_handler(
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
        let number = value.real.hypot(value.imaginary);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(number),
            format_number(number),
        )
    }

    pub(super) fn imargument_handler(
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
        if value.real == 0.0 && value.imaginary == 0.0 {
            return excel_div_zero_error();
        }
        let number = value.imaginary.atan2(value.real);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(number),
            format_number(number),
        )
    }

    pub(super) fn imconjugate_handler(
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
        complex_text_result(ComplexValue::new(
            value.real,
            -value.imaginary,
            value.suffix,
        ))
    }

    fn im_unary_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        operation: fn(ComplexValue) -> Option<ComplexValue>,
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
        match operation(value) {
            Some(value) => complex_text_result(value),
            None => excel_num_error(),
        }
    }

    pub(super) fn imcos_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        self.im_unary_handler(
            current,
            args,
            binding,
            interactive,
            original_text,
            complex_cos,
        )
    }

    pub(super) fn imexp_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        self.im_unary_handler(
            current,
            args,
            binding,
            interactive,
            original_text,
            complex_exp,
        )
    }

    pub(super) fn imln_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        self.im_unary_handler(
            current,
            args,
            binding,
            interactive,
            original_text,
            complex_ln,
        )
    }

    pub(super) fn imlog10_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        self.im_unary_handler(
            current,
            args,
            binding,
            interactive,
            original_text,
            complex_log10,
        )
    }

    pub(super) fn imlog2_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        self.im_unary_handler(
            current,
            args,
            binding,
            interactive,
            original_text,
            complex_log2,
        )
    }

    pub(super) fn imsin_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        self.im_unary_handler(
            current,
            args,
            binding,
            interactive,
            original_text,
            complex_sin,
        )
    }

    pub(super) fn imsqrt_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        self.im_unary_handler(
            current,
            args,
            binding,
            interactive,
            original_text,
            complex_sqrt,
        )
    }

    pub(super) fn eval_complex_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
        _original_text: &str,
    ) -> Option<Result<ComplexValue, EvalResult>> {
        let value = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        if value.status != EvalStatus::FullEvaluation {
            return None;
        }
        Some(match complex_from_value(&value.value) {
            Some(value) => Ok(value),
            None => Err(if coercion::coerce_number(&value.value).is_some() {
                excel_num_error()
            } else {
                excel_value_error()
            }),
        })
    }
}
