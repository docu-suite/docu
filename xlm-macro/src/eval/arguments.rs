use docu_core::excel::{CellRef, Value};

use crate::parser::{Expr, ParsedCellRef};

use super::reference_utils::expand_range;
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn eval_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        index: usize,
        interactive: bool,
    ) -> EvalResult {
        args.get(index)
            .map(|arg| self.evaluate(current, arg, interactive))
            .unwrap_or_else(|| EvalResult::new(EvalStatus::FullEvaluation, Value::Blank, ""))
    }

    pub(super) fn evaluate_reparsed_formula_expr(
        &mut self,
        current: &CellRef,
        expr: &Expr,
        interactive: bool,
    ) -> EvalResult {
        // Dynamic formula text has already crossed a binder boundary as text.
        // After parsing that text, evaluate the resulting expression directly.
        self.evaluate(current, expr, interactive)
    }

    pub(super) fn eval_bound_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        mode: binder::ArgumentMode,
        default_index: usize,
        interactive: bool,
    ) -> EvalResult {
        let choice = binding.first_argument_with_mode_or_default(mode, default_index);
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        self.eval_arg(current, args, choice.index, interactive)
    }

    pub(super) fn eval_nth_bound_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        mode: binder::ArgumentMode,
        ordinal: usize,
        default_index: usize,
        interactive: bool,
    ) -> EvalResult {
        let choice = binding.nth_argument_with_mode_or_default(mode, ordinal, default_index);
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        self.eval_arg(current, args, choice.index, interactive)
    }

    pub(super) fn eval_bound_arg_at_mode(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        mode: binder::ArgumentMode,
        index: usize,
        interactive: bool,
    ) -> EvalResult {
        let choice = binding.argument_at_mode_or_default(mode, index);
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        self.eval_arg(current, args, choice.index, interactive)
    }

    pub(super) fn eval_values_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        index: usize,
        interactive: bool,
    ) -> Option<Vec<Value>> {
        let evaluated = self.eval_arg(current, args, index, interactive);
        if evaluated.status != EvalStatus::FullEvaluation {
            return None;
        }
        match evaluated.value {
            Value::Array(values) => Some(values),
            Value::Matrix(rows) => Some(rows.into_iter().flatten().collect()),
            Value::Cell(cell_ref) => {
                let value = self.evaluate_cell(current, &ParsedCellRef::A1(cell_ref), interactive);
                (value.status == EvalStatus::FullEvaluation).then_some(vec![value.value])
            }
            Value::Range(range) => expand_range(&range.start, &range.end)
                .into_iter()
                .map(|cell_ref| {
                    let value =
                        self.evaluate_cell(current, &ParsedCellRef::A1(cell_ref), interactive);
                    (value.status == EvalStatus::FullEvaluation).then_some(value.value)
                })
                .collect(),
            value => Some(vec![value]),
        }
    }

    pub(super) fn eval_bound_values_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        mode: binder::ArgumentMode,
        ordinal: usize,
        default_index: usize,
        interactive: bool,
    ) -> Option<Vec<Value>> {
        let choice = binding.nth_argument_with_mode_or_default(mode, ordinal, default_index);
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        self.eval_values_arg(current, args, choice.index, interactive)
    }

    pub(super) fn record_bound_argument_choice(
        &mut self,
        diagnostic: Option<String>,
        args: &[Expr],
        index: usize,
    ) {
        if args.get(index).is_some()
            && let Some(diagnostic) = diagnostic
        {
            self.record_semantic_violation(diagnostic);
        }
    }
}
