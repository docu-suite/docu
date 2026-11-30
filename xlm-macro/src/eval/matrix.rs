use std::cmp::Ordering;

use docu_core::excel::{CellRef, Value};

use super::result_utils::{excel_num_error, excel_value_error, number_result, partial_text_result};
use super::{EvalResult, EvalStatus, Interpreter, binder};
use crate::parser::Expr;

pub(super) fn numeric_matrix_result(matrix: Vec<Vec<f64>>) -> EvalResult {
    let values = matrix
        .into_iter()
        .map(|row| row.into_iter().map(Value::Number).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Matrix(values.clone()),
        Value::Matrix(values).display_text(),
    )
}

impl Interpreter {
    pub(super) fn mdeterm_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 1 {
            return partial_text_result(original_text);
        }
        let Some(matrix) =
            self.eval_bound_numeric_matrix_arg(current, args, binding, 0, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if !is_square_matrix(&matrix) {
            return excel_value_error();
        }
        number_result(matrix_determinant(&matrix))
    }

    pub(super) fn minverse_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 1 {
            return partial_text_result(original_text);
        }
        let Some(matrix) =
            self.eval_bound_numeric_matrix_arg(current, args, binding, 0, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        if !is_square_matrix(&matrix) {
            return excel_value_error();
        }
        let Some(inverse) = invert_matrix(&matrix) else {
            return excel_num_error();
        };
        numeric_matrix_result(inverse)
    }

    pub(super) fn mmult_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 2 {
            return partial_text_result(original_text);
        }
        let Some(left) =
            self.eval_bound_numeric_matrix_arg(current, args, binding, 0, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(right) =
            self.eval_bound_numeric_matrix_arg(current, args, binding, 1, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(product) = multiply_matrices(&left, &right) else {
            return excel_value_error();
        };
        numeric_matrix_result(product)
    }

    pub(super) fn transpose_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() != 1 {
            return partial_text_result(original_text);
        }
        let Some(matrix) =
            self.eval_bound_numeric_matrix_arg(current, args, binding, 0, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(transposed) = transpose_matrix(&matrix) else {
            return excel_value_error();
        };
        numeric_matrix_result(transposed)
    }

    // Excel documents FREQUENCY as returning one more vertical bucket than the
    // supplied bins array: each bin counts values <= that bin and > the prior
    // bin, followed by a final count above the last bin.
    // https://support.microsoft.com/en-us/office/frequency-function-44e3be2b-4da0-42cd-a3f7-fd9ea898fdb9
    pub(super) fn frequency_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let Some(data) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 0, 0, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(mut bins) =
            self.eval_bound_numeric_vector_arg(current, args, binding, 1, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        bins.sort_by(f64::total_cmp);

        let mut counts = vec![0.0; bins.len() + 1];
        for value in data {
            let bucket = bins
                .iter()
                .position(|bin| value <= *bin)
                .unwrap_or(bins.len());
            counts[bucket] += 1.0;
        }
        numeric_matrix_result(counts.into_iter().map(|count| vec![count]).collect())
    }
}

fn is_square_matrix(matrix: &[Vec<f64>]) -> bool {
    !matrix.is_empty() && matrix.iter().all(|row| row.len() == matrix.len())
}

fn matrix_determinant(matrix: &[Vec<f64>]) -> f64 {
    let n = matrix.len();
    let mut work = matrix.to_vec();
    let mut sign = 1.0;
    let mut det = 1.0;
    for pivot_index in 0..n {
        let Some(pivot_row) = (pivot_index..n).max_by(|left, right| {
            work[*left][pivot_index]
                .abs()
                .partial_cmp(&work[*right][pivot_index].abs())
                .unwrap_or(Ordering::Equal)
        }) else {
            return 0.0;
        };
        if work[pivot_row][pivot_index].abs() <= f64::EPSILON {
            return 0.0;
        }
        if pivot_row != pivot_index {
            work.swap(pivot_row, pivot_index);
            sign = -sign;
        }
        let pivot = work[pivot_index][pivot_index];
        det *= pivot;
        for row in pivot_index + 1..n {
            let factor = work[row][pivot_index] / pivot;
            for col in pivot_index + 1..n {
                work[row][col] -= factor * work[pivot_index][col];
            }
        }
    }
    det * sign
}

fn invert_matrix(matrix: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = matrix.len();
    let mut work = vec![vec![0.0; n * 2]; n];
    for row in 0..n {
        for col in 0..n {
            work[row][col] = matrix[row][col];
        }
        work[row][n + row] = 1.0;
    }
    for pivot_index in 0..n {
        let pivot_row = (pivot_index..n).max_by(|left, right| {
            work[*left][pivot_index]
                .abs()
                .partial_cmp(&work[*right][pivot_index].abs())
                .unwrap_or(Ordering::Equal)
        })?;
        if work[pivot_row][pivot_index].abs() <= f64::EPSILON {
            return None;
        }
        if pivot_row != pivot_index {
            work.swap(pivot_row, pivot_index);
        }
        let pivot = work[pivot_index][pivot_index];
        for col in 0..n * 2 {
            work[pivot_index][col] /= pivot;
        }
        for row in 0..n {
            if row == pivot_index {
                continue;
            }
            let factor = work[row][pivot_index];
            for col in 0..n * 2 {
                work[row][col] -= factor * work[pivot_index][col];
            }
        }
    }
    Some(
        work.into_iter()
            .map(|row| row.into_iter().skip(n).collect())
            .collect(),
    )
}

fn multiply_matrices(left: &[Vec<f64>], right: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let left_cols = left.first()?.len();
    let right_cols = right.first()?.len();
    if left_cols == 0
        || right_cols == 0
        || left.iter().any(|row| row.len() != left_cols)
        || right.iter().any(|row| row.len() != right_cols)
        || left_cols != right.len()
    {
        return None;
    }
    let mut output = vec![vec![0.0; right_cols]; left.len()];
    for row in 0..left.len() {
        for col in 0..right_cols {
            output[row][col] = (0..left_cols)
                .map(|index| left[row][index] * right[index][col])
                .sum();
        }
    }
    Some(output)
}

fn transpose_matrix(matrix: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let cols = matrix.first()?.len();
    if cols == 0 || matrix.iter().any(|row| row.len() != cols) {
        return None;
    }
    let mut output = vec![vec![0.0; matrix.len()]; cols];
    for row in 0..matrix.len() {
        for col in 0..cols {
            output[col][row] = matrix[row][col];
        }
    }
    Some(output)
}
