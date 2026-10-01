use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::result_utils::{excel_num_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn dec2hex_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(number) =
            self.eval_bound_finite_number_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let number = number.trunc() as i64;
        let places = if args.len() > 1 {
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
                .filter(|value| value.is_finite() && *value >= 0.0)
                .map(|value| value.trunc() as usize)
        } else {
            None
        };

        let Some(text) = dec_to_hex_40bit(number, places) else {
            return excel_num_error();
        };
        EvalResult::new(EvalStatus::FullEvaluation, Value::Text(text.clone()), text)
    }

    pub(super) fn dec2base_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        radix: u32,
    ) -> EvalResult {
        let number = match self.eval_bound_finite_number_arg_or_error(
            current,
            args,
            binding,
            0,
            interactive,
            original_text,
        ) {
            Ok(number) => number,
            Err(result) => return result,
        };
        let number = number.trunc() as i64;
        let places = if args.len() > 1 {
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
                .filter(|value| value.is_finite() && *value >= 0.0)
                .map(|value| value.trunc() as usize)
        } else {
            None
        };
        let text = match radix {
            2 => dec_to_bin_10bit(number, places),
            8 => dec_to_oct_30bit(number, places),
            _ => None,
        };
        let Some(text) = text else {
            return excel_num_error();
        };
        EvalResult::new(EvalStatus::FullEvaluation, Value::Text(text.clone()), text)
    }

    pub(super) fn hex2dec_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(hex) = self.eval_bound_text_arg(current, args, binding, 0, interactive) else {
            return partial_text_result(original_text);
        };
        let Some(number) = hex_to_dec_40bit(&hex) else {
            return excel_num_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(number as f64),
            number.to_string(),
        )
    }

    pub(super) fn hex2base_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        radix: u32,
    ) -> EvalResult {
        let Some(hex) = self.eval_bound_text_arg(current, args, binding, 0, interactive) else {
            return partial_text_result(original_text);
        };
        let Some(number) = hex_to_dec_40bit(&hex) else {
            return excel_num_error();
        };
        let places = self.optional_places(current, args, binding, interactive);
        let Some(places) = places else {
            return partial_text_result(original_text);
        };
        let text = match radix {
            2 => dec_to_bin_10bit(number, places),
            8 => dec_to_oct_30bit(number, places),
            _ => None,
        };
        let Some(text) = text else {
            return excel_num_error();
        };
        EvalResult::new(EvalStatus::FullEvaluation, Value::Text(text.clone()), text)
    }

    pub(super) fn oct2dec_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(oct) = self.eval_bound_text_arg(current, args, binding, 0, interactive) else {
            return partial_text_result(original_text);
        };
        let Some(number) = oct_to_dec_30bit(&oct) else {
            return excel_num_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(number as f64),
            number.to_string(),
        )
    }

    pub(super) fn bin2dec_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(bin) = self.eval_bound_text_arg(current, args, binding, 0, interactive) else {
            return partial_text_result(original_text);
        };
        let Some(number) = bin_to_dec_10bit(&bin) else {
            return excel_num_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(number as f64),
            number.to_string(),
        )
    }

    pub(super) fn bin2base_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        radix: u32,
    ) -> EvalResult {
        let Some(bin) = self.eval_bound_text_arg(current, args, binding, 0, interactive) else {
            return partial_text_result(original_text);
        };
        let Some(number) = bin_to_dec_10bit(&bin) else {
            return excel_num_error();
        };
        let places = self.optional_places(current, args, binding, interactive);
        let Some(places) = places else {
            return partial_text_result(original_text);
        };
        let text = match radix {
            8 => dec_to_oct_30bit(number, places),
            16 => dec_to_hex_40bit(number, places),
            _ => None,
        };
        let Some(text) = text else {
            return excel_num_error();
        };
        EvalResult::new(EvalStatus::FullEvaluation, Value::Text(text.clone()), text)
    }

    pub(super) fn oct2base_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        radix: u32,
    ) -> EvalResult {
        let Some(oct) = self.eval_bound_text_arg(current, args, binding, 0, interactive) else {
            return partial_text_result(original_text);
        };
        let Some(number) = oct_to_dec_30bit(&oct) else {
            return excel_num_error();
        };
        let places = self.optional_places(current, args, binding, interactive);
        let Some(places) = places else {
            return partial_text_result(original_text);
        };
        let text = match radix {
            2 => dec_to_bin_10bit(number, places),
            16 => dec_to_hex_40bit(number, places),
            _ => None,
        };
        let Some(text) = text else {
            return excel_num_error();
        };
        EvalResult::new(EvalStatus::FullEvaluation, Value::Text(text.clone()), text)
    }

    fn optional_places(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> Option<Option<usize>> {
        if args.len() <= 1 {
            return Some(None);
        }
        self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(|value| Some(value.trunc() as usize))
    }
}

pub(super) fn dec_to_hex_40bit(number: i64, places: Option<usize>) -> Option<String> {
    const MIN: i64 = -549_755_813_888;
    const MAX: i64 = 549_755_813_887;
    const TWO_40: i64 = 1_i64 << 40;

    if !(MIN..=MAX).contains(&number) {
        return None;
    }
    if let Some(places) = places
        && places > 10
    {
        return None;
    }

    let value = if number < 0 { TWO_40 + number } else { number };
    let mut text = format!("{value:X}");
    if number < 0 {
        return Some(format!("{text:0>10}"));
    }
    if let Some(places) = places {
        if places < text.len() {
            return None;
        }
        while text.len() < places {
            text.insert(0, '0');
        }
    }
    Some(text)
}

pub(super) fn dec_to_bin_10bit(number: i64, places: Option<usize>) -> Option<String> {
    const MIN: i64 = -512;
    const MAX: i64 = 511;
    const TWO_10: i64 = 1_i64 << 10;

    if !(MIN..=MAX).contains(&number) {
        return None;
    }
    if let Some(places) = places
        && places > 10
    {
        return None;
    }
    let value = if number < 0 { TWO_10 + number } else { number };
    let mut text = format!("{value:b}");
    if number < 0 {
        return Some(format!("{text:0>10}"));
    }
    if let Some(places) = places {
        if places < text.len() {
            return None;
        }
        while text.len() < places {
            text.insert(0, '0');
        }
    }
    Some(text)
}

pub(super) fn dec_to_oct_30bit(number: i64, places: Option<usize>) -> Option<String> {
    const MIN: i64 = -536_870_912;
    const MAX: i64 = 536_870_911;
    const TWO_30: i64 = 1_i64 << 30;

    if !(MIN..=MAX).contains(&number) {
        return None;
    }
    if let Some(places) = places
        && places > 10
    {
        return None;
    }
    let value = if number < 0 { TWO_30 + number } else { number };
    let mut text = format!("{value:o}");
    if number < 0 {
        return Some(format!("{text:0>10}"));
    }
    if let Some(places) = places {
        if places < text.len() {
            return None;
        }
        while text.len() < places {
            text.insert(0, '0');
        }
    }
    Some(text)
}

pub(super) fn bin_to_dec_10bit(text: &str) -> Option<i64> {
    const TWO_9: i64 = 1_i64 << 9;
    const TWO_10: i64 = 1_i64 << 10;

    let text = text.trim();
    if text.is_empty() || text.len() > 10 || !text.chars().all(|ch| matches!(ch, '0' | '1')) {
        return None;
    }
    let value = i64::from_str_radix(text, 2).ok()?;
    if text.len() == 10 && value >= TWO_9 {
        Some(value - TWO_10)
    } else {
        Some(value)
    }
}

pub(super) fn hex_to_dec_40bit(text: &str) -> Option<i64> {
    const TWO_39: i64 = 1_i64 << 39;
    const TWO_40: i64 = 1_i64 << 40;

    let text = text.trim();
    if text.is_empty() || text.len() > 10 || !text.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return None;
    }
    let value = i64::from_str_radix(text, 16).ok()?;
    if text.len() == 10 && value >= TWO_39 {
        Some(value - TWO_40)
    } else {
        Some(value)
    }
}

pub(super) fn oct_to_dec_30bit(text: &str) -> Option<i64> {
    const TWO_29: i64 = 1_i64 << 29;
    const TWO_30: i64 = 1_i64 << 30;

    let text = text.trim();
    if text.is_empty() || text.len() > 10 || !text.chars().all(|ch| matches!(ch, '0'..='7')) {
        return None;
    }
    let value = i64::from_str_radix(text, 8).ok()?;
    if text.len() == 10 && value >= TWO_29 {
        Some(value - TWO_30)
    } else {
        Some(value)
    }
}
