use std::collections::HashSet;

use chrono::{Datelike, NaiveDate, Timelike};

pub(super) fn excel_serial_datetime(value: f64) -> Option<chrono::NaiveDateTime> {
    if !value.is_finite() {
        return None;
    }
    // Excel serial-date functions take a serial_number argument. Reuse the
    // workbook display convention used for MS-XLS DateMode / MS-XLSB date1904
    // handling; XLM corpus samples currently exercise the default 1900 system.
    let base = NaiveDate::from_ymd_opt(1899, 12, 30)?;
    let days = value.trunc() as i64;
    let seconds = (value.fract().abs() * 86_400.0).round() as i64;
    let date = base.checked_add_signed(chrono::Duration::days(days))?;
    let datetime = date.and_hms_opt(0, 0, 0)?;
    Some(datetime + chrono::Duration::seconds(seconds))
}

pub(super) fn excel_serial_date(value: f64) -> Option<NaiveDate> {
    excel_serial_datetime(value).map(|datetime| datetime.date())
}

pub(super) fn excel_date_serial_from_date(date: NaiveDate) -> Option<i64> {
    let base = NaiveDate::from_ymd_opt(1899, 12, 30)?;
    Some(date.signed_duration_since(base).num_days())
}

pub(super) fn parse_invariant_date_text(text: &str) -> Option<NaiveDate> {
    let text = text.trim();
    let formats = [
        "%Y-%m-%d", "%Y/%m/%d", "%d.%m.%Y", "%m/%d/%Y", "%d-%b-%Y", "%d %b %Y", "%b %d %Y",
        "%B %d %Y",
    ];
    formats
        .iter()
        .find_map(|format| NaiveDate::parse_from_str(text, format).ok())
}

pub(super) fn parse_timevalue_text(text: &str) -> Option<f64> {
    let text = text.trim();
    let formats = ["%H:%M:%S", "%H:%M", "%I:%M:%S %p", "%I:%M %p"];
    let time = formats
        .iter()
        .find_map(|format| chrono::NaiveTime::parse_from_str(text, format).ok())?;
    Some(time.num_seconds_from_midnight() as f64 / 86_400.0)
}

pub(super) fn completed_years(start: NaiveDate, end: NaiveDate) -> i32 {
    let mut years = end.year() - start.year();
    let anniversary = same_month_day_or_month_end(end.year(), start.month(), start.day());
    if anniversary.is_some_and(|date| date > end) {
        years -= 1;
    }
    years
}

pub(super) fn completed_months(start: NaiveDate, end: NaiveDate) -> i32 {
    let mut months = (end.year() - start.year()) * 12 + end.month() as i32 - start.month() as i32;
    if end.day() < start.day() {
        months -= 1;
    }
    months
}

pub(super) fn same_month_day_or_month_end(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(year, month, day).or_else(|| {
        days_in_month(year, month)
            .and_then(|month_day| NaiveDate::from_ymd_opt(year, month, month_day))
    })
}

pub(super) fn previous_month(year: i32, month: u32) -> (i32, u32) {
    if month == 1 {
        (year - 1, 12)
    } else {
        (year, month - 1)
    }
}

pub(super) fn days360_between(start: NaiveDate, end: NaiveDate, european: bool) -> i32 {
    let mut start_day = start.day() as i32;
    let mut end_day = end.day() as i32;
    if european {
        start_day = start_day.min(30);
        end_day = end_day.min(30);
    } else {
        if start_day == 31 {
            start_day = 30;
        }
        if end_day == 31 && start_day >= 30 {
            end_day = 30;
        }
    }
    (end.year() - start.year()) * 360
        + (end.month() as i32 - start.month() as i32) * 30
        + (end_day - start_day)
}

pub(super) fn edate_serial(start: NaiveDate, months: i32) -> Option<i64> {
    let month_index = start.year().checked_mul(12)? + start.month0() as i32;
    let target_index = month_index.checked_add(months)?;
    let year = target_index.div_euclid(12);
    let month0 = target_index.rem_euclid(12);
    let month = month0 as u32 + 1;
    let day = start.day().min(days_in_month(year, month)?);
    let target = NaiveDate::from_ymd_opt(year, month, day)?;
    let base = NaiveDate::from_ymd_opt(1899, 12, 30)?;
    Some(target.signed_duration_since(base).num_days())
}

pub(super) fn eomonth_serial(start: NaiveDate, months: i32) -> Option<i64> {
    let month_index = start.year().checked_mul(12)? + start.month0() as i32;
    let target_index = month_index.checked_add(months)?;
    let year = target_index.div_euclid(12);
    let month = target_index.rem_euclid(12) as u32 + 1;
    let day = days_in_month(year, month)?;
    let target = NaiveDate::from_ymd_opt(year, month, day)?;
    let base = NaiveDate::from_ymd_opt(1899, 12, 30)?;
    Some(target.signed_duration_since(base).num_days())
}

pub(super) fn days_in_month(year: i32, month: u32) -> Option<u32> {
    let (next_year, next_month) = if month == 12 {
        (year.checked_add(1)?, 1)
    } else {
        (year, month.checked_add(1)?)
    };
    let first_next = NaiveDate::from_ymd_opt(next_year, next_month, 1)?;
    Some((first_next - chrono::Duration::days(1)).day())
}

pub(super) fn days_from_week_start(day: chrono::Weekday, week_start: chrono::Weekday) -> i32 {
    let day = day.num_days_from_monday() as i32;
    let start = week_start.num_days_from_monday() as i32;
    (day - start).rem_euclid(7)
}

fn is_weekday(date: NaiveDate, holidays: &HashSet<i64>) -> bool {
    let weekday = date.weekday();
    !matches!(weekday, chrono::Weekday::Sat | chrono::Weekday::Sun)
        && excel_date_serial_from_date(date).is_some_and(|serial| !holidays.contains(&serial))
}

pub(super) fn workday_date(
    start: NaiveDate,
    days: i64,
    holidays: &HashSet<i64>,
) -> Option<NaiveDate> {
    if days == 0 {
        return Some(start);
    }
    let step = if days > 0 { 1 } else { -1 };
    let mut remaining = days.abs();
    let mut date = start;
    while remaining > 0 {
        date = date.checked_add_signed(chrono::Duration::days(step))?;
        if is_weekday(date, holidays) {
            remaining -= 1;
        }
    }
    Some(date)
}

pub(super) fn networkdays_count(start: NaiveDate, end: NaiveDate, holidays: &HashSet<i64>) -> i64 {
    let step = if start <= end { 1 } else { -1 };
    let mut date = start;
    let mut count = 0;
    loop {
        if is_weekday(date, holidays) {
            count += step;
        }
        if date == end {
            break;
        }
        let Some(next) = date.checked_add_signed(chrono::Duration::days(step)) else {
            break;
        };
        date = next;
    }
    count
}

pub(super) fn yearfrac_value(start: NaiveDate, end: NaiveDate, basis: i32) -> Option<f64> {
    let (start, end, sign) = if start <= end {
        (start, end, 1.0)
    } else {
        (end, start, -1.0)
    };
    let actual_days = end.signed_duration_since(start).num_days() as f64;
    let value = match basis {
        0 => days360_between(start, end, false) as f64 / 360.0,
        1 => actual_days / actual_actual_year_length(start, end)?,
        2 => actual_days / 360.0,
        3 => actual_days / 365.0,
        4 => days360_between(start, end, true) as f64 / 360.0,
        _ => return None,
    };
    Some(value * sign)
}

fn actual_actual_year_length(start: NaiveDate, end: NaiveDate) -> Option<f64> {
    if start == end {
        return Some(days_in_year(start.year())? as f64);
    }
    if start.year() == end.year() {
        return Some(days_in_year(start.year())? as f64);
    }
    let years = (start.year()..=end.year()).collect::<Vec<_>>();
    let total = years
        .iter()
        .map(|year| days_in_year(*year))
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .sum::<u32>();
    Some(total as f64 / years.len() as f64)
}

fn days_in_year(year: i32) -> Option<u32> {
    let start = NaiveDate::from_ymd_opt(year, 1, 1)?;
    let end = NaiveDate::from_ymd_opt(year + 1, 1, 1)?;
    Some(end.signed_duration_since(start).num_days() as u32)
}

pub(super) fn excel_date_serial(year: i32, month: i32, day: i32) -> Option<i64> {
    let year = if (0..=1899).contains(&year) {
        year + 1900
    } else {
        year
    };
    let month_index = year.checked_mul(12)?.checked_add(month.checked_sub(1)?)?;
    let normalized_year = month_index.div_euclid(12);
    let normalized_month = month_index.rem_euclid(12) as u32 + 1;
    let first = NaiveDate::from_ymd_opt(normalized_year, normalized_month, 1)?;
    let date = first.checked_add_signed(chrono::Duration::days((day - 1) as i64))?;
    let base = NaiveDate::from_ymd_opt(1899, 12, 30)?;
    Some(date.signed_duration_since(base).num_days())
}
