use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::display_utils::wrap_str_literal;
use super::result_utils::excel_num_error;
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    // BAHTTEXT is a documented worksheet text function that renders a number
    // as Thai baht/satang words.
    // https://support.microsoft.com/en-us/office/bahttext-function-5ba4d0b4-abd3-4325-8d22-7a92d59aab9c
    pub(super) fn bahttext_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let number = match self.eval_bound_number_arg_or_error(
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
        if !number.is_finite() {
            return excel_num_error();
        }
        let Some(text) = bahttext(number) else {
            return excel_num_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }
}

fn bahttext(number: f64) -> Option<String> {
    let negative = number.is_sign_negative();
    let rounded_cents = (number.abs() * 100.0 + 0.5).floor();
    if rounded_cents > u64::MAX as f64 {
        return None;
    }
    let rounded_cents = rounded_cents as u64;
    let baht = rounded_cents / 100;
    let satang = rounded_cents % 100;
    let mut text = String::new();
    if negative && rounded_cents != 0 {
        text.push_str(THAI_NEGATIVE);
    }
    text.push_str(&thai_number_text(baht));
    text.push_str(THAI_BAHT);
    if satang == 0 {
        text.push_str(THAI_EXACT);
    } else {
        text.push_str(&thai_number_text(satang));
        text.push_str(THAI_SATANG);
    }
    Some(text)
}

fn thai_number_text(number: u64) -> String {
    if number == 0 {
        return THAI_DIGITS[0].to_string();
    }
    let mut groups = Vec::new();
    let mut remaining = number;
    while remaining > 0 {
        groups.push((remaining % 1_000_000) as u32);
        remaining /= 1_000_000;
    }
    let mut text = String::new();
    for (index, group) in groups.iter().enumerate().rev() {
        if *group != 0 {
            text.push_str(&thai_group_text(*group, index + 1 < groups.len()));
        }
        if index > 0 {
            text.push_str(THAI_MILLION);
        }
    }
    text
}

fn thai_group_text(group: u32, has_higher_group: bool) -> String {
    let mut text = String::new();
    let places = [100_000_u32, 10_000, 1_000, 100, 10, 1];
    for place in places {
        let digit = (group / place) % 10;
        if digit == 0 {
            continue;
        }
        match place {
            10 => match digit {
                1 => text.push_str(THAI_TEN),
                2 => {
                    text.push_str(THAI_TWENTY_PREFIX);
                    text.push_str(THAI_TEN);
                }
                _ => {
                    text.push_str(THAI_DIGITS[digit as usize]);
                    text.push_str(THAI_TEN);
                }
            },
            1 if digit == 1 && (group > 1 || has_higher_group) => text.push_str(THAI_ONE_SUFFIX),
            1 => text.push_str(THAI_DIGITS[digit as usize]),
            _ => {
                text.push_str(THAI_DIGITS[digit as usize]);
                text.push_str(thai_place_text(place));
            }
        }
    }
    text
}

fn thai_place_text(place: u32) -> &'static str {
    match place {
        100_000 => THAI_HUNDRED_THOUSAND,
        10_000 => THAI_TEN_THOUSAND,
        1_000 => THAI_THOUSAND,
        100 => THAI_HUNDRED,
        _ => "",
    }
}

const THAI_DIGITS: [&str; 10] = [
    "\u{0E28}\u{0E39}\u{0E19}\u{0E22}\u{0E4C}",
    "\u{0E2B}\u{0E19}\u{0E36}\u{0E48}\u{0E07}",
    "\u{0E2A}\u{0E2D}\u{0E07}",
    "\u{0E2A}\u{0E32}\u{0E21}",
    "\u{0E2A}\u{0E35}\u{0E48}",
    "\u{0E2B}\u{0E49}\u{0E32}",
    "\u{0E2B}\u{0E01}",
    "\u{0E40}\u{0E08}\u{0E47}\u{0E14}",
    "\u{0E41}\u{0E1B}\u{0E14}",
    "\u{0E40}\u{0E01}\u{0E49}\u{0E32}",
];
const THAI_NEGATIVE: &str = "\u{0E25}\u{0E1A}";
const THAI_ONE_SUFFIX: &str = "\u{0E40}\u{0E2D}\u{0E47}\u{0E14}";
const THAI_TWENTY_PREFIX: &str = "\u{0E22}\u{0E35}\u{0E48}";
const THAI_TEN: &str = "\u{0E2A}\u{0E34}\u{0E1A}";
const THAI_HUNDRED: &str = "\u{0E23}\u{0E49}\u{0E2D}\u{0E22}";
const THAI_THOUSAND: &str = "\u{0E1E}\u{0E31}\u{0E19}";
const THAI_TEN_THOUSAND: &str = "\u{0E2B}\u{0E21}\u{0E37}\u{0E48}\u{0E19}";
const THAI_HUNDRED_THOUSAND: &str = "\u{0E41}\u{0E2A}\u{0E19}";
const THAI_MILLION: &str = "\u{0E25}\u{0E49}\u{0E32}\u{0E19}";
const THAI_BAHT: &str = "\u{0E1A}\u{0E32}\u{0E17}";
const THAI_SATANG: &str = "\u{0E2A}\u{0E15}\u{0E32}\u{0E07}\u{0E04}\u{0E4C}";
const THAI_EXACT: &str = "\u{0E16}\u{0E49}\u{0E27}\u{0E19}";
