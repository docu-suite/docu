use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::result_utils::{excel_div_zero_error, excel_num_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder, format_number};

impl Interpreter {
    // https://support.microsoft.com/en-us/office/effect-function-910d4e4c-79e2-4009-95e6-507e04f11bc4
    // https://support.microsoft.com/en-us/office/nominal-function-7f1ae29b-6b92-435e-b950-ad8b190ddd2b
    pub(super) fn effect_nominal_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        effect: bool,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let (Some(rate), Some(periods)) = (values.first().copied(), values.get(1).copied()) else {
            return partial_text_result(original_text);
        };
        let periods = periods.trunc();
        if rate <= 0.0 || periods < 1.0 {
            return excel_num_error();
        }
        let value = if effect {
            (1.0 + rate / periods).powf(periods) - 1.0
        } else {
            periods * ((1.0 + rate).powf(1.0 / periods) - 1.0)
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // https://support.microsoft.com/en-us/office/dollarde-function-db85aab0-1677-428a-9dfd-a38476693427
    // https://support.microsoft.com/en-us/office/dollarfr-function-0835d163-3023-4a33-9824-3042c5d4f495
    pub(super) fn dollar_fraction_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        decimal: bool,
    ) -> EvalResult {
        let Some(values) = self.eval_bound_numeric_args(current, args, binding, interactive) else {
            return partial_text_result(original_text);
        };
        let (Some(dollar), Some(fraction)) = (values.first().copied(), values.get(1).copied())
        else {
            return partial_text_result(original_text);
        };
        let fraction = fraction.trunc();
        if fraction < 0.0 {
            return excel_num_error();
        }
        if fraction == 0.0 {
            return excel_div_zero_error();
        }
        let integer = dollar.trunc();
        let value = if decimal {
            integer + (dollar - integer) * 100.0 / fraction
        } else {
            integer + (dollar - integer) * fraction / 100.0
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }
}
