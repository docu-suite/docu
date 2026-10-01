use docu_core::excel::{CellRef, Value};

use crate::parser::{Expr, ExprKind};

use super::display_utils::format_number;
use super::matrix::numeric_matrix_result;
use super::result_utils::{
    excel_div_zero_error, excel_na_error, excel_num_error, number_result, partial_text_result,
};
use super::{EvalResult, EvalStatus, Interpreter, binder};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PairedStat {
    Correl,
    Covar,
    Intercept,
    Rsq,
    Slope,
    Steyx,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct PairedStats {
    pub(super) n: usize,
    pub(super) mean_x: f64,
    pub(super) mean_y: f64,
    pub(super) ssx: f64,
    pub(super) ssy: f64,
    pub(super) ssxy: f64,
}

// Excel documents CORREL/PEARSON, SLOPE, INTERCEPT, FORECAST, COVAR, RSQ, and
// STEYX in terms of paired arrays, means, covariance, and linear regression.
// https://support.microsoft.com/en-us/office/correl-function-995dcef7-0c0a-4bed-a3fb-239d7b68ca92
// https://support.microsoft.com/en-us/office/slope-function-11fb8f97-3117-4813-98aa-61d7e01276b9
// https://support.microsoft.com/en-us/office/forecast-function-50ca49c9-7b40-4892-94e4-7ad38bbeda99
pub(super) fn paired_stats(known_y: &[f64], known_x: &[f64]) -> Option<PairedStats> {
    if known_y.len() != known_x.len() {
        return None;
    }
    let n = known_y.len();
    if n == 0 {
        return Some(PairedStats {
            n,
            mean_x: 0.0,
            mean_y: 0.0,
            ssx: 0.0,
            ssy: 0.0,
            ssxy: 0.0,
        });
    }
    let mean_y = known_y.iter().sum::<f64>() / n as f64;
    let mean_x = known_x.iter().sum::<f64>() / n as f64;
    let mut ssx = 0.0;
    let mut ssy = 0.0;
    let mut ssxy = 0.0;
    for (y, x) in known_y.iter().zip(known_x.iter()) {
        let dx = x - mean_x;
        let dy = y - mean_y;
        ssx += dx * dx;
        ssy += dy * dy;
        ssxy += dx * dy;
    }
    Some(PairedStats {
        n,
        mean_x,
        mean_y,
        ssx,
        ssy,
        ssxy,
    })
}

pub(super) fn linear_coefficients(stats: &PairedStats) -> Option<(f64, f64)> {
    if stats.ssx == 0.0 {
        return None;
    }
    let slope = stats.ssxy / stats.ssx;
    let intercept = stats.mean_y - slope * stats.mean_x;
    Some((slope, intercept))
}

pub(super) fn default_regression_x(len: usize) -> Vec<f64> {
    (1..=len).map(|index| index as f64).collect()
}

// https://support.microsoft.com/en-us/office/trend-function-e2f135f0-8827-4096-9873-9a7cf7b51ef1
// https://support.microsoft.com/en-us/office/growth-function-541a91dc-3d5e-437d-b156-21324e68b80d
pub(super) fn regression_predictions(
    known_y: &[f64],
    known_x: &[f64],
    new_x: &[f64],
    constant: bool,
    exponential: bool,
) -> Option<Vec<f64>> {
    if new_x.is_empty() || !new_x.iter().all(|value| value.is_finite()) {
        return None;
    }
    let (slope, intercept) = regression_fit(known_y, known_x, constant, exponential)?;
    Some(
        new_x
            .iter()
            .map(|x| {
                let value = slope * x + intercept;
                if exponential { value.exp() } else { value }
            })
            .collect(),
    )
}

pub(super) fn regression_fit(
    known_y: &[f64],
    known_x: &[f64],
    constant: bool,
    exponential: bool,
) -> Option<(f64, f64)> {
    if known_y.len() != known_x.len()
        || known_y.is_empty()
        || !known_y.iter().chain(known_x).all(|value| value.is_finite())
    {
        return None;
    }
    let transformed_y = if exponential {
        let mut values = Vec::with_capacity(known_y.len());
        for value in known_y {
            if *value <= 0.0 {
                return None;
            }
            values.push(value.ln());
        }
        values
    } else {
        known_y.to_vec()
    };

    Some(if constant {
        let stats = paired_stats(&transformed_y, known_x)?;
        linear_coefficients(&stats)?
    } else {
        let denominator = known_x.iter().map(|value| value * value).sum::<f64>();
        if denominator == 0.0 {
            return None;
        }
        let numerator = transformed_y
            .iter()
            .zip(known_x)
            .map(|(y, x)| y * x)
            .sum::<f64>();
        (numerator / denominator, 0.0)
    })
}

impl Interpreter {
    pub(super) fn paired_stats_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        stat: PairedStat,
    ) -> EvalResult {
        let Some((left, right)) =
            self.eval_bound_paired_numeric_vectors(current, args, binding, 0, 1, 0, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(stats) = paired_stats(&left, &right) else {
            return excel_na_error();
        };
        let value = match stat {
            PairedStat::Covar => {
                if stats.n == 0 {
                    return excel_div_zero_error();
                }
                stats.ssxy / stats.n as f64
            }
            PairedStat::Correl | PairedStat::Rsq => {
                if stats.ssx == 0.0 || stats.ssy == 0.0 {
                    return excel_div_zero_error();
                }
                let correl = stats.ssxy / (stats.ssx * stats.ssy).sqrt();
                if matches!(stat, PairedStat::Rsq) {
                    correl * correl
                } else {
                    correl
                }
            }
            PairedStat::Slope | PairedStat::Intercept => {
                let Some((slope, intercept)) = linear_coefficients(&stats) else {
                    return excel_div_zero_error();
                };
                if matches!(stat, PairedStat::Slope) {
                    slope
                } else {
                    intercept
                }
            }
            PairedStat::Steyx => {
                if stats.n < 3 || stats.ssx == 0.0 {
                    return excel_div_zero_error();
                }
                let residual = (stats.ssy - (stats.ssxy * stats.ssxy / stats.ssx)).max(0.0);
                (residual / (stats.n - 2) as f64).sqrt()
            }
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn forecast_handler(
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
        let Some((known_y, known_x)) =
            self.eval_bound_paired_numeric_vectors(current, args, binding, 0, 1, 1, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(stats) = paired_stats(&known_y, &known_x) else {
            return excel_na_error();
        };
        let Some((slope, intercept)) = linear_coefficients(&stats) else {
            return excel_div_zero_error();
        };
        let value = slope * x + intercept;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn regression_predict_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        exponential: bool,
    ) -> EvalResult {
        let Some(known_y) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let known_x = if let Some(_arg) = args
            .get(1)
            .filter(|arg| !matches!(arg.kind, ExprKind::Empty))
        {
            let Some(values) =
                self.eval_bound_numeric_vector_arg(current, args, binding, 1, 1, interactive)
            else {
                return partial_text_result(original_text);
            };
            values
        } else {
            default_regression_x(known_y.len())
        };
        let new_x = if let Some(_arg) = args
            .get(2)
            .filter(|arg| !matches!(arg.kind, ExprKind::Empty))
        {
            let Some(values) =
                self.eval_bound_numeric_vector_arg(current, args, binding, 2, 2, interactive)
            else {
                return partial_text_result(original_text);
            };
            values
        } else {
            known_x.clone()
        };
        let constant = if args
            .get(3)
            .is_some_and(|arg| !matches!(arg.kind, ExprKind::Empty))
        {
            let Some(value) =
                self.eval_bound_bool_arg_or_default(current, args, binding, 3, true, interactive)
            else {
                return partial_text_result(original_text);
            };
            value
        } else {
            true
        };

        let Some(values) =
            regression_predictions(&known_y, &known_x, &new_x, constant, exponential)
        else {
            return excel_num_error();
        };
        if values.len() == 1 {
            return number_result(values[0]);
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Array(values.iter().copied().map(Value::Number).collect()),
            Value::Array(values.into_iter().map(Value::Number).collect()).display_text(),
        )
    }

    pub(super) fn regression_coefficients_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        exponential: bool,
    ) -> EvalResult {
        let Some(known_y) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let known_x = if let Some(_arg) = args
            .get(1)
            .filter(|arg| !matches!(arg.kind, ExprKind::Empty))
        {
            let Some(values) =
                self.eval_bound_numeric_vector_arg(current, args, binding, 1, 1, interactive)
            else {
                return partial_text_result(original_text);
            };
            values
        } else {
            default_regression_x(known_y.len())
        };
        let constant = if args
            .get(2)
            .is_some_and(|arg| !matches!(arg.kind, ExprKind::Empty))
        {
            let Some(value) =
                self.eval_bound_bool_arg_or_default(current, args, binding, 2, true, interactive)
            else {
                return partial_text_result(original_text);
            };
            value
        } else {
            true
        };
        if args
            .get(3)
            .is_some_and(|arg| !matches!(arg.kind, ExprKind::Empty))
        {
            let Some(stats) =
                self.eval_bound_bool_arg_or_default(current, args, binding, 3, false, interactive)
            else {
                return partial_text_result(original_text);
            };
            if stats {
                return partial_text_result(original_text);
            }
        }
        let Some((slope, intercept)) = regression_fit(&known_y, &known_x, constant, exponential)
        else {
            return excel_num_error();
        };
        let (slope, intercept) = if exponential {
            (slope.exp(), intercept.exp())
        } else {
            (slope, intercept)
        };
        numeric_matrix_result(vec![vec![slope, intercept]])
    }

    pub(super) fn eval_bound_paired_numeric_vectors(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        left_ordinal: usize,
        right_ordinal: usize,
        left_default_index: usize,
        right_default_index: usize,
        interactive: bool,
    ) -> Option<(Vec<f64>, Vec<f64>)> {
        let left = self.eval_bound_numeric_vector_arg(
            current,
            args,
            binding,
            left_ordinal,
            left_default_index,
            interactive,
        )?;
        let right = self.eval_bound_numeric_vector_arg(
            current,
            args,
            binding,
            right_ordinal,
            right_default_index,
            interactive,
        )?;
        Some((left, right))
    }
}
