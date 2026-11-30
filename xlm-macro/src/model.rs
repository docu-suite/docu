use std::collections::{BTreeMap, BTreeSet};

use docu_core::excel::{
    Cell, CellRef, DefinedNameValue, FormulaSourcePart, Sheet, SheetType, parse_cell_addr,
};
use serde::{Deserialize, Serialize};

use crate::eval::unwrap_str_literal;
use crate::parser::parse_formula;

pub(crate) type MacroSheetSnapshot = BTreeMap<String, Sheet>;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Workbook {
    name: String,
    #[serde(skip)]
    applied_password: Option<String>,
    macrosheets: BTreeMap<String, Sheet>,
    worksheets: BTreeMap<String, Sheet>,
    defined_names: BTreeMap<String, DefinedNameValue>,
    external_function_names: BTreeSet<String>,
}

impl Workbook {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn sheet(&self, name: &str) -> Option<&Sheet> {
        self.macrosheets
            .get(name)
            .or_else(|| self.worksheets.get(name))
    }

    pub(crate) fn macro_sheet(&self, name: &str) -> Option<&Sheet> {
        self.macrosheets.get(name)
    }

    pub(crate) fn sheet_mut(&mut self, name: &str) -> Option<&mut Sheet> {
        if self.macrosheets.contains_key(name) {
            self.macrosheets.get_mut(name)
        } else {
            self.worksheets.get_mut(name)
        }
    }

    pub(crate) fn insert_sheet(&mut self, sheet: Sheet) {
        match &sheet.sheet_type {
            SheetType::Macro => {
                self.macrosheets.insert(sheet.name.clone(), sheet);
            }
            SheetType::Worksheet => {
                self.worksheets.insert(sheet.name.clone(), sheet);
            }
            SheetType::Unknown(_) => {}
        }
    }

    pub fn macro_sheets(&self) -> impl Iterator<Item = &Sheet> {
        self.macrosheets.values()
    }

    pub fn worksheet_sheets(&self) -> impl Iterator<Item = &Sheet> {
        self.worksheets.values()
    }

    pub fn sheets(&self) -> impl Iterator<Item = &Sheet> {
        self.macrosheets.values().chain(self.worksheets.values())
    }

    pub(crate) fn sheet_names(&self) -> impl Iterator<Item = &str> {
        self.macrosheets
            .keys()
            .chain(self.worksheets.keys())
            .map(String::as_str)
    }

    pub(crate) fn macro_sheet_snapshot(&self) -> MacroSheetSnapshot {
        self.macrosheets.clone()
    }

    pub(crate) fn restore_macro_sheet_snapshot(&mut self, snapshot: MacroSheetSnapshot) {
        self.macrosheets = snapshot;
    }

    pub fn macro_sheet_count(&self) -> usize {
        self.macrosheets.len()
    }

    pub fn worksheet_count(&self) -> usize {
        self.worksheets.len()
    }

    pub fn defined_name_count(&self) -> usize {
        self.defined_names.len()
    }

    pub fn defined_names(&self) -> impl Iterator<Item = (&str, &DefinedNameValue)> {
        self.defined_names
            .iter()
            .map(|(name, value)| (name.as_str(), value))
    }

    pub fn defined_name(&self, name: &str) -> Option<&DefinedNameValue> {
        self.defined_names.get(name)
    }

    pub fn has_defined_name(&self, name: &str) -> bool {
        self.defined_names.contains_key(name)
    }

    pub(crate) fn set_defined_names<I>(&mut self, names: I)
    where
        I: IntoIterator<Item = (String, DefinedNameValue)>,
    {
        self.defined_names = names.into_iter().collect();
    }

    pub(crate) fn insert_defined_name(
        &mut self,
        name: String,
        value: DefinedNameValue,
    ) -> Option<DefinedNameValue> {
        self.defined_names.insert(name, value)
    }

    pub(crate) fn insert_defined_name_if_absent<F>(&mut self, name: String, value: F)
    where
        F: FnOnce() -> DefinedNameValue,
    {
        self.defined_names.entry(name).or_insert_with(value);
    }

    pub(crate) fn remove_defined_name(&mut self, name: &str) -> Option<DefinedNameValue> {
        self.defined_names.remove(name)
    }

    pub fn cell(&self, cell_ref: &CellRef) -> Option<&Cell> {
        let sheet = cell_ref.sheet.as_ref()?;
        self.sheet(sheet)?.cells.get(&cell_ref.local_addr())
    }

    pub(crate) fn cell_mut(&mut self, cell_ref: &CellRef) -> Option<&mut Cell> {
        let sheet = cell_ref.sheet.as_ref()?;
        self.sheet_mut(sheet)?.cells.get_mut(&cell_ref.local_addr())
    }

    pub fn applied_password(&self) -> Option<&str> {
        self.applied_password.as_deref()
    }

    pub(crate) fn set_applied_password(&mut self, password: Option<String>) {
        self.applied_password = password;
    }

    pub(crate) fn set_applied_password_if_absent(&mut self, password: String) {
        self.applied_password.get_or_insert(password);
    }

    pub fn external_function_name_count(&self) -> usize {
        self.external_function_names.len()
    }

    pub fn external_function_names(&self) -> impl Iterator<Item = &str> {
        self.external_function_names.iter().map(String::as_str)
    }

    pub fn has_external_function_name(&self, name: &str) -> bool {
        self.external_function_names.contains(name)
    }

    pub(crate) fn set_external_function_names<I>(&mut self, names: I)
    where
        I: IntoIterator<Item = String>,
    {
        self.external_function_names = names.into_iter().collect();
    }

    #[cfg(test)]
    pub(crate) fn insert_external_function_name(&mut self, name: String) {
        self.external_function_names.insert(name);
    }

    pub fn set_cell_value(&mut self, cell_ref: &CellRef, text: String, set_value_only: bool) {
        self.set_cell_value_with_formula_source_parts(cell_ref, text, set_value_only, None);
    }

    pub(crate) fn set_cell_value_with_formula_source_parts(
        &mut self,
        cell_ref: &CellRef,
        text: String,
        set_value_only: bool,
        formula_source_parts: Option<Vec<FormulaSourcePart>>,
    ) {
        let Some(sheet_name) = cell_ref.sheet.clone() else {
            return;
        };
        if !self.macrosheets.contains_key(&sheet_name) {
            self.macrosheets.insert(
                sheet_name.clone(),
                Sheet::new(sheet_name.clone(), SheetType::Macro),
            );
        }
        let sheet = self
            .macrosheets
            .get_mut(&sheet_name)
            .expect("sheet was inserted");
        let addr = cell_ref.local_addr();
        let cell = sheet
            .cells
            .entry(addr)
            .or_insert_with(|| Cell::new(sheet_name.clone(), cell_ref.col.clone(), cell_ref.row));
        let unwrapped = unwrap_str_literal(&text);
        let mut next_value = Some(unwrapped.clone());
        if !set_value_only {
            if unwrapped.starts_with('=') {
                if parse_formula(&unwrapped).is_ok() {
                    cell.formula = Some(unwrapped.clone());
                    next_value = None;
                } else {
                    log::warn!(
                        "anomaly: evaluation: storing invalid FORMULA text as a value fragment"
                    );
                    cell.formula = None;
                }
            } else if let Some(formula) = generated_function_formula(&unwrapped) {
                // special case: generated cells may contain bare function-call
                // text such as FORMULA(...); install parseable text as a
                // formula so later staged commands can execute.
                // sha256: d727163d625801916093ef36fe820961ed4afe5df16b2b4a2ee1f845eeb2a30a
                cell.formula = Some(formula);
                next_value = None;
            } else if let Some((label, value)) = split_xlm_name_assignment(&unwrapped) {
                cell.formula = Some(format!(
                    "=SET.NAME(\"{}\",{})",
                    label.replace('"', "\"\""),
                    value
                ));
            } else {
                cell.formula = None;
            }
        }
        cell.value = next_value;
        cell.formula_source_parts = formula_source_parts;
        cell.is_set = true;
    }
}

fn split_xlm_name_assignment(text: &str) -> Option<(&str, &str)> {
    let mut chars = text.char_indices().peekable();
    let mut in_string = false;
    while let Some((index, ch)) = chars.next() {
        if ch == '"' {
            if in_string && matches!(chars.peek(), Some((_, '"'))) {
                chars.next();
            } else {
                in_string = !in_string;
            }
            continue;
        }
        if ch == '=' && !in_string {
            let label = text[..index].trim();
            let value = text[index + 1..].trim();
            return is_xlm_name_assignment_label(label)
                .then_some(())
                .filter(|_| !value.is_empty())
                .map(|_| (label, value));
        }
    }
    None
}

fn generated_function_formula(text: &str) -> Option<String> {
    let trimmed = text.trim_start();
    let head = trimmed.split('(').next()?;
    if head == trimmed
        || head.is_empty()
        || !head
            .chars()
            .all(|ch| ch.is_ascii_alphabetic() || ch == '.' || ch == '_')
    {
        return None;
    }
    let formula = format!("={trimmed}");
    parse_formula(&formula).is_ok().then_some(formula)
}

fn is_xlm_name_assignment_label(label: &str) -> bool {
    if label.is_empty() || parse_cell_addr(label).is_some() {
        return false;
    }
    let mut chars = label.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_alphabetic() || matches!(first, '_' | '\\' | '?' | '.'))
        && chars.all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '\\' | '?' | '.'))
}

#[cfg(test)]
mod tests {
    use docu_core::excel::CellRef;

    use super::Workbook;

    #[test]
    fn formula_name_assignment_text_becomes_set_name_formula() {
        let mut workbook = Workbook::new("name-assignment");
        let cell_ref = CellRef::new(Some("Macro1".to_string()), "A", 36);
        workbook.set_cell_value(&cell_ref, r#"šœƒ=ABSREF("R[1]C",šœƒ)"#.to_string(), false);

        let cell = workbook.cell(&cell_ref).unwrap();
        assert_eq!(
            cell.formula.as_deref(),
            Some(r#"=SET.NAME("šœƒ",ABSREF("R[1]C",šœƒ))"#)
        );
    }

    #[test]
    fn invalid_formula_text_is_kept_as_value_fragment() {
        let mut workbook = Workbook::new("formula-fragment");
        let cell_ref = CellRef::new(Some("Macro1".to_string()), "A", 1);
        workbook.set_cell_value(&cell_ref, "=".to_string(), false);

        let cell = workbook.cell(&cell_ref).unwrap();
        assert_eq!(cell.value.as_deref(), Some("="));
        assert!(cell.formula.is_none());
    }

    #[test]
    fn formula_text_is_installed_without_cached_value() {
        let mut workbook = Workbook::new("formula");
        let cell_ref = CellRef::new(Some("Macro1".to_string()), "A", 1);
        workbook.set_cell_value(&cell_ref, r#"=CALL("x","y","J")"#.to_string(), false);

        let cell = workbook.cell(&cell_ref).unwrap();
        assert_eq!(cell.formula.as_deref(), Some(r#"=CALL("x","y","J")"#));
        assert!(cell.value.is_none());
    }

    #[test]
    fn generated_function_body_is_installed_as_formula() {
        let mut workbook = Workbook::new("generated-formula");
        let cell_ref = CellRef::new(Some("Macro1".to_string()), "B", 2);
        workbook.set_cell_value(&cell_ref, r#"FORMULA("payload",R1C1)"#.to_string(), false);

        let cell = workbook.cell(&cell_ref).unwrap();
        assert_eq!(cell.formula.as_deref(), Some(r#"=FORMULA("payload",R1C1)"#));
        assert!(cell.value.is_none());

        workbook.set_cell_value(&cell_ref, "plain text".to_string(), false);
        let cell = workbook.cell(&cell_ref).unwrap();
        assert!(cell.formula.is_none());
        assert_eq!(cell.value.as_deref(), Some("plain text"));
    }
}
