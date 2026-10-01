use docu_core::excel::CellRef;

use crate::parser::Expr;

use super::result_utils::{
    excel_div_zero_error, excel_na_error, excel_num_error, number_result, partial_text_result,
};
use super::statistics_descriptive::variance_from_numbers;
use super::statistics_distribution::{
    f_distribution_right_tail, regularized_gamma_p, sample_mean, student_t_two_tail,
};
use super::{EvalResult, Interpreter, binder};

impl Interpreter {
    // Legacy Excel statistical test functions share the same array coercion and
    // distribution helpers as their modern replacements.
    // CHITEST(observed_range, expected_range), FTEST(array1, array2), and
    // TTEST(array1, array2, tails, type).
    // https://support.microsoft.com/en-us/office/chitest-function-981ff871-b694-4134-848e-38ec704577ac
    // https://support.microsoft.com/en-us/office/ftest-function-100a59e7-4108-46f8-8443-78ffacb6c0a7
    // https://support.microsoft.com/en-us/office/ttest-function-1696ffc1-4811-40fd-9d13-a0eaad83c7ae
    pub(super) fn chitest_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 2 {
            return partial_text_result(original_text);
        }
        let Some(observed) =
            self.eval_bound_numeric_matrix_arg(current, args, binding, 0, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(expected) =
            self.eval_bound_numeric_matrix_arg(current, args, binding, 1, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        if observed.is_empty()
            || expected.is_empty()
            || observed.len() != expected.len()
            || observed
                .iter()
                .zip(expected.iter())
                .any(|(left, right)| left.len() != right.len())
        {
            return excel_na_error();
        }
        let rows = observed.len();
        let cols = observed.first().map_or(0, Vec::len);
        if rows < 2 || cols < 2 {
            return excel_num_error();
        }
        let mut chi = 0.0;
        for (observed_row, expected_row) in observed.iter().zip(expected.iter()) {
            for (observed, expected) in observed_row.iter().zip(expected_row.iter()) {
                if *expected <= 0.0 {
                    return excel_div_zero_error();
                }
                chi += (observed - expected).powi(2) / expected;
            }
        }
        let degrees = ((rows - 1) * (cols - 1)) as f64;
        number_result(1.0 - regularized_gamma_p(degrees / 2.0, chi / 2.0))
    }

    pub(super) fn ftest_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 2 {
            return partial_text_result(original_text);
        }
        let Some((left, right)) =
            self.eval_bound_paired_numeric_vectors(current, args, binding, 0, 1, 0, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        if left.len() < 2 || right.len() < 2 {
            return excel_div_zero_error();
        }
        let left_variance = variance_from_numbers(&left, false);
        let right_variance = variance_from_numbers(&right, false);
        if left_variance <= 0.0 || right_variance <= 0.0 {
            return excel_div_zero_error();
        }
        let ratio = left_variance / right_variance;
        let df_left = (left.len() - 1) as f64;
        let df_right = (right.len() - 1) as f64;
        let right_tail = f_distribution_right_tail(ratio, df_left, df_right);
        number_result((2.0 * right_tail.min(1.0 - right_tail)).clamp(0.0, 1.0))
    }

    pub(super) fn ttest_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 4 {
            return partial_text_result(original_text);
        }
        let Some((left, right)) =
            self.eval_bound_paired_numeric_vectors(current, args, binding, 0, 1, 0, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(tails) = self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(test_type) =
            self.eval_bound_finite_number_arg(current, args, binding, 3, interactive)
        else {
            return partial_text_result(original_text);
        };
        let tails = tails.trunc() as i32;
        let test_type = test_type.trunc() as i32;
        if !matches!(tails, 1 | 2) || !matches!(test_type, 1 | 2 | 3) {
            return excel_num_error();
        }
        let (t_value, degrees) = match test_type {
            1 => {
                if left.len() != right.len() {
                    return excel_na_error();
                }
                if left.len() < 2 {
                    return excel_div_zero_error();
                }
                let differences = left
                    .iter()
                    .zip(right.iter())
                    .map(|(left, right)| left - right)
                    .collect::<Vec<_>>();
                let mean = differences.iter().sum::<f64>() / differences.len() as f64;
                let variance = variance_from_numbers(&differences, false);
                if variance <= 0.0 {
                    return excel_div_zero_error();
                }
                (
                    mean.abs() / (variance / differences.len() as f64).sqrt(),
                    (differences.len() - 1) as f64,
                )
            }
            2 => {
                if left.len() < 2 || right.len() < 2 {
                    return excel_div_zero_error();
                }
                let left_variance = variance_from_numbers(&left, false);
                let right_variance = variance_from_numbers(&right, false);
                let degrees = (left.len() + right.len() - 2) as f64;
                let pooled = ((left.len() - 1) as f64 * left_variance
                    + (right.len() - 1) as f64 * right_variance)
                    / degrees;
                if pooled <= 0.0 {
                    return excel_div_zero_error();
                }
                let mean_delta = sample_mean(&left) - sample_mean(&right);
                (
                    mean_delta.abs()
                        / (pooled * (1.0 / left.len() as f64 + 1.0 / right.len() as f64)).sqrt(),
                    degrees,
                )
            }
            3 => {
                if left.len() < 2 || right.len() < 2 {
                    return excel_div_zero_error();
                }
                let left_variance = variance_from_numbers(&left, false);
                let right_variance = variance_from_numbers(&right, false);
                let left_term = left_variance / left.len() as f64;
                let right_term = right_variance / right.len() as f64;
                let denominator = left_term + right_term;
                if denominator <= 0.0 {
                    return excel_div_zero_error();
                }
                let df_denominator = left_term.powi(2) / (left.len() - 1) as f64
                    + right_term.powi(2) / (right.len() - 1) as f64;
                if df_denominator <= 0.0 {
                    return excel_div_zero_error();
                }
                let mean_delta = sample_mean(&left) - sample_mean(&right);
                (
                    mean_delta.abs() / denominator.sqrt(),
                    denominator.powi(2) / df_denominator,
                )
            }
            _ => unreachable!("validated TTEST type"),
        };
        let two_tail = student_t_two_tail(t_value, degrees);
        number_result(if tails == 1 { two_tail / 2.0 } else { two_tail })
    }
}
