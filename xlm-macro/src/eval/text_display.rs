use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::coercion;
use super::display_utils::{unwrap_str_literal, wrap_str_literal};
use super::result_utils::partial_text_result;
use super::text_format::{format_fixed_decimal, from_full_width_ascii, to_full_width_ascii};
use super::{EvalResult, EvalStatus, Interpreter, binder, format_number};

impl Interpreter {
    pub(super) fn text_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let value = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            0,
            interactive,
        );
        let format = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            1,
            interactive,
        );
        if value.status == EvalStatus::FullEvaluation && unwrap_str_literal(&format.text) == "0" {
            let number = coercion::coerce_number(&value.value).unwrap_or(0.0).trunc();
            EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(number),
                format_number(number),
            )
        } else if value.status == EvalStatus::FullEvaluation
            && matches!(value.value, Value::Text(_) | Value::BinaryString { .. })
            && coercion::coerce_number(&format.value).is_some()
        {
            // special case: some samples use TEXT on staged text with a numeric
            // format as an obfuscation step; keeping the text preserves the
            // generated formula stream.
            // sha256: 756186368250a9902ae168c2f0c6a77d3fdd70f7a5589c36f8c7bd80cf8756e4
            // sha256: a0de1f3af78bef68ddfcabf4b7cedfa0e466ac65648a5e81e591702b463c96b1
            // sha256: fa391403aa028fa7b42a9f3491908f6f25414c35bfd104f8cf186220fb3b4f83
            let text = value.value.display_text();
            EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Text(text.clone()),
                wrap_str_literal(&text, false),
            )
        } else {
            EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                if value.status != EvalStatus::FullEvaluation
                    || format.status != EvalStatus::FullEvaluation
                {
                    original_text
                } else {
                    "0"
                },
            )
        }
    }

    // DOLLAR/USDOLLAR and FIXED round numbers to fixed decimals and return text.
    // The full display shape is locale-sensitive; this emulator uses invariant
    // comma grouping and "." decimal output for deterministic deobfuscation.
    // https://support.microsoft.com/en-us/office/dollar-function-a6cd05d9-9740-4ad3-a469-8109d18ff611
    // https://support.microsoft.com/en-us/office/fixed-function-ffd5723c-324c-45e9-8b96-e41be2a8274a
    pub(super) fn fixed_dollar_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        dollar: bool,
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
            Ok(number) => number,
            Err(result) => return result,
        };
        let decimals = if args.len() > 1 {
            let Some(value) =
                self.eval_bound_number_arg_or_default(current, args, binding, 1, 2.0, interactive)
            else {
                return partial_text_result(original_text);
            };
            value.trunc() as i32
        } else {
            2
        };
        let no_commas = if args.len() > 2 {
            let Some(value) =
                self.eval_bound_bool_arg_or_default(current, args, binding, 2, false, interactive)
            else {
                return partial_text_result(original_text);
            };
            value
        } else {
            false
        };
        let text = format_fixed_decimal(number, decimals, !no_commas, dollar);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }

    // Microsoft documents ASC/DBCS as double-byte character set conversions.
    // The emulator uses invariant non-DBCS behavior: ordinary macro text is
    // returned unchanged, which is deterministic and matches ASCII obfuscation.
    // https://support.microsoft.com/en-us/office/asc-function-0b6abf1c-c663-4004-a964-ebc00b723266
    // https://support.microsoft.com/en-us/office/dbcs-function-a4025e73-63b2-4958-9423-21a24794c9e5
    pub(super) fn dbcs_conversion_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        to_full_width: bool,
    ) -> EvalResult {
        let Some(source) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let text = if to_full_width {
            to_full_width_ascii(&source)
        } else {
            from_full_width_ascii(&source)
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }
}
