use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::display_utils::format_number;
use super::result_utils::{excel_div_zero_error, excel_num_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DeviationKind {
    AveDev,
    DevSq,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum MeanKind {
    Geo,
    Har,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct VarianceMode {
    pub(super) population: bool,
    pub(super) variance_only: bool,
    pub(super) include_text: bool,
}

impl VarianceMode {
    pub(super) const VAR: Self = Self::new(false, true, false);
    pub(super) const VARP: Self = Self::new(true, true, false);
    pub(super) const VARA: Self = Self::new(false, true, true);
    pub(super) const VARPA: Self = Self::new(true, true, true);
    pub(super) const STDEV: Self = Self::new(false, false, false);
    pub(super) const STDEVP: Self = Self::new(true, false, false);
    pub(super) const STDEVA: Self = Self::new(false, false, true);
    pub(super) const STDEVPA: Self = Self::new(true, false, true);

    const fn new(population: bool, variance_only: bool, include_text: bool) -> Self {
        Self {
            population,
            variance_only,
            include_text,
        }
    }
}

pub(super) fn variance_from_numbers(numbers: &[f64], population: bool) -> f64 {
    let mean = numbers.iter().sum::<f64>() / numbers.len() as f64;
    let denominator = if population {
        numbers.len() as f64
    } else {
        (numbers.len() - 1) as f64
    };
    numbers
        .iter()
        .map(|value| {
            let delta = value - mean;
            delta * delta
        })
        .sum::<f64>()
        / denominator
}

impl Interpreter {
    pub(super) fn deviation_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: DeviationKind,
    ) -> EvalResult {
        let Some(numbers) =
            self.eval_bound_numeric_vector_args(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if numbers.is_empty() {
            return excel_num_error();
        }
        let average = numbers.iter().sum::<f64>() / numbers.len() as f64;
        let value = match kind {
            DeviationKind::AveDev => {
                numbers
                    .iter()
                    .map(|value| (value - average).abs())
                    .sum::<f64>()
                    / numbers.len() as f64
            }
            DeviationKind::DevSq => numbers
                .iter()
                .map(|value| (value - average).powi(2))
                .sum::<f64>(),
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn mean_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: MeanKind,
    ) -> EvalResult {
        let Some(numbers) =
            self.eval_bound_numeric_vector_args(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if numbers.is_empty() || numbers.iter().any(|value| *value <= 0.0) {
            return excel_num_error();
        }
        let value = match kind {
            MeanKind::Geo => {
                let log_sum = numbers.iter().map(|value| value.ln()).sum::<f64>();
                (log_sum / numbers.len() as f64).exp()
            }
            MeanKind::Har => {
                numbers.len() as f64 / numbers.iter().map(|value| 1.0 / value).sum::<f64>()
            }
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn variance_family_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        mode: VarianceMode,
    ) -> EvalResult {
        // Excel's A variants include logical values and text typed directly in
        // the argument list, while references/arrays use contained values.
        // https://support.microsoft.com/en-us/office/stdeva-function-5ff38888-7ea5-48de-9a6d-11ed73b29e9d
        // https://support.microsoft.com/en-us/office/vara-function-3de77469-fa3a-47b4-85fd-81758a1e1d07
        let numbers = if mode.include_text {
            self.eval_bound_numeric_a_args(current, args, binding, 0, interactive)
        } else {
            self.eval_bound_numeric_vector_args(current, args, binding, 0, interactive)
        };
        let Some(numbers) = numbers else {
            return partial_text_result(original_text);
        };
        let min_count = if mode.population { 1 } else { 2 };
        if numbers.len() < min_count {
            return excel_div_zero_error();
        }
        let average = numbers.iter().sum::<f64>() / numbers.len() as f64;
        let divisor = if mode.population {
            numbers.len() as f64
        } else {
            (numbers.len() - 1) as f64
        };
        let variance = numbers
            .iter()
            .map(|value| (value - average).powi(2))
            .sum::<f64>()
            / divisor;
        let value = if mode.variance_only {
            variance
        } else {
            variance.sqrt()
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }
}
