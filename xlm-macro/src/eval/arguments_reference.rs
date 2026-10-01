use docu_core::excel::{
    CellRef, DefinedNameValue, RangeRef, Value, column_to_index, parse_cell_addr, parse_range_addr,
};

use crate::parser::{Expr, ExprKind};

use super::display_utils::unwrap_str_literal;
use super::name_utils::{cell_like_defined_name, runtime_defined_name_key};
use super::{EvalResult, EvalStatus, Interpreter, binder};

pub(super) enum BoundReferenceOrValue {
    Missing,
    Reference(CellRef),
    Value(EvalResult),
}

pub(super) struct ReferenceShape {
    pub(super) rows: f64,
    pub(super) columns: f64,
    pub(super) areas: f64,
}

impl Interpreter {
    pub(super) fn eval_bound_reference_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        default_index: usize,
        interactive: bool,
    ) -> Option<CellRef> {
        self.eval_nth_bound_reference_arg(current, args, binding, 0, default_index, interactive)
    }

    pub(super) fn eval_bound_reference_arg_without_projection_diagnostic(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        default_index: usize,
        interactive: bool,
    ) -> Option<CellRef> {
        self.eval_nth_bound_reference_arg_inner(
            current,
            args,
            binding,
            0,
            default_index,
            interactive,
            false,
        )
    }

    pub(super) fn eval_bound_reference_or_value_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        default_index: usize,
        interactive: bool,
    ) -> BoundReferenceOrValue {
        self.eval_nth_bound_reference_or_value_arg(
            current,
            args,
            binding,
            0,
            default_index,
            interactive,
        )
    }

    pub(super) fn eval_nth_bound_reference_or_value_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        ordinal: usize,
        default_index: usize,
        interactive: bool,
    ) -> BoundReferenceOrValue {
        let choice = binding.nth_argument_with_mode_or_default(
            binder::ArgumentMode::ReferenceOrValue,
            ordinal,
            default_index,
        );
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        let Some(arg) = args.get(choice.index) else {
            return BoundReferenceOrValue::Missing;
        };
        if let Some(cell_ref) = self.reference_from_expr(current, arg) {
            return BoundReferenceOrValue::Reference(
                self.with_default_reference_sheet(current, cell_ref),
            );
        }
        let evaluated = self.evaluate(current, arg, interactive);
        if evaluated.status == EvalStatus::FullEvaluation {
            if let Value::Cell(cell_ref) = &evaluated.value {
                return BoundReferenceOrValue::Reference(
                    self.with_default_reference_sheet(current, cell_ref.clone()),
                );
            }
        }
        BoundReferenceOrValue::Value(evaluated)
    }

    pub(super) fn eval_bound_reference_test_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        default_index: usize,
        interactive: bool,
    ) -> Option<bool> {
        let choice = binding.first_argument_with_mode_or_default(
            binder::ArgumentMode::ReferenceTest,
            default_index,
        );
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        let arg = args.get(choice.index)?;
        if self.reference_from_expr(current, arg).is_some() {
            return Some(true);
        }
        let evaluated = self.evaluate(current, arg, interactive);
        if evaluated.status != EvalStatus::FullEvaluation {
            return None;
        }
        Some(matches!(evaluated.value, Value::Cell(_) | Value::Range(_)))
    }

    pub(super) fn eval_nth_bound_reference_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        ordinal: usize,
        default_index: usize,
        interactive: bool,
    ) -> Option<CellRef> {
        self.eval_nth_bound_reference_arg_inner(
            current,
            args,
            binding,
            ordinal,
            default_index,
            interactive,
            true,
        )
    }

    fn eval_nth_bound_reference_arg_inner(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        ordinal: usize,
        default_index: usize,
        interactive: bool,
        emit_projection_diagnostic: bool,
    ) -> Option<CellRef> {
        let choice = binding.nth_argument_with_mode_or_default(
            binder::ArgumentMode::Reference,
            ordinal,
            default_index,
        );
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        let result = self.eval_reference_arg(current, args, choice.index, interactive);
        if emit_projection_diagnostic && result.is_none() && args.get(choice.index).is_some() {
            self.record_semantic_violation(binding.projection_diagnostic(
                "reference-coercion",
                choice.index,
                "reference",
            ));
        }
        result
    }

    fn with_default_reference_sheet(&self, current: &CellRef, mut cell_ref: CellRef) -> CellRef {
        if cell_ref.sheet.is_none() {
            cell_ref.sheet = self.active_sheet.clone().or_else(|| current.sheet.clone());
        }
        cell_ref
    }

    pub(super) fn reference_from_expr(&self, current: &CellRef, expr: &Expr) -> Option<CellRef> {
        match &expr.kind {
            ExprKind::Cell(parsed) => cell_like_defined_name(parsed)
                .and_then(|name| self.reference_from_defined_name(current, &name))
                .or_else(|| parsed.resolve(current)),
            ExprKind::Name(name) => self.reference_from_defined_name(current, name),
            ExprKind::DefinedName { name, .. } => self.reference_from_defined_name(current, name),
            _ => None,
        }
    }

    pub(super) fn eval_reference_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        index: usize,
        interactive: bool,
    ) -> Option<CellRef> {
        let mut cell_ref = if let Some(arg) = args.get(index) {
            self.reference_from_expr(current, arg).or_else(|| {
                let evaluated_ref = self.evaluate(current, arg, interactive);
                if evaluated_ref.status != EvalStatus::FullEvaluation {
                    return None;
                }
                match evaluated_ref.value {
                    Value::Cell(cell_ref) => Some(cell_ref),
                    _ => parse_cell_addr(&unwrap_str_literal(&evaluated_ref.value.display_text()))
                        .or_else(|| parse_cell_addr(&evaluated_ref.text_unwrapped())),
                }
            })?
        } else {
            self.active_cell.clone().unwrap_or_else(|| current.clone())
        };
        if cell_ref.sheet.is_none() {
            cell_ref.sheet = self.active_sheet.clone().or_else(|| current.sheet.clone());
        }
        Some(cell_ref)
    }

    pub(super) fn reference_from_defined_name(
        &self,
        current: &CellRef,
        name: &str,
    ) -> Option<CellRef> {
        let value = self
            .workbook
            .defined_name(&runtime_defined_name_key(name))?;
        let mut cell_ref = match value {
            DefinedNameValue::Cell(cell_ref) => cell_ref.clone(),
            DefinedNameValue::Value(Value::Cell(cell_ref)) => cell_ref.clone(),
            DefinedNameValue::Text(text) => parse_reference_cell_text(text)?,
            DefinedNameValue::Value(value) => parse_reference_cell_text(&value.display_text())?,
        };
        if cell_ref.sheet.is_none() {
            cell_ref.sheet = current.sheet.clone();
        }
        Some(cell_ref)
    }

    pub(super) fn eval_bound_range_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        ordinal: usize,
        default_index: usize,
        interactive: bool,
    ) -> Option<RangeRef> {
        let choice = binding.nth_argument_with_mode_or_default(
            binder::ArgumentMode::Range,
            ordinal,
            default_index,
        );
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        if let Some(arg) = args.get(choice.index)
            && let Some(cell_ref) = self.reference_from_expr(current, arg)
        {
            let cell_ref = self.with_default_reference_sheet(current, cell_ref);
            return Some(RangeRef {
                start: cell_ref.clone(),
                end: cell_ref,
                selected: None,
            });
        }
        let evaluated = self.eval_arg(current, args, choice.index, interactive);
        if evaluated.status == EvalStatus::FullEvaluation {
            match evaluated.value {
                Value::Range(range) => return Some(range),
                Value::Cell(cell_ref) => {
                    return Some(RangeRef {
                        start: cell_ref.clone(),
                        end: cell_ref,
                        selected: None,
                    });
                }
                _ => {}
            }
        }
        if args.get(choice.index).is_some() {
            self.record_semantic_violation(binding.projection_diagnostic(
                "reference-coercion",
                choice.index,
                "range",
            ));
        }
        None
    }

    pub(super) fn eval_bound_reference_shape_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        default_index: usize,
        interactive: bool,
    ) -> Option<ReferenceShape> {
        let choice =
            binding.first_argument_with_mode_or_default(binder::ArgumentMode::Range, default_index);
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        let evaluated = self.eval_arg(current, args, choice.index, interactive);
        if evaluated.status != EvalStatus::FullEvaluation {
            return None;
        }
        let result = match evaluated.value {
            Value::Cell(_) => Some(ReferenceShape {
                rows: 1.0,
                columns: 1.0,
                areas: 1.0,
            }),
            Value::Range(range) => {
                let columns = column_to_index(&range.start.col)?
                    .abs_diff(column_to_index(&range.end.col)?)
                    as f64
                    + 1.0;
                Some(ReferenceShape {
                    rows: range.end.row.abs_diff(range.start.row) as f64 + 1.0,
                    columns,
                    areas: 1.0,
                })
            }
            Value::Array(values) => Some(ReferenceShape {
                rows: values.len() as f64,
                columns: 1.0,
                areas: 1.0,
            }),
            Value::Matrix(rows) => Some(ReferenceShape {
                rows: rows.len() as f64,
                columns: rows.first().map(|row| row.len()).unwrap_or_default() as f64,
                areas: 1.0,
            }),
            _ => None,
        };
        if result.is_none() && args.get(choice.index).is_some() {
            self.record_semantic_violation(binding.projection_diagnostic(
                "reference-coercion",
                choice.index,
                "reference shape",
            ));
        }
        result
    }
}

fn parse_reference_cell_text(text: &str) -> Option<CellRef> {
    parse_cell_addr(text).or_else(|| parse_range_addr(text).map(|range| range.start))
}
