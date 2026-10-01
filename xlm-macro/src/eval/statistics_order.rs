use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::display_utils::format_number;
use super::result_utils::{
    excel_div_zero_error, excel_na_error, excel_num_error, excel_value_error, partial_text_result,
};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn minmax_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        max_mode: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(numbers) =
            self.eval_bound_numeric_vector_args(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(number) = numbers.into_iter().reduce(|left, right| {
            if max_mode {
                left.max(right)
            } else {
                left.min(right)
            }
        }) else {
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), "0");
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(number),
            format_number(number),
        )
    }

    pub(super) fn minmaxa_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        max_mode: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(numbers) = self.eval_bound_numeric_a_args(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(number) = numbers.into_iter().reduce(|left, right| {
            if max_mode {
                left.max(right)
            } else {
                left.min(right)
            }
        }) else {
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), "0");
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(number),
            format_number(number),
        )
    }

    pub(super) fn average_handler(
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
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(original_text.to_string()),
                original_text,
            );
        };
        if numbers.is_empty() {
            return EvalResult::new(
                EvalStatus::Error,
                Value::Error(original_text.into()),
                original_text,
            );
        }
        let total = numbers.iter().sum::<f64>();
        let value = total / numbers.len() as f64;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn averagea_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(numbers) = self.eval_bound_numeric_a_args(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if numbers.is_empty() {
            return excel_div_zero_error();
        }
        let total = numbers.iter().sum::<f64>();
        let value = total / numbers.len() as f64;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn median_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(mut numbers) =
            self.eval_bound_numeric_vector_args(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if numbers.is_empty() {
            return excel_num_error();
        }
        numbers.sort_by(|left, right| left.total_cmp(right));
        let mid = numbers.len() / 2;
        let value = if numbers.len() % 2 == 0 {
            (numbers[mid - 1] + numbers[mid]) / 2.0
        } else {
            numbers[mid]
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn large_small_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        large: bool,
    ) -> EvalResult {
        let Some(mut numbers) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return excel_value_error();
        };
        let k = match self.eval_bound_finite_number_arg_or_error(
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
        let k = k.trunc() as usize;
        if k == 0 || k > numbers.len() {
            return excel_num_error();
        }
        if large {
            numbers.sort_by(|left, right| right.total_cmp(left));
        } else {
            numbers.sort_by(|left, right| left.total_cmp(right));
        }
        let value = numbers[k - 1];
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // https://support.microsoft.com/en-us/office/rank-function-6a2fc49d-1831-4a03-9d8c-c279cf99f723
    pub(super) fn rank_handler(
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
        let Some(values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 1, interactive)
        else {
            return excel_value_error();
        };
        let ascending = self
            .eval_bound_number_arg(current, args, binding, 2, interactive)
            .unwrap_or(0.0)
            != 0.0;
        if !values
            .iter()
            .any(|value| (*value - number).abs() <= f64::EPSILON)
        {
            return excel_na_error();
        }
        let better = values
            .iter()
            .filter(|value| {
                if ascending {
                    **value < number
                } else {
                    **value > number
                }
            })
            .count();
        let rank = better + 1;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(rank as f64),
            format_number(rank as f64),
        )
    }

    // Legacy PERCENTILE/QUARTILE use the inclusive percentile algorithm.
    // https://support.microsoft.com/en-us/office/percentile-function-91b43a53-543c-4708-93de-d626debdddca
    // https://support.microsoft.com/en-us/office/quartile-function-93cf8f62-60cd-4fdb-8a92-8451041e1a2a
    pub(super) fn percentile_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(mut values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return excel_value_error();
        };
        let k = match self.eval_bound_number_arg_or_error(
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
        let Some(value) = percentile_inc(&mut values, k) else {
            return excel_num_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn quartile_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let quart = match self.eval_bound_number_arg_or_error(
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
        let quart = quart.trunc();
        if !(0.0..=4.0).contains(&quart) {
            return excel_num_error();
        }
        let percentile = quart / 4.0;
        let Some(mut values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return excel_value_error();
        };
        let Some(value) = percentile_inc(&mut values, percentile) else {
            return excel_num_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // https://support.microsoft.com/en-us/office/percentrank-function-f1b5836c-9619-4847-9fc9-080ec9024442
    pub(super) fn percentrank_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(mut values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return excel_value_error();
        };
        let x = match self.eval_bound_number_arg_or_error(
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
        let significance = self
            .eval_bound_number_arg(current, args, binding, 2, interactive)
            .unwrap_or(3.0)
            .trunc() as i32;
        if values.len() < 2 || significance < 1 {
            return excel_num_error();
        }
        let Some(value) = percentrank_inc(&mut values, x) else {
            return excel_na_error();
        };
        let factor = 10_f64.powi(significance);
        let value = (value * factor).floor() / factor;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // https://support.microsoft.com/en-us/office/trimmean-function-d90c9878-a119-4746-88fa-63d988f511d3
    pub(super) fn trimmean_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(mut values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return excel_value_error();
        };
        let percent = match self.eval_bound_number_arg_or_error(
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
        if values.is_empty() || !(0.0..=1.0).contains(&percent) {
            return excel_num_error();
        }
        values.sort_by(|left, right| left.total_cmp(right));
        let trim_each_side = ((values.len() as f64 * percent).floor() as usize) / 2;
        if trim_each_side * 2 >= values.len() {
            return excel_num_error();
        }
        let kept = &values[trim_each_side..values.len() - trim_each_side];
        let value = kept.iter().sum::<f64>() / kept.len() as f64;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }
}

fn percentile_inc(values: &mut [f64], k: f64) -> Option<f64> {
    if values.is_empty() || !(0.0..=1.0).contains(&k) || !k.is_finite() {
        return None;
    }
    values.sort_by(|left, right| left.total_cmp(right));
    if values.len() == 1 {
        return Some(values[0]);
    }
    let rank = k * (values.len() - 1) as f64;
    let lower = rank.floor() as usize;
    let upper = rank.ceil() as usize;
    if lower == upper {
        return Some(values[lower]);
    }
    let fraction = rank - lower as f64;
    Some(values[lower] + (values[upper] - values[lower]) * fraction)
}

fn percentrank_inc(values: &mut [f64], x: f64) -> Option<f64> {
    values.sort_by(|left, right| left.total_cmp(right));
    if x < values[0] || x > values[values.len() - 1] {
        return None;
    }
    for (index, value) in values.iter().enumerate() {
        if (*value - x).abs() <= f64::EPSILON {
            return Some(index as f64 / (values.len() - 1) as f64);
        }
    }
    for index in 0..values.len() - 1 {
        let lower = values[index];
        let upper = values[index + 1];
        if x > lower && x < upper {
            let fraction = (x - lower) / (upper - lower);
            return Some((index as f64 + fraction) / (values.len() - 1) as f64);
        }
    }
    None
}
