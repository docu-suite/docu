use docu_core::excel::{CellRef, Value, format_cell_ref};

use crate::parser::{Expr, ExprKind, parse_formula};

use super::expr_utils::{expr_references_name, set_name_label_from_expr};
use super::result_utils::{excel_value_error, partial_text_result};
use super::types::BranchFrame;
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn end_if_handler(&mut self) -> EvalResult {
        if self.indent_level > self.while_stack.len() {
            self.indent_level = self.indent_level.saturating_sub(1);
        }
        self.indent_current_line = true;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text("END.IF".to_string()),
            "END.IF",
        )
    }

    pub(super) fn if_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() == 1 {
            let (condition, active) =
                self.eval_bound_control_condition_arg(current, args, binding, 0, interactive);
            let text = if condition.status == EvalStatus::FullEvaluation {
                format!("{original_text} -> [{}]", condition.value.display_text())
            } else {
                original_text.to_string()
            };
            if condition.status != EvalStatus::FullEvaluation {
                return EvalResult::new(condition.status, Value::Number(0.0), text);
            }
            if active {
                self.indent_level += 1;
                return EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), text);
            }
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), text)
                .with_next(self.next_cell_for_false_if(current))
                .without_fallthrough();
        }
        if args.len() != 3 {
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(0.0),
                original_text,
            );
        }

        if self
            .branch_stack
            .iter()
            .any(|frame| frame.current.local_addr() == current.local_addr())
        {
            return EvalResult::new(
                EvalStatus::End,
                Value::Number(0.0),
                format!("[[LOOP]]: {original_text}"),
            );
        }

        let (condition_index, true_index, false_index) = binding.if_condition_and_branches(0, 1, 2);
        let (condition, active) = self.eval_bound_control_condition_arg(
            current,
            args,
            binding,
            condition_index,
            interactive,
        );
        if condition.status == EvalStatus::FullEvaluation {
            let branch_index = if active { true_index } else { false_index };
            let desc = if branch_index == 1 {
                "[TRUE]"
            } else {
                "[FALSE]"
            };
            if matches!(args[branch_index].kind, ExprKind::Empty) {
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    Value::Number(0.0),
                    original_text,
                );
            }
            if self.eval_depth > 1 {
                let branch_result = self.eval_bound_arg_at_mode(
                    current,
                    args,
                    binding,
                    binder::ArgumentMode::LazyBranch,
                    branch_index,
                    interactive,
                );
                if branch_result.next_cell().is_none() {
                    return branch_result;
                }
            }
            self.branch_stack.push(BranchFrame {
                current: current.clone(),
                formula: Some(args[branch_index].clone()),
                macrosheets: self.workbook.macro_sheet_snapshot(),
                evaluated_values: self.evaluated_values.clone(),
                function_call_stack: self.function_call_stack.clone(),
                indent: self.indent_level,
                desc: desc.to_string(),
            });
            EvalResult::new(EvalStatus::Branching, Value::Number(0.0), original_text)
        } else {
            let false_snapshot = self.workbook.macro_sheet_snapshot();
            self.branch_stack.push(BranchFrame {
                current: current.clone(),
                formula: Some(args[false_index].clone()),
                macrosheets: false_snapshot,
                evaluated_values: self.evaluated_values.clone(),
                function_call_stack: self.function_call_stack.clone(),
                indent: self.indent_level,
                desc: "[FALSE]".to_string(),
            });
            self.branch_stack.push(BranchFrame {
                current: current.clone(),
                formula: Some(args[true_index].clone()),
                macrosheets: self.workbook.macro_sheet_snapshot(),
                evaluated_values: self.evaluated_values.clone(),
                function_call_stack: self.function_call_stack.clone(),
                indent: self.indent_level,
                desc: "[TRUE]".to_string(),
            });
            EvalResult::new(EvalStatus::FullBranching, Value::Number(0.0), original_text)
        }
    }

    pub(super) fn iferror_handler(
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
        if value.status != EvalStatus::FullEvaluation {
            return partial_text_result(original_text);
        }
        if matches!(value.value, Value::Error(_)) {
            let fallback_index = binding.first_lazy_argument_after(0).unwrap_or(1);
            self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::LazyBranch,
                fallback_index,
                interactive,
            )
        } else {
            value
        }
    }

    pub(super) fn choose_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let index = match self.eval_bound_number_arg_or_error(
            current,
            args,
            binding,
            0,
            interactive,
            original_text,
        ) {
            Ok(index) => index,
            Err(result) => return result,
        };
        let index = index.trunc();
        if index < 1.0 {
            return excel_value_error();
        }
        let index = index as usize;
        if index >= args.len() {
            return excel_value_error();
        }
        self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::LazyBranch,
            index,
            interactive,
        )
    }

    pub(super) fn else_handler(&mut self, current: &CellRef, original_text: &str) -> EvalResult {
        if self.indent_level > self.while_stack.len() {
            self.indent_level = self.indent_level.saturating_sub(1);
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text("ELSE".to_string()),
            original_text,
        )
        .with_next(self.next_cell_after_if_end(current))
        .without_fallthrough()
    }

    pub(super) fn else_if_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let parent_depth = self.if_parent_depth_before(current);
        if self.indent_level > parent_depth {
            self.indent_level = parent_depth;
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Text("ELSE.IF".to_string()),
                original_text,
            )
            .with_next(self.next_cell_after_if_end(current))
            .without_fallthrough();
        }

        let (condition, active) =
            self.eval_bound_control_condition_arg(current, args, binding, 0, interactive);
        let text = if condition.status == EvalStatus::FullEvaluation {
            format!("{original_text} -> [{}]", condition.value.display_text())
        } else {
            original_text.to_string()
        };
        if condition.status != EvalStatus::FullEvaluation {
            return EvalResult::new(condition.status, Value::Number(0.0), text);
        }
        if active {
            self.indent_level = parent_depth + 1;
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), text);
        }
        self.indent_level = parent_depth;
        EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), text)
            .with_next(self.next_cell_for_false_if(current))
            .without_fallthrough()
    }

    pub(super) fn goto_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        self.jump_handler(current, args, binding, interactive, original_text, "GOTO")
    }

    fn jump_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        name: &str,
    ) -> EvalResult {
        if let Some(next) = self.eval_bound_reference_arg_without_projection_diagnostic(
            current,
            args,
            binding,
            0,
            interactive,
        ) {
            let text = format!("{name}({})", format_cell_ref(&next));
            return self.goto_cell(current, &next, &text);
        }
        self.record_control_flow_target_fallback(args, binding);
        EvalResult::new(
            EvalStatus::PartialEvaluation,
            Value::Number(0.0),
            original_text,
        )
    }

    pub(super) fn goto_cell(&self, _current: &CellRef, target: &CellRef, text: &str) -> EvalResult {
        let next = self.get_formula_cell(
            target.sheet.as_deref().unwrap_or_default(),
            &target.col,
            target.row,
        );
        EvalResult::new(
            if next.is_some() {
                EvalStatus::FullEvaluation
            } else {
                EvalStatus::PartialEvaluation
            },
            Value::Number(0.0),
            text,
        )
        .with_next(next)
    }

    fn record_control_flow_target_fallback(
        &mut self,
        args: &[Expr],
        binding: &binder::FunctionBinding,
    ) {
        if args.first().is_some() {
            self.record_semantic_violation(binding.projection_diagnostic(
                "control-flow-fallback",
                0,
                "macro target reference",
            ));
        }
    }

    pub(super) fn branch_override_should_fallthrough(
        &self,
        current: &CellRef,
        expr: &Expr,
    ) -> bool {
        let Some(label) = set_name_label_from_expr(expr) else {
            return false;
        };
        let Some(next_cell) = self.get_formula_cell(
            current.sheet.as_deref().unwrap_or_default(),
            &current.col,
            current.row + 1,
        ) else {
            return false;
        };
        let Some(formula) = self
            .workbook
            .cell(&next_cell)
            .and_then(|cell| cell.formula.as_deref())
        else {
            return false;
        };
        parse_formula(formula)
            .map(|formula_expr| expr_references_name(&formula_expr, &label))
            .unwrap_or(false)
    }
}
