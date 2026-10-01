use std::collections::BTreeMap;

use crate::host_eval::{normalize_pcode_cell_addr, normalize_pcode_host_name, pcode_column_name};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PcodeHostData {
    pub document_name: String,
    pub document_path: String,
    pub application_startup_path: String,
    pub document_text: Option<String>,
    sheets: BTreeMap<String, PcodeHostSheet>,
    default_sheet: Option<String>,
    form_controls: BTreeMap<String, PcodeFormControls>,
    form_control_names: BTreeMap<String, PcodeFormControls>,
    form_properties: BTreeMap<String, String>,
    document_properties: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct PcodeHostSheet {
    cells: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct PcodeFormControls {
    properties: BTreeMap<String, String>,
}

impl Default for PcodeHostData {
    fn default() -> Self {
        Self {
            document_name: "Book1.xlsm".to_string(),
            document_path: "C:\\Users\\Public\\Documents".to_string(),
            application_startup_path:
                "C:\\Program Files\\Microsoft Office\\root\\Office16\\XLSTART".to_string(),
            document_text: None,
            sheets: BTreeMap::new(),
            default_sheet: None,
            form_controls: BTreeMap::new(),
            form_control_names: BTreeMap::new(),
            form_properties: BTreeMap::new(),
            document_properties: BTreeMap::new(),
        }
    }
}

impl PcodeHostData {
    pub fn new(
        document_name: impl Into<String>,
        document_path: impl Into<String>,
        application_startup_path: impl Into<String>,
    ) -> Self {
        Self {
            document_name: document_name.into(),
            document_path: document_path.into(),
            application_startup_path: application_startup_path.into(),
            document_text: None,
            sheets: BTreeMap::new(),
            default_sheet: None,
            form_controls: BTreeMap::new(),
            form_control_names: BTreeMap::new(),
            form_properties: BTreeMap::new(),
            document_properties: BTreeMap::new(),
        }
    }

    pub fn with_document_text(mut self, document_text: impl Into<String>) -> Self {
        self.set_document_text(document_text);
        self
    }

    pub fn set_document_text(&mut self, document_text: impl Into<String>) {
        self.document_text = Some(document_text.into());
    }

    pub fn insert_cell(
        &mut self,
        sheet: impl Into<String>,
        addr: impl Into<String>,
        value: impl Into<String>,
    ) {
        let sheet = sheet.into();
        if self.default_sheet.is_none() {
            self.default_sheet = Some(sheet.clone());
        }
        self.sheets
            .entry(normalize_pcode_host_name(&sheet))
            .or_default()
            .cells
            .insert(normalize_pcode_cell_addr(&addr.into()), value.into());
    }

    pub(crate) fn sheet_cell_by_addr(&self, sheet: &str, addr: &str) -> Option<&str> {
        self.sheets
            .get(&normalize_pcode_host_name(sheet))?
            .cells
            .get(&normalize_pcode_cell_addr(addr))
            .map(String::as_str)
    }

    pub(crate) fn sheet_cell_by_row_col(
        &self,
        sheet: &str,
        row: usize,
        col: usize,
    ) -> Option<&str> {
        let addr = format!("{}{}", pcode_column_name(col)?, row);
        self.sheet_cell_by_addr(sheet, &addr)
    }

    pub(crate) fn cell_by_addr(&self, addr: &str) -> Option<&str> {
        let sheet = self.default_sheet.as_deref()?;
        self.sheet_cell_by_addr(sheet, addr)
    }

    pub(crate) fn cell_by_row_col(&self, row: usize, col: usize) -> Option<&str> {
        let sheet = self.default_sheet.as_deref()?;
        self.sheet_cell_by_row_col(sheet, row, col)
    }

    pub fn insert_form_control_property(
        &mut self,
        form: impl AsRef<str>,
        index: usize,
        property: impl AsRef<str>,
        value: impl Into<String>,
    ) {
        let form_key = normalize_pcode_host_name(form.as_ref());
        let property_key = normalize_pcode_host_name(property.as_ref());
        self.form_controls
            .entry(form_key)
            .or_default()
            .properties
            .insert(format!("{index}:{property_key}"), value.into());
    }

    pub fn insert_named_form_control_property(
        &mut self,
        form: impl AsRef<str>,
        name: impl AsRef<str>,
        property: impl AsRef<str>,
        value: impl Into<String>,
    ) {
        let form_key = normalize_pcode_host_name(form.as_ref());
        let name_key = normalize_pcode_host_name(name.as_ref());
        let property_key = normalize_pcode_host_name(property.as_ref());
        self.form_control_names
            .entry(form_key)
            .or_default()
            .properties
            .insert(format!("{name_key}:{property_key}"), value.into());
    }

    pub fn insert_form_property(
        &mut self,
        form: impl AsRef<str>,
        property: impl AsRef<str>,
        value: impl Into<String>,
    ) {
        let key = format!(
            "{}:{}",
            normalize_pcode_host_name(form.as_ref()),
            normalize_pcode_host_name(property.as_ref())
        );
        self.form_properties.insert(key, value.into());
    }

    pub fn insert_document_property(&mut self, name: impl AsRef<str>, value: impl Into<String>) {
        self.document_properties
            .insert(document_property_key(name.as_ref()), value.into());
    }

    pub(crate) fn form_control_property(
        &self,
        form: &str,
        index: usize,
        property: &str,
    ) -> Option<&str> {
        self.form_controls
            .get(&normalize_pcode_host_name(form))?
            .properties
            .get(&format!("{index}:{}", normalize_pcode_host_name(property)))
            .map(String::as_str)
    }

    pub(crate) fn named_form_control_property(
        &self,
        form: &str,
        name: &str,
        property: &str,
    ) -> Option<&str> {
        self.form_control_names
            .get(&normalize_pcode_host_name(form))?
            .properties
            .get(&format!(
                "{}:{}",
                normalize_pcode_host_name(name),
                normalize_pcode_host_name(property)
            ))
            .map(String::as_str)
    }

    pub(crate) fn named_form_control_default_value(&self, form: &str, name: &str) -> Option<&str> {
        self.named_form_control_property(form, name, "Caption")
            .or_else(|| self.named_form_control_property(form, name, "Value"))
            .or_else(|| self.named_form_control_property(form, name, "Text"))
    }

    pub(crate) fn form_property(&self, form: &str, property: &str) -> Option<&str> {
        self.form_properties
            .get(&format!(
                "{}:{}",
                normalize_pcode_host_name(form),
                normalize_pcode_host_name(property)
            ))
            .map(String::as_str)
    }

    pub(crate) fn document_property(&self, name: &str) -> Option<&str> {
        self.document_properties
            .get(&document_property_key(name))
            .map(String::as_str)
    }
}

pub(crate) fn document_property_key(name: &str) -> String {
    match normalize_pcode_host_name(name).as_str() {
        "full name" | "fullname" => "full name".to_string(),
        "last author" | "lastauthor" | "lastsavedby" => "last author".to_string(),
        "application name" | "applicationname" | "application" => "application name".to_string(),
        "creation date" | "creationdate" | "created" => "creation date".to_string(),
        "last save time" | "lastsavetime" | "modified" => "last save time".to_string(),
        other => other.to_string(),
    }
}
