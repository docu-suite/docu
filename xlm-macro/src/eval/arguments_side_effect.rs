use docu_core::excel::{CellRef, Value};

use crate::parser::{Expr, ExprKind, ParsedCellRef};

use super::byte_string::display_call_arg;
use super::expr_utils::{function_name_literal, user_call_target_text};
use super::reference_utils::format_relative_cell_ref;
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn side_effect_argument_text(
        &mut self,
        current: &CellRef,
        arg: &Expr,
        interactive: bool,
    ) -> String {
        if let Some(text) = self.macro_call_text_without_execution(current, arg) {
            return text;
        }
        if let Some(cell_ref) = self.reference_from_expr(current, arg) {
            let result = self.evaluate_cell(current, &ParsedCellRef::A1(cell_ref), interactive);
            return display_call_arg(&result);
        }
        self.evaluate(current, arg, interactive).text
    }

    pub(super) fn side_effect_argument_texts(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        interactive: bool,
    ) -> Vec<String> {
        args.iter()
            .map(|arg| self.side_effect_argument_text(current, arg, interactive))
            .collect()
    }

    pub(super) fn bound_side_effect_argument_texts(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> Vec<String> {
        if !binding.has_argument_mode(binder::ArgumentMode::SideEffectArgument) {
            return self.side_effect_argument_texts(current, args, interactive);
        }
        args.iter()
            .enumerate()
            .map(|(index, _)| {
                let choice = binding.nth_argument_with_mode_or_default(
                    binder::ArgumentMode::SideEffectArgument,
                    index,
                    index,
                );
                self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
                args.get(choice.index)
                    .map(|arg| self.side_effect_argument_text(current, arg, interactive))
                    .unwrap_or_default()
            })
            .collect()
    }

    pub(super) fn eval_side_effect_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: Option<&binder::FunctionBinding>,
        index: usize,
        interactive: bool,
    ) -> EvalResult {
        if let Some(binding) = binding
            && binding.has_argument_mode(binder::ArgumentMode::SideEffectArgument)
        {
            return self.eval_nth_bound_arg(
                current,
                args,
                binding,
                binder::ArgumentMode::SideEffectArgument,
                index,
                index,
                interactive,
            );
        }
        self.eval_arg(current, args, index, interactive)
    }

    pub(super) fn evaluate_argument_list(
        &mut self,
        current: &CellRef,
        name: &str,
        args: &[Expr],
        interactive: bool,
    ) -> EvalResult {
        let texts = args
            .iter()
            .map(|arg| {
                self.macro_call_text_without_execution(current, arg)
                    .unwrap_or_else(|| self.evaluate(current, arg, interactive).text)
            })
            .collect::<Vec<_>>();
        let text = format!("{}({})", name, texts.join(","));
        EvalResult::new(
            EvalStatus::PartialEvaluation,
            Value::Text(text.clone()),
            text,
        )
    }

    pub(super) fn macro_call_text_without_execution(
        &self,
        current: &CellRef,
        expr: &Expr,
    ) -> Option<String> {
        let ExprKind::FunctionCall { name, args } = &expr.kind else {
            return None;
        };

        if let Some(target) = match &name.kind {
            ExprKind::Cell(parsed) => parsed.resolve(current),
            ExprKind::Name(name) | ExprKind::DefinedName { name, .. } => {
                self.reference_from_defined_name(current, name)
            }
            _ => None,
        } {
            let arg_texts = args.iter().map(|arg| arg.text.clone()).collect::<Vec<_>>();
            return Some(format!(
                "{}({})",
                format_relative_cell_ref(current, &target),
                arg_texts.join(",")
            ));
        }

        if function_name_literal(name)
            .map(|function| function.eq_ignore_ascii_case("User"))
            .unwrap_or(false)
        {
            if let Some((arg, target)) = args.first().and_then(|arg| {
                self.reference_from_expr(current, arg)
                    .map(|target| (arg, target))
            }) {
                return Some(format!(
                    "{}()",
                    user_call_target_text(current, &target, arg)
                ));
            }
        }

        None
    }
}
