use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::display_utils::format_number;
use super::result_utils::{
    excel_div_zero_error, excel_na_error, excel_num_error, excel_value_error, number_result,
    partial_text_result,
};
use super::statistics_distribution::{inverse_normal_cdf, normal_cdf, normal_pdf};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn standardize_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 3 {
            return partial_text_result(original_text);
        }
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
        let mean = match self.eval_bound_number_arg_or_error(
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
        let standard_dev = match self.eval_bound_number_arg_or_error(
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
        if !standard_dev.is_finite() || standard_dev <= 0.0 {
            return excel_num_error();
        }
        let value = (x - mean) / standard_dev;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn normdist_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        standard: bool,
    ) -> EvalResult {
        let expected_args = if standard { 1 } else { 4 };
        if args.len() != expected_args {
            return partial_text_result(original_text);
        }
        let Some(x) = self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let (mean, standard_dev, cumulative) = if standard {
            (0.0, 1.0, true)
        } else {
            let Some(mean) =
                self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
            else {
                return partial_text_result(original_text);
            };
            let Some(standard_dev) =
                self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
            else {
                return partial_text_result(original_text);
            };
            let Some(cumulative) = self.eval_bound_bool_arg(current, args, binding, 3, interactive)
            else {
                return partial_text_result(original_text);
            };
            (mean, standard_dev, cumulative)
        };
        if standard_dev <= 0.0 {
            return excel_num_error();
        }
        let z = (x - mean) / standard_dev;
        let value = if cumulative {
            normal_cdf(z)
        } else {
            normal_pdf(z) / standard_dev
        };
        number_result(value)
    }

    pub(super) fn lognormdist_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 3 {
            return partial_text_result(original_text);
        }
        let Some(x) = self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(mean) = self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(standard_dev) =
            self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        if x <= 0.0 || standard_dev <= 0.0 {
            return excel_num_error();
        }
        number_result(normal_cdf((x.ln() - mean) / standard_dev))
    }

    pub(super) fn norminv_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        standard: bool,
    ) -> EvalResult {
        let expected_args = if standard { 1 } else { 3 };
        if args.len() != expected_args {
            return partial_text_result(original_text);
        }
        let Some(probability) =
            self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if probability <= 0.0 || probability >= 1.0 {
            return excel_num_error();
        }
        let z = inverse_normal_cdf(probability);
        if standard {
            return number_result(z);
        }
        let Some(mean) = self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(standard_dev) =
            self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        if standard_dev <= 0.0 {
            return excel_num_error();
        }
        number_result(mean + standard_dev * z)
    }

    pub(super) fn loginv_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 3 {
            return partial_text_result(original_text);
        }
        let Some(probability) =
            self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(mean) = self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(standard_dev) =
            self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        if probability <= 0.0 || probability >= 1.0 || standard_dev <= 0.0 {
            return excel_num_error();
        }
        number_result((mean + standard_dev * inverse_normal_cdf(probability)).exp())
    }

    pub(super) fn confidence_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 3 {
            return partial_text_result(original_text);
        }
        let Some(alpha) = self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(standard_dev) =
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(size) = self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        if alpha <= 0.0 || alpha >= 1.0 || standard_dev <= 0.0 || size < 1.0 {
            return excel_num_error();
        }
        let critical = inverse_normal_cdf(1.0 - alpha / 2.0);
        number_result(critical * standard_dev / size.sqrt())
    }

    pub(super) fn ztest_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if !(2..=3).contains(&args.len()) {
            return partial_text_result(original_text);
        }
        let Some(values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return excel_value_error();
        };
        if values.is_empty() {
            return excel_na_error();
        }
        let Some(x) = self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let sigma = if args.len() == 3 {
            let Some(sigma) =
                self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
            else {
                return partial_text_result(original_text);
            };
            sigma
        } else {
            if values.len() < 2 {
                return excel_div_zero_error();
            }
            let mean = values.iter().sum::<f64>() / values.len() as f64;
            let variance = values
                .iter()
                .map(|value| (value - mean).powi(2))
                .sum::<f64>()
                / (values.len() - 1) as f64;
            variance.sqrt()
        };
        if sigma <= 0.0 {
            return excel_num_error();
        }
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let z = (mean - x) / (sigma / (values.len() as f64).sqrt());
        number_result(1.0 - normal_cdf(z))
    }
}
