use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::date_time_serial::{excel_serial_date, yearfrac_value};
use super::finance_types::{DiscountSecurityKind, TbillKind};
use super::result_utils::{excel_num_error, excel_value_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder, format_number};

impl Interpreter {
    // Excel documents T-bill functions with actual days between settlement and
    // maturity over a 360-day year.
    // https://support.microsoft.com/en-us/office/tbillprice-function-eacca992-c29d-425a-9eb8-0513fe6035a2
    pub(super) fn tbill_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: TbillKind,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let (Some(settlement), Some(maturity), Some(rate_or_price)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        if ![settlement, maturity, rate_or_price]
            .iter()
            .all(|value| value.is_finite())
        {
            return excel_value_error();
        }
        let settlement = settlement.trunc();
        let maturity = maturity.trunc();
        let dsm = maturity - settlement;
        if dsm <= 0.0 || dsm > 365.0 || rate_or_price <= 0.0 {
            return excel_num_error();
        }
        let value = match kind {
            TbillKind::Eq => {
                let discount = rate_or_price;
                let denominator = 360.0 - discount * dsm;
                if denominator <= 0.0 {
                    return excel_num_error();
                }
                365.0 * discount / denominator
            }
            TbillKind::Price => {
                let discount = rate_or_price;
                100.0 * (1.0 - discount * dsm / 360.0)
            }
            TbillKind::Yield => (100.0 - rate_or_price) / rate_or_price * 360.0 / dsm,
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // Excel documents these discount-security functions in terms of settlement,
    // maturity, price/investment/redemption, discount, and an optional day-count
    // basis. Reuse the same basis handling as YEARFRAC to keep date semantics
    // centralized.
    // https://support.microsoft.com/en-us/office/disc-function-71fce9f3-3f05-4acf-a5a3-eac6ef4daa53
    pub(super) fn discount_security_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: DiscountSecurityKind,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let (Some(settlement), Some(maturity), Some(first), Some(second)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
            values.get(3).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        if ![settlement, maturity, first, second]
            .iter()
            .all(|value| value.is_finite())
        {
            return excel_value_error();
        }
        let basis = values.get(4).copied().unwrap_or(0.0).trunc() as i32;
        let (Some(settlement_date), Some(maturity_date)) =
            (excel_serial_date(settlement), excel_serial_date(maturity))
        else {
            return excel_value_error();
        };
        if settlement_date >= maturity_date || first <= 0.0 || second <= 0.0 {
            return excel_num_error();
        }
        let Some(yearfrac) = yearfrac_value(settlement_date, maturity_date, basis) else {
            return excel_num_error();
        };
        if yearfrac <= 0.0 {
            return excel_num_error();
        }
        let value = match kind {
            DiscountSecurityKind::Disc => {
                let price = first;
                let redemption = second;
                if price >= redemption {
                    return excel_num_error();
                }
                (redemption - price) / redemption / yearfrac
            }
            DiscountSecurityKind::Intrate => {
                let investment = first;
                let redemption = second;
                if investment >= redemption {
                    return excel_num_error();
                }
                (redemption - investment) / investment / yearfrac
            }
            DiscountSecurityKind::PriceDisc => {
                let discount = first;
                let redemption = second;
                redemption * (1.0 - discount * yearfrac)
            }
            DiscountSecurityKind::YieldDisc => {
                let price = first;
                let redemption = second;
                if price >= redemption {
                    return excel_num_error();
                }
                (redemption - price) / price / yearfrac
            }
            DiscountSecurityKind::Received => {
                let investment = first;
                let discount = second;
                let denominator = 1.0 - discount * yearfrac;
                if denominator <= 0.0 {
                    return excel_num_error();
                }
                investment / denominator
            }
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }
}
