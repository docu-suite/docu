use docu_core::excel::{Value, parse_bool_like, parse_number_like};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum CoercionFailure {
    SourceError(String),
    NotCoercible,
    NonFinite,
}

pub(super) fn coerce_number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(value) => Some(*value),
        Value::Bool(value) => Some(if *value { 1.0 } else { 0.0 }),
        Value::Text(value) | Value::BinaryString { text: value, .. } => parse_number_like(value),
        Value::Blank | Value::Cell(_) | Value::Range(_) | Value::Array(_) | Value::Matrix(_) => {
            None
        }
        Value::Error(_) => None,
    }
}

pub(super) fn coerce_number_result(value: &Value) -> Result<f64, CoercionFailure> {
    match value {
        Value::Error(error) => Err(CoercionFailure::SourceError(error.clone())),
        _ => coerce_number(value).ok_or(CoercionFailure::NotCoercible),
    }
}

pub(super) fn coerce_finite_number(value: &Value) -> Option<f64> {
    coerce_number(value).filter(|number| number.is_finite())
}

pub(super) fn coerce_finite_number_result(value: &Value) -> Result<f64, CoercionFailure> {
    let number = coerce_number_result(value)?;
    if number.is_finite() {
        Ok(number)
    } else {
        Err(CoercionFailure::NonFinite)
    }
}

pub(super) fn coerce_count_cell_number(text: &str) -> Option<f64> {
    parse_number_like(text)
}

pub(super) fn coerce_comparison_number(value: &Value, cell_text: Option<&str>) -> Option<f64> {
    match value {
        Value::Blank => Some(0.0),
        Value::Cell(_) => cell_text.and_then(parse_number_like),
        // Excel's legacy implicit-intersection logic reduces array results to
        // a scalar in single-cell formula contexts; arrays use the top-left
        // value.
        // https://support.microsoft.com/en-us/excel/implicit-intersection-operator
        Value::Array(values) => values.first().and_then(coerce_number),
        Value::Matrix(rows) => rows.first()?.first().and_then(coerce_number),
        _ => coerce_number(value),
    }
}

pub(super) fn coerce_bool(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(value) => Some(*value),
        Value::Number(value) => Some(*value != 0.0),
        Value::Text(value) | Value::BinaryString { text: value, .. } => parse_bool_like(value),
        Value::Blank | Value::Cell(_) | Value::Range(_) | Value::Array(_) | Value::Matrix(_) => {
            None
        }
        Value::Error(_) => None,
    }
}

#[allow(dead_code)]
pub(super) fn coerce_text(value: &Value) -> Option<String> {
    match value {
        Value::Error(_) | Value::Cell(_) | Value::Range(_) | Value::Array(_) | Value::Matrix(_) => {
            None
        }
        Value::Blank => Some(String::new()),
        Value::Number(_) | Value::Bool(_) | Value::Text(_) | Value::BinaryString { .. } => {
            Some(value.display_text())
        }
    }
}

// Excel's A-aggregate variants include logical and text values that the plain
// aggregate functions skip or reject differently.
// https://support.microsoft.com/en-us/office/averagea-function-f5f84098-d453-4f4c-bbba-3d2c66356091
// https://support.microsoft.com/en-us/office/maxa-function-814bda1e-3840-4bff-9365-2f59ac2ee62d
// https://support.microsoft.com/en-us/office/mina-function-245a6f46-7ca5-4dc7-ab49-805341bc31d3
pub(super) fn coerce_a_aggregate_number(value: &Value, ignore_blank: bool) -> Option<Option<f64>> {
    match value {
        Value::Blank if ignore_blank => Some(None),
        Value::Blank => Some(Some(0.0)),
        Value::Number(value) if value.is_finite() => Some(Some(*value)),
        Value::Bool(value) => Some(Some(if *value { 1.0 } else { 0.0 })),
        Value::Text(text) | Value::BinaryString { text, .. } => {
            Some(Some(parse_number_like(text).unwrap_or(0.0)))
        }
        Value::Error(_) => None,
        _ => None,
    }
}
