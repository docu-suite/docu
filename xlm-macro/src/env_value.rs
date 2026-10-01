use docu_core::excel::{Value, parse_bool_like, parse_number_like};

#[derive(Clone, Debug)]
pub(crate) struct EnvValue {
    pub(crate) value: Value,
    pub(crate) text: String,
}

impl EnvValue {
    pub(crate) fn number(number: f64) -> Self {
        Self {
            value: Value::Number(number),
            text: format_number(number),
        }
    }

    pub(crate) fn text(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            value: value_from_text(&text),
            text,
        }
    }

    pub(crate) fn text_array(values: Vec<String>) -> Self {
        let text = format!("[{}]", values.join(", "));
        Self {
            value: Value::Array(values.into_iter().map(Value::Text).collect()),
            text,
        }
    }
}

fn value_from_text(text: &str) -> Value {
    if let Some(value) = parse_number_like(text) {
        Value::Number(value)
    } else if let Some(value) = parse_bool_like(text) {
        Value::Bool(value)
    } else {
        Value::Text(text.to_string())
    }
}

fn format_number(number: f64) -> String {
    if number.is_finite()
        && number.fract() == 0.0
        && number >= i64::MIN as f64
        && number < i64::MAX as f64
    {
        format!("{}", number as i64)
    } else {
        let rounded = (number * 10_000_000_000.0).round() / 10_000_000_000.0;
        format!("{rounded}")
    }
}
