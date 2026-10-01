use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::display_utils::format_number;
use super::finance_cashflow_math::{irr_value, mirr_value, rate_value, xirr_value, xnpv_value};
use super::finance_types::FinancialValueKind;
use super::result_utils::{
    excel_div_zero_error, excel_num_error, excel_value_error, partial_text_result,
};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    // Excel documents these as deterministic worksheet formulas over numeric
    // arguments; keep the lightweight emulator closed-form and side-effect free.
    // https://support.microsoft.com/en-us/office/pmt-function-0214da64-9a63-4996-bc20-214433fa6441
    // https://support.microsoft.com/en-us/office/fv-function-2eef9f44-a084-4c61-bdd8-4fe4bb1b71b3
    // https://support.microsoft.com/en-us/office/pv-function-23879d31-0e02-4321-be01-da16e8168cbd
    pub(super) fn financial_value_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: FinancialValueKind,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let Some(rate) = values.first().copied() else {
            return partial_text_result(original_text);
        };
        let Some(nper) = values.get(1).copied() else {
            return partial_text_result(original_text);
        };
        let third = values.get(2).copied().unwrap_or(0.0);
        let fourth = values.get(3).copied().unwrap_or(0.0);
        let due = values.get(4).copied().unwrap_or(0.0).trunc();
        if due != 0.0 && due != 1.0 {
            return excel_num_error();
        }
        let value = match kind {
            FinancialValueKind::Fv => {
                let pmt = third;
                let pv = fourth;
                if rate == 0.0 {
                    -(pv + pmt * nper)
                } else {
                    let factor = (1.0 + rate).powf(nper);
                    -(pv * factor + pmt * (1.0 + rate * due) * (factor - 1.0) / rate)
                }
            }
            FinancialValueKind::Pmt => {
                let pv = third;
                let fv = fourth;
                if nper == 0.0 {
                    return excel_num_error();
                }
                if rate == 0.0 {
                    -(pv + fv) / nper
                } else {
                    let factor = (1.0 + rate).powf(nper);
                    -rate * (fv + pv * factor) / ((1.0 + rate * due) * (factor - 1.0))
                }
            }
            FinancialValueKind::Pv => {
                let pmt = third;
                let fv = fourth;
                if rate == 0.0 {
                    -(fv + pmt * nper)
                } else {
                    let factor = (1.0 + rate).powf(nper);
                    -(fv + pmt * (1.0 + rate * due) * (factor - 1.0) / rate) / factor
                }
            }
        };
        if !value.is_finite() {
            return excel_num_error();
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // https://support.microsoft.com/en-us/office/nper-function-240535b5-6653-4d2d-bfcf-b6a38151d815
    pub(super) fn nper_handler(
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
        let (Some(rate), Some(pmt), Some(pv)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        let fv = values.get(3).copied().unwrap_or(0.0);
        let due = values.get(4).copied().unwrap_or(0.0).trunc();
        if due != 0.0 && due != 1.0 {
            return excel_num_error();
        }
        let value = if rate == 0.0 {
            if pmt == 0.0 {
                return excel_div_zero_error();
            }
            -(pv + fv) / pmt
        } else {
            let payment = pmt * (1.0 + rate * due);
            let numerator = payment - fv * rate;
            let denominator = pv * rate + payment;
            if denominator == 0.0 {
                return excel_num_error();
            }
            let ratio = numerator / denominator;
            if ratio <= 0.0 {
                return excel_num_error();
            }
            ratio.ln() / (1.0 + rate).ln()
        };
        if !value.is_finite() {
            return excel_num_error();
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // https://support.microsoft.com/en-us/office/npv-function-8672cb67-2576-4d07-b67b-ac28acf2a568
    pub(super) fn npv_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 2 {
            return partial_text_result(original_text);
        }
        let rate = match self.eval_bound_number_arg_or_error(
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
        if rate == -1.0 {
            return excel_div_zero_error();
        }
        let Some(values) =
            self.eval_bound_numeric_vector_args(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let mut total = 0.0;
        for (index, value) in values.iter().enumerate() {
            total += value / (1.0 + rate).powi(index as i32 + 1);
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(total),
            format_number(total),
        )
    }

    // FVSCHEDULE, IRR, MIRR, and RATE are documented worksheet
    // financial formulas. Keep these side-effect free and numeric-only.
    // https://support.microsoft.com/en-us/office/fvschedule-function-bec29522-bd87-4082-bab9-a241f3fb251d
    // https://support.microsoft.com/en-us/office/irr-function-64925eaa-9988-495b-b290-3ad0c163c1bc
    // https://support.microsoft.com/en-us/office/mirr-function-b020f038-7492-4fb4-93c1-35c345b53524
    // https://support.microsoft.com/en-us/office/rate-function-9f665657-4a7e-4bb7-a030-83fc59e748ce
    pub(super) fn fvschedule_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let mut value = match self.eval_bound_finite_number_arg_or_error(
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
        let Some(rates) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 1, interactive)
        else {
            return excel_value_error();
        };
        for rate in rates {
            if !rate.is_finite() {
                return excel_value_error();
            }
            value *= 1.0 + rate;
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn irr_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        _original_text: &str,
    ) -> EvalResult {
        let Some(values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return excel_value_error();
        };
        let guess = self
            .eval_bound_number_arg(current, args, binding, 1, interactive)
            .unwrap_or(0.1);
        match irr_value(&values, guess) {
            Some(value) if value.is_finite() => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(value),
                format_number(value),
            ),
            _ => excel_num_error(),
        }
    }

    pub(super) fn mirr_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return excel_value_error();
        };
        let finance_rate = match self.eval_bound_number_arg_or_error(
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
        let reinvest_rate = match self.eval_bound_number_arg_or_error(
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
        match mirr_value(&values, finance_rate, reinvest_rate) {
            Some(value) if value.is_finite() => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(value),
                format_number(value),
            ),
            _ => excel_div_zero_error(),
        }
    }

    pub(super) fn rate_handler(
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
        let (Some(nper), Some(pmt), Some(pv)) = (
            values.first().copied(),
            values.get(1).copied(),
            values.get(2).copied(),
        ) else {
            return partial_text_result(original_text);
        };
        let fv = values.get(3).copied().unwrap_or(0.0);
        let payment_type = values.get(4).copied().unwrap_or(0.0);
        let guess = values.get(5).copied().unwrap_or(0.1);
        match rate_value(nper, pmt, pv, fv, payment_type, guess) {
            Some(value) if value.is_finite() => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(value),
                format_number(value),
            ),
            _ => excel_num_error(),
        }
    }

    pub(super) fn xirr_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return excel_value_error();
        };
        let Some(dates) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 1, 1, interactive)
        else {
            return excel_value_error();
        };
        let guess = if args.len() >= 3 {
            match self.eval_bound_finite_number_arg_or_error(
                current,
                args,
                binding,
                2,
                interactive,
                original_text,
            ) {
                Ok(value) => value,
                Err(result) => return result,
            }
        } else {
            0.1
        };
        match xirr_value(&values, &dates, guess) {
            Some(value) if value.is_finite() => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(value),
                format_number(value),
            ),
            _ => excel_num_error(),
        }
    }

    // https://support.microsoft.com/en-us/office/xnpv-function-1b42bbf6-370f-4532-a0eb-d67c16b664b7
    pub(super) fn xnpv_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let rate = match self.eval_bound_finite_number_arg_or_error(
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
        let Some(values) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 1, interactive)
        else {
            return excel_value_error();
        };
        let Some(dates) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 1, 2, interactive)
        else {
            return excel_value_error();
        };
        match xnpv_value(rate, &values, &dates) {
            Some(value) if value.is_finite() => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(value),
                format_number(value),
            ),
            _ => excel_num_error(),
        }
    }
}
