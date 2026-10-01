use docu_core::excel::CellRef;

use crate::parser::Expr;

use super::result_utils::{excel_num_error, number_result, partial_text_result};
use super::statistics_distribution::{
    binomial_probability, f_distribution_right_tail, inverse_f_distribution_right_tail,
    inverse_regularized_beta, inverse_regularized_gamma_p, inverse_student_t_two_tail,
    log_combination, regularized_beta, regularized_gamma_p, student_t_two_tail,
};
use super::{EvalResult, Interpreter, binder};

impl Interpreter {
    pub(super) fn betadist_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if !(3..=5).contains(&args.len()) {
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
        let lower = if args.len() >= 4 {
            let Some(value) =
                self.eval_bound_finite_number_arg(current, args, binding, 3, interactive)
            else {
                return partial_text_result(original_text);
            };
            value
        } else {
            0.0
        };
        let upper = if args.len() >= 5 {
            let Some(value) =
                self.eval_bound_finite_number_arg(current, args, binding, 4, interactive)
            else {
                return partial_text_result(original_text);
            };
            value
        } else {
            1.0
        };
        if alpha <= 0.0 || beta <= 0.0 || upper <= lower || x < lower || x > upper {
            return excel_num_error();
        }
        let scaled = (x - lower) / (upper - lower);
        number_result(regularized_beta(scaled, alpha, beta))
    }

    pub(super) fn betainv_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if !(3..=5).contains(&args.len()) {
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
        let lower = if args.len() >= 4 {
            let Some(value) =
                self.eval_bound_finite_number_arg(current, args, binding, 3, interactive)
            else {
                return partial_text_result(original_text);
            };
            value
        } else {
            0.0
        };
        let upper = if args.len() >= 5 {
            let Some(value) =
                self.eval_bound_finite_number_arg(current, args, binding, 4, interactive)
            else {
                return partial_text_result(original_text);
            };
            value
        } else {
            1.0
        };
        if !(0.0..=1.0).contains(&probability) || alpha <= 0.0 || beta <= 0.0 || upper <= lower {
            return excel_num_error();
        }
        let scaled = inverse_regularized_beta(probability, alpha, beta);
        number_result(lower + (upper - lower) * scaled)
    }

    // Legacy Excel probability helpers use documented distribution contracts:
    // CRITBINOM(trials, probability_s, alpha) and
    // HYPGEOMDIST(sample_s, number_sample, population_s, number_pop).
    // https://support.microsoft.com/en-us/office/critbinom-function-eb6b871d-796b-4d21-b69b-e4350d5f407b
    // https://support.microsoft.com/en-us/office/hypgeomdist-function-23e37961-2871-4195-9629-d0b2c108a12e
    pub(super) fn chidist_handler(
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
        let Some(x) = self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(degrees) =
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        if x < 0.0 || degrees < 1.0 {
            return excel_num_error();
        }
        number_result(1.0 - regularized_gamma_p(degrees.trunc() / 2.0, x / 2.0))
    }

    pub(super) fn chiinv_handler(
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
        let Some(probability) =
            self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(degrees) =
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        if probability <= 0.0 || probability > 1.0 || degrees < 1.0 {
            return excel_num_error();
        }
        number_result(inverse_regularized_gamma_p(1.0 - probability, degrees.trunc() / 2.0) * 2.0)
    }

    pub(super) fn critbinom_handler(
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
        let Some(trials) =
            self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(probability) =
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(alpha) = self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        let trials = trials.trunc() as i64;
        if trials < 0 || !(0.0..=1.0).contains(&probability) || !(0.0..=1.0).contains(&alpha) {
            return excel_num_error();
        }
        let mut cumulative = 0.0;
        for successes in 0..=trials {
            cumulative += binomial_probability(trials as u64, successes as u64, probability);
            if cumulative >= alpha {
                return number_result(successes as f64);
            }
        }
        number_result(trials as f64)
    }

    pub(super) fn fdist_handler(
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
        let Some(deg1) = self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(deg2) = self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        if x < 0.0 || deg1 < 1.0 || deg2 < 1.0 {
            return excel_num_error();
        }
        number_result(f_distribution_right_tail(x, deg1.trunc(), deg2.trunc()))
    }

    pub(super) fn finv_handler(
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
        let Some(deg1) = self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(deg2) = self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        if probability <= 0.0 || probability > 1.0 || deg1 < 1.0 || deg2 < 1.0 {
            return excel_num_error();
        }
        number_result(inverse_f_distribution_right_tail(
            probability,
            deg1.trunc(),
            deg2.trunc(),
        ))
    }

    pub(super) fn hypgeomdist_handler(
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
        let Some(sample_successes) =
            self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(sample_size) =
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(population_successes) =
            self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(population_size) =
            self.eval_bound_finite_number_arg(current, args, binding, 3, interactive)
        else {
            return partial_text_result(original_text);
        };
        let x = sample_successes.trunc() as i64;
        let n = sample_size.trunc() as i64;
        let m = population_successes.trunc() as i64;
        let population = population_size.trunc() as i64;
        let min_successes = 0.max(n - (population - m));
        let max_successes = n.min(m);
        if x < min_successes
            || x > max_successes
            || n < 0
            || m < 0
            || population < 0
            || n > population
            || m > population
        {
            return excel_num_error();
        }
        let value = (log_combination(m as u64, x as u64)
            + log_combination((population - m) as u64, (n - x) as u64)
            - log_combination(population as u64, n as u64))
        .exp();
        number_result(value)
    }

    pub(super) fn tdist_handler(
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
        let Some(degrees) =
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(tails) = self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        let tails = tails.trunc() as i32;
        if x < 0.0 || degrees < 1.0 || !matches!(tails, 1 | 2) {
            return excel_num_error();
        }
        let two_tail = student_t_two_tail(x, degrees.trunc());
        number_result(if tails == 1 { two_tail / 2.0 } else { two_tail })
    }

    pub(super) fn tinv_handler(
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
        let Some(probability) =
            self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(degrees) =
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        if probability <= 0.0 || probability > 1.0 || degrees < 1.0 {
            return excel_num_error();
        }
        number_result(inverse_student_t_two_tail(probability, degrees.trunc()))
    }
}
