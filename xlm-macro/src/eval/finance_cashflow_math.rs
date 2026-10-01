// XNPV follows Excel's dated cash-flow discounting contract:
// https://support.microsoft.com/en-us/office/xnpv-function-1b42bbf6-370f-4532-a0eb-d67c16b664b7
pub(super) fn xnpv_value(rate: f64, values: &[f64], dates: &[f64]) -> Option<f64> {
    if values.len() != dates.len()
        || values.is_empty()
        || !rate.is_finite()
        || rate <= -1.0
        || !values.iter().all(|value| value.is_finite())
        || !dates.iter().all(|value| value.is_finite())
    {
        return None;
    }
    let start_date = dates[0].trunc();
    if dates.iter().any(|date| date.trunc() < start_date) {
        return None;
    }
    let base = 1.0 + rate;
    let mut total = 0.0;
    for (cash_flow, date) in values.iter().zip(dates.iter()) {
        let years = (date.trunc() - start_date) / 365.0;
        total += cash_flow / base.powf(years);
    }
    total.is_finite().then_some(total)
}

// XIRR follows the documented Excel contract:
// https://support.microsoft.com/en-us/office/xirr-function-de1242ec-6477-445b-b11b-a303ad9adc9d
pub(super) fn xirr_value(values: &[f64], dates: &[f64], guess: f64) -> Option<f64> {
    if values.len() != dates.len()
        || values.is_empty()
        || !guess.is_finite()
        || guess <= -1.0
        || !values.iter().all(|value| value.is_finite())
        || !dates.iter().all(|value| value.is_finite())
        || !values.iter().any(|value| *value > 0.0)
        || !values.iter().any(|value| *value < 0.0)
    {
        return None;
    }
    let start_date = dates[0].trunc();
    if dates.iter().any(|date| date.trunc() < start_date) {
        return None;
    }

    let mut rate = guess;
    for _ in 0..100 {
        let (value, derivative) = xirr_function_and_derivative(values, dates, start_date, rate)?;
        if value.abs() <= 1e-8 {
            return Some(rate);
        }
        if derivative == 0.0 || !derivative.is_finite() {
            return None;
        }
        let mut next = rate - value / derivative;
        let mut dampening = 0;
        while (!next.is_finite() || next <= -1.0) && dampening < 16 {
            next = (rate + (-0.999_999_999)) / 2.0;
            dampening += 1;
        }
        if !next.is_finite() || next <= -1.0 {
            return None;
        }
        if (next - rate).abs() <= 1e-10 {
            return Some(next);
        }
        rate = next;
    }
    None
}

fn xirr_function_and_derivative(
    values: &[f64],
    dates: &[f64],
    start_date: f64,
    rate: f64,
) -> Option<(f64, f64)> {
    let base = 1.0 + rate;
    if base <= 0.0 {
        return None;
    }
    let mut value = 0.0;
    let mut derivative = 0.0;
    for (cash_flow, date) in values.iter().zip(dates.iter()) {
        let years = (date.trunc() - start_date) / 365.0;
        let discount = base.powf(years);
        if !discount.is_finite() || discount == 0.0 {
            return None;
        }
        value += cash_flow / discount;
        derivative -= years * cash_flow / (discount * base);
    }
    Some((value, derivative))
}

// CUMIPMT follows the documented Analysis ToolPak argument contract:
// https://support.microsoft.com/en-us/office/cumipmt-function-61067bb0-9016-427d-b95b-1a752af0e606
pub(super) fn cumipmt_value(
    rate: f64,
    nper: f64,
    pv: f64,
    start_period: f64,
    end_period: f64,
    payment_type: f64,
) -> Option<f64> {
    if ![rate, nper, pv, start_period, end_period, payment_type]
        .iter()
        .all(|value| value.is_finite())
    {
        return None;
    }
    if rate <= 0.0
        || nper <= 0.0
        || pv <= 0.0
        || start_period < 1.0
        || end_period < start_period
        || !is_integral(nper)
        || !is_integral(start_period)
        || !is_integral(end_period)
        || !is_integral(payment_type)
    {
        return None;
    }
    let nper = nper as u32;
    let start_period = start_period as u32;
    let end_period = end_period as u32;
    let payment_type = payment_type as u32;
    if !matches!(payment_type, 0 | 1) || end_period > nper {
        return None;
    }

    let factor = (1.0 + rate).powf(nper as f64);
    let payment = pv * rate * factor / (factor - 1.0);

    let mut balance = pv;
    let mut interest = 0.0;
    for period in 1..=end_period {
        let end_period_interest = balance * rate;
        let period_interest = if payment_type == 0 {
            end_period_interest
        } else if period == 1 {
            0.0
        } else {
            end_period_interest / (1.0 + rate)
        };
        if period >= start_period {
            interest -= period_interest;
        }
        balance += end_period_interest - payment;
    }
    Some(interest)
}

// CUMPRINC uses the same Analysis ToolPak period contract as CUMIPMT:
// https://support.microsoft.com/en-us/office/cumprinc-function-94a4516d-bd65-41a1-bc16-053a6af4c04d
pub(super) fn cumprinc_value(
    rate: f64,
    nper: f64,
    pv: f64,
    start_period: f64,
    end_period: f64,
    payment_type: f64,
) -> Option<f64> {
    if ![rate, nper, pv, start_period, end_period, payment_type]
        .iter()
        .all(|value| value.is_finite())
    {
        return None;
    }
    if rate <= 0.0
        || nper <= 0.0
        || pv <= 0.0
        || start_period < 1.0
        || end_period < start_period
        || !is_integral(nper)
        || !is_integral(start_period)
        || !is_integral(end_period)
        || !is_integral(payment_type)
    {
        return None;
    }
    let nper = nper as u32;
    let start_period = start_period as u32;
    let end_period = end_period as u32;
    let payment_type = payment_type as u32;
    if !matches!(payment_type, 0 | 1) || end_period > nper {
        return None;
    }

    let factor = (1.0 + rate).powf(nper as f64);
    let payment = pv * rate * factor / (factor - 1.0);
    let mut balance = pv;
    let mut principal = 0.0;
    for period in 1..=end_period {
        let end_period_interest = balance * rate;
        let period_interest = if payment_type == 0 {
            end_period_interest
        } else if period == 1 {
            0.0
        } else {
            end_period_interest / (1.0 + rate)
        };
        if period >= start_period {
            principal -= payment - period_interest;
        }
        balance += end_period_interest - payment;
    }
    Some(principal)
}

pub(super) fn irr_value(values: &[f64], guess: f64) -> Option<f64> {
    if values.is_empty()
        || !guess.is_finite()
        || guess <= -1.0
        || !values.iter().all(|value| value.is_finite())
        || !values.iter().any(|value| *value > 0.0)
        || !values.iter().any(|value| *value < 0.0)
    {
        return None;
    }
    let mut rate = guess;
    for _ in 0..100 {
        let (value, derivative) = irr_function_and_derivative(values, rate)?;
        if value.abs() <= 1e-8 {
            return Some(rate);
        }
        if derivative == 0.0 || !derivative.is_finite() {
            return None;
        }
        let mut next = rate - value / derivative;
        let mut dampening = 0;
        while (!next.is_finite() || next <= -1.0) && dampening < 16 {
            next = (rate + (-0.999_999_999)) / 2.0;
            dampening += 1;
        }
        if !next.is_finite() || next <= -1.0 {
            return None;
        }
        if (next - rate).abs() <= 1e-10 {
            return Some(next);
        }
        rate = next;
    }
    None
}

fn irr_function_and_derivative(values: &[f64], rate: f64) -> Option<(f64, f64)> {
    let base = 1.0 + rate;
    if base <= 0.0 {
        return None;
    }
    let mut value = 0.0;
    let mut derivative = 0.0;
    for (index, cash_flow) in values.iter().enumerate() {
        let period = index as f64;
        let discount = base.powf(period);
        if !discount.is_finite() || discount == 0.0 {
            return None;
        }
        value += cash_flow / discount;
        derivative -= period * cash_flow / (discount * base);
    }
    Some((value, derivative))
}

pub(super) fn mirr_value(values: &[f64], finance_rate: f64, reinvest_rate: f64) -> Option<f64> {
    if values.len() < 2
        || !finance_rate.is_finite()
        || !reinvest_rate.is_finite()
        || finance_rate <= -1.0
        || reinvest_rate <= -1.0
        || !values.iter().all(|value| value.is_finite())
        || !values.iter().any(|value| *value > 0.0)
        || !values.iter().any(|value| *value < 0.0)
    {
        return None;
    }
    let periods = values.len() - 1;
    let mut positive_future_value = 0.0;
    let mut negative_present_value = 0.0;
    for (index, cash_flow) in values.iter().enumerate() {
        if *cash_flow > 0.0 {
            positive_future_value +=
                cash_flow * (1.0 + reinvest_rate).powi((periods - index) as i32);
        } else if *cash_flow < 0.0 {
            negative_present_value += cash_flow / (1.0 + finance_rate).powi(index as i32);
        }
    }
    if positive_future_value <= 0.0 || negative_present_value >= 0.0 {
        return None;
    }
    Some((positive_future_value / -negative_present_value).powf(1.0 / periods as f64) - 1.0)
}

pub(super) fn rate_value(
    nper: f64,
    pmt: f64,
    pv: f64,
    fv: f64,
    payment_type: f64,
    guess: f64,
) -> Option<f64> {
    if ![nper, pmt, pv, fv, payment_type, guess]
        .iter()
        .all(|value| value.is_finite())
        || nper <= 0.0
        || guess <= -1.0
        || !matches!(payment_type.trunc() as i32, 0 | 1)
    {
        return None;
    }
    let payment_type = payment_type.trunc();
    let mut rate = guess;
    for _ in 0..100 {
        let value = rate_equation(nper, pmt, pv, fv, payment_type, rate)?;
        if value.abs() <= 1e-8 {
            return Some(rate);
        }
        let step = 1e-6_f64.max(rate.abs() * 1e-6);
        let left = rate_equation(nper, pmt, pv, fv, payment_type, rate - step)?;
        let right = rate_equation(nper, pmt, pv, fv, payment_type, rate + step)?;
        let derivative = (right - left) / (2.0 * step);
        if derivative == 0.0 || !derivative.is_finite() {
            return None;
        }
        let mut next = rate - value / derivative;
        let mut dampening = 0;
        while (!next.is_finite() || next <= -1.0) && dampening < 16 {
            next = (rate + (-0.999_999_999)) / 2.0;
            dampening += 1;
        }
        if !next.is_finite() || next <= -1.0 {
            return None;
        }
        if (next - rate).abs() <= 1e-10 {
            return Some(next);
        }
        rate = next;
    }
    None
}

fn rate_equation(
    nper: f64,
    pmt: f64,
    pv: f64,
    fv: f64,
    payment_type: f64,
    rate: f64,
) -> Option<f64> {
    if rate <= -1.0 {
        return None;
    }
    let value = if rate.abs() <= 1e-10 {
        pv + pmt * nper + fv
    } else {
        let factor = (1.0 + rate).powf(nper);
        pv * factor + pmt * (1.0 + rate * payment_type) * (factor - 1.0) / rate + fv
    };
    value.is_finite().then_some(value)
}

pub(super) fn financial_payment(
    rate: f64,
    nper: f64,
    pv: f64,
    fv: f64,
    payment_type: f64,
) -> Option<f64> {
    if ![rate, nper, pv, fv, payment_type]
        .iter()
        .all(|value| value.is_finite())
        || nper == 0.0
        || !matches!(payment_type.trunc() as i32, 0 | 1)
    {
        return None;
    }
    let payment_type = payment_type.trunc();
    let value = if rate == 0.0 {
        -(pv + fv) / nper
    } else {
        let factor = (1.0 + rate).powf(nper);
        -rate * (fv + pv * factor) / ((1.0 + rate * payment_type) * (factor - 1.0))
    };
    value.is_finite().then_some(value)
}

fn financial_future_value(
    rate: f64,
    nper: f64,
    pmt: f64,
    pv: f64,
    payment_type: f64,
) -> Option<f64> {
    if ![rate, nper, pmt, pv, payment_type]
        .iter()
        .all(|value| value.is_finite())
        || !matches!(payment_type.trunc() as i32, 0 | 1)
    {
        return None;
    }
    let payment_type = payment_type.trunc();
    let value = if rate == 0.0 {
        -(pv + pmt * nper)
    } else {
        let factor = (1.0 + rate).powf(nper);
        -(pv * factor + pmt * (1.0 + rate * payment_type) * (factor - 1.0) / rate)
    };
    value.is_finite().then_some(value)
}

pub(super) fn ipmt_value(
    rate: f64,
    period: f64,
    nper: f64,
    pv: f64,
    fv: f64,
    payment_type: f64,
) -> Option<f64> {
    if ![rate, period, nper, pv, fv, payment_type]
        .iter()
        .all(|value| value.is_finite())
        || period < 1.0
        || period > nper
        || !is_integral(payment_type)
    {
        return None;
    }
    let payment_type = payment_type.trunc();
    if !matches!(payment_type as i32, 0 | 1) {
        return None;
    }
    if rate == 0.0 {
        return Some(0.0);
    }
    if payment_type == 1.0 && period == 1.0 {
        return Some(0.0);
    }
    let payment = financial_payment(rate, nper, pv, fv, payment_type)?;
    let periods_before_interest = if payment_type == 1.0 {
        period - 2.0
    } else {
        period - 1.0
    };
    financial_future_value(rate, periods_before_interest, payment, pv, payment_type)
        .map(|balance| balance * rate)
}

fn is_integral(value: f64) -> bool {
    value.fract() == 0.0
}
