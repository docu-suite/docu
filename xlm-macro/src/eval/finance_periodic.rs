use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::finance_cashflow_math::{cumipmt_value, cumprinc_value, financial_payment, ipmt_value};
use super::result_utils::{excel_num_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder, format_number};

impl Interpreter {
    // IPMT, ISPMT, PPMT, CUMIPMT, and CUMPRINC are period-oriented worksheet
    // financial formulas. Keep these side-effect free and numeric-only.
    // https://support.microsoft.com/en-us/office/ipmt-function-5cce0ad6-8402-4a41-8d29-61a0b054cb6f
    // https://support.microsoft.com/en-us/office/ispmt-function-fa58adb6-9d39-4ce0-8f43-75399cea56cc
    // https://support.microsoft.com/en-us/office/ppmt-function-c370d9e3-7749-4ca4-beea-b06c6ac95e1b
    pub(super) fn ppmt_handler(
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
        let (Some(rate), Some(period), Some(nper), Some(pv)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
            values.get(3).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        let fv = values.get(4).copied().unwrap_or(0.0);
        let payment_type = values.get(5).copied().unwrap_or(0.0);
        let Some(payment) = financial_payment(rate, nper, pv, fv, payment_type) else {
            return excel_num_error();
        };
        let Some(interest) = ipmt_value(rate, period, nper, pv, fv, payment_type) else {
            return excel_num_error();
        };
        let value = payment - interest;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn ipmt_handler(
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
        let (Some(rate), Some(period), Some(nper), Some(pv)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
            values.get(3).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        let fv = values.get(4).copied().unwrap_or(0.0);
        let payment_type = values.get(5).copied().unwrap_or(0.0);
        match ipmt_value(rate, period, nper, pv, fv, payment_type) {
            Some(value) if value.is_finite() => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(value),
                format_number(value),
            ),
            _ => excel_num_error(),
        }
    }

    pub(super) fn ispmt_handler(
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
        let (Some(rate), Some(period), Some(nper), Some(pv)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
            values.get(3).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        if ![rate, period, nper, pv]
            .iter()
            .all(|value| value.is_finite())
            || nper == 0.0
        {
            return excel_num_error();
        }
        let value = pv * rate * (period / nper - 1.0);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn cumipmt_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(numbers) = self.eval_bound_numeric_args(current, args, binding, interactive)
        else {
            return partial_text_result(original_text);
        };
        if numbers.len() != 6 {
            return partial_text_result(original_text);
        }
        let value = cumipmt_value(
            numbers[0], numbers[1], numbers[2], numbers[3], numbers[4], numbers[5],
        );
        match value {
            Some(value) if value.is_finite() => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(value),
                format_number(value),
            ),
            _ => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Error("#NUM!".to_string()),
                "#NUM!",
            ),
        }
    }

    pub(super) fn cumprinc_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(numbers) = self.eval_bound_numeric_args(current, args, binding, interactive)
        else {
            return partial_text_result(original_text);
        };
        if numbers.len() != 6 {
            return partial_text_result(original_text);
        }
        let value = cumprinc_value(
            numbers[0], numbers[1], numbers[2], numbers[3], numbers[4], numbers[5],
        );
        match value {
            Some(value) if value.is_finite() => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(value),
                format_number(value),
            ),
            _ => excel_num_error(),
        }
    }
}
