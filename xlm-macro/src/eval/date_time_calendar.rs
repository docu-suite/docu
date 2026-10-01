use std::collections::HashSet;

use chrono::{Datelike, NaiveDate};
use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::date_time_serial::{
    completed_months, completed_years, days_from_week_start, days_in_month, days360_between,
    edate_serial, eomonth_serial, excel_date_serial_from_date, excel_serial_date,
    excel_serial_datetime, networkdays_count, previous_month, same_month_day_or_month_end,
    workday_date, yearfrac_value,
};
use super::display_utils::{format_number, unwrap_str_literal};
use super::result_utils::{excel_num_error, excel_value_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn edate_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let serial = match self.eval_bound_finite_number_arg_or_error(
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
        let months = match self.eval_bound_finite_number_arg_or_error(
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
        let Some(datetime) = excel_serial_datetime(serial) else {
            return excel_value_error();
        };
        let Some(result) = edate_serial(datetime.date(), months.trunc() as i32) else {
            return excel_value_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result as f64),
            result.to_string(),
        )
    }

    pub(super) fn eomonth_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let serial = match self.eval_bound_finite_number_arg_or_error(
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
        let months = match self.eval_bound_finite_number_arg_or_error(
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
        let Some(datetime) = excel_serial_datetime(serial) else {
            return excel_value_error();
        };
        let Some(result) = eomonth_serial(datetime.date(), months.trunc() as i32) else {
            return excel_value_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result as f64),
            result.to_string(),
        )
    }

    pub(super) fn weeknum_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let serial = match self.eval_bound_finite_number_arg_or_error(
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
        let return_type = match self.eval_bound_optional_number_arg_or_error(
            current,
            args,
            binding,
            1,
            1.0,
            interactive,
            original_text,
        ) {
            Ok(value) => value.trunc() as i32,
            Err(result) => return result,
        };
        let Some(datetime) = excel_serial_datetime(serial) else {
            return excel_num_error();
        };
        let Some(first_day) = NaiveDate::from_ymd_opt(datetime.year(), 1, 1) else {
            return excel_num_error();
        };
        let week_start = match return_type {
            1 | 17 => chrono::Weekday::Sun,
            2 | 11 => chrono::Weekday::Mon,
            12 => chrono::Weekday::Tue,
            13 => chrono::Weekday::Wed,
            14 => chrono::Weekday::Thu,
            15 => chrono::Weekday::Fri,
            16 => chrono::Weekday::Sat,
            _ => return excel_num_error(),
        };
        let first_offset = days_from_week_start(first_day.weekday(), week_start);
        let day_of_year = datetime.ordinal() as i32 - 1;
        let week = ((day_of_year + first_offset) / 7 + 1) as f64;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(week),
            format_number(week),
        )
    }

    // WORKDAY and NETWORKDAYS are deterministic weekday counters with optional
    // holiday ranges. The emulator uses Excel's Saturday/Sunday weekend model.
    // https://support.microsoft.com/en-us/office/workday-function-f764a5b7-05fc-4494-9486-60d494efbf33
    // https://support.microsoft.com/en-us/office/networkdays-function-48e717bf-a7a3-495f-969e-5005e3eb18e7
    pub(super) fn workday_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let start = match self.eval_bound_number_arg_or_error(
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
        let days = match self.eval_bound_finite_number_arg_or_error(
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
        let Some(start) = excel_serial_date(start) else {
            return excel_value_error();
        };
        let Some(holidays) = self.holiday_set(current, args, binding, 2, interactive) else {
            return partial_text_result(original_text);
        };
        let Some(result) = workday_date(start, days.trunc() as i64, &holidays) else {
            return excel_num_error();
        };
        let Some(serial) = excel_date_serial_from_date(result) else {
            return excel_num_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(serial as f64),
            serial.to_string(),
        )
    }

    pub(super) fn networkdays_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let start = match self.eval_bound_number_arg_or_error(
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
        let end = match self.eval_bound_number_arg_or_error(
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
        let (Some(start), Some(end)) = (excel_serial_date(start), excel_serial_date(end)) else {
            return excel_value_error();
        };
        let Some(holidays) = self.holiday_set(current, args, binding, 2, interactive) else {
            return partial_text_result(original_text);
        };
        let value = networkdays_count(start, end, &holidays) as f64;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn holiday_set(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> Option<HashSet<i64>> {
        if args.len() <= index {
            return Some(HashSet::new());
        }
        Some(
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, index, interactive)?
                .into_iter()
                .map(|value| value.trunc() as i64)
                .collect(),
        )
    }

    // https://support.microsoft.com/en-us/office/yearfrac-function-3844141e-c76d-4143-82b6-208454ddc6a8
    pub(super) fn yearfrac_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let start = match self.eval_bound_number_arg_or_error(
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
        let end = match self.eval_bound_number_arg_or_error(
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
        let basis = match self.eval_bound_optional_number_arg_or_error(
            current,
            args,
            binding,
            2,
            0.0,
            interactive,
            original_text,
        ) {
            Ok(value) => value.trunc() as i32,
            Err(result) => return result,
        };
        let (Some(start), Some(end)) = (excel_serial_date(start), excel_serial_date(end)) else {
            return excel_value_error();
        };
        let Some(value) = yearfrac_value(start, end, basis) else {
            return excel_num_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    // https://support.microsoft.com/en-us/office/days360-function-b9a509fd-49ef-407e-94df-0cbda5718c2a
    pub(super) fn days360_handler(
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
        let (Some(start), Some(end)) = (values.first().copied(), values.get(1).copied()) else {
            return partial_text_result(original_text);
        };
        let european = values.get(2).copied().unwrap_or(0.0) != 0.0;
        let (Some(start), Some(end)) = (excel_serial_date(start), excel_serial_date(end)) else {
            return excel_value_error();
        };
        let value = days360_between(start, end, european);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value as f64),
            format_number(value as f64),
        )
    }

    // https://support.microsoft.com/en-us/office/datedif-function-25dba1a4-2812-480b-84dd-8b32a451b35c
    pub(super) fn datedif_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let unit = self.eval_bound_text_arg(current, args, binding, 2, interactive);
        let start = match self.eval_bound_number_arg_or_error(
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
        let end = match self.eval_bound_number_arg_or_error(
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
        let Some(unit) = unit else {
            return partial_text_result(original_text);
        };
        let (Some(start), Some(end)) = (excel_serial_date(start), excel_serial_date(end)) else {
            return excel_value_error();
        };
        if end < start {
            return excel_num_error();
        }
        let unit = unwrap_str_literal(&unit).to_ascii_uppercase();
        let value = match unit.as_str() {
            "Y" => completed_years(start, end),
            "M" => completed_months(start, end),
            "D" => end.signed_duration_since(start).num_days() as i32,
            "MD" => {
                let mut days = end.day() as i32 - start.day() as i32;
                if days < 0 {
                    let (prev_year, prev_month) = previous_month(end.year(), end.month());
                    days += days_in_month(prev_year, prev_month).unwrap_or(30) as i32;
                }
                days
            }
            "YM" => completed_months(start, end).rem_euclid(12),
            "YD" => {
                let Some(mut aligned) =
                    same_month_day_or_month_end(end.year(), start.month(), start.day())
                else {
                    return excel_value_error();
                };
                if aligned > end {
                    aligned =
                        same_month_day_or_month_end(end.year() - 1, start.month(), start.day())
                            .unwrap_or(aligned);
                }
                end.signed_duration_since(aligned).num_days() as i32
            }
            _ => return excel_num_error(),
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value as f64),
            format_number(value as f64),
        )
    }

    pub(super) fn weekday_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let serial = match self.eval_bound_finite_number_arg_or_error(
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
        let return_type = match self.eval_bound_optional_number_arg_or_error(
            current,
            args,
            binding,
            1,
            1.0,
            interactive,
            original_text,
        ) {
            Ok(value) => value.trunc() as i32,
            Err(result) => return result,
        };
        let Some(datetime) = excel_serial_datetime(serial) else {
            return excel_num_error();
        };
        let iso = datetime.date().weekday().number_from_monday() as i32;
        let value = match return_type {
            1 => iso % 7 + 1,
            2 => iso,
            3 => iso - 1,
            11..=17 => {
                let start = return_type - 10;
                (iso - start).rem_euclid(7) + 1
            }
            _ => return excel_num_error(),
        } as f64;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }
}
