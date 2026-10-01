use docu_core::excel::{CellRef, Value};

use crate::parser::{Expr, ExprKind};

use super::coercion;
use super::display_utils::{format_number, wrap_str_literal};
use super::expr_utils::function_name_literal;
use super::result_utils::{excel_value_error, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn and_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let mut status = EvalStatus::FullEvaluation;
        for index in 0..args.len() {
            let Some(value) = self.eval_bound_bool_arg_or_default(
                current,
                args,
                binding,
                index,
                false,
                interactive,
            ) else {
                status = EvalStatus::PartialEvaluation;
                break;
            };
            if !value {
                return EvalResult::new(status, Value::Bool(false), "False");
            }
        }
        EvalResult::new(status, Value::Bool(true), "True")
    }

    pub(super) fn or_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let mut status = EvalStatus::FullEvaluation;
        for index in 0..args.len() {
            let Some(value) = self.eval_bound_bool_arg_or_default(
                current,
                args,
                binding,
                index,
                false,
                interactive,
            ) else {
                status = EvalStatus::PartialEvaluation;
                continue;
            };
            if value {
                return EvalResult::new(status, Value::Bool(true), "True");
            }
        }
        EvalResult::new(status, Value::Bool(false), "False")
    }

    pub(super) fn not_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        if let Some(value) =
            self.eval_bound_bool_arg_or_default(current, args, binding, 0, false, interactive)
        {
            let result = !value;
            EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Bool(result),
                result.to_string(),
            )
        } else {
            EvalResult::new(EvalStatus::PartialEvaluation, Value::Bool(true), "True")
        }
    }

    pub(super) fn isnumber_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let arg = self.eval_bound_shape_arg(current, args, binding, 0, interactive);
        let result = coercion::coerce_number(&arg.value).is_some();
        EvalResult::new(
            arg.status,
            Value::Bool(result),
            if result { "1" } else { "0" },
        )
    }

    pub(super) fn iserror_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        name: &str,
    ) -> EvalResult {
        let arg = self.eval_bound_shape_arg(current, args, binding, 0, interactive);
        let mut value = matches!(arg.value, Value::Blank | Value::Error(_));
        if self.iserror_loc.as_ref() == Some(current) {
            if self.iserror_val == value {
                self.iserror_count += 1;
                if self.iserror_count >= 10 {
                    value = !value;
                    self.iserror_loc = None;
                }
            } else {
                self.iserror_val = value;
                self.iserror_count = 1;
            }
        } else {
            self.iserror_loc = Some(current.clone());
            self.iserror_val = value;
            self.iserror_count = 1;
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Bool(value),
            format!("{name}({})", wrap_str_literal(&arg.text_unwrapped(), false)),
        )
    }

    pub(super) fn isna_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let arg = self.eval_bound_shape_arg(current, args, binding, 0, interactive);
        let value = matches!(&arg.value, Value::Error(error) if error.eq_ignore_ascii_case("#N/A"));
        EvalResult::new(
            arg.status,
            Value::Bool(value),
            format!("ISNA({})", wrap_str_literal(&arg.text_unwrapped(), false)),
        )
    }

    pub(super) fn is_predicate_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        predicate: fn(&Value) -> bool,
    ) -> EvalResult {
        let arg = self.eval_bound_shape_arg(current, args, binding, 0, interactive);
        if arg.status != EvalStatus::FullEvaluation {
            return partial_text_result(original_text);
        }
        let value = predicate(&arg.value);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Bool(value),
            value.to_string(),
        )
    }

    pub(super) fn is_even_odd_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        odd: bool,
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
        let truncated = number.abs().trunc() as i64;
        let value = truncated % 2 == if odd { 1 } else { 0 };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Bool(value),
            value.to_string(),
        )
    }

    pub(super) fn isref_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(value) =
            self.eval_bound_reference_test_arg(current, args, binding, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Bool(value),
            value.to_string(),
        )
    }

    pub(super) fn n_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let arg = self.eval_bound_shape_arg(current, args, binding, 0, interactive);
        if arg.status != EvalStatus::FullEvaluation {
            return partial_text_result(original_text);
        }
        match arg.value {
            Value::Error(error) => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Error(error.clone()),
                error,
            ),
            Value::Number(number) => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(number),
                format_number(number),
            ),
            Value::Bool(value) => {
                let number = if value { 1.0 } else { 0.0 };
                EvalResult::new(
                    EvalStatus::FullEvaluation,
                    Value::Number(number),
                    format_number(number),
                )
            }
            _ => EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), "0"),
        }
    }

    pub(super) fn type_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let arg = self.eval_bound_shape_arg(current, args, binding, 0, interactive);
        if arg.status != EvalStatus::FullEvaluation {
            return partial_text_result(original_text);
        }
        let number = match arg.value {
            Value::Number(_) => 1.0,
            Value::Text(_) | Value::BinaryString { .. } => 2.0,
            Value::Bool(_) => 4.0,
            Value::Error(_) => 16.0,
            Value::Array(_) | Value::Matrix(_) => 64.0,
            Value::Blank | Value::Cell(_) | Value::Range(_) => 1.0,
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(number),
            format_number(number),
        )
    }

    pub(super) fn error_type_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let arg = self.eval_bound_shape_arg(current, args, binding, 0, interactive);
        if arg.status != EvalStatus::FullEvaluation {
            if args.first().is_some_and(expr_is_direct_run_call) {
                // [MS-XLS] 2.4.300 `Run` evaluates a macro target reference.
                // Excel reports a reference error when that target cannot be
                // resolved; ERROR.TYPE maps #REF! to 4.
                return EvalResult::new(EvalStatus::FullEvaluation, Value::Number(4.0), "4");
            }
            return partial_text_result(original_text);
        }
        let Value::Error(error) = arg.value else {
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Error("#N/A".to_string()),
                "#N/A",
            );
        };
        let number = match error.to_ascii_uppercase().as_str() {
            "#NULL!" => 1.0,
            "#DIV/0!" => 2.0,
            "#VALUE!" => 3.0,
            "#REF!" => 4.0,
            "#NAME?" => 5.0,
            "#NUM!" => 6.0,
            "#N/A" => 7.0,
            "#GETTING_DATA" => 8.0,
            _ => return excel_value_error(),
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(number),
            format_number(number),
        )
    }

    pub(super) fn last_error_handler(&mut self) -> EvalResult {
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error("#N/A".to_string()),
            "#N/A",
        )
    }
}

fn expr_is_direct_run_call(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::FunctionCall { name, .. } => {
            function_name_literal(name).is_some_and(|function| function.eq_ignore_ascii_case("RUN"))
        }
        ExprKind::Group(inner) => expr_is_direct_run_call(inner),
        _ => false,
    }
}
