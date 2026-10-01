use docu_core::excel::{CellRef, Value};

use crate::parser::{Expr, ExprKind};

use super::display_utils::unwrap_str_literal;
use super::name_utils::runtime_defined_name_key;
use super::result_utils::{
    excel_value_error, partial_text_result, result_text_for_string_function,
};
use super::{EvalResult, EvalStatus, Interpreter, binder, coercion};

impl Interpreter {
    pub(super) fn eval_bound_numeric_args(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> Option<Vec<f64>> {
        let mut numbers = Vec::new();
        for index in 0..args.len() {
            let value = self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::EagerValue,
                index,
                interactive,
            );
            if value.status != EvalStatus::FullEvaluation {
                return None;
            }
            match coercion::coerce_number(&value.value) {
                Some(number) => numbers.push(number),
                None => {
                    if is_non_empty_argument(args, index) {
                        self.record_semantic_violation(binding.projection_diagnostic(
                            "type-coercion",
                            index,
                            "number",
                        ));
                    }
                    return None;
                }
            }
        }
        Some(numbers)
    }

    pub(super) fn eval_bound_number_arg_or_error(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
        original_text: &str,
    ) -> Result<f64, EvalResult> {
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        if evaluated.status != EvalStatus::FullEvaluation {
            return Err(partial_text_result(original_text));
        }
        coercion::coerce_number_result(&evaluated.value).map_err(|error| {
            if !matches!(error, coercion::CoercionFailure::SourceError(_)) {
                self.record_semantic_violation(binding.projection_diagnostic(
                    "type-coercion",
                    index,
                    "number",
                ));
            }
            numeric_coercion_error_result(error)
        })
    }

    pub(super) fn eval_bound_number_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> Option<f64> {
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        if evaluated.status != EvalStatus::FullEvaluation {
            return None;
        }
        let result = coercion::coerce_number(&evaluated.value);
        if result.is_none() && is_non_empty_argument(args, index) {
            self.record_semantic_violation(binding.projection_diagnostic(
                "type-coercion",
                index,
                "number",
            ));
        }
        result
    }

    pub(super) fn eval_bound_number_arg_or_default(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        default: f64,
        interactive: bool,
    ) -> Option<f64> {
        let Some(_) = args.get(index) else {
            return Some(default);
        };
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        if evaluated.status != EvalStatus::FullEvaluation {
            return None;
        }
        match coercion::coerce_number(&evaluated.value) {
            Some(value) => Some(value),
            None => {
                if is_non_empty_argument(args, index) {
                    self.record_semantic_violation(binding.projection_diagnostic(
                        "type-coercion",
                        index,
                        "number",
                    ));
                }
                Some(default)
            }
        }
    }

    pub(super) fn eval_bound_finite_number_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> Option<f64> {
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        if evaluated.status != EvalStatus::FullEvaluation {
            return None;
        }
        let result = coercion::coerce_finite_number(&evaluated.value);
        if result.is_none() && is_non_empty_argument(args, index) {
            self.record_semantic_violation(binding.projection_diagnostic(
                "type-coercion",
                index,
                "finite number",
            ));
        }
        result
    }

    pub(super) fn eval_bound_optional_number_arg_or_error(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        default: f64,
        interactive: bool,
        original_text: &str,
    ) -> Result<f64, EvalResult> {
        if args.get(index).is_none() {
            return Ok(default);
        }
        self.eval_bound_number_arg_or_error(
            current,
            args,
            binding,
            index,
            interactive,
            original_text,
        )
    }

    pub(super) fn eval_bound_finite_number_arg_or_error(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
        original_text: &str,
    ) -> Result<f64, EvalResult> {
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        if evaluated.status != EvalStatus::FullEvaluation {
            return Err(partial_text_result(original_text));
        }
        coercion::coerce_finite_number_result(&evaluated.value).map_err(|error| {
            self.record_semantic_violation(binding.projection_diagnostic(
                "type-coercion",
                index,
                "finite number",
            ));
            numeric_coercion_error_result(error)
        })
    }

    pub(super) fn eval_bound_bool_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> Option<bool> {
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        if evaluated.status != EvalStatus::FullEvaluation {
            return None;
        }
        let result = coercion::coerce_bool(&evaluated.value);
        if result.is_none() && is_non_empty_argument(args, index) {
            self.record_semantic_violation(binding.projection_diagnostic(
                "type-coercion",
                index,
                "boolean",
            ));
        }
        result
    }

    pub(super) fn eval_bound_bool_arg_or_default(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        default: bool,
        interactive: bool,
    ) -> Option<bool> {
        let Some(_) = args.get(index) else {
            return Some(default);
        };
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        if evaluated.status != EvalStatus::FullEvaluation {
            return None;
        }
        match coercion::coerce_bool(&evaluated.value) {
            Some(value) => Some(value),
            None => {
                if is_non_empty_argument(args, index) {
                    self.record_semantic_violation(binding.projection_diagnostic(
                        "type-coercion",
                        index,
                        "boolean",
                    ));
                }
                Some(default)
            }
        }
    }

    pub(super) fn eval_bound_control_condition_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> (EvalResult, bool) {
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        let value = match coercion::coerce_bool(&evaluated.value) {
            Some(value) => value,
            None => {
                if evaluated.status == EvalStatus::FullEvaluation
                    && !matches!(evaluated.value, Value::Error(_))
                    && is_non_empty_argument(args, index)
                {
                    self.record_semantic_violation(binding.projection_diagnostic(
                        "type-coercion",
                        index,
                        "boolean control condition",
                    ));
                }
                false
            }
        };
        (evaluated, value)
    }

    pub(super) fn eval_bound_shape_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> EvalResult {
        self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        )
    }

    pub(super) fn eval_bound_text_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> Option<String> {
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        if evaluated.status != EvalStatus::FullEvaluation {
            return None;
        }
        let result = coercion::coerce_text(&evaluated.value);
        if result.is_none() && is_non_empty_argument(args, index) {
            self.record_semantic_violation(binding.projection_diagnostic(
                "type-coercion",
                index,
                "text",
            ));
        }
        result
    }

    pub(super) fn eval_bound_string_function_text_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> Option<String> {
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        (evaluated.status == EvalStatus::FullEvaluation)
            .then(|| result_text_for_string_function(&evaluated))
    }

    pub(super) fn eval_bound_string_function_text_arg_or_error(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
        original_text: &str,
    ) -> Result<String, EvalResult> {
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        match evaluated.value {
            Value::Error(_) => Err(evaluated),
            _ if evaluated.status == EvalStatus::FullEvaluation => {
                Ok(result_text_for_string_function(&evaluated))
            }
            _ => Err(partial_text_result(original_text)),
        }
    }

    pub(super) fn eval_bound_defined_name_label_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> Option<String> {
        let choice =
            binding.argument_at_mode_or_default(binder::ArgumentMode::DefinedNameLabel, index);
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        let arg = args.get(choice.index)?;
        if let Some(label) = literal_defined_name_label(arg) {
            return Some(runtime_defined_name_key(&unwrap_str_literal(&label)));
        }
        let evaluated = self.evaluate(current, arg, interactive);
        if evaluated.status != EvalStatus::FullEvaluation {
            return None;
        }
        let Some(label) = coercion::coerce_text(&evaluated.value) else {
            if is_non_empty_argument(args, choice.index) {
                self.record_semantic_violation(binding.projection_diagnostic(
                    "type-coercion",
                    choice.index,
                    "defined-name label",
                ));
            }
            return None;
        };
        Some(runtime_defined_name_key(&unwrap_str_literal(&label)))
    }
}

fn is_non_empty_argument(args: &[Expr], index: usize) -> bool {
    args.get(index)
        .is_some_and(|arg| !matches!(arg.kind, ExprKind::Empty))
}

fn literal_defined_name_label(arg: &Expr) -> Option<String> {
    match &arg.kind {
        ExprKind::Text(text) | ExprKind::Name(text) => Some(text.clone()),
        ExprKind::DefinedName { name, .. } => Some(name.clone()),
        ExprKind::Cell(_) => Some(arg.text.clone()),
        ExprKind::Empty => None,
        _ => None,
    }
}

fn numeric_coercion_error_result(error: coercion::CoercionFailure) -> EvalResult {
    match error {
        coercion::CoercionFailure::SourceError(error) => EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error(error.clone()),
            error,
        ),
        coercion::CoercionFailure::NotCoercible | coercion::CoercionFailure::NonFinite => {
            excel_value_error()
        }
    }
}
