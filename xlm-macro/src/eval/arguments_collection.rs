use docu_core::excel::{CellRef, RangeRef, Value, column_to_index, index_to_column};

use crate::parser::{Expr, ParsedCellRef};

use super::reference_utils::expand_range;
use super::{EvalStatus, Interpreter, binder, coercion};

impl Interpreter {
    pub(super) fn eval_bound_numeric_vector_args(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        start_index: usize,
        interactive: bool,
    ) -> Option<Vec<f64>> {
        let mut numbers = Vec::new();
        for index in start_index..args.len() {
            let value = self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::Range,
                index,
                interactive,
            );
            if value.status != EvalStatus::FullEvaluation {
                return None;
            }
            numbers.extend(self.numeric_vector_from_value(current, value.value, interactive)?);
        }
        Some(numbers)
    }

    pub(super) fn eval_bound_numeric_a_args(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        start_index: usize,
        interactive: bool,
    ) -> Option<Vec<f64>> {
        let mut numbers = Vec::new();
        for index in start_index..args.len() {
            let value = self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::Range,
                index,
                interactive,
            );
            if value.status != EvalStatus::FullEvaluation {
                return None;
            }
            numbers.extend(self.numeric_a_vector_from_value(current, value.value, interactive)?);
        }
        Some(numbers)
    }

    pub(super) fn numeric_vector_from_value(
        &mut self,
        current: &CellRef,
        value: Value,
        interactive: bool,
    ) -> Option<Vec<f64>> {
        // Numeric worksheet/statistical functions project references by
        // collecting numeric cells and ignoring blanks/text inside the range;
        // direct scalar arguments still have to coerce as numbers.
        match value {
            Value::Array(values) => values.iter().map(coercion::coerce_finite_number).collect(),
            Value::Matrix(rows) => rows
                .iter()
                .flatten()
                .map(coercion::coerce_finite_number)
                .collect(),
            Value::Range(range) => Some(
                expand_range(&range.start, &range.end)
                    .into_iter()
                    .filter_map(|cell_ref| {
                        let value =
                            self.evaluate_cell(current, &ParsedCellRef::A1(cell_ref), interactive);
                        (value.status == EvalStatus::FullEvaluation)
                            .then(|| coercion::coerce_finite_number(&value.value))
                            .flatten()
                    })
                    .collect(),
            ),
            value => coercion::coerce_finite_number(&value).map(|number| vec![number]),
        }
    }

    pub(super) fn eval_bound_numeric_vector_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        ordinal: usize,
        default_index: usize,
        interactive: bool,
    ) -> Option<Vec<f64>> {
        let choice = binding.nth_argument_with_mode_or_default(
            binder::ArgumentMode::Range,
            ordinal,
            default_index,
        );
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        let evaluated = self.eval_arg(current, args, choice.index, interactive);
        (evaluated.status == EvalStatus::FullEvaluation)
            .then(|| self.numeric_vector_from_value(current, evaluated.value, interactive))
            .flatten()
            .or_else(|| {
                if args.get(choice.index).is_some() {
                    self.record_semantic_violation(binding.projection_diagnostic(
                        "type-coercion",
                        choice.index,
                        "numeric vector",
                    ));
                }
                None
            })
    }

    pub(super) fn eval_range_matrix_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        index: usize,
        interactive: bool,
    ) -> Option<Vec<Vec<Value>>> {
        let evaluated = self.eval_arg(current, args, index, interactive);
        if evaluated.status != EvalStatus::FullEvaluation {
            return None;
        }
        let Value::Range(range) = evaluated.value else {
            return None;
        };
        self.range_matrix(current, &range, interactive)
    }

    pub(super) fn eval_bound_range_matrix_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        ordinal: usize,
        default_index: usize,
        interactive: bool,
    ) -> Option<Vec<Vec<Value>>> {
        let choice = binding.nth_argument_with_mode_or_default(
            binder::ArgumentMode::Range,
            ordinal,
            default_index,
        );
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        let result = self.eval_range_matrix_arg(current, args, choice.index, interactive);
        if result.is_none() && args.get(choice.index).is_some() {
            self.record_semantic_violation(binding.projection_diagnostic(
                "reference-coercion",
                choice.index,
                "range",
            ));
        }
        result
    }

    pub(super) fn eval_numeric_matrix_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        index: usize,
        interactive: bool,
    ) -> Option<Vec<Vec<f64>>> {
        let evaluated = self.eval_arg(current, args, index, interactive);
        if evaluated.status != EvalStatus::FullEvaluation {
            return None;
        }
        let values = match evaluated.value {
            Value::Range(range) => self.range_matrix(current, &range, interactive)?,
            Value::Matrix(rows) => rows,
            _ => return None,
        };
        values
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|value| coercion::coerce_finite_number(&value))
                    .collect()
            })
            .collect()
    }

    pub(super) fn eval_bound_numeric_matrix_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        ordinal: usize,
        default_index: usize,
        interactive: bool,
    ) -> Option<Vec<Vec<f64>>> {
        let choice = binding.nth_argument_with_mode_or_default(
            binder::ArgumentMode::Range,
            ordinal,
            default_index,
        );
        self.record_bound_argument_choice(choice.diagnostic, args, choice.index);
        let result = self.eval_numeric_matrix_arg(current, args, choice.index, interactive);
        if result.is_none() && args.get(choice.index).is_some() {
            self.record_semantic_violation(binding.projection_diagnostic(
                "type-coercion",
                choice.index,
                "numeric matrix",
            ));
        }
        result
    }

    pub(super) fn range_matrix(
        &mut self,
        current: &CellRef,
        range: &RangeRef,
        interactive: bool,
    ) -> Option<Vec<Vec<Value>>> {
        let start_col = column_to_index(&range.start.col)?;
        let end_col = column_to_index(&range.end.col)?;
        let min_col = start_col.min(end_col);
        let max_col = start_col.max(end_col);
        let min_row = range.start.row.min(range.end.row);
        let max_row = range.start.row.max(range.end.row);
        let sheet = range
            .start
            .sheet
            .clone()
            .or_else(|| range.end.sheet.clone());

        let mut rows = Vec::new();
        for row in min_row..=max_row {
            let mut values = Vec::new();
            for col in min_col..=max_col {
                let col_name = index_to_column(col)?;
                let cell_ref = CellRef::new(sheet.clone(), col_name, row);
                let value = self.evaluate_cell(current, &ParsedCellRef::A1(cell_ref), interactive);
                if value.status != EvalStatus::FullEvaluation {
                    return None;
                }
                values.push(value.value);
            }
            rows.push(values);
        }
        Some(rows)
    }

    pub(super) fn numeric_a_vector_from_value(
        &mut self,
        current: &CellRef,
        value: Value,
        interactive: bool,
    ) -> Option<Vec<f64>> {
        match value {
            Value::Array(values) => {
                let mut numbers = Vec::new();
                for value in values {
                    if let Some(number) = coercion::coerce_a_aggregate_number(&value, false)? {
                        numbers.push(number);
                    }
                }
                Some(numbers)
            }
            Value::Range(range) => {
                let mut numbers = Vec::new();
                for cell_ref in expand_range(&range.start, &range.end) {
                    let value =
                        self.evaluate_cell(current, &ParsedCellRef::A1(cell_ref), interactive);
                    if value.status != EvalStatus::FullEvaluation {
                        return None;
                    }
                    if let Some(number) = coercion::coerce_a_aggregate_number(&value.value, true)? {
                        numbers.push(number);
                    }
                }
                Some(numbers)
            }
            value => coercion::coerce_a_aggregate_number(&value, false)
                .map(|value| value.into_iter().collect()),
        }
    }

    pub(super) fn eval_bound_subtotal_values(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        start_index: usize,
        interactive: bool,
    ) -> Option<Vec<Value>> {
        let mut values = Vec::new();
        for index in start_index..args.len() {
            let evaluated = self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::Range,
                index,
                interactive,
            );
            if evaluated.status != EvalStatus::FullEvaluation {
                return None;
            }
            match evaluated.value {
                Value::Array(items) => values.extend(items),
                Value::Range(range) => {
                    for cell_ref in expand_range(&range.start, &range.end) {
                        let value =
                            self.evaluate_cell(current, &ParsedCellRef::A1(cell_ref), interactive);
                        if value.status != EvalStatus::FullEvaluation {
                            return None;
                        }
                        values.push(value.value);
                    }
                }
                value => values.push(value),
            }
        }
        Some(values)
    }
}
