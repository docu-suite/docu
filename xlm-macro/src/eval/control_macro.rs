use docu_core::excel::{CellRef, DefinedNameValue, Value, format_cell_ref};

use crate::parser::{Expr, parse_formula};

use super::expr_utils::user_call_target_text;
use super::flow_utils::mark_side_effect_call_stack;
use super::types::{
    EvalResult, EvalStatus, FunctionCallFrame, MacroCallArgument, PendingSideEffect,
};
use super::{Interpreter, binder};

impl Interpreter {
    pub(super) fn run_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if let Some(next) = self.eval_bound_reference_arg_without_projection_diagnostic(
            current,
            args,
            binding,
            0,
            interactive,
        ) {
            let text = format!("RUN({})", format_cell_ref(&next));
            let call_args = self.collect_macro_call_args(current, &args[1..]);
            self.push_function_call(current.clone(), call_args);
            return self.goto_cell(current, &next, &text);
        }
        EvalResult::new(
            EvalStatus::PartialEvaluation,
            Value::Number(0.0),
            original_text,
        )
    }

    pub(super) fn collect_macro_call_args(
        &self,
        current: &CellRef,
        args: &[Expr],
    ) -> Vec<MacroCallArgument> {
        args.iter()
            .cloned()
            .map(|expr| MacroCallArgument {
                reference: self.reference_from_expr(current, &expr),
                mode: binder::ArgumentMode::MacroCallArgument,
                caller: current.clone(),
                expr,
            })
            .collect()
    }

    pub(super) fn evaluate_macro_function_call(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        nested: bool,
        interactive: bool,
        target: &CellRef,
        original_text: &str,
    ) -> EvalResult {
        let call_args = self.collect_macro_call_args(current, args);
        if self.should_inline_nested_macro_call(nested, target)
            && let Some(result) =
                self.evaluate_macro_cell_inline(current, target, call_args.clone())
        {
            return result;
        }
        let stack_before_call = self.function_call_stack.clone();
        self.push_function_call(current.clone(), call_args);
        let call_stack = self.function_call_stack.clone();
        let result = self.goto_cell(current, target, original_text);
        if self.collect_side_effects && !interactive {
            self.pending_side_effects.push(PendingSideEffect {
                cell: current.clone(),
                result: result.clone(),
                function_call_stack: mark_side_effect_call_stack(call_stack),
            });
        }
        // Nested macro-cell calls are queued as side-effect paths because this
        // evaluator cannot suspend and resume the parent expression. The parent
        // expression must keep its own call stack unless a handler such as
        // SET.NAME explicitly waits to bind the return.
        if nested && self.preserve_nested_macro_call_stack == 0 {
            self.function_call_stack = stack_before_call;
        }
        result
    }

    fn should_inline_nested_macro_call(&self, nested: bool, target: &CellRef) -> bool {
        if !nested {
            return false;
        }
        if self.preserve_nested_macro_call_stack > 0 {
            return true;
        }
        self.macro_cell_declares_arguments(target)
    }

    pub(super) fn macro_cell_declares_arguments(&self, target: &CellRef) -> bool {
        self.workbook
            .cell(target)
            .and_then(|cell| cell.formula.as_deref())
            .is_some_and(|formula| {
                formula
                    .trim_start()
                    .trim_start_matches('=')
                    .trim_start()
                    .to_ascii_uppercase()
                    .starts_with("ARGUMENT(")
            })
    }

    pub(super) fn push_function_call(
        &mut self,
        return_cell: CellRef,
        args: Vec<MacroCallArgument>,
    ) {
        self.function_call_stack.push(FunctionCallFrame {
            return_cell,
            args,
            next_arg_index: 0,
            return_defined_name: None,
            allow_implicit_return: true,
        });
    }

    pub(super) fn side_effect_call_stack(&self) -> Vec<FunctionCallFrame> {
        mark_side_effect_call_stack(self.function_call_stack.clone())
    }

    pub(super) fn pop_macro_call_argument(&mut self) -> Option<MacroCallArgument> {
        let frame = self.function_call_stack.last_mut()?;
        let arg = frame.args.get(frame.next_arg_index).cloned();
        if arg.is_some() {
            frame.next_arg_index += 1;
        }
        arg
    }

    pub(super) fn user_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if !args.is_empty()
            && let Some(target) = self.eval_bound_reference_arg_without_projection_diagnostic(
                current,
                args,
                binding,
                0,
                interactive,
            )
        {
            let text = args
                .first()
                .map(|arg| format!("{}()", user_call_target_text(current, &target, arg)))
                .unwrap_or_else(|| original_text.to_string());
            // XLM User helpers can be used as scalar subexpressions; in that
            // context the caller needs the callee's RETURN value immediately.
            if self.preserve_nested_macro_call_stack > 0
                && let Some(result) = self.evaluate_macro_cell_inline(current, &target, Vec::new())
            {
                return result;
            }
            self.push_function_call(current.clone(), Vec::new());
            let result = self.goto_cell(current, &target, &text);
            if self.collect_side_effects
                && !interactive
                && self.preserve_nested_macro_call_stack == 0
            {
                self.pending_side_effects.push(PendingSideEffect {
                    cell: current.clone(),
                    result: result.clone(),
                    function_call_stack: self.side_effect_call_stack(),
                });
            }
            return result;
        }

        self.evaluate_argument_list(current, "User", args, interactive)
    }

    fn evaluate_macro_cell_inline(
        &mut self,
        caller: &CellRef,
        target: &CellRef,
        call_args: Vec<MacroCallArgument>,
    ) -> Option<EvalResult> {
        let mut current = self.get_formula_cell(
            target.sheet.as_deref().unwrap_or_default(),
            &target.col,
            target.row,
        )?;
        let stack_before = self.function_call_stack.clone();
        let pushed_depth = stack_before.len() + 1;
        self.push_function_call(caller.clone(), call_args);

        for _ in 0..64 {
            let formula = self.workbook.cell(&current)?.formula.as_ref()?.clone();
            let expr = parse_formula(&formula).ok()?;
            let mut result = self.evaluate(&current, &expr, false);
            if self.function_call_stack.len() < pushed_depth {
                result.clear_next_cell();
                return Some(result);
            }
            let next = result.next_cell().cloned().or_else(|| {
                (!result.suppress_fallthrough
                    && matches!(
                        result.status,
                        EvalStatus::FullEvaluation
                            | EvalStatus::PartialEvaluation
                            | EvalStatus::NotImplemented
                            | EvalStatus::Ignored
                    ))
                .then(|| {
                    self.get_formula_cell(
                        current.sheet.as_deref().unwrap_or_default(),
                        &current.col,
                        current.row + 1,
                    )
                })
                .flatten()
            });
            let Some(next) = next else {
                self.function_call_stack = stack_before;
                return Some(result);
            };
            current = next;
        }

        self.function_call_stack = stack_before;
        None
    }

    pub(super) fn return_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let mut result = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            0,
            interactive,
        );
        if let Some(frame) = self.function_call_stack.pop() {
            let return_cell = frame.return_cell;
            if let Some(label) = frame.return_defined_name {
                let name_value = match &result.value {
                    Value::Cell(cell_ref) => DefinedNameValue::Cell(cell_ref.clone()),
                    _ => DefinedNameValue::Value(result.value.clone()),
                };
                self.workbook.insert_defined_name(label, name_value);
            }
            if let Some(cell) = self.workbook.cell_mut(&return_cell) {
                cell.value = Some(result.value.display_text());
            }
            self.evaluated_values
                .insert(return_cell.clone(), result.value.clone());
            result.set_next_cell(self.get_formula_cell(
                return_cell.sheet.as_deref().unwrap_or_default(),
                &return_cell.col,
                return_cell.row + 1,
            ));
            if result.next_cell().is_none() {
                result = result.without_fallthrough();
            }
        }
        if result.text.is_empty() {
            result.text = "RETURN()".to_string();
        }
        result
    }

    pub(super) fn return_from_function_call(&mut self) -> Option<CellRef> {
        while let Some(frame) = self.function_call_stack.pop() {
            if !frame.allow_implicit_return {
                return None;
            }
            let return_cell = frame.return_cell;
            if let Some(next) = self.get_formula_cell(
                return_cell.sheet.as_deref().unwrap_or_default(),
                &return_cell.col,
                return_cell.row + 1,
            ) {
                return Some(next);
            }
        }
        None
    }
}
