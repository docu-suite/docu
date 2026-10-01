use chrono::{Datelike, Timelike};

use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::date_time_serial::{
    excel_date_serial, excel_date_serial_from_date, excel_serial_datetime,
    parse_invariant_date_text, parse_timevalue_text,
};
use super::display_utils::format_number;
use super::result_utils::{excel_num_error, excel_value_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DatePart {
    Year,
    Month,
    Hour,
    Minute,
    Second,
}

impl Interpreter {
    pub(super) fn day_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if self.environment.config().day.is_some() {
            if let Some(value) = self.environment.day(None) {
                return self.env_result(original_text, value);
            }
        }
        let serial = self.eval_bound_number_arg(current, args, binding, 0, interactive);
        if let Some(value) = self.environment.day(serial) {
            return self.env_result(original_text, value);
        }
        EvalResult::new(
            EvalStatus::NotImplemented,
            Value::Text(original_text.to_string()),
            original_text,
        )
    }

    pub(super) fn now_handler(&mut self, original_text: &str) -> EvalResult {
        let value = self.environment.now();
        self.env_result(original_text, value)
    }

    pub(super) fn today_handler(&mut self, original_text: &str) -> EvalResult {
        let value = self.environment.today();
        self.env_result(original_text, value)
    }

    pub(super) fn date_part_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        part: DatePart,
    ) -> EvalResult {
        let Some(serial) =
            self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(datetime) = excel_serial_datetime(serial) else {
            return partial_text_result(original_text);
        };
        let value = match part {
            DatePart::Year => datetime.year() as f64,
            DatePart::Month => datetime.month() as f64,
            DatePart::Hour => datetime.time().hour() as f64,
            DatePart::Minute => datetime.time().minute() as f64,
            DatePart::Second => datetime.time().second() as f64,
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn date_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let year = match self.eval_bound_number_arg_or_error(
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
        let month = match self.eval_bound_number_arg_or_error(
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
        let day = match self.eval_bound_number_arg_or_error(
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
        let Some(serial) = excel_date_serial(
            year.trunc() as i32,
            month.trunc() as i32,
            day.trunc() as i32,
        ) else {
            return excel_num_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(serial as f64),
            serial.to_string(),
        )
    }

    // DATEVALUE is locale-sensitive in Excel. Use a small deterministic parser
    // for common workbook-literal forms instead of depending on host locale.
    // https://support.microsoft.com/en-us/office/datevalue-function-df8b07d4-7761-4a93-bc33-b7471bbff252
    pub(super) fn datevalue_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(text) = self.eval_bound_text_arg(current, args, binding, 0, interactive) else {
            return partial_text_result(original_text);
        };
        let Some(date) = parse_invariant_date_text(&text) else {
            return excel_value_error();
        };
        let Some(serial) = excel_date_serial_from_date(date) else {
            return excel_num_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(serial as f64),
            serial.to_string(),
        )
    }

    pub(super) fn time_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let hour = match self.eval_bound_number_arg_or_error(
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
        let minute = match self.eval_bound_number_arg_or_error(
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
        let second = match self.eval_bound_number_arg_or_error(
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
        let seconds = (hour.trunc() as i64)
            .saturating_mul(3600)
            .saturating_add((minute.trunc() as i64).saturating_mul(60))
            .saturating_add(second.trunc() as i64);
        let seconds = seconds.rem_euclid(86_400);
        let value = seconds as f64 / 86_400.0;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // TIMEVALUE is documented as text-to-time and returns the fractional day.
    // Keep parsing locale-invariant for generated fixtures and malware literals.
    // https://support.microsoft.com/en-us/office/timevalue-function-0b615c12-33d8-4431-bf3d-f3eb6d186645
    pub(super) fn timevalue_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(text) = self.eval_bound_text_arg(current, args, binding, 0, interactive) else {
            return partial_text_result(original_text);
        };
        let Some(value) = parse_timevalue_text(&text) else {
            return excel_value_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }
}
