use std::collections::HashMap;

use crate::emulator_support::{column_name, normalize_name, split_sheet_addr};

#[derive(Clone, Debug, Default)]
pub struct HostData {
    sheets: HashMap<String, HostSheet>,
    form_controls: HashMap<String, String>,
    form_control_names: HashMap<String, String>,
    form_properties: HashMap<String, String>,
    document_properties: HashMap<String, String>,
    default_sheet: Option<String>,
    document_text: Option<String>,
    document_name: Option<String>,
    document_path: Option<String>,
    application_startup_path: Option<String>,
}

#[derive(Clone, Debug, Default)]
struct HostSheet {
    cells: HashMap<String, String>,
}

impl HostData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_cell(
        &mut self,
        sheet: impl Into<String>,
        addr: impl Into<String>,
        value: impl Into<String>,
    ) {
        let sheet = sheet.into();
        let key = normalize_name(&sheet);
        if self.default_sheet.is_none() {
            self.default_sheet = Some(sheet.clone());
        }
        self.sheets
            .entry(key)
            .or_insert_with(|| HostSheet {
                cells: HashMap::new(),
            })
            .cells
            .insert(addr.into().to_ascii_uppercase(), value.into());
    }

    pub fn insert_cell_if_absent(
        &mut self,
        sheet: impl Into<String>,
        addr: impl Into<String>,
        value: impl Into<String>,
    ) {
        let sheet = sheet.into();
        let key = normalize_name(&sheet);
        if self.default_sheet.is_none() {
            self.default_sheet = Some(sheet.clone());
        }
        self.sheets
            .entry(key)
            .or_insert_with(|| HostSheet {
                cells: HashMap::new(),
            })
            .cells
            .entry(addr.into().to_ascii_uppercase())
            .or_insert_with(|| value.into());
    }

    pub fn set_document_text(&mut self, text: impl Into<String>) {
        self.document_text = Some(text.into());
    }

    pub fn set_document_name(&mut self, name: impl Into<String>) {
        self.document_name = Some(name.into());
    }

    pub fn set_document_path(&mut self, path: impl Into<String>) {
        self.document_path = Some(path.into());
    }

    pub fn set_application_startup_path(&mut self, path: impl Into<String>) {
        self.application_startup_path = Some(path.into());
    }

    pub fn insert_document_property(&mut self, name: impl AsRef<str>, value: impl Into<String>) {
        self.document_properties
            .insert(document_property_key(name.as_ref()), value.into());
    }

    pub(crate) fn document_name(&self) -> &str {
        self.document_name.as_deref().unwrap_or("Book1.xlsm")
    }

    pub(crate) fn document_path(&self) -> &str {
        self.document_path
            .as_deref()
            .unwrap_or("C:\\Users\\Public\\Documents")
    }

    pub(crate) fn application_startup_path(&self) -> &str {
        self.application_startup_path
            .as_deref()
            .unwrap_or("C:\\Program Files\\Microsoft Office\\root\\Office16\\XLSTART")
    }

    pub(crate) fn document_text(&self) -> Option<&str> {
        self.document_text.as_deref()
    }

    pub(crate) fn document_property(&self, name: &str) -> Option<&str> {
        self.document_properties
            .get(&document_property_key(name))
            .map(String::as_str)
    }

    pub fn insert_form_control_property(
        &mut self,
        form: impl AsRef<str>,
        index: usize,
        property: impl AsRef<str>,
        value: impl Into<String>,
    ) {
        self.form_controls.insert(
            form_control_property_key(form.as_ref(), index, property.as_ref()),
            value.into(),
        );
    }

    pub fn insert_named_form_control_property(
        &mut self,
        form: impl AsRef<str>,
        name: impl AsRef<str>,
        property: impl AsRef<str>,
        value: impl Into<String>,
    ) {
        self.form_control_names.insert(
            named_form_control_property_key(form.as_ref(), name.as_ref(), property.as_ref()),
            value.into(),
        );
    }

    pub fn insert_form_property(
        &mut self,
        form: impl AsRef<str>,
        property: impl AsRef<str>,
        value: impl Into<String>,
    ) {
        self.form_properties.insert(
            form_property_key(form.as_ref(), property.as_ref()),
            value.into(),
        );
    }

    pub(crate) fn form_control_property(
        &self,
        form: &str,
        index: usize,
        property: &str,
    ) -> Option<&str> {
        self.form_controls
            .get(&form_control_property_key(form, index, property))
            .map(String::as_str)
    }

    pub(crate) fn named_form_control_property(
        &self,
        form: &str,
        name: &str,
        property: &str,
    ) -> Option<&str> {
        self.form_control_names
            .get(&named_form_control_property_key(form, name, property))
            .map(String::as_str)
    }

    pub(crate) fn named_form_control_default_value(&self, form: &str, name: &str) -> Option<&str> {
        self.named_form_control_property(form, name, "Caption")
            .or_else(|| self.named_form_control_property(form, name, "Value"))
            .or_else(|| self.named_form_control_property(form, name, "Text"))
    }

    pub(crate) fn named_form_control_exists(&self, form: &str, name: &str) -> bool {
        let prefix = format!("{}:{}:", normalize_name(form), normalize_name(name));
        self.form_control_names
            .keys()
            .any(|key| key.starts_with(&prefix))
    }

    pub(crate) fn form_property(&self, form: &str, property: &str) -> Option<&str> {
        self.form_properties
            .get(&form_property_key(form, property))
            .map(String::as_str)
    }

    pub(crate) fn form_has_properties(&self, form: &str) -> bool {
        let prefix = format!("{}:", normalize_name(form));
        self.form_properties
            .keys()
            .any(|key| key.starts_with(&prefix))
            || self
                .form_control_names
                .keys()
                .any(|key| key.starts_with(&prefix))
    }

    pub(crate) fn cell_by_row_col(&self, module: &str, row: usize, col: usize) -> Option<&str> {
        let addr = format!("{}{}", column_name(col)?, row);
        self.cell_by_addr(module, &addr)
    }

    pub(crate) fn cell_by_addr(&self, module: &str, addr: &str) -> Option<&str> {
        let (sheet, addr) = split_sheet_addr(addr);
        let sheet_key = sheet
            .map(normalize_name)
            .or_else(|| self.sheet_for_module(module))
            .or_else(|| self.default_sheet.as_deref().map(normalize_name))?;
        self.sheets
            .get(&sheet_key)?
            .cells
            .get(&addr.to_ascii_uppercase())
            .map(String::as_str)
    }

    pub(crate) fn sheet_exists(&self, sheet: &str) -> bool {
        self.sheets.contains_key(&normalize_name(sheet))
    }

    pub(crate) fn sheet_cell_by_addr(&self, sheet: &str, addr: &str) -> Option<&str> {
        self.sheets
            .get(&normalize_name(sheet))?
            .cells
            .get(&addr.trim().trim_start_matches('$').to_ascii_uppercase())
            .map(String::as_str)
    }

    pub(crate) fn sheet_cell_by_row_col(
        &self,
        sheet: &str,
        row: usize,
        col: usize,
    ) -> Option<&str> {
        let addr = format!("{}{}", column_name(col)?, row);
        self.sheet_cell_by_addr(sheet, &addr)
    }

    fn sheet_for_module(&self, module: &str) -> Option<String> {
        let stem = module
            .rsplit('/')
            .next()
            .unwrap_or(module)
            .split('.')
            .next()
            .unwrap_or(module);
        let key = normalize_name(stem);
        self.sheets
            .contains_key(&key)
            .then_some(key)
            .or_else(|| self.default_sheet.as_deref().map(normalize_name))
    }
}

fn form_control_property_key(form: &str, index: usize, property: &str) -> String {
    format!(
        "{}:{index}:{}",
        normalize_name(form),
        normalize_name(property)
    )
}

fn named_form_control_property_key(form: &str, name: &str, property: &str) -> String {
    format!(
        "{}:{}:{}",
        normalize_name(form),
        normalize_name(name),
        normalize_name(property)
    )
}

fn form_property_key(form: &str, property: &str) -> String {
    format!("{}:{}", normalize_name(form), normalize_name(property))
}

pub(crate) fn document_property_key(name: &str) -> String {
    match normalize_name(name).as_str() {
        "full name" | "fullname" => "full name".to_string(),
        "last author" | "lastauthor" | "lastsavedby" => "last author".to_string(),
        "application name" | "applicationname" | "application" => "application name".to_string(),
        "creation date" | "creationdate" | "created" => "creation date".to_string(),
        "last save time" | "lastsavetime" | "modified" => "last save time".to_string(),
        other => other.to_string(),
    }
}
