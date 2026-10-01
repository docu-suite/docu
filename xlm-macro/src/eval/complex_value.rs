use docu_core::excel::{Value, parse_number_like};

use super::display_utils::{format_number, wrap_str_literal};
use super::{EvalResult, EvalStatus};

#[derive(Clone, Copy, Debug)]
pub(super) struct ComplexValue {
    pub(super) real: f64,
    pub(super) imaginary: f64,
    pub(super) suffix: char,
}

impl ComplexValue {
    pub(super) fn new(real: f64, imaginary: f64, suffix: char) -> Self {
        Self {
            real: clean_signed_zero(real),
            imaginary: clean_signed_zero(imaginary),
            suffix,
        }
    }
}

pub(super) fn complex_text_result(value: ComplexValue) -> EvalResult {
    let text = format_complex(value);
    EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Text(text.clone()),
        wrap_str_literal(&text, false),
    )
}

pub(super) fn complex_from_value(value: &Value) -> Option<ComplexValue> {
    match value {
        Value::Number(value) if value.is_finite() => Some(ComplexValue::new(*value, 0.0, 'i')),
        Value::Text(text) | Value::BinaryString { text, .. } => parse_complex_text(text),
        _ => None,
    }
}

pub(super) fn complex_suffixes_compatible(left: ComplexValue, right: ComplexValue) -> bool {
    left.imaginary == 0.0 || right.imaginary == 0.0 || left.suffix == right.suffix
}

pub(super) fn complex_exp(value: ComplexValue) -> Option<ComplexValue> {
    let scale = value.real.exp();
    Some(ComplexValue::new(
        scale * value.imaginary.cos(),
        scale * value.imaginary.sin(),
        value.suffix,
    ))
    .filter(|value| value.real.is_finite() && value.imaginary.is_finite())
}

pub(super) fn complex_ln(value: ComplexValue) -> Option<ComplexValue> {
    if value.real == 0.0 && value.imaginary == 0.0 {
        return None;
    }
    Some(ComplexValue::new(
        value.real.hypot(value.imaginary).ln(),
        value.imaginary.atan2(value.real),
        value.suffix,
    ))
}

pub(super) fn complex_log10(value: ComplexValue) -> Option<ComplexValue> {
    let value = complex_ln(value)?;
    let divisor = 10_f64.ln();
    Some(ComplexValue::new(
        value.real / divisor,
        value.imaginary / divisor,
        value.suffix,
    ))
}

pub(super) fn complex_log2(value: ComplexValue) -> Option<ComplexValue> {
    let value = complex_ln(value)?;
    let divisor = 2_f64.ln();
    Some(ComplexValue::new(
        value.real / divisor,
        value.imaginary / divisor,
        value.suffix,
    ))
}

pub(super) fn complex_sin(value: ComplexValue) -> Option<ComplexValue> {
    Some(ComplexValue::new(
        value.real.sin() * value.imaginary.cosh(),
        value.real.cos() * value.imaginary.sinh(),
        value.suffix,
    ))
    .filter(|value| value.real.is_finite() && value.imaginary.is_finite())
}

pub(super) fn complex_cos(value: ComplexValue) -> Option<ComplexValue> {
    Some(ComplexValue::new(
        value.real.cos() * value.imaginary.cosh(),
        -value.real.sin() * value.imaginary.sinh(),
        value.suffix,
    ))
    .filter(|value| value.real.is_finite() && value.imaginary.is_finite())
}

pub(super) fn complex_sqrt(value: ComplexValue) -> Option<ComplexValue> {
    let radius = value.real.hypot(value.imaginary);
    let real = ((radius + value.real) / 2.0).sqrt();
    let mut imaginary = ((radius - value.real) / 2.0).sqrt();
    if value.imaginary < 0.0 {
        imaginary = -imaginary;
    }
    Some(ComplexValue::new(real, imaginary, value.suffix))
        .filter(|value| value.real.is_finite() && value.imaginary.is_finite())
}

pub(super) fn complex_power(value: ComplexValue, power: f64) -> Option<ComplexValue> {
    if value.real == 0.0 && value.imaginary == 0.0 && power <= 0.0 {
        return None;
    }
    let log = complex_ln(value)?;
    complex_exp(ComplexValue::new(
        log.real * power,
        log.imaginary * power,
        value.suffix,
    ))
}

fn parse_complex_text(text: &str) -> Option<ComplexValue> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    if let Some(real) = parse_number_like(text).filter(|value| value.is_finite()) {
        return Some(ComplexValue::new(real, 0.0, 'i'));
    }
    let suffix = text.chars().last()?;
    if !matches!(suffix, 'i' | 'j') {
        return None;
    }
    let body = &text[..text.len() - suffix.len_utf8()];
    let split_at = complex_split_real_imaginary(body);
    let (real, imaginary) = if let Some(split_at) = split_at {
        let real = parse_number_like(&body[..split_at])?;
        let imaginary = parse_complex_coefficient(&body[split_at..])?;
        (real, imaginary)
    } else {
        (0.0, parse_complex_coefficient(body)?)
    };
    if real.is_finite() && imaginary.is_finite() {
        Some(ComplexValue::new(real, imaginary, suffix))
    } else {
        None
    }
}

fn complex_split_real_imaginary(body: &str) -> Option<usize> {
    let bytes = body.as_bytes();
    for index in (1..bytes.len()).rev() {
        let ch = bytes[index] as char;
        if matches!(ch, '+' | '-') && !matches!(bytes[index - 1] as char, 'e' | 'E') {
            return Some(index);
        }
    }
    None
}

fn parse_complex_coefficient(text: &str) -> Option<f64> {
    match text {
        "" | "+" => Some(1.0),
        "-" => Some(-1.0),
        _ => parse_number_like(text),
    }
}

fn format_complex(value: ComplexValue) -> String {
    let real = clean_signed_zero(value.real);
    let imaginary = clean_signed_zero(value.imaginary);
    if imaginary == 0.0 {
        return format_number(real);
    }
    let imaginary_text = format_imaginary_coefficient(imaginary.abs(), value.suffix);
    if real == 0.0 {
        if imaginary < 0.0 {
            format!("-{imaginary_text}")
        } else {
            imaginary_text
        }
    } else if imaginary < 0.0 {
        format!("{}-{imaginary_text}", format_number(real))
    } else {
        format!("{}+{imaginary_text}", format_number(real))
    }
}

fn format_imaginary_coefficient(value: f64, suffix: char) -> String {
    if value == 1.0 {
        suffix.to_string()
    } else {
        format!("{}{}", format_number(value), suffix)
    }
}

fn clean_signed_zero(value: f64) -> f64 {
    if value.abs() < 5e-11 { 0.0 } else { value }
}
