use docu_core::excel::{CellRef, DefinedNameValue, format_cell_ref};

use crate::parser::{Expr, ExprKind};

use super::types::LoopFrame;
use super::{Interpreter, MAX_STAGNANT_WHILE_ITERATIONS};

impl Interpreter {
    pub(super) fn while_loop_made_progress(&mut self, frame: &LoopFrame) -> bool {
        let Some(condition_expr) = frame.condition_expr.as_ref() else {
            return true;
        };
        let loop_key = format_cell_ref(&frame.start_point);
        let current_signature = self.loop_condition_signature(&frame.start_point, condition_expr);
        let stagnant_iterations = self.while_stagnation.entry(loop_key).or_default();
        if frame.progress_signature != current_signature {
            *stagnant_iterations = 0;
            return true;
        }

        *stagnant_iterations += 1;
        *stagnant_iterations <= MAX_STAGNANT_WHILE_ITERATIONS
    }

    pub(super) fn loop_condition_signature(
        &self,
        current: &CellRef,
        expr: &Expr,
    ) -> Option<String> {
        let mut parts = Vec::new();
        self.collect_condition_signature_parts(current, expr, &mut parts);
        if parts.is_empty() {
            return None;
        }
        parts.sort();
        parts.dedup();
        Some(parts.join("|"))
    }

    fn collect_condition_signature_parts(
        &self,
        current: &CellRef,
        expr: &Expr,
        parts: &mut Vec<String>,
    ) {
        match &expr.kind {
            ExprKind::Name(name) | ExprKind::DefinedName { name, .. } => {
                let key = name.to_ascii_lowercase();
                let signature = match self.workbook.defined_name(&key) {
                    Some(value) => self.defined_name_signature(value),
                    None => "missing".to_string(),
                };
                parts.push(format!("name:{key}={signature}"));
            }
            ExprKind::Cell(parsed) => {
                if let Some(cell_ref) = parsed.resolve(current) {
                    parts.push(self.cell_signature(&cell_ref));
                }
            }
            ExprKind::Range {
                start,
                end,
                selected,
            } => {
                if let Some(start) = start.resolve(current) {
                    parts.push(self.cell_signature(&start));
                }
                if let Some(end) = end.resolve(current) {
                    parts.push(self.cell_signature(&end));
                }
                if let Some(selected) = selected.as_ref().and_then(|cell| cell.resolve(current)) {
                    parts.push(self.cell_signature(&selected));
                }
            }
            ExprKind::Array(values) => {
                for value in values {
                    self.collect_condition_signature_parts(current, value, parts);
                }
            }
            ExprKind::Group(inner) => self.collect_condition_signature_parts(current, inner, parts),
            ExprKind::Unary { expr, .. } => {
                self.collect_condition_signature_parts(current, expr, parts);
            }
            ExprKind::Binary { left, right, .. } => {
                self.collect_condition_signature_parts(current, left, parts);
                self.collect_condition_signature_parts(current, right, parts);
            }
            ExprKind::FunctionCall { name, args } => {
                // special case: loop-progress detection must include simulated
                // file sizes when WHILE(FSIZE(...)) advances through FWRITE.
                // sha256: d727163d625801916093ef36fe820961ed4afe5df16b2b4a2ee1f845eeb2a30a
                if name.text.eq_ignore_ascii_case("FSIZE") {
                    parts.push(format!("files:{}", self.file_state_signature()));
                }
                // special case: loop-progress detection must include moving active selection in ACTIVE.CELL conditions.
                // sha256: cf501b08f49205fb2ccecf801c87e13deecb2dd80be8729357a496ff74b5adbe
                if name.text.eq_ignore_ascii_case("ACTIVE.CELL") {
                    let active = self.active_cell.as_ref().unwrap_or(current);
                    parts.push(format!(
                        "active:{}={}",
                        format_cell_ref(active),
                        self.cell_signature(active)
                    ));
                }
                for arg in args {
                    self.collect_condition_signature_parts(current, arg, parts);
                }
            }
            ExprKind::Empty
            | ExprKind::Number(_)
            | ExprKind::Text(_)
            | ExprKind::Bool(_)
            | ExprKind::Error(_) => {}
        }
    }

    pub(super) fn condition_missing_reference(
        &self,
        current: &CellRef,
        expr: &Expr,
    ) -> Option<CellRef> {
        match &expr.kind {
            ExprKind::Name(_) | ExprKind::DefinedName { .. } | ExprKind::Cell(_) => {
                let cell_ref = self.reference_from_expr(current, expr)?;
                self.workbook.cell(&cell_ref).is_none().then_some(cell_ref)
            }
            ExprKind::Range {
                start,
                end,
                selected,
            } => [start.resolve(current), end.resolve(current)]
                .into_iter()
                .chain([selected.as_ref().and_then(|cell| cell.resolve(current))])
                .flatten()
                .find(|cell_ref| self.workbook.cell(cell_ref).is_none()),
            ExprKind::Array(values) => values
                .iter()
                .find_map(|value| self.condition_missing_reference(current, value)),
            ExprKind::Group(inner) => self.condition_missing_reference(current, inner),
            ExprKind::Unary { expr, .. } => self.condition_missing_reference(current, expr),
            ExprKind::Binary { left, right, .. } => self
                .condition_missing_reference(current, left)
                .or_else(|| self.condition_missing_reference(current, right)),
            ExprKind::FunctionCall { args, .. } => args
                .iter()
                .find_map(|arg| self.condition_missing_reference(current, arg)),
            ExprKind::Empty
            | ExprKind::Number(_)
            | ExprKind::Text(_)
            | ExprKind::Bool(_)
            | ExprKind::Error(_) => None,
        }
    }

    fn defined_name_signature(&self, value: &DefinedNameValue) -> String {
        match value {
            DefinedNameValue::Text(text) => format!("text:{text}"),
            DefinedNameValue::Cell(cell_ref) => format!("cell:{}", self.cell_signature(cell_ref)),
            DefinedNameValue::Value(value) => format!("value:{}", value.display_text()),
        }
    }

    fn cell_signature(&self, cell_ref: &CellRef) -> String {
        match self.workbook.cell(cell_ref) {
            Some(cell) => format!(
                "cell:{}:value={:?}:formula={:?}",
                format_cell_ref(cell_ref),
                cell.value,
                cell.formula
            ),
            None => format!("cell:{}:missing", format_cell_ref(cell_ref)),
        }
    }

    fn file_state_signature(&self) -> String {
        self.files
            .iter()
            .map(|(name, file)| {
                format!(
                    "{name}:{}:{}:{}",
                    file.content_len(),
                    file.position(),
                    file.content_known()
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    }
}
