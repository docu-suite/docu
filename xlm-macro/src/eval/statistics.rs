use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::coercion;
use super::display_utils::format_number;
use super::result_utils::{
    excel_div_zero_error, excel_num_error, excel_value_error, partial_text_result,
};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    // https://support.microsoft.com/en-us/office/skew-function-bdf49d86-b1ef-4804-a046-28eaea69c9fa
    pub(super) fn skew_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) =
            self.eval_bound_numeric_vector_args(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if values.len() < 3 {
            return excel_div_zero_error();
        }
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let n = values.len() as f64;
        let variance = values
            .iter()
            .map(|value| (value - mean).powi(2))
            .sum::<f64>()
            / (n - 1.0);
        let stdev = variance.sqrt();
        if stdev == 0.0 {
            return excel_div_zero_error();
        }
        let sum_cubes = values
            .iter()
            .map(|value| ((value - mean) / stdev).powi(3))
            .sum::<f64>();
        let value = n / ((n - 1.0) * (n - 2.0)) * sum_cubes;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // https://support.microsoft.com/en-us/office/kurt-function-bc3a265c-5da4-4dcb-b7fd-c237789095ab
    pub(super) fn kurt_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) =
            self.eval_bound_numeric_vector_args(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if values.len() < 4 {
            return excel_div_zero_error();
        }
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let n = values.len() as f64;
        let variance = values
            .iter()
            .map(|value| (value - mean).powi(2))
            .sum::<f64>()
            / (n - 1.0);
        if variance == 0.0 {
            return excel_div_zero_error();
        }
        let sum_fourths = values
            .iter()
            .map(|value| (value - mean).powi(4))
            .sum::<f64>();
        let value = (n * (n + 1.0) * sum_fourths)
            / ((n - 1.0) * (n - 2.0) * (n - 3.0) * variance.powi(2))
            - (3.0 * (n - 1.0).powi(2)) / ((n - 2.0) * (n - 3.0));
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // https://support.microsoft.com/en-us/office/prob-function-9ac30561-c81c-4259-8253-34f0a238fc49
    pub(super) fn prob_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 2 {
            return partial_text_result(original_text);
        }
        let Some(x_values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return excel_value_error();
        };
        let Some(probabilities) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 1, 1, interactive)
        else {
            return excel_value_error();
        };
        if x_values.len() != probabilities.len()
            || probabilities
                .iter()
                .any(|value| !value.is_finite() || *value < 0.0 || *value > 1.0)
        {
            return excel_num_error();
        }
        let probability_sum = probabilities.iter().sum::<f64>();
        if (probability_sum - 1.0).abs() > 1e-7 {
            return excel_num_error();
        }
        let lower = match self.eval_bound_number_arg_or_error(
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
        let upper = if args.len() > 3 {
            Some(
                match self.eval_bound_number_arg_or_error(
                    current,
                    args,
                    binding,
                    3,
                    interactive,
                    original_text,
                ) {
                    Ok(value) => value,
                    Err(result) => return result,
                },
            )
        } else {
            Some(lower)
        };
        let Some(upper) = upper else {
            return excel_value_error();
        };
        let value = x_values
            .iter()
            .zip(probabilities.iter())
            .filter_map(|(x, probability)| (*x >= lower && *x <= upper).then_some(*probability))
            .sum::<f64>();
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // https://support.microsoft.com/en-us/office/seriessum-function-a3ab25b5-1093-4f5b-b084-96c49087f637
    pub(super) fn seriessum_handler(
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
        let n = match self.eval_bound_number_arg_or_error(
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
        let m = match self.eval_bound_number_arg_or_error(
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
        let Some(coefficients) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 3, interactive)
        else {
            return excel_value_error();
        };
        let value = coefficients
            .iter()
            .enumerate()
            .map(|(index, coefficient)| coefficient * x.powf(n + m * index as f64))
            .sum::<f64>();
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // SUBTOTAL is documented as a selector over ordinary aggregate functions.
    // Hidden-row filtering is outside the lightweight workbook model; codes
    // 101..109 therefore share behavior with 1..9 for the supported aggregates.
    // https://support.microsoft.com/en-us/office/subtotal-function-7b027003-f060-4ade-9040-e478765b9939
    pub(super) fn subtotal_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let function_num = match self.eval_bound_finite_number_arg_or_error(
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
        let code = (function_num.trunc() as i32).rem_euclid(100);
        let value = match code {
            1 => {
                let Some(values) =
                    self.eval_bound_numeric_vector_args(current, args, binding, 1, interactive)
                else {
                    return partial_text_result(original_text);
                };
                if values.is_empty() {
                    return excel_div_zero_error();
                }
                values.iter().sum::<f64>() / values.len() as f64
            }
            2 => {
                let Some(values) =
                    self.eval_bound_subtotal_values(current, args, binding, 1, interactive)
                else {
                    return partial_text_result(original_text);
                };
                values
                    .iter()
                    .filter(|value| coercion::coerce_number(value).is_some())
                    .count() as f64
            }
            3 => {
                let Some(values) =
                    self.eval_bound_subtotal_values(current, args, binding, 1, interactive)
                else {
                    return partial_text_result(original_text);
                };
                values
                    .iter()
                    .filter(|value| !matches!(value, Value::Blank))
                    .count() as f64
            }
            4 => {
                let Some(values) =
                    self.eval_bound_numeric_vector_args(current, args, binding, 1, interactive)
                else {
                    return partial_text_result(original_text);
                };
                values.into_iter().reduce(f64::max).unwrap_or(0.0)
            }
            5 => {
                let Some(values) =
                    self.eval_bound_numeric_vector_args(current, args, binding, 1, interactive)
                else {
                    return partial_text_result(original_text);
                };
                values.into_iter().reduce(f64::min).unwrap_or(0.0)
            }
            6 => {
                let Some(values) =
                    self.eval_bound_numeric_vector_args(current, args, binding, 1, interactive)
                else {
                    return partial_text_result(original_text);
                };
                values.iter().product::<f64>()
            }
            9 => {
                let Some(values) =
                    self.eval_bound_numeric_vector_args(current, args, binding, 1, interactive)
                else {
                    return partial_text_result(original_text);
                };
                values.iter().sum::<f64>()
            }
            _ => return excel_value_error(),
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn mode_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(numbers) =
            self.eval_bound_numeric_vector_args(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if numbers.is_empty() {
            return excel_num_error();
        }
        let mut best_value = numbers[0];
        let mut best_count = 1usize;
        for (index, candidate) in numbers.iter().enumerate() {
            let count = numbers[index..]
                .iter()
                .filter(|value| (**value - *candidate).abs() <= f64::EPSILON)
                .count();
            if count > best_count {
                best_value = *candidate;
                best_count = count;
            }
        }
        if best_count < 2 {
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Error("#N/A".to_string()),
                "#N/A",
            );
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(best_value),
            format_number(best_value),
        )
    }
}
