use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::byte_string::{
    append_text_bytes, char_code_from_number, display_text_or_bytes, format_bytes_literal,
    should_display_as_bytes, unicode_to_latin1,
};
use super::coercion;
use super::result_utils::excel_value_error;
use super::{EvalResult, EvalStatus, Interpreter, binder, format_number};

impl Interpreter {
    pub(super) fn code_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if let Some(text) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        {
            let code = text.chars().next().map(unicode_to_latin1).unwrap_or(0) as f64;
            EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(code),
                format_number(code),
            )
        } else {
            EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                original_text.to_string(),
            )
        }
    }

    pub(super) fn char_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let arg = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            0,
            interactive,
        );
        if arg.status == EvalStatus::FullEvaluation {
            let value = coercion::coerce_number(&arg.value).unwrap_or(f64::NAN);
            if value.is_finite() && (0.0..=255.0).contains(&value) {
                let byte = char_code_from_number(value) as u8;
                let text = (byte as char).to_string();
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    Value::BinaryString {
                        text: text.clone(),
                        bytes: vec![byte],
                    },
                    if should_display_as_bytes(&[byte]) {
                        format_bytes_literal(&[byte])
                    } else {
                        text
                    },
                );
            }
            let text = if value.is_finite() {
                format!("CHAR({})", format_number(value))
            } else {
                original_text.to_string()
            };
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(text.clone()),
                text,
            );
        }
        EvalResult::new(
            EvalStatus::PartialEvaluation,
            Value::Text(format!("CHAR({})", arg.text)),
            format!("CHAR({})", arg.text),
        )
    }

    pub(super) fn unicode_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let text = match self.eval_bound_string_function_text_arg_or_error(
            current,
            args,
            binding,
            0,
            interactive,
            original_text,
        ) {
            Ok(text) => text,
            Err(result) => return result,
        };
        let Some(ch) = text.chars().next() else {
            return excel_value_error();
        };
        let value = ch as u32 as f64;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(value),
            format_number(value),
        )
    }

    pub(super) fn concatenate_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let mut text = String::new();
        let mut bytes = Vec::new();
        let mut has_binary = false;
        for index in 0..args.len() {
            let value = self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::EagerValue,
                index,
                interactive,
            );
            if value.status == EvalStatus::FullEvaluation && matches!(value.value, Value::Error(_))
            {
                return value;
            }
            append_text_bytes(&mut text, &mut bytes, &mut has_binary, &value.value);
        }
        let value = if has_binary {
            Value::BinaryString {
                text: text.clone(),
                bytes: bytes.clone(),
            }
        } else {
            Value::Text(text.clone())
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            value,
            display_text_or_bytes(&text, has_binary.then_some(bytes.as_slice())),
        )
    }
}
