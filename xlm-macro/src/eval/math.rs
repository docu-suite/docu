use docu_core::excel::{CellRef, Value};

use crate::parser::{Expr, ParsedCellRef};

use super::coercion;
use super::display_utils::format_number;
use super::reference_utils::expand_range;
use super::result_utils::{number_result, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SumSquaresKind {
    X2MinusY2,
    X2PlusY2,
    XMinusY2,
}

impl Interpreter {
    pub(super) fn product_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let mut total = 1.0;
        for index in 0..args.len() {
            let value = self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::Range,
                index,
                interactive,
            );
            if value.status != EvalStatus::FullEvaluation {
                return EvalResult::new(
                    EvalStatus::PartialEvaluation,
                    Value::Text(original_text.to_string()),
                    original_text,
                );
            }
            total *= self.product_numeric_values(current, value.value, interactive);
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(total),
            format_number(total),
        )
    }

    fn product_numeric_values(
        &mut self,
        current: &CellRef,
        value: Value,
        interactive: bool,
    ) -> f64 {
        match value {
            Value::Array(values) => {
                product_or_zero(values.iter().filter_map(coercion::coerce_number))
            }
            Value::Matrix(rows) => {
                product_or_zero(rows.iter().flatten().filter_map(coercion::coerce_number))
            }
            Value::Range(range) => product_or_zero(
                expand_range(&range.start, &range.end)
                    .into_iter()
                    .filter_map(|cell_ref| {
                        let value =
                            self.evaluate_cell(current, &ParsedCellRef::A1(cell_ref), interactive);
                        (value.status == EvalStatus::FullEvaluation)
                            .then(|| coercion::coerce_number(&value.value))
                            .flatten()
                    }),
            ),
            value => coercion::coerce_number(&value).unwrap_or(0.0),
        }
    }

    pub(super) fn sum_squares_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: SumSquaresKind,
    ) -> EvalResult {
        let Some(left_values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(right_values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 1, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        if left_values.len() != right_values.len() {
            return EvalResult::new(
                EvalStatus::Error,
                Value::Error(original_text.to_string()),
                original_text,
            );
        }
        let total = left_values
            .iter()
            .zip(right_values.iter())
            .map(|(left, right)| match kind {
                SumSquaresKind::X2MinusY2 => left.powi(2) - right.powi(2),
                SumSquaresKind::X2PlusY2 => left.powi(2) + right.powi(2),
                SumSquaresKind::XMinusY2 => (left - right).powi(2),
            })
            .sum::<f64>();
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(total),
            format_number(total),
        )
    }

    pub(super) fn abs_handler(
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
        number_result(arg.abs())
    }

    pub(super) fn sumsq_handler(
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
        let value = numbers.iter().map(|number| number * number).sum::<f64>();
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn rand_handler(&mut self, args: &[Expr], original_text: &str) -> EvalResult {
        if !args.is_empty() {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(original_text.to_string()),
                original_text,
            );
        }
        let value = self.environment.rand();
        self.env_result(original_text, value)
    }

    pub(super) fn mod_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let left = match self.eval_bound_number_arg_or_default(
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
        let right = match self.eval_bound_number_arg_or_default(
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
        if right == 0.0 {
            return EvalResult::new(
                EvalStatus::Error,
                Value::Error("#DIV/0!".to_string()),
                "#DIV/0!",
            );
        }
        let value = left - right * (left / right).floor();
        number_result(value)
    }

    pub(super) fn sign_handler(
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
        let value = if number > 0.0 {
            1.0
        } else if number < 0.0 {
            -1.0
        } else {
            0.0
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn gestep_handler(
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
        let step = match self.eval_bound_optional_number_arg_or_error(
            current,
            args,
            binding,
            1,
            0.0,
            interactive,
            original_text,
        ) {
            Ok(value) => value,
            Err(result) => return result,
        };
        let value = if number >= step { 1.0 } else { 0.0 };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn delta_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let number1 = match self.eval_bound_number_arg_or_error(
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
        let number2 = match self.eval_bound_optional_number_arg_or_error(
            current,
            args,
            binding,
            1,
            0.0,
            interactive,
            original_text,
        ) {
            Ok(value) => value,
            Err(result) => return result,
        };
        let value = if (number1 - number2).abs() <= f64::EPSILON {
            1.0
        } else {
            0.0
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }
}

fn product_or_zero(numbers: impl Iterator<Item = f64>) -> f64 {
    let mut seen = false;
    let mut product = 1.0;
    for number in numbers {
        seen = true;
        product *= number;
    }
    if seen { product } else { 0.0 }
}
