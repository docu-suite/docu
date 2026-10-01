pub(super) fn excel_trim_spaces(input: &str) -> String {
    input
        .split(' ')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub(super) fn excel_proper_case(input: &str) -> String {
    let mut new_word = true;
    let mut output = String::new();
    for ch in input.chars() {
        if ch.is_alphabetic() {
            if new_word {
                output.extend(ch.to_uppercase());
            } else {
                output.extend(ch.to_lowercase());
            }
            new_word = false;
        } else {
            output.push(ch);
            new_word = true;
        }
    }
    output
}

pub(super) fn substitute_instance(
    source: &str,
    old_text: &str,
    new_text: &str,
    instance_num: usize,
) -> String {
    let mut matches = source.match_indices(old_text);
    let Some((start, _)) = matches.nth(instance_num.saturating_sub(1)) else {
        return source.to_string();
    };
    let mut output = String::new();
    output.push_str(&source[..start]);
    output.push_str(new_text);
    output.push_str(&source[start + old_text.len()..]);
    output
}

pub(super) fn format_fixed_decimal(
    number: f64,
    decimals: i32,
    commas: bool,
    dollar: bool,
) -> String {
    let rounded = if decimals >= 0 {
        let factor = 10_f64.powi(decimals);
        (number * factor).round() / factor
    } else {
        let factor = 10_f64.powi(-decimals);
        (number / factor).round() * factor
    };
    let digits = decimals.max(0) as usize;
    let mut text = format!("{:.*}", digits, rounded.abs());
    if commas {
        if let Some(dot) = text.find('.') {
            let grouped = group_decimal_integer(&text[..dot]);
            text = format!("{}{}", grouped, &text[dot..]);
        } else {
            text = group_decimal_integer(&text);
        }
    }
    if dollar {
        text.insert(0, '$');
        if rounded < 0.0 {
            format!("({text})")
        } else {
            text
        }
    } else if rounded < 0.0 {
        format!("-{text}")
    } else {
        text
    }
}

pub(super) fn to_full_width_ascii(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            ' ' => '\u{3000}',
            '!'..='~' => char::from_u32(ch as u32 - 0x21 + 0xFF01).unwrap_or(ch),
            _ => ch,
        })
        .collect()
}

pub(super) fn from_full_width_ascii(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            '\u{3000}' => ' ',
            '\u{FF01}'..='\u{FF5E}' => char::from_u32(ch as u32 - 0xFF01 + 0x21).unwrap_or(ch),
            _ => ch,
        })
        .collect()
}

fn group_decimal_integer(input: &str) -> String {
    let mut grouped = String::new();
    for (index, ch) in input.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    grouped.chars().rev().collect()
}
