use docu_core::excel::CellRef;

use crate::parser::Expr;

use super::date_time_serial::{excel_date_serial_from_date, excel_serial_date, yearfrac_value};
use super::finance_security_math::{coupon_elapsed_days, coupon_period_days, coupon_schedule};
use super::finance_types::CouponKind;
use super::result_utils::{excel_num_error, excel_value_error, number_result, partial_text_result};
use super::{EvalResult, Interpreter, binder};

impl Interpreter {
    // ACCRINT/ACCRINTM follow the documented worksheet date/rate contracts and
    // reuse YEARFRAC day-count handling for deterministic, side-effect-free
    // accrued-interest estimates.
    // https://support.microsoft.com/en-us/office/accrint-function-fe45d089-6722-4fb3-9379-e1f911d8dc74
    // https://support.microsoft.com/en-us/office/accrintm-function-f62f01f9-5754-4cc4-805b-0e70199328a7
    pub(super) fn accrint_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        maturity_only: bool,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let (issue, interest_end, rate, par, basis) = if maturity_only {
            let (Some(issue), Some(maturity), Some(rate)) = (
                values.first().copied(),
                values.get(1).copied(),
                values.get(2).copied(),
            ) else {
                return partial_text_result(original_text);
            };
            (
                issue,
                maturity,
                rate,
                values.get(3).copied().unwrap_or(100.0),
                values.get(4).copied().unwrap_or(0.0).trunc() as i32,
            )
        } else {
            let (Some(issue), Some(first_interest), Some(settlement), Some(rate)) = (
                values.first().copied(),
                values.get(1).copied(),
                values.get(2).copied(),
                values.get(3).copied(),
            ) else {
                return partial_text_result(original_text);
            };
            let calc_from_issue = values.get(7).copied().unwrap_or(1.0) != 0.0;
            (
                if calc_from_issue {
                    issue
                } else {
                    first_interest
                },
                settlement,
                rate,
                values.get(4).copied().unwrap_or(100.0),
                values.get(6).copied().unwrap_or(0.0).trunc() as i32,
            )
        };
        if ![issue, interest_end, rate, par]
            .iter()
            .all(|value| value.is_finite())
            || rate <= 0.0
            || par <= 0.0
        {
            return excel_num_error();
        }
        let (Some(issue), Some(interest_end)) =
            (excel_serial_date(issue), excel_serial_date(interest_end))
        else {
            return excel_value_error();
        };
        if issue >= interest_end {
            return excel_num_error();
        }
        let Some(yearfrac) = yearfrac_value(issue, interest_end, basis) else {
            return excel_num_error();
        };
        number_result(par * rate * yearfrac)
    }

    // Coupon date helpers follow Excel's settlement/maturity/frequency/basis
    // contract for the COUP* family.
    pub(super) fn coupon_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: CouponKind,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let (Some(settlement), Some(maturity), Some(frequency)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        if ![settlement, maturity, frequency]
            .iter()
            .all(|value| value.is_finite())
        {
            return excel_value_error();
        }
        let frequency = frequency.trunc() as i32;
        let basis = values.get(3).copied().unwrap_or(0.0).trunc() as i32;
        let (Some(settlement_date), Some(maturity_date)) =
            (excel_serial_date(settlement), excel_serial_date(maturity))
        else {
            return excel_value_error();
        };
        let Some(schedule) = coupon_schedule(settlement_date, maturity_date, frequency) else {
            return excel_num_error();
        };
        let value = match kind {
            CouponKind::DayBs => coupon_elapsed_days(schedule.previous, settlement_date, basis),
            CouponKind::Days => {
                coupon_period_days(schedule.previous, schedule.next, frequency, basis)
            }
            CouponKind::DaysNc => coupon_elapsed_days(settlement_date, schedule.next, basis),
            CouponKind::Ncd => excel_date_serial_from_date(schedule.next).map(|value| value as f64),
            CouponKind::Num => Some(schedule.remaining_coupons as f64),
            CouponKind::Pcd => {
                excel_date_serial_from_date(schedule.previous).map(|value| value as f64)
            }
        };
        match value {
            Some(value) if value.is_finite() => number_result(value),
            _ => excel_num_error(),
        }
    }
}
