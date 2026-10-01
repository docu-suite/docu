use docu_core::excel::{
    CellRef, DefinedNameValue, RangeRef, Value, column_to_index, format_cell_ref, parse_number_like,
};

use crate::parser::{Expr, ExprKind};

use super::coercion;
use super::display_utils::{format_number, unwrap_str_literal, wrap_str_literal};
use super::reference_utils::{expand_range, format_relative_cell_ref};
use super::result_utils::partial_text_result;
use super::types::{DiagnosticFlag, EvalResult, EvalStatus, ForLoopState, LoopFrame};
use super::{Interpreter, binder};

impl Interpreter {
    pub(super) fn for_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 3 {
            return partial_text_result(original_text);
        }
        let variable = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            0,
            interactive,
        );
        let label = unwrap_str_literal(&variable.value.display_text()).to_ascii_lowercase();
        let Some(start_number) =
            self.eval_bound_finite_number_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(end_number) =
            self.eval_bound_finite_number_arg(current, args, binding, 2, interactive)
        else {
            return partial_text_result(original_text);
        };
        let step_number = if args.len() >= 4 {
            let Some(step_number) =
                self.eval_bound_finite_number_arg(current, args, binding, 3, interactive)
            else {
                return partial_text_result(original_text);
            };
            step_number
        } else {
            1.0
        };
        if variable.status != EvalStatus::FullEvaluation {
            return partial_text_result(original_text);
        }
        if label.is_empty() || step_number == 0.0 {
            return partial_text_result(original_text);
        }

        let text = if args.len() >= 4 {
            format!(
                "FOR({},{},{},{})",
                wrap_str_literal(&label, false),
                format_number(start_number),
                format_number(end_number),
                format_number(step_number)
            )
        } else {
            format!(
                "FOR({},{},{})",
                wrap_str_literal(&label, false),
                format_number(start_number),
                format_number(end_number)
            )
        };
        let active = for_loop_value_in_range(start_number, end_number, step_number);
        if !active {
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), text)
                .with_next(self.next_cell_after_loop_end(current))
                .without_fallthrough();
        }

        self.workbook.insert_defined_name(
            label.clone(),
            DefinedNameValue::Value(Value::Number(start_number)),
        );
        let body = self
            .get_formula_cell(
                current.sheet.as_deref().unwrap_or_default(),
                &current.col,
                current.row + 1,
            )
            .unwrap_or_else(|| current.clone());
        self.while_stack.push(LoopFrame {
            start_point: body,
            active: true,
            iterator_cells: None,
            iterator_index: 0,
            variable_name: Some(label),
            numeric_loop: Some(ForLoopState {
                end: end_number,
                step: step_number,
            }),
            condition_expr: None,
            progress_signature: None,
        });
        self.indent_level += 1;
        EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), text)
    }

    pub(super) fn forcell_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 2 {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                original_text,
            );
        }
        let variable_value = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            0,
            interactive,
        );
        if variable_value.status != EvalStatus::FullEvaluation {
            return partial_text_result(original_text);
        }
        let variable =
            unwrap_str_literal(&variable_value.value.display_text()).to_ascii_lowercase();
        let range_choice =
            binding.nth_argument_with_mode_or_default(binder::ArgumentMode::Range, 0, 1);
        self.record_bound_argument_choice(range_choice.diagnostic, args, range_choice.index);
        let Some(cells) =
            self.forcell_range_cells(current, args, binding, range_choice.index, interactive)
        else {
            return partial_text_result(original_text);
        };

        let mut frame = LoopFrame {
            start_point: current.clone(),
            active: true,
            iterator_cells: Some(cells),
            iterator_index: 0,
            variable_name: Some(variable.clone()),
            numeric_loop: None,
            condition_expr: None,
            progress_signature: None,
        };
        if let Some(cell_ref) = frame
            .iterator_cells
            .as_ref()
            .and_then(|cells| cells.first())
            .cloned()
        {
            self.workbook
                .insert_defined_name(variable, DefinedNameValue::Cell(cell_ref));
            frame.iterator_index = 1;
        } else {
            frame.active = false;
        }
        if !frame.active {
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(0.0),
                original_text,
            )
            .with_next(self.next_cell_after_loop_end(current))
            .without_fallthrough();
        }
        self.while_stack.push(frame);
        self.indent_level += 1;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(0.0),
            original_text,
        )
    }

    fn forcell_range_cells(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> Option<Vec<CellRef>> {
        if let Some(Expr {
            kind:
                ExprKind::Range {
                    start,
                    end,
                    selected: _,
                },
            ..
        }) = args.get(index)
            && let (Some(start), Some(mut end)) = (start.resolve(current), end.resolve(current))
        {
            if end.sheet.is_none() {
                end.sheet = start.sheet.clone();
            }
            return Some(expand_range(&start, &end));
        }
        if let Some(arg) = args.get(index)
            && forcell_relaxed_a1_range_arg(current, &arg.text).is_some()
        {
            return Some(Vec::new());
        }
        let evaluated = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::Range,
            index,
            interactive,
        );
        if let (EvalStatus::FullEvaluation, Value::Range(range)) =
            (evaluated.status, evaluated.value)
        {
            return Some(expand_range(
                &range.start,
                &CellRef {
                    sheet: range.end.sheet.or_else(|| range.start.sheet.clone()),
                    ..range.end
                },
            ));
        }
        if args.get(index).is_some() {
            self.record_semantic_violation(binding.projection_diagnostic(
                "reference-coercion",
                index,
                "range",
            ));
        }
        None
    }

    pub(super) fn while_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let (condition, mut active) =
            self.eval_bound_control_condition_arg(current, args, binding, 0, interactive);
        let missing_reference = args
            .first()
            .and_then(|arg| self.condition_missing_reference(current, arg));
        if active {
            if let Some(cell_ref) = &missing_reference {
                self.anomaly(
                    &[DiagnosticFlag::LoopBreak],
                    format!(
                        "stopping WHILE loop at {} because condition references missing cell {}",
                        current, cell_ref
                    ),
                );
                active = false;
            }
        }
        let text = if condition.status == EvalStatus::FullEvaluation {
            if let Some(cell_ref) = missing_reference.as_ref() {
                format!(
                    "{original_text} -> [{}] [missing {}]",
                    condition.value.display_text(),
                    format_relative_cell_ref(current, cell_ref)
                )
            } else {
                format!("{original_text} -> [{}]", condition.value.display_text())
            }
        } else {
            original_text.to_string()
        };
        let Some(condition_expr) = args.first() else {
            self.while_stagnation.remove(&format_cell_ref(current));
            return EvalResult::new(condition.status, Value::Number(0.0), text)
                .with_next(self.next_cell_after_loop_end(current))
                .without_fallthrough();
        };
        let progress_signature = self.loop_condition_signature(current, condition_expr);
        if !active {
            self.while_stagnation.remove(&format_cell_ref(current));
            return EvalResult::new(condition.status, Value::Number(0.0), text)
                .with_next(self.next_cell_after_loop_end(current))
                .without_fallthrough();
        }
        self.while_stack.push(LoopFrame {
            start_point: current.clone(),
            active,
            iterator_cells: None,
            iterator_index: 0,
            variable_name: None,
            numeric_loop: None,
            condition_expr: Some(condition_expr.clone()),
            progress_signature,
        });
        self.indent_level += 1;
        EvalResult::new(condition.status, Value::Number(0.0), text)
    }

    pub(super) fn next_handler(&mut self) -> EvalResult {
        let mut next_cell = None;
        let mut keep_indent = false;
        if self.indent_level == self.while_stack.len() {
            if let Some(mut frame) = self.while_stack.pop() {
                if let Some(cells) = frame.iterator_cells.clone() {
                    if frame.iterator_index < cells.len() {
                        if let Some(variable) = &frame.variable_name {
                            self.workbook.insert_defined_name(
                                variable.clone(),
                                DefinedNameValue::Cell(cells[frame.iterator_index].clone()),
                            );
                        }
                        frame.iterator_index += 1;
                        next_cell = Some(frame.start_point.clone());
                        self.while_stack.push(frame);
                    }
                } else if let (Some(variable), Some(loop_state)) =
                    (frame.variable_name.clone(), frame.numeric_loop.clone())
                {
                    let current_value = self
                        .workbook
                        .defined_name(&variable)
                        .and_then(defined_name_number)
                        .unwrap_or(0.0);
                    let next_value = current_value + loop_state.step;
                    // Excel leaves a numeric FOR variable at the first value
                    // outside the loop range after the final NEXT.
                    self.workbook.insert_defined_name(
                        variable.clone(),
                        DefinedNameValue::Value(Value::Number(next_value)),
                    );
                    if for_loop_value_in_range(next_value, loop_state.end, loop_state.step) {
                        next_cell = Some(frame.start_point.clone());
                        self.while_stack.push(frame);
                        keep_indent = true;
                    }
                } else if frame.active {
                    if self.while_loop_made_progress(&frame) {
                        next_cell = Some(frame.start_point.clone());
                    } else {
                        self.anomaly(
                            &[DiagnosticFlag::LoopBreak],
                            format!("stopping stagnant WHILE loop at {}", frame.start_point),
                        );
                    }
                }
            }
            if !keep_indent {
                self.indent_level = self.indent_level.saturating_sub(1);
            }
            self.indent_current_line = true;
        }
        if next_cell.is_some() {
            EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), "NEXT")
                .with_next(next_cell)
        } else {
            EvalResult::new(EvalStatus::Ignored, Value::Number(0.0), "NEXT")
        }
    }
}

// special case: FOR.CELL loop ranges may be stored outside Excel's worksheet grid
// and must still be usable as iterator labels when BIFF/XLSB formulas preserve them.
// sha256: 0ff427596f6dd368c22a36acbe5add4f97ffe792f9c6a9ef2ab44dd4a25979ce
fn forcell_relaxed_a1_range_arg(current: &CellRef, text: &str) -> Option<RangeRef> {
    let (start_text, end_text) = text.trim().trim_matches('"').split_once(':')?;
    let start = forcell_relaxed_a1_cell(current, start_text)?;
    let mut end = forcell_relaxed_a1_cell(current, end_text)?;
    if end.sheet.is_none() {
        end.sheet = start.sheet.clone();
    }
    Some(RangeRef {
        start,
        end,
        selected: None,
    })
}

fn forcell_relaxed_a1_cell(current: &CellRef, text: &str) -> Option<CellRef> {
    let cleaned = text.trim().trim_matches('"');
    let (sheet, addr) = cleaned
        .rsplit_once('!')
        .map(|(sheet, addr)| (Some(strip_formula_sheet_quotes(sheet)), addr))
        .unwrap_or((current.sheet.clone(), cleaned));
    let compact = addr.replace('$', "");
    let split_at = compact
        .char_indices()
        .find_map(|(index, ch)| ch.is_ascii_digit().then_some(index))?;
    let (col, row) = compact.split_at(split_at);
    let col = col.to_ascii_uppercase();
    if col.is_empty() || column_to_index(&col).is_none() {
        return None;
    }
    let row = row.parse::<u32>().ok()?;
    (row > 0).then_some(CellRef::new(sheet, col, row))
}

fn strip_formula_sheet_quotes(sheet: &str) -> String {
    let sheet = sheet.trim();
    if sheet.starts_with('\'') && sheet.ends_with('\'') && sheet.len() >= 2 {
        sheet[1..sheet.len() - 1].replace("''", "'")
    } else {
        sheet.to_string()
    }
}

fn defined_name_number(value: &DefinedNameValue) -> Option<f64> {
    match value {
        DefinedNameValue::Value(value) => coercion::coerce_number(value),
        DefinedNameValue::Text(text) => parse_number_like(text),
        DefinedNameValue::Cell(_) => None,
    }
}

fn for_loop_value_in_range(value: f64, end: f64, step: f64) -> bool {
    if step > 0.0 {
        value <= end
    } else {
        value >= end
    }
}
