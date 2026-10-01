use std::collections::HashSet;

use docu_core::excel::{CellRef, column_to_index, parse_cell_addr};

use crate::parser::{ExprKind, parse_formula};

use super::Interpreter;
use super::expr_utils::function_name_literal;
use super::name_utils::runtime_defined_name_key;

impl Interpreter {
    pub(super) fn resolve_macro_entry_target(&self, target: &str) -> Option<String> {
        if parse_cell_addr(target).is_some() {
            return Some(target.to_string());
        }

        let mut current = target.to_string();
        let mut seen = HashSet::new();
        for _ in 0..16 {
            let key = runtime_defined_name_key(&current);
            if !seen.insert(key.clone()) {
                return None;
            }
            let value = self.workbook.defined_name(&key)?;
            let text = value.display_text();
            if parse_cell_addr(&text).is_some() {
                return Some(text);
            }
            // Excel allows a defined name to point at another defined name.
            // Resolve bounded aliases before entry selection so auto_open can
            // target a helper name declared later in the BIFF Lbl table.
            // sha256: fc9349e657a2719f1c2dcc568c6e186aa1642ecd10a588f3dd8873bde5cc3e22
            current = text;
        }
        None
    }

    pub(super) fn get_formula_cell(
        &self,
        sheet_name: &str,
        col: &str,
        row: u32,
    ) -> Option<CellRef> {
        let sheet = self.workbook.macro_sheet(sheet_name)?;
        for current_row in row..row.saturating_add(10_000) {
            let addr = format!("{}{}", col.to_ascii_uppercase(), current_row);
            if sheet
                .cells
                .get(&addr)
                .and_then(|cell| cell.formula.as_ref())
                .is_some()
            {
                return Some(CellRef::new(Some(sheet_name.to_string()), col, current_row));
            }
        }
        None
    }

    pub(super) fn formula_cell_function_name(&self, cell_ref: &CellRef) -> Option<String> {
        let formula = self.workbook.cell(cell_ref)?.formula.as_ref()?;
        let expr = parse_formula(formula).ok()?;
        let ExprKind::FunctionCall { name, .. } = &expr.kind else {
            return None;
        };
        function_name_literal(name).map(|name| name.to_ascii_uppercase())
    }

    pub(super) fn next_cell_after_loop_end(&self, current: &CellRef) -> Option<CellRef> {
        let sheet_name = current.sheet.as_deref().unwrap_or_default();
        let mut row = current.row + 1;
        let mut depth = 0usize;
        // XLM loop bodies are skipped when WHILE starts false or FOR.CELL has no
        // first iterator cell; execution resumes after the matching NEXT.
        while let Some(cell_ref) = self.get_formula_cell(sheet_name, &current.col, row) {
            if let Some(function) = self.formula_cell_function_name(&cell_ref) {
                match function.as_str() {
                    "WHILE" | "FOR" | "FOR.CELL" => depth += 1,
                    "NEXT" if depth == 0 => {
                        return self.get_formula_cell(sheet_name, &current.col, cell_ref.row + 1);
                    }
                    "NEXT" => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
            row = cell_ref.row + 1;
        }
        None
    }

    pub(super) fn next_cell_for_false_if(&self, current: &CellRef) -> Option<CellRef> {
        let sheet_name = current.sheet.as_deref().unwrap_or_default();
        let mut row = current.row + 1;
        let mut depth = 0usize;
        while let Some(cell_ref) = self.get_formula_cell(sheet_name, &current.col, row) {
            if let Some(function) = self.formula_cell_function_name(&cell_ref) {
                match function.as_str() {
                    "IF" => depth += 1,
                    "ELSE.IF" if depth == 0 => return Some(cell_ref),
                    "ELSE" if depth == 0 => {
                        return self.get_formula_cell(sheet_name, &cell_ref.col, cell_ref.row + 1);
                    }
                    "END.IF" if depth == 0 => {
                        return self.get_formula_cell(sheet_name, &cell_ref.col, cell_ref.row + 1);
                    }
                    "END.IF" => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
            row = cell_ref.row + 1;
        }
        None
    }

    pub(super) fn next_cell_after_if_end(&self, current: &CellRef) -> Option<CellRef> {
        let sheet_name = current.sheet.as_deref().unwrap_or_default();
        let mut row = current.row + 1;
        let mut depth = 0usize;
        while let Some(cell_ref) = self.get_formula_cell(sheet_name, &current.col, row) {
            if let Some(function) = self.formula_cell_function_name(&cell_ref) {
                match function.as_str() {
                    "IF" => depth += 1,
                    "END.IF" if depth == 0 => {
                        return self.get_formula_cell(sheet_name, &cell_ref.col, cell_ref.row + 1);
                    }
                    "END.IF" => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
            row = cell_ref.row + 1;
        }
        None
    }

    pub(super) fn if_parent_depth_before(&self, current: &CellRef) -> usize {
        let sheet_name = current.sheet.as_deref().unwrap_or_default();
        let mut row = 1;
        let mut depth = 0usize;
        while let Some(cell_ref) = self.get_formula_cell(sheet_name, &current.col, row) {
            if cell_ref.row >= current.row {
                break;
            }
            if let Some(function) = self.formula_cell_function_name(&cell_ref) {
                match function.as_str() {
                    "IF" => depth += 1,
                    "END.IF" => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
            row = cell_ref.row + 1;
        }
        depth.saturating_sub(1)
    }

    pub(super) fn defined_name_prefix(&self, prefix: &str) -> Vec<(String, String)> {
        self.workbook
            .defined_names()
            .filter(|(name, _)| name.starts_with(prefix))
            .map(|(name, value)| (name.to_string(), value.display_text()))
            .collect()
    }

    pub(super) fn defined_name_formula_targets(&self) -> Vec<(String, String)> {
        let mut targets = self
            .workbook
            .defined_names()
            .filter(|(name, _)| !name.starts_with('_') && !name.starts_with("print_"))
            .filter_map(|(name, value)| {
                let target = value.display_text();
                let cell_ref = parse_cell_addr(&target)?;
                let sheet_name = cell_ref.sheet.as_ref()?;
                self.get_formula_cell(sheet_name, &cell_ref.col, cell_ref.row)?;
                if self.macro_cell_declares_arguments(&cell_ref) {
                    // XLM names whose target starts with ARGUMENT declare callable
                    // macro-function helpers. They are not workbook entry points
                    // when auto_open/auto_close is absent.
                    // sha256: 52d4dd633bc5e7ccf1f15922352099cb942ae62b14997b5f040641285adcc765
                    // sha256: cab2347dd605b54ad6b2c913e6251eb0b795718dd7b8bc5d8ff0170572fb165c
                    return None;
                }
                Some((name.to_string(), target))
            })
            .collect::<Vec<_>>();
        if targets.len() > 8 {
            targets.clear();
        }
        targets
    }

    pub(super) fn first_macrosheet_formula_targets(&self) -> Vec<(String, String)> {
        self.workbook
            .macro_sheets()
            .filter_map(|sheet| {
                sheet
                    .cells
                    .values()
                    .filter(|cell| cell.formula.is_some())
                    .min_by_key(|cell| {
                        (cell.row, column_to_index(&cell.column).unwrap_or(u32::MAX))
                    })
                    .map(|cell| {
                        (
                            format!("{}!{}", sheet.name, cell.local_addr()),
                            CellRef::new(Some(sheet.name.clone()), cell.column.clone(), cell.row)
                                .to_string(),
                        )
                    })
            })
            .collect()
    }
}
