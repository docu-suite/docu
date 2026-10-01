use chrono::{Datelike, NaiveDate};

use super::date_time_serial::{days_in_month, days360_between, excel_serial_date, yearfrac_value};

#[derive(Clone, Copy, Debug)]
pub(super) struct CouponSchedule {
    pub(super) previous: NaiveDate,
    pub(super) next: NaiveDate,
    pub(super) remaining_coupons: u32,
}

pub(super) fn coupon_schedule(
    settlement: NaiveDate,
    maturity: NaiveDate,
    frequency: i32,
) -> Option<CouponSchedule> {
    if settlement >= maturity || !matches!(frequency, 1 | 2 | 4) {
        return None;
    }
    let months_per_coupon = 12 / frequency;
    let mut next = maturity;
    let mut previous = add_months_clamped(next, -months_per_coupon)?;
    let mut guard = 0;
    while previous > settlement {
        next = previous;
        previous = add_months_clamped(previous, -months_per_coupon)?;
        guard += 1;
        if guard > 400 {
            return None;
        }
    }

    let mut remaining_coupons = 1;
    let mut cursor = next;
    while cursor < maturity {
        cursor = add_months_clamped(cursor, months_per_coupon)?;
        remaining_coupons += 1;
        if remaining_coupons > 400 {
            return None;
        }
    }
    Some(CouponSchedule {
        previous,
        next,
        remaining_coupons,
    })
}

fn add_months_clamped(date: NaiveDate, months: i32) -> Option<NaiveDate> {
    let month_index = date.year().checked_mul(12)? + date.month0() as i32;
    let target_index = month_index.checked_add(months)?;
    let year = target_index.div_euclid(12);
    let month = target_index.rem_euclid(12) as u32 + 1;
    let day = date.day().min(days_in_month(year, month)?);
    NaiveDate::from_ymd_opt(year, month, day)
}

pub(super) fn coupon_elapsed_days(start: NaiveDate, end: NaiveDate, basis: i32) -> Option<f64> {
    let value = match basis {
        0 => days360_between(start, end, false) as f64,
        1..=3 => end.signed_duration_since(start).num_days() as f64,
        4 => days360_between(start, end, true) as f64,
        _ => return None,
    };
    Some(value)
}

pub(super) fn coupon_period_days(
    previous: NaiveDate,
    next: NaiveDate,
    frequency: i32,
    basis: i32,
) -> Option<f64> {
    let value = match basis {
        0 | 2 | 4 => 360.0 / frequency as f64,
        1 => next.signed_duration_since(previous).num_days() as f64,
        3 => 365.0 / frequency as f64,
        _ => return None,
    };
    Some(value)
}

#[derive(Clone, Debug)]
struct BondCashflowSchedule {
    frequency: f64,
    accrued_fraction: f64,
    exponents: Vec<f64>,
}

fn regular_bond_schedule(
    settlement: NaiveDate,
    maturity: NaiveDate,
    frequency: i32,
    basis: i32,
) -> Option<BondCashflowSchedule> {
    let schedule = coupon_schedule(settlement, maturity, frequency)?;
    let period_days = coupon_period_days(schedule.previous, schedule.next, frequency, basis)?;
    let accrued_days = coupon_elapsed_days(schedule.previous, settlement, basis)?;
    let days_to_next = coupon_elapsed_days(settlement, schedule.next, basis)?;
    if period_days <= 0.0 || days_to_next <= 0.0 {
        return None;
    }
    let first_exponent = days_to_next / period_days;
    let exponents = (0..schedule.remaining_coupons)
        .map(|index| first_exponent + index as f64)
        .collect::<Vec<_>>();
    Some(BondCashflowSchedule {
        frequency: frequency as f64,
        accrued_fraction: accrued_days / period_days,
        exponents,
    })
}

fn regular_bond_schedule_from_serials(
    settlement: f64,
    maturity: f64,
    frequency: f64,
    basis: i32,
) -> Option<BondCashflowSchedule> {
    if ![settlement, maturity, frequency]
        .iter()
        .all(|value| value.is_finite())
    {
        return None;
    }
    let frequency = frequency.trunc() as i32;
    let (settlement, maturity) = (excel_serial_date(settlement)?, excel_serial_date(maturity)?);
    regular_bond_schedule(settlement, maturity, frequency, basis)
}

fn regular_bond_dirty_price(
    rate: f64,
    yield_rate: f64,
    redemption: f64,
    schedule: &BondCashflowSchedule,
) -> Option<f64> {
    if ![rate, yield_rate, redemption]
        .iter()
        .all(|value| value.is_finite())
        || rate < 0.0
        || redemption <= 0.0
        || yield_rate <= -schedule.frequency
    {
        return None;
    }
    let base = 1.0 + yield_rate / schedule.frequency;
    if base <= 0.0 {
        return None;
    }
    let coupon = 100.0 * rate / schedule.frequency;
    let mut price = 0.0;
    for (index, exponent) in schedule.exponents.iter().copied().enumerate() {
        let mut cash_flow = coupon;
        if index + 1 == schedule.exponents.len() {
            cash_flow += redemption;
        }
        price += cash_flow / base.powf(exponent);
    }
    price.is_finite().then_some(price)
}

pub(super) fn regular_bond_price(
    settlement: f64,
    maturity: f64,
    rate: f64,
    yield_rate: f64,
    redemption: f64,
    frequency: f64,
    basis: i32,
) -> Option<f64> {
    let schedule = regular_bond_schedule_from_serials(settlement, maturity, frequency, basis)?;
    let dirty = regular_bond_dirty_price(rate, yield_rate, redemption, &schedule)?;
    let accrued = 100.0 * rate / schedule.frequency * schedule.accrued_fraction;
    (dirty - accrued).is_finite().then_some(dirty - accrued)
}

pub(super) fn regular_bond_yield(
    settlement: f64,
    maturity: f64,
    rate: f64,
    price: f64,
    redemption: f64,
    frequency: f64,
    basis: i32,
) -> Option<f64> {
    if ![rate, price, redemption, frequency]
        .iter()
        .all(|value| value.is_finite())
        || rate < 0.0
        || price <= 0.0
        || redemption <= 0.0
    {
        return None;
    }
    let schedule = regular_bond_schedule_from_serials(settlement, maturity, frequency, basis)?;
    let mut low = -0.999_999 * schedule.frequency;
    let mut high = 1.0;
    let price_at = |yield_rate: f64| {
        let dirty = regular_bond_dirty_price(rate, yield_rate, redemption, &schedule)?;
        let accrued = 100.0 * rate / schedule.frequency * schedule.accrued_fraction;
        Some(dirty - accrued)
    };
    if price_at(low)? < price {
        return None;
    }
    while price_at(high)? > price {
        high *= 2.0;
        if high > 1.0e6 {
            return None;
        }
    }
    for _ in 0..100 {
        let mid = (low + high) / 2.0;
        if price_at(mid)? > price {
            low = mid;
        } else {
            high = mid;
        }
    }
    Some((low + high) / 2.0)
}

pub(super) fn odd_last_coupon_price(
    settlement: f64,
    maturity: f64,
    last_interest: f64,
    rate: f64,
    yield_rate: f64,
    redemption: f64,
    frequency: f64,
    basis: i32,
) -> Option<f64> {
    validate_odd_coupon_numbers(&[
        settlement,
        maturity,
        last_interest,
        rate,
        yield_rate,
        redemption,
        frequency,
    ])?;
    let frequency = validate_frequency_basis(frequency, basis)?;
    if rate < 0.0 || yield_rate <= -(frequency as f64) || redemption <= 0.0 {
        return None;
    }
    let (settlement, maturity, last_interest) = (
        excel_serial_date(settlement)?,
        excel_serial_date(maturity)?,
        excel_serial_date(last_interest)?,
    );
    if !(maturity > settlement && settlement > last_interest) {
        return None;
    }
    let period_days = coupon_period_days(last_interest, maturity, frequency, basis)?;
    let accrued_days = coupon_elapsed_days(last_interest, settlement, basis)?;
    let settlement_to_maturity = coupon_elapsed_days(settlement, maturity, basis)?;
    let last_to_maturity = coupon_elapsed_days(last_interest, maturity, basis)?;
    if period_days <= 0.0 || settlement_to_maturity <= 0.0 {
        return None;
    }
    let coupon = 100.0 * rate / frequency as f64;
    let denominator = 1.0 + yield_rate / frequency as f64 * settlement_to_maturity / period_days;
    if denominator <= 0.0 {
        return None;
    }
    let redemption_with_coupon = redemption + coupon * last_to_maturity / period_days;
    let accrued = coupon * accrued_days / period_days;
    let value = redemption_with_coupon / denominator - accrued;
    value.is_finite().then_some(value)
}

pub(super) fn odd_first_coupon_price(
    settlement: f64,
    maturity: f64,
    issue: f64,
    first_coupon: f64,
    rate: f64,
    yield_rate: f64,
    redemption: f64,
    frequency: f64,
    basis: i32,
) -> Option<f64> {
    validate_odd_coupon_numbers(&[
        settlement,
        maturity,
        issue,
        first_coupon,
        rate,
        yield_rate,
        redemption,
        frequency,
    ])?;
    let frequency = validate_frequency_basis(frequency, basis)?;
    if rate < 0.0 || yield_rate <= -(frequency as f64) || redemption <= 0.0 {
        return None;
    }
    let (settlement, maturity, issue, first_coupon) = (
        excel_serial_date(settlement)?,
        excel_serial_date(maturity)?,
        excel_serial_date(issue)?,
        excel_serial_date(first_coupon)?,
    );
    if !(maturity > first_coupon && first_coupon > settlement && settlement > issue) {
        return None;
    }
    let months_per_coupon = 12 / frequency;
    let coupon = 100.0 * rate / frequency as f64;
    let base = 1.0 + yield_rate / frequency as f64;
    if base <= 0.0 {
        return None;
    }

    let odd_fraction =
        odd_first_quasi_coupon_fraction(issue, first_coupon, first_coupon, frequency, basis)?;
    let accrued_fraction =
        odd_first_quasi_coupon_fraction(issue, settlement, first_coupon, frequency, basis)?;
    let current_period_start =
        odd_first_quasi_period_start(settlement, first_coupon, months_per_coupon)?;
    let current_period_end = add_months_clamped(current_period_start, months_per_coupon)?;
    let period_days =
        coupon_period_days(current_period_start, current_period_end, frequency, basis)?;
    let days_to_first = coupon_elapsed_days(settlement, first_coupon, basis)?;
    if period_days <= 0.0 || days_to_first <= 0.0 {
        return None;
    }
    let first_exponent = days_to_first / period_days;
    let mut value = coupon * odd_fraction / base.powf(first_exponent);

    let mut coupon_date = first_coupon;
    let mut exponent = first_exponent;
    let mut guard = 0;
    while coupon_date < maturity {
        coupon_date = add_months_clamped(coupon_date, months_per_coupon)?;
        exponent += 1.0;
        guard += 1;
        if coupon_date > maturity || guard > 400 {
            return None;
        }
        let mut cash_flow = coupon;
        if coupon_date == maturity {
            cash_flow += redemption;
        }
        value += cash_flow / base.powf(exponent);
    }

    value -= coupon * accrued_fraction;
    value.is_finite().then_some(value)
}

pub(super) fn odd_coupon_yield<F>(target_price: f64, mut price_at: F) -> Option<f64>
where
    F: FnMut(f64) -> Option<f64>,
{
    if !target_price.is_finite() || target_price <= 0.0 {
        return None;
    }
    let mut low = -0.999_999;
    let mut high = 1.0;
    if price_at(low)? < target_price {
        return None;
    }
    while price_at(high)? > target_price {
        high *= 2.0;
        if high > 1.0e6 {
            return None;
        }
    }
    for _ in 0..100 {
        let mid = (low + high) / 2.0;
        if price_at(mid)? > target_price {
            low = mid;
        } else {
            high = mid;
        }
    }
    Some((low + high) / 2.0)
}

fn odd_first_quasi_coupon_fraction(
    start: NaiveDate,
    end: NaiveDate,
    first_coupon: NaiveDate,
    frequency: i32,
    basis: i32,
) -> Option<f64> {
    if end <= start {
        return Some(0.0);
    }
    let months_per_coupon = 12 / frequency;
    let mut period_end = first_coupon;
    let mut period_start = add_months_clamped(period_end, -months_per_coupon)?;
    while period_start > start {
        period_end = period_start;
        period_start = add_months_clamped(period_end, -months_per_coupon)?;
    }

    let mut total = 0.0;
    let mut guard = 0;
    while period_start < end {
        let overlap_start = if start > period_start {
            start
        } else {
            period_start
        };
        let overlap_end = if end < period_end { end } else { period_end };
        if overlap_end > overlap_start {
            let period_days = coupon_period_days(period_start, period_end, frequency, basis)?;
            let overlap_days = coupon_elapsed_days(overlap_start, overlap_end, basis)?;
            if period_days <= 0.0 {
                return None;
            }
            total += overlap_days / period_days;
        }
        if period_end >= first_coupon {
            break;
        }
        period_start = period_end;
        period_end = add_months_clamped(period_end, months_per_coupon)?;
        guard += 1;
        if guard > 400 {
            return None;
        }
    }
    total.is_finite().then_some(total)
}

fn odd_first_quasi_period_start(
    settlement: NaiveDate,
    first_coupon: NaiveDate,
    months_per_coupon: i32,
) -> Option<NaiveDate> {
    let mut period_end = first_coupon;
    let mut period_start = add_months_clamped(period_end, -months_per_coupon)?;
    let mut guard = 0;
    while period_start > settlement {
        period_end = period_start;
        period_start = add_months_clamped(period_end, -months_per_coupon)?;
        guard += 1;
        if guard > 400 {
            return None;
        }
    }
    Some(period_start)
}

fn validate_frequency_basis(frequency: f64, basis: i32) -> Option<i32> {
    if !frequency.is_finite() {
        return None;
    }
    let frequency = frequency.trunc() as i32;
    matches!(frequency, 1 | 2 | 4)
        .then_some(frequency)
        .filter(|_| (0..=4).contains(&basis))
}

fn validate_odd_coupon_numbers(values: &[f64]) -> Option<()> {
    values.iter().all(|value| value.is_finite()).then_some(())
}

pub(super) fn regular_bond_duration(
    settlement: f64,
    maturity: f64,
    coupon_rate: f64,
    yield_rate: f64,
    frequency: f64,
    basis: i32,
) -> Option<f64> {
    if ![coupon_rate, yield_rate, frequency]
        .iter()
        .all(|value| value.is_finite())
        || coupon_rate < 0.0
        || yield_rate <= -frequency.trunc()
    {
        return None;
    }
    let schedule = regular_bond_schedule_from_serials(settlement, maturity, frequency, basis)?;
    let base = 1.0 + yield_rate / schedule.frequency;
    if base <= 0.0 {
        return None;
    }
    let coupon = 100.0 * coupon_rate / schedule.frequency;
    let mut weighted = 0.0;
    let mut present_value = 0.0;
    for (index, exponent) in schedule.exponents.iter().copied().enumerate() {
        let mut cash_flow = coupon;
        if index + 1 == schedule.exponents.len() {
            cash_flow += 100.0;
        }
        let pv = cash_flow / base.powf(exponent);
        weighted += (exponent / schedule.frequency) * pv;
        present_value += pv;
    }
    (present_value > 0.0).then_some(weighted / present_value)
}

fn maturity_security_dates(
    settlement: f64,
    maturity: f64,
    issue: f64,
    basis: i32,
) -> Option<(f64, f64, f64)> {
    let (settlement, maturity, issue) = (
        excel_serial_date(settlement)?,
        excel_serial_date(maturity)?,
        excel_serial_date(issue)?,
    );
    if issue >= settlement || settlement >= maturity {
        return None;
    }
    let issue_to_settlement = yearfrac_value(issue, settlement, basis)?;
    let issue_to_maturity = yearfrac_value(issue, maturity, basis)?;
    let settlement_to_maturity = yearfrac_value(settlement, maturity, basis)?;
    Some((
        issue_to_settlement,
        issue_to_maturity,
        settlement_to_maturity,
    ))
}

pub(super) fn maturity_security_price(
    settlement: f64,
    maturity: f64,
    issue: f64,
    rate: f64,
    yield_rate: f64,
    basis: i32,
) -> Option<f64> {
    if ![rate, yield_rate].iter().all(|value| value.is_finite()) || rate < 0.0 || yield_rate < 0.0 {
        return None;
    }
    let (issue_to_settlement, issue_to_maturity, settlement_to_maturity) =
        maturity_security_dates(settlement, maturity, issue, basis)?;
    let value = (100.0 + issue_to_maturity * rate * 100.0)
        / (1.0 + settlement_to_maturity * yield_rate)
        - issue_to_settlement * rate * 100.0;
    value.is_finite().then_some(value)
}

pub(super) fn maturity_security_yield(
    settlement: f64,
    maturity: f64,
    issue: f64,
    rate: f64,
    price: f64,
    basis: i32,
) -> Option<f64> {
    if ![rate, price].iter().all(|value| value.is_finite()) || rate < 0.0 || price <= 0.0 {
        return None;
    }
    let (issue_to_settlement, issue_to_maturity, settlement_to_maturity) =
        maturity_security_dates(settlement, maturity, issue, basis)?;
    let denominator = price + issue_to_settlement * rate * 100.0;
    if denominator <= 0.0 || settlement_to_maturity <= 0.0 {
        return None;
    }
    let value =
        ((100.0 + issue_to_maturity * rate * 100.0) / denominator - 1.0) / settlement_to_maturity;
    value.is_finite().then_some(value)
}
