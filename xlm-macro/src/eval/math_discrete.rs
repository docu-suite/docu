use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::display_utils::{format_number, wrap_str_literal};
use super::result_utils::{excel_num_error, excel_value_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    // ROMAN supports several simplified forms in Excel. The classic form is
    // deterministic and enough for current lightweight emulation; nonzero forms
    // remain partial rather than pretending to be implemented.
    // https://support.microsoft.com/en-us/office/roman-function-d6b0b99e-de46-4704-a518-b45a0f8b56f5
    pub(super) fn roman_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let number = match self.eval_bound_finite_number_arg_or_error(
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
        let Some(form) =
            self.eval_bound_number_arg_or_default(current, args, binding, 1, 0.0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let form = form.trunc() as i32;
        if form != 0 {
            return partial_text_result(original_text);
        }
        let Some(text) = classic_roman(number.trunc() as i32) else {
            return excel_value_error();
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }

    pub(super) fn arabic_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(roman) = self.eval_bound_text_arg(current, args, binding, 0, interactive) else {
            return partial_text_result(original_text);
        };
        if let Some(value) = roman_to_int(&roman) {
            EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(value as f64),
                value.to_string(),
            )
        } else {
            EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(original_text.to_string()),
                original_text,
            )
        }
    }

    pub(super) fn fact_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        double_factorial: bool,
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
        if !number.is_finite() || number < 0.0 || number > 170.0 {
            return EvalResult::new(
                EvalStatus::Error,
                Value::Error(original_text.to_string()),
                original_text,
            );
        }
        let mut value = 1.0;
        let mut n = number.trunc() as u64;
        if double_factorial {
            while n > 1 {
                value *= n as f64;
                n = n.saturating_sub(2);
            }
        } else {
            for factor in 2..=n {
                value *= factor as f64;
            }
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn combin_permut_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        permutation: bool,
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
        let chosen = match self.eval_bound_number_arg_or_error(
            current,
            args,
            binding,
            1,
            interactive,
            original_text,
        ) {
            Ok(value) => value,
            Err(result) => return result,
        };
        let number = number.trunc();
        let chosen = chosen.trunc();
        if number < 0.0 || chosen < 0.0 || chosen > number || number > 170.0 {
            return excel_num_error();
        }
        let number = number as u64;
        let chosen = chosen as u64;
        let mut result = 1.0;
        if permutation {
            for value in (number - chosen + 1)..=number {
                result *= value as f64;
            }
        } else {
            let chosen = chosen.min(number - chosen);
            for i in 1..=chosen {
                result *= (number - chosen + i) as f64;
                result /= i as f64;
            }
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result),
            format_number(result),
        )
    }

    pub(super) fn multinomial_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(numbers) = self.eval_bound_numeric_args(current, args, binding, interactive)
        else {
            return partial_text_result(original_text);
        };
        let mut total = 0_u64;
        let mut denominator = 1.0;
        for number in numbers {
            if !number.is_finite() || number < 0.0 || number > 170.0 {
                return excel_num_error();
            }
            let value = number.trunc() as u64;
            total = total.saturating_add(value);
            denominator *= factorial_value(value);
        }
        if total > 170 {
            return excel_num_error();
        }
        let result = factorial_value(total) / denominator;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result),
            format_number(result),
        )
    }

    pub(super) fn gcd_lcm_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        lcm_mode: bool,
    ) -> EvalResult {
        let Some(numbers) = self.eval_bound_numeric_args(current, args, binding, interactive)
        else {
            return partial_text_result(original_text);
        };
        let mut result = if lcm_mode { 1_u64 } else { 0_u64 };
        for number in numbers {
            if !number.is_finite() || number < 0.0 {
                return excel_num_error();
            }
            let value = number.trunc() as u64;
            result = if lcm_mode {
                lcm_u64(result, value).unwrap_or(u64::MAX)
            } else {
                gcd_u64(result, value)
            };
            if result == u64::MAX {
                return excel_num_error();
            }
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(result as f64),
            format_number(result as f64),
        )
    }
}

fn classic_roman(number: i32) -> Option<String> {
    if !(1..=3999).contains(&number) {
        return None;
    }
    let mut remaining = number;
    let mut output = String::new();
    for (value, numeral) in [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while remaining >= value {
            output.push_str(numeral);
            remaining -= value;
        }
    }
    Some(output)
}

fn factorial_value(number: u64) -> f64 {
    (2..=number).fold(1.0, |result, value| result * value as f64)
}

fn gcd_u64(mut left: u64, mut right: u64) -> u64 {
    while right != 0 {
        let rem = left % right;
        left = right;
        right = rem;
    }
    left
}

fn lcm_u64(left: u64, right: u64) -> Option<u64> {
    if left == 0 || right == 0 {
        return Some(0);
    }
    let gcd = gcd_u64(left, right);
    left.checked_div(gcd)?.checked_mul(right)
}

fn roman_to_int(input: &str) -> Option<i32> {
    let mut total = 0;
    let mut prev = 0;
    for ch in input.chars().rev() {
        let value = match ch.to_ascii_uppercase() {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            'D' => 500,
            'M' => 1000,
            _ => return None,
        };
        if value < prev {
            total -= value;
        } else {
            total += value;
            prev = value;
        }
    }
    Some(total)
}
