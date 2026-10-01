use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike};

use crate::array_state::PcodeArrayStates;
use crate::host_api::normalize_pcode_runtime_call_name;
use crate::model::PcodeLiftedExpr;
use crate::name_map::PcodeNameMap;
use crate::rendering::render_identifier;
use crate::value_state::PcodeStringState;
use crate::{
    PcodeRuntimeScalar, PcodeStringFunctionSummary, evaluate_pcode_runtime_number_expr,
    evaluate_pcode_runtime_string_expr, evaluate_pcode_runtime_string_expr_with_arrays,
    evaluate_pcode_string_function_call, render_pcode_call_with_preview_args,
};

pub(crate) fn evaluate_pcode_environment_call(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> Option<(String, String)> {
    let (callee, args) = match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            (names.identifier(*id).or_else(|| names.member(*id))?, args)
        }
        PcodeLiftedExpr::BuiltinCall { name, args } => (*name, args),
        _ => return None,
    };
    let normalized = normalize_pcode_runtime_call_name(callee);
    if let Some(value) = evaluate_pcode_environment_datetime_call(
        normalized.as_str(),
        args,
        string_states,
        scalar_states,
        array_states,
        names,
    ) {
        let expression = render_pcode_call_with_preview_args(
            callee,
            args,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        );
        return Some((expression, value));
    }
    if matches!(normalized.as_str(), "curdir" | "curdir$") && args.is_empty() {
        let expression = render_pcode_call_with_preview_args(
            callee,
            args,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        );
        return Some((expression, emulated_pcode_curdir()));
    }
    if matches!(normalized.as_str(), "dir" | "dir$") && args.len() <= 1 {
        let expression = render_pcode_call_with_preview_args(
            callee,
            args,
            string_states,
            scalar_states,
            array_states,
            string_function_summaries,
            names,
        );
        return Some((expression, String::new()));
    }
    if !matches!(normalized.as_str(), "environ" | "environ$") || args.len() != 1 {
        return None;
    }
    let key = evaluate_pcode_runtime_string_expr(&args[0], string_states, scalar_states, names)
        .or_else(|| {
            evaluate_pcode_string_function_call(
                &args[0],
                string_states,
                scalar_states,
                array_states,
                string_function_summaries,
                names,
            )
        })?;
    let expression = render_pcode_call_with_preview_args(
        callee,
        args,
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        names,
    );
    Some((expression, emulated_pcode_environ(&key)))
}

pub(crate) fn evaluate_pcode_environment_datetime_call(
    normalized: &str,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<String> {
    match normalized {
        "now" | "fnnow" if args.is_empty() => Some(format_pcode_datetime(emulated_pcode_now())),
        "date" | "fndate" if args.is_empty() => Some(format_pcode_date(emulated_pcode_today())),
        "time" | "fntime" if args.is_empty() => Some(format_pcode_time(emulated_pcode_time())),
        "dateadd" | "fndateadd" => {
            let interval = evaluate_pcode_runtime_string_expr_with_arrays(
                args.first()?,
                string_states,
                scalar_states,
                array_states,
                names,
            )?;
            let amount = evaluate_pcode_runtime_number_expr(
                args.get(1)?,
                string_states,
                scalar_states,
                names,
            )?;
            let base = evaluate_pcode_datetime_arg(
                args.get(2)?,
                string_states,
                scalar_states,
                array_states,
                names,
            )?;
            apply_pcode_dateadd(&interval, amount, base).map(format_pcode_datetime)
        }
        _ => None,
    }
}

pub(crate) fn evaluate_pcode_datetime_arg(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    names: &PcodeNameMap,
) -> Option<NaiveDateTime> {
    if let PcodeLiftedExpr::Id { id } | PcodeLiftedExpr::Member { id } = expr {
        let name = normalize_pcode_runtime_call_name(render_identifier(*id, names).as_str());
        match name.as_str() {
            "now" | "fnnow" => return Some(emulated_pcode_now()),
            "date" | "fndate" => return Some(emulated_pcode_today().and_time(NaiveTime::MIN)),
            "time" | "fntime" => {
                return Some(emulated_pcode_today().and_time(emulated_pcode_time()));
            }
            _ => {}
        }
    }
    if let PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } = expr {
        let callee =
            normalize_pcode_runtime_call_name(names.identifier(*id).or_else(|| names.member(*id))?);
        match callee.as_str() {
            "now" | "fnnow" if args.is_empty() => return Some(emulated_pcode_now()),
            "date" | "fndate" if args.is_empty() => {
                return Some(emulated_pcode_today().and_time(NaiveTime::MIN));
            }
            "dateadd" | "fndateadd" => {
                let interval = evaluate_pcode_runtime_string_expr_with_arrays(
                    args.first()?,
                    string_states,
                    scalar_states,
                    array_states,
                    names,
                )?;
                let amount = evaluate_pcode_runtime_number_expr(
                    args.get(1)?,
                    string_states,
                    scalar_states,
                    names,
                )?;
                let base = evaluate_pcode_datetime_arg(
                    args.get(2)?,
                    string_states,
                    scalar_states,
                    array_states,
                    names,
                )?;
                return apply_pcode_dateadd(&interval, amount, base);
            }
            _ => {}
        }
    }
    if let PcodeLiftedExpr::BuiltinCall { name, args } = expr {
        let callee = normalize_pcode_runtime_call_name(name);
        match callee.as_str() {
            "now" | "fnnow" if args.is_empty() => return Some(emulated_pcode_now()),
            "date" | "fndate" if args.is_empty() => {
                return Some(emulated_pcode_today().and_time(NaiveTime::MIN));
            }
            _ => {}
        }
    }
    let text = evaluate_pcode_runtime_string_expr_with_arrays(
        expr,
        string_states,
        scalar_states,
        array_states,
        names,
    )?;
    parse_pcode_datetime(&text)
}

pub(crate) fn emulated_pcode_today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 6, 25).expect("default P-code environment date is valid")
}

pub(crate) fn emulated_pcode_time() -> NaiveTime {
    NaiveTime::from_hms_opt(0, 0, 0).expect("default P-code environment time is valid")
}

pub(crate) fn emulated_pcode_now() -> NaiveDateTime {
    emulated_pcode_today().and_time(emulated_pcode_time())
}

pub(crate) fn apply_pcode_dateadd(
    interval: &str,
    amount: f64,
    base: NaiveDateTime,
) -> Option<NaiveDateTime> {
    let amount = amount.trunc() as i64;
    match interval.to_ascii_lowercase().as_str() {
        "yyyy" => base
            .date()
            .with_year(base.year() + amount as i32)
            .map(|date| date.and_time(base.time())),
        "q" => add_pcode_months(base, amount * 3),
        "m" => add_pcode_months(base, amount),
        "y" | "d" | "w" => base.checked_add_signed(Duration::days(amount)),
        "ww" => base.checked_add_signed(Duration::weeks(amount)),
        "h" => base.checked_add_signed(Duration::hours(amount)),
        "n" => base.checked_add_signed(Duration::minutes(amount)),
        "s" => base.checked_add_signed(Duration::seconds(amount)),
        _ => None,
    }
}

pub(crate) fn add_pcode_months(base: NaiveDateTime, months: i64) -> Option<NaiveDateTime> {
    let date = base.date();
    let total = i64::from(date.year()) * 12 + i64::from(date.month0()) + months;
    let year = total.div_euclid(12) as i32;
    let month0 = total.rem_euclid(12) as u32;
    let day = date.day().min(last_day_of_pcode_month(year, month0 + 1)?);
    NaiveDate::from_ymd_opt(year, month0 + 1, day).map(|date| date.and_time(base.time()))
}

pub(crate) fn last_day_of_pcode_month(year: i32, month: u32) -> Option<u32> {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(next_year, next_month, 1)?
        .pred_opt()
        .map(|date| date.day())
}

pub(crate) fn format_pcode_date(date: NaiveDate) -> String {
    format!("{:02}.{:02}.{:04}", date.day(), date.month(), date.year())
}

pub(crate) fn format_pcode_time(time: NaiveTime) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}

pub(crate) fn format_pcode_datetime(value: NaiveDateTime) -> String {
    format!(
        "{} {}",
        format_pcode_date(value.date()),
        format_pcode_time(value.time())
    )
}

pub(crate) fn parse_pcode_datetime(value: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(value, "%d.%m.%Y %H:%M")
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M"))
        .ok()
        .or_else(|| {
            NaiveDate::parse_from_str(value, "%d.%m.%Y")
                .or_else(|_| NaiveDate::parse_from_str(value, "%Y-%m-%d"))
                .ok()
                .map(|date| date.and_time(NaiveTime::MIN))
        })
}

pub(crate) fn emulated_pcode_curdir() -> String {
    "C:\\Users\\Public\\Documents".to_string()
}

pub(crate) fn emulated_pcode_environ(key: &str) -> String {
    match key.to_ascii_uppercase().as_str() {
        "WINDIR" | "SYSTEMROOT" => "C:\\Windows".to_string(),
        "PROGRAMW6432" => "C:\\Program Files".to_string(),
        "USERPROFILE" => "C:\\Users\\Public".to_string(),
        "TEMP" | "TMP" => "C:\\Users\\Public\\Temp".to_string(),
        "APPDATA" => "C:\\Users\\Public\\AppData\\Roaming".to_string(),
        "LOCALAPPDATA" => "C:\\Users\\Public\\AppData\\Local".to_string(),
        "ALLUSERSPROFILE" => "C:\\ProgramData".to_string(),
        "COMSPEC" => "C:\\Windows\\System32\\cmd.exe".to_string(),
        "USERNAME" => "Public".to_string(),
        _ => String::new(),
    }
}

pub(crate) fn expand_pcode_percent_environment_vars(text: &str) -> String {
    let mut expanded = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        expanded.push_str(&rest[..start]);
        let after_start = &rest[start + 1..];
        let Some(end) = after_start.find('%') else {
            expanded.push('%');
            expanded.push_str(after_start);
            return expanded;
        };
        let key = &after_start[..end];
        if !key.is_empty()
            && key
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
        {
            let value = emulated_pcode_environ(key);
            if value.is_empty() {
                expanded.push('%');
                expanded.push_str(key);
                expanded.push('%');
            } else {
                expanded.push_str(&value);
            }
        } else {
            expanded.push('%');
            expanded.push_str(key);
            expanded.push('%');
        }
        rest = &after_start[end + 1..];
    }
    expanded.push_str(rest);
    expanded
}
