use docu_core::excel::CellRef;

use crate::parser::Expr;

use super::finance_security_math::{
    maturity_security_price, maturity_security_yield, odd_coupon_yield, odd_first_coupon_price,
    odd_last_coupon_price, regular_bond_duration, regular_bond_price, regular_bond_yield,
};
use super::finance_types::{BondPriceKind, BondYieldKind, DurationKind, OddCouponKind};
use super::result_utils::{excel_num_error, number_result, partial_text_result};
use super::{EvalResult, Interpreter, binder};

impl Interpreter {
    // Regular coupon bond helpers follow Excel's PRICE/YIELD/DURATION contract:
    // settlement, maturity, coupon/yield, redemption, frequency, and basis.
    // The emulator models clean price as discounted future cash flows minus
    // accrued coupon interest, and solves YIELD by bounded bisection.
    // https://support.microsoft.com/en-us/office/price-function-3d053ab8-5d89-4222-a0d8-17ef45c78602
    // https://support.microsoft.com/en-us/office/yield-function-f5f5ca43-c4bd-434f-8bd2-ed3c9727a4fe
    // https://support.microsoft.com/en-us/office/duration-function-b254ea57-eadc-4602-a86a-c8e369334038
    pub(super) fn bond_price_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: BondPriceKind,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let value = match kind {
            BondPriceKind::Price => {
                let (
                    Some(settlement),
                    Some(maturity),
                    Some(rate),
                    Some(yield_rate),
                    Some(redemption),
                    Some(frequency),
                ) = (
                    values.first().copied(),
                    values.get(1).copied(),
                    values.get(2).copied(),
                    values.get(3).copied(),
                    values.get(4).copied(),
                    values.get(5).copied(),
                )
                else {
                    return partial_text_result(original_text);
                };
                let basis = values.get(6).copied().unwrap_or(0.0).trunc() as i32;
                regular_bond_price(
                    settlement, maturity, rate, yield_rate, redemption, frequency, basis,
                )
            }
            BondPriceKind::PriceMat => {
                let (Some(settlement), Some(maturity), Some(issue), Some(rate), Some(yield_rate)) = (
                    values.first().copied(),
                    values.get(1).copied(),
                    values.get(2).copied(),
                    values.get(3).copied(),
                    values.get(4).copied(),
                ) else {
                    return partial_text_result(original_text);
                };
                let basis = values.get(5).copied().unwrap_or(0.0).trunc() as i32;
                maturity_security_price(settlement, maturity, issue, rate, yield_rate, basis)
            }
        };
        match value {
            Some(value) if value.is_finite() => number_result(value),
            _ => excel_num_error(),
        }
    }

    pub(super) fn bond_yield_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: BondYieldKind,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let value = match kind {
            BondYieldKind::Yield => {
                let (
                    Some(settlement),
                    Some(maturity),
                    Some(rate),
                    Some(price),
                    Some(redemption),
                    Some(frequency),
                ) = (
                    values.first().copied(),
                    values.get(1).copied(),
                    values.get(2).copied(),
                    values.get(3).copied(),
                    values.get(4).copied(),
                    values.get(5).copied(),
                )
                else {
                    return partial_text_result(original_text);
                };
                let basis = values.get(6).copied().unwrap_or(0.0).trunc() as i32;
                regular_bond_yield(
                    settlement, maturity, rate, price, redemption, frequency, basis,
                )
            }
            BondYieldKind::YieldMat => {
                let (Some(settlement), Some(maturity), Some(issue), Some(rate), Some(price)) = (
                    values.first().copied(),
                    values.get(1).copied(),
                    values.get(2).copied(),
                    values.get(3).copied(),
                    values.get(4).copied(),
                ) else {
                    return partial_text_result(original_text);
                };
                let basis = values.get(5).copied().unwrap_or(0.0).trunc() as i32;
                maturity_security_yield(settlement, maturity, issue, rate, price, basis)
            }
        };
        match value {
            Some(value) if value.is_finite() => number_result(value),
            _ => excel_num_error(),
        }
    }

    // Odd first/last coupon functions are documented as bond clean-price
    // formulas with non-standard first/last accrual periods. YIELD variants
    // are solved iteratively from the corresponding PRICE formula.
    // https://support.microsoft.com/en-us/excel/oddfprice-function
    // https://support.microsoft.com/en-us/excel/oddfyield-function
    // https://support.microsoft.com/en-us/excel/oddlprice-function
    // https://support.microsoft.com/en-us/excel/oddlyield-function
    pub(super) fn odd_coupon_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: OddCouponKind,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let value = match kind {
            OddCouponKind::FirstPrice | OddCouponKind::FirstYield => {
                let (
                    Some(settlement),
                    Some(maturity),
                    Some(issue),
                    Some(first_coupon),
                    Some(rate),
                    Some(price_or_yield),
                    Some(redemption),
                    Some(frequency),
                ) = (
                    values.first().copied(),
                    values.get(1).copied(),
                    values.get(2).copied(),
                    values.get(3).copied(),
                    values.get(4).copied(),
                    values.get(5).copied(),
                    values.get(6).copied(),
                    values.get(7).copied(),
                )
                else {
                    return partial_text_result(original_text);
                };
                let basis = values.get(8).copied().unwrap_or(0.0).trunc() as i32;
                match kind {
                    OddCouponKind::FirstPrice => odd_first_coupon_price(
                        settlement,
                        maturity,
                        issue,
                        first_coupon,
                        rate,
                        price_or_yield,
                        redemption,
                        frequency,
                        basis,
                    ),
                    OddCouponKind::FirstYield => odd_coupon_yield(price_or_yield, |yield_rate| {
                        odd_first_coupon_price(
                            settlement,
                            maturity,
                            issue,
                            first_coupon,
                            rate,
                            yield_rate,
                            redemption,
                            frequency,
                            basis,
                        )
                    }),
                    _ => None,
                }
            }
            OddCouponKind::LastPrice | OddCouponKind::LastYield => {
                let (
                    Some(settlement),
                    Some(maturity),
                    Some(last_interest),
                    Some(rate),
                    Some(price_or_yield),
                    Some(redemption),
                    Some(frequency),
                ) = (
                    values.first().copied(),
                    values.get(1).copied(),
                    values.get(2).copied(),
                    values.get(3).copied(),
                    values.get(4).copied(),
                    values.get(5).copied(),
                    values.get(6).copied(),
                )
                else {
                    return partial_text_result(original_text);
                };
                let basis = values.get(7).copied().unwrap_or(0.0).trunc() as i32;
                match kind {
                    OddCouponKind::LastPrice => odd_last_coupon_price(
                        settlement,
                        maturity,
                        last_interest,
                        rate,
                        price_or_yield,
                        redemption,
                        frequency,
                        basis,
                    ),
                    OddCouponKind::LastYield => odd_coupon_yield(price_or_yield, |yield_rate| {
                        odd_last_coupon_price(
                            settlement,
                            maturity,
                            last_interest,
                            rate,
                            yield_rate,
                            redemption,
                            frequency,
                            basis,
                        )
                    }),
                    _ => None,
                }
            }
        };
        match value {
            Some(value) if value.is_finite() => number_result(value),
            _ => excel_num_error(),
        }
    }

    pub(super) fn duration_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: DurationKind,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let (Some(settlement), Some(maturity), Some(coupon), Some(yield_rate), Some(frequency)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
            values.get(3).copied(),
            values.get(4).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        let basis = values.get(5).copied().unwrap_or(0.0).trunc() as i32;
        let Some(mut duration) =
            regular_bond_duration(settlement, maturity, coupon, yield_rate, frequency, basis)
        else {
            return excel_num_error();
        };
        if kind == DurationKind::Modified {
            duration /= 1.0 + yield_rate / frequency.trunc();
        }
        number_result(duration)
    }
}
