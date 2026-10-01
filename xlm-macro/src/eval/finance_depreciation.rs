use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::date_time_serial::{excel_serial_date, yearfrac_value};
use super::display_utils::format_number;
use super::result_utils::{
    excel_div_zero_error, excel_num_error, number_result, partial_text_result,
};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    // Excel documents AMORDEGRC as depreciation with a rate-dependent
    // acceleration coefficient. The exact terminal-period rounding is not
    // specified by MS-XLS, so this follows local Excel oracle checks captured
    // in the generated financial fixture.
    // https://support.microsoft.com/en-us/office/amordegrc-function-a14d3441-4fb7-4f05-9e2c-6d3e2f7a688c
    pub(super) fn amordegrc_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let [
            cost,
            purchase,
            first_period,
            salvage,
            requested_period,
            rate,
            basis,
            ..,
        ] = values.as_slice()
        else {
            return partial_text_result(original_text);
        };
        let basis = basis.trunc() as i32;
        let requested_period = requested_period.trunc();
        if *cost <= 0.0
            || *salvage < 0.0
            || *salvage >= *cost
            || *rate <= 0.0
            || *rate >= 0.5
            || requested_period < 0.0
            || !(0..=4).contains(&basis)
        {
            return excel_num_error();
        }
        let (Some(purchase), Some(first_period)) = (
            excel_serial_date(*purchase),
            excel_serial_date(*first_period),
        ) else {
            return excel_num_error();
        };
        if first_period < purchase {
            return excel_num_error();
        }
        let Some(first_fraction) = yearfrac_value(purchase, first_period, basis) else {
            return excel_num_error();
        };

        let requested_period = requested_period as i32;
        let adjusted_rate = *rate * amordegrc_coefficient(*rate);
        let terminal_start = (1.0 / *rate - 2.0).ceil() as i32;
        let mut book = *cost;
        let first_exact = book * adjusted_rate * first_fraction;
        book -= first_exact;
        if requested_period == 0 {
            return number_result(first_exact.round());
        }

        let mut terminal_depreciation = None;
        for current_period in 1..=requested_period {
            let (depreciation, book_delta) = if current_period >= terminal_start {
                let terminal = *terminal_depreciation.get_or_insert_with(|| (book / 2.0).round());
                let depreciation = if current_period <= terminal_start + 1 && book > *salvage {
                    terminal
                } else {
                    0.0
                };
                (depreciation, depreciation)
            } else {
                let exact = book * adjusted_rate;
                (exact.round(), exact)
            };
            if current_period == requested_period {
                return number_result(depreciation);
            }
            book -= book_delta;
        }

        number_result(0.0)
    }

    // Excel documents AMORLINC as linear depreciation for French accounting:
    // first period is prorated from purchase date to first period end, later
    // periods are straight-line and capped by cost minus salvage.
    // https://support.microsoft.com/en-us/office/amorlinc-function-7d417b45-f7f5-4dba-a0a5-3451a81079a8
    pub(super) fn amorlinc_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let [
            cost,
            purchase,
            first_period,
            salvage,
            period,
            rate,
            basis,
            ..,
        ] = values.as_slice()
        else {
            return partial_text_result(original_text);
        };
        let basis = basis.trunc() as i32;
        let period = period.trunc();
        if *cost <= 0.0
            || *salvage < 0.0
            || *salvage >= *cost
            || *rate <= 0.0
            || period < 0.0
            || !(0..=4).contains(&basis)
        {
            return excel_num_error();
        }
        let (Some(purchase), Some(first_period)) = (
            excel_serial_date(*purchase),
            excel_serial_date(*first_period),
        ) else {
            return excel_num_error();
        };
        if first_period < purchase {
            return excel_num_error();
        }
        let Some(first_fraction) = yearfrac_value(purchase, first_period, basis) else {
            return excel_num_error();
        };
        let depreciable = cost - salvage;
        let full_period = cost * rate;
        let first_depreciation = (full_period * first_fraction).min(depreciable);
        let value = if period == 0.0 {
            first_depreciation
        } else {
            let accumulated_before = first_depreciation + full_period * (period - 1.0);
            let remaining = depreciable - accumulated_before;
            if remaining <= 0.0 {
                0.0
            } else {
                full_period.min(remaining)
            }
        };
        number_result(value)
    }

    // https://support.microsoft.com/en-us/office/sln-function-cdb666e5-c1c6-40a7-806a-e695edc2f1c8
    pub(super) fn sln_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let (Some(cost), Some(salvage), Some(life)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        if life == 0.0 {
            return excel_div_zero_error();
        }
        let value = (cost - salvage) / life;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // https://support.microsoft.com/en-us/office/syd-function-069f8106-b60b-4ca2-98e0-2a0f206bdb27
    pub(super) fn syd_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let (Some(cost), Some(salvage), Some(life), Some(period)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
            values.get(3).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        if life <= 0.0 || period <= 0.0 || period > life {
            return excel_num_error();
        }
        let value = (cost - salvage) * (life - period + 1.0) * 2.0 / (life * (life + 1.0));
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn ddb_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let (Some(cost), Some(salvage), Some(life), Some(period)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
            values.get(3).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        let factor = values.get(4).copied().unwrap_or(2.0);
        if cost < 0.0 || salvage < 0.0 || life <= 0.0 || period <= 0.0 || factor <= 0.0 {
            return excel_num_error();
        }
        let mut book = cost;
        let mut depreciation = 0.0;
        for _ in 1..=period.trunc() as usize {
            depreciation = (book * factor / life).min(book - salvage).max(0.0);
            book -= depreciation;
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(depreciation),
            format_number(depreciation),
        )
    }

    pub(super) fn db_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let (Some(cost), Some(salvage), Some(life), Some(period)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
            values.get(3).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        let month = values.get(4).copied().unwrap_or(12.0);
        if cost <= 0.0
            || salvage < 0.0
            || life <= 0.0
            || period <= 0.0
            || month <= 0.0
            || month > 12.0
        {
            return excel_num_error();
        }
        let rate = ((1.0 - (salvage / cost).powf(1.0 / life)) * 1000.0).round() / 1000.0;
        let mut book = cost;
        let mut depreciation = 0.0;
        let period = period.trunc() as usize;
        for current_period in 1..=period {
            depreciation = if current_period == 1 {
                cost * rate * month / 12.0
            } else if current_period == life.trunc() as usize + 1 {
                book * rate * (12.0 - month) / 12.0
            } else {
                book * rate
            };
            book -= depreciation;
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(depreciation),
            format_number(depreciation),
        )
    }

    // https://support.microsoft.com/en-us/office/vdb-function-dde4e207-f3fa-488d-91d2-66d55e861d73
    pub(super) fn vdb_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let (Some(cost), Some(salvage), Some(life), Some(start), Some(end)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
            values.get(3).copied(),
            values.get(4).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        let factor = values.get(5).copied().unwrap_or(2.0);
        let no_switch = values.get(6).copied().is_some_and(|value| value != 0.0);
        if cost < 0.0
            || salvage < 0.0
            || life <= 0.0
            || start < 0.0
            || end < start
            || factor <= 0.0
            || ![cost, salvage, life, start, end, factor]
                .iter()
                .all(|value| value.is_finite())
        {
            return excel_num_error();
        }
        let Some(value) = vdb_value(cost, salvage, life, start, end, factor, no_switch) else {
            return excel_num_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }
}

fn vdb_value(
    cost: f64,
    salvage: f64,
    life: f64,
    start_period: f64,
    end_period: f64,
    factor: f64,
    no_switch: bool,
) -> Option<f64> {
    if end_period == start_period {
        return Some(0.0);
    }
    let mut book = cost;
    let mut total = 0.0;
    let last_period = end_period.ceil() as usize;
    for period in 1..=last_period {
        let period_start = period as f64 - 1.0;
        let period_end = period as f64;
        let mut depreciation = (book * factor / life).min((book - salvage).max(0.0));
        if !no_switch {
            let remaining_life = life - period_start;
            if remaining_life <= 0.0 {
                return None;
            }
            let straight_line = (book - salvage).max(0.0) / remaining_life;
            if straight_line > depreciation {
                depreciation = straight_line;
            }
        }
        let overlap = end_period.min(period_end) - start_period.max(period_start);
        if overlap > 0.0 {
            total += depreciation * overlap;
        }
        book -= depreciation;
    }
    Some(total)
}

fn amordegrc_coefficient(rate: f64) -> f64 {
    let life = 1.0 / rate;
    if life < 3.0 {
        1.0
    } else if life < 5.0 {
        1.5
    } else if life <= 6.0 {
        2.0
    } else {
        2.5
    }
}
