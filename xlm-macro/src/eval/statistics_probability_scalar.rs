use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::display_utils::format_number;
use super::result_utils::{excel_num_error, number_result, partial_text_result};
use super::statistics_distribution::{
    binomial_probability, erf_approx, erfc_approx, inverse_regularized_gamma_p, ln_gamma,
    regularized_gamma_p,
};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn erf_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if !(1..=2).contains(&args.len()) {
            return partial_text_result(original_text);
        }
        let Some(lower) = self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let value = if args.len() == 2 {
            let Some(upper) =
                self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
            else {
                return partial_text_result(original_text);
            };
            erf_approx(upper) - erf_approx(lower)
        } else {
            erf_approx(lower)
        };
        number_result(value)
    }

    pub(super) fn erfc_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 1 {
            return partial_text_result(original_text);
        }
        let Some(x) = self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        number_result(erfc_approx(x))
    }

    pub(super) fn gammaln_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 1 {
            return partial_text_result(original_text);
        }
        let Some(x) = self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if x <= 0.0 {
            return excel_num_error();
        }
        number_result(ln_gamma(x))
    }

    pub(super) fn gammadist_handler(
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
        let Some(x) = self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(alpha) = self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(beta) = self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(cumulative) = self.eval_bound_bool_arg(current, args, binding, 3, interactive)
        else {
            return partial_text_result(original_text);
        };
        if x < 0.0 || alpha <= 0.0 || beta <= 0.0 {
            return excel_num_error();
        }
        let scaled = x / beta;
        let value = if cumulative {
            regularized_gamma_p(alpha, scaled)
        } else if x == 0.0 && alpha < 1.0 {
            f64::INFINITY
        } else {
            ((alpha - 1.0) * x.ln() - x / beta - ln_gamma(alpha) - alpha * beta.ln()).exp()
        };
        if !value.is_finite() {
            return excel_num_error();
        }
        number_result(value)
    }

    pub(super) fn gammainv_handler(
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
        let Some(alpha) = self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(beta) = self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        if !(0.0..=1.0).contains(&probability) || alpha <= 0.0 || beta <= 0.0 {
            return excel_num_error();
        }
        number_result(inverse_regularized_gamma_p(probability, alpha) * beta)
    }

    pub(super) fn expondist_handler(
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
        let Some(lambda) =
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(cumulative) = self.eval_bound_bool_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        if x < 0.0 || lambda <= 0.0 {
            return excel_num_error();
        }
        let value = if cumulative {
            1.0 - (-lambda * x).exp()
        } else {
            lambda * (-lambda * x).exp()
        };
        number_result(value)
    }

    pub(super) fn weibull_handler(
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
        let Some(x) = self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(alpha) = self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(beta) = self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(cumulative) = self.eval_bound_bool_arg(current, args, binding, 3, interactive)
        else {
            return partial_text_result(original_text);
        };
        if x < 0.0 || alpha <= 0.0 || beta <= 0.0 {
            return excel_num_error();
        }
        let scaled = (x / beta).powf(alpha);
        let value = if cumulative {
            1.0 - (-scaled).exp()
        } else if x == 0.0 && alpha < 1.0 {
            f64::INFINITY
        } else {
            (alpha / beta) * (x / beta).powf(alpha - 1.0) * (-scaled).exp()
        };
        if !value.is_finite() {
            return excel_num_error();
        }
        number_result(value)
    }

    pub(super) fn poisson_handler(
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
        let Some(cumulative) = self.eval_bound_bool_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        if x < 0.0 || mean <= 0.0 {
            return excel_num_error();
        }
        let k = x.trunc() as u64;
        let mut term = (-mean).exp();
        let mut sum = term;
        for index in 1..=k {
            term *= mean / index as f64;
            if cumulative {
                sum += term;
            }
        }
        number_result(if cumulative { sum } else { term })
    }

    pub(super) fn binomdist_handler(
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
        let Some(successes) =
            self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(trials) =
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(probability) =
            self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(cumulative) = self.eval_bound_bool_arg(current, args, binding, 3, interactive)
        else {
            return partial_text_result(original_text);
        };
        let k = successes.trunc() as i64;
        let n = trials.trunc() as i64;
        if k < 0 || n < 0 || k > n || !(0.0..=1.0).contains(&probability) {
            return excel_num_error();
        }
        let value = if cumulative {
            (0..=k)
                .map(|i| binomial_probability(n as u64, i as u64, probability))
                .sum()
        } else {
            binomial_probability(n as u64, k as u64, probability)
        };
        number_result(value)
    }

    pub(super) fn negbinomdist_handler(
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
        let Some(failures) =
            self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(successes) =
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(probability) =
            self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        let failures = failures.trunc() as i64;
        let successes = successes.trunc() as i64;
        if failures < 0 || successes < 1 || probability <= 0.0 || probability >= 1.0 {
            return excel_num_error();
        }
        let value = (ln_gamma((failures + successes) as f64)
            - ln_gamma((failures + 1) as f64)
            - ln_gamma(successes as f64)
            + successes as f64 * probability.ln()
            + failures as f64 * (1.0 - probability).ln())
        .exp();
        number_result(value)
    }

    pub(super) fn fisher_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        inverse: bool,
    ) -> EvalResult {
        let x = match self.eval_bound_finite_number_arg_or_error(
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
        let value = if inverse {
            let exp = (2.0 * x).exp();
            (exp - 1.0) / (exp + 1.0)
        } else {
            if x <= -1.0 || x >= 1.0 {
                return excel_num_error();
            }
            0.5 * ((1.0 + x) / (1.0 - x)).ln()
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }
}
