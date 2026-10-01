use docu_core::excel::{CellRef, Value, parse_number_like};

use crate::parser::Expr;

use super::display_utils::{format_number, wrap_str_literal};
use super::result_utils::partial_text_result;
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn function_error_handler(
        &mut self,
        current: &CellRef,
        name: &str,
        args: &[Expr],
        interactive: bool,
        error: &str,
    ) -> EvalResult {
        let texts = self.side_effect_argument_texts(current, args, interactive);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error(error.to_string()),
            format!("{name}({}) -> {error}", texts.join(",")),
        )
    }

    pub(super) fn exact_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(left) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(right) =
            self.eval_bound_string_function_text_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let value = left == right;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Bool(value),
            value.to_string(),
        )
    }

    // HYPERLINK returns the friendly name when supplied, otherwise the link
    // location. Navigation/click behavior is outside this evaluator.
    // https://support.microsoft.com/en-us/office/hyperlink-function-333c7ce6-c5ae-4164-9c47-7de9b76f577f
    pub(super) fn hyperlink_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if !(1..=2).contains(&args.len()) {
            return partial_text_result(original_text);
        }
        let Some(text) = self.eval_bound_string_function_text_arg(
            current,
            args,
            binding,
            args.len() - 1,
            interactive,
        ) else {
            return partial_text_result(original_text);
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(text.clone()),
            wrap_str_literal(&text, false),
        )
    }

    pub(super) fn value_handler(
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
        let raw_text = arg.text_unwrapped();
        // special case: numeric strings may include Excel's leading-apostrophe
        // text-prefix marker; VALUE should parse the visible numeric text.
        // sha256: d727163d625801916093ef36fe820961ed4afe5df16b2b4a2ee1f845eeb2a30a
        let text = raw_text.strip_prefix('\'').unwrap_or(&raw_text);
        if let Some(number) = parse_number_like(&text) {
            EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(number),
                format_number(number),
            )
        } else if text.is_empty() {
            // Empty-string coercion keeps XLM row-walker malware moving when a
            // lookup table is exhausted. The upstream Python interpreter
            // returned numeric 0 for invalid VALUE arguments even while marking
            // them as errors; Rust treats this common empty case as recoverable
            // so corpus output does not contain a misleading deobfuscation
            // error after the payload was already recovered.
            EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), "0")
        } else if arg.status != EvalStatus::FullEvaluation {
            partial_text_result(original_text)
        } else {
            EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                original_text,
            )
        }
    }

    pub(super) fn find_search_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        case_sensitive: bool,
    ) -> EvalResult {
        let Some(needle) =
            self.eval_bound_string_function_text_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(haystack) =
            self.eval_bound_string_function_text_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let start_num = if args.len() > 2 {
            let Some(start_num) =
                self.eval_bound_number_arg_or_default(current, args, binding, 2, 1.0, interactive)
            else {
                return partial_text_result(original_text);
            };
            start_num
        } else {
            1.0
        };
        let start = start_num.max(1.0) as usize;
        let offset = start.saturating_sub(1);
        let haystack_tail = haystack.chars().skip(offset).collect::<String>();
        let (needle_cmp, haystack_cmp) = if case_sensitive {
            (needle, haystack_tail)
        } else {
            (
                needle.to_ascii_lowercase(),
                haystack_tail.to_ascii_lowercase(),
            )
        };
        if let Some(index) = haystack_cmp.find(&needle_cmp) {
            let char_index = haystack_cmp[..index].chars().count();
            let position = offset + char_index + 1;
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(position as f64),
                position.to_string(),
            );
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error("#VALUE!".to_string()),
            "#VALUE!",
        )
    }

    pub(super) fn t_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let arg = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            0,
            interactive,
        );
        let text = match arg.value {
            Value::Bool(_) => String::new(),
            other => other.display_text(),
        };
        EvalResult::new(
            arg.status,
            Value::Text(text.clone()),
            wrap_str_literal(&text, true),
        )
    }
}
