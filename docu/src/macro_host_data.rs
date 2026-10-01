use docu_core::DocumentMetadata;
use docu_core::spreadsheet::WorkbookCells;
use docu_core::vba::VbaProject;
use vba_macro::HostData;
use vba_pcode::PcodeHostData;

const DOCUMENT_PATH: &str = "C:\\Users\\Public\\Documents";
const OFFICE_STARTUP_PATH: &str = "C:\\Program Files\\Microsoft Office\\root\\Office16\\XLSTART";

pub(crate) fn build_vba_host_data(
    file_name: &str,
    metadata: &DocumentMetadata,
    worksheet_cells: &WorkbookCells,
    document_text: Option<&str>,
    project: &VbaProject,
) -> HostData {
    let mut host_data = HostData::new();
    host_data.set_document_name(file_name.to_string());
    host_data.set_document_path(DOCUMENT_PATH);
    host_data.set_application_startup_path(OFFICE_STARTUP_PATH);
    populate_macro_host_data(
        &mut host_data,
        file_name,
        metadata,
        worksheet_cells,
        document_text,
        Some(project),
    );
    host_data
}

pub(crate) fn build_pcode_host_data(
    file_name: &str,
    metadata: &DocumentMetadata,
    worksheet_cells: &WorkbookCells,
    document_text: Option<&str>,
    project: Option<&VbaProject>,
) -> PcodeHostData {
    let mut host_data = PcodeHostData::new(file_name, DOCUMENT_PATH, OFFICE_STARTUP_PATH);
    populate_macro_host_data(
        &mut host_data,
        file_name,
        metadata,
        worksheet_cells,
        document_text,
        project,
    );
    host_data
}

trait DocumentPropertySink {
    fn insert_document_property(&mut self, name: &str, value: String);
}

trait MacroHostDataSink: DocumentPropertySink {
    fn set_document_text(&mut self, text: String);
    fn insert_cell(&mut self, sheet: String, addr: String, value: String);
    fn insert_form_property(&mut self, form: &str, property: &str, value: String);
    fn insert_form_control_property(
        &mut self,
        form: &str,
        index: usize,
        property: &str,
        value: String,
    );
    fn insert_named_form_control_property(
        &mut self,
        form: &str,
        name: &str,
        property: &str,
        value: String,
    );
}

impl DocumentPropertySink for HostData {
    fn insert_document_property(&mut self, name: &str, value: String) {
        HostData::insert_document_property(self, name, value);
    }
}

impl MacroHostDataSink for HostData {
    fn set_document_text(&mut self, text: String) {
        HostData::set_document_text(self, text);
    }

    fn insert_cell(&mut self, sheet: String, addr: String, value: String) {
        HostData::insert_cell(self, sheet, addr, value);
    }

    fn insert_form_property(&mut self, form: &str, property: &str, value: String) {
        HostData::insert_form_property(self, form, property, value);
    }

    fn insert_form_control_property(
        &mut self,
        form: &str,
        index: usize,
        property: &str,
        value: String,
    ) {
        HostData::insert_form_control_property(self, form, index, property, value);
    }

    fn insert_named_form_control_property(
        &mut self,
        form: &str,
        name: &str,
        property: &str,
        value: String,
    ) {
        HostData::insert_named_form_control_property(self, form, name, property, value);
    }
}

impl DocumentPropertySink for PcodeHostData {
    fn insert_document_property(&mut self, name: &str, value: String) {
        PcodeHostData::insert_document_property(self, name, value);
    }
}

impl MacroHostDataSink for PcodeHostData {
    fn set_document_text(&mut self, text: String) {
        PcodeHostData::set_document_text(self, text);
    }

    fn insert_cell(&mut self, sheet: String, addr: String, value: String) {
        PcodeHostData::insert_cell(self, sheet, addr, value);
    }

    fn insert_form_property(&mut self, form: &str, property: &str, value: String) {
        PcodeHostData::insert_form_property(self, form, property, value);
    }

    fn insert_form_control_property(
        &mut self,
        form: &str,
        index: usize,
        property: &str,
        value: String,
    ) {
        PcodeHostData::insert_form_control_property(self, form, index, property, value);
    }

    fn insert_named_form_control_property(
        &mut self,
        form: &str,
        name: &str,
        property: &str,
        value: String,
    ) {
        PcodeHostData::insert_named_form_control_property(self, form, name, property, value);
    }
}

fn populate_macro_host_data(
    host_data: &mut impl MacroHostDataSink,
    file_name: &str,
    metadata: &DocumentMetadata,
    worksheet_cells: &WorkbookCells,
    document_text: Option<&str>,
    project: Option<&VbaProject>,
) {
    insert_document_metadata(host_data, metadata);
    insert_document_identity(host_data, file_name);
    for (sheet, addr, value) in worksheet_cells.value_cells() {
        host_data.insert_cell(sheet.to_string(), addr.to_string(), value.to_string());
    }
    if let Some(text) = document_text {
        host_data.set_document_text(text.to_string());
    }
    if let Some(project) = project {
        insert_vba_project_host_data(host_data, project);
    }
}

fn insert_vba_project_host_data(host_data: &mut impl MacroHostDataSink, project: &VbaProject) {
    for property in &project.form_properties {
        host_data.insert_form_property(&property.form, &property.property, property.value.clone());
    }
    for control in &project.form_controls {
        host_data.insert_form_control_property(
            &control.form,
            control.index,
            &control.property,
            control.value.clone(),
        );
        if let Some(name) = &control.name {
            host_data.insert_named_form_control_property(
                &control.form,
                name,
                &control.property,
                control.value.clone(),
            );
        }
    }
}

fn insert_document_identity(host_data: &mut impl DocumentPropertySink, file_name: &str) {
    host_data.insert_document_property("Name", file_name.to_string());
    host_data.insert_document_property("Path", DOCUMENT_PATH.to_string());
    host_data.insert_document_property("Full Name", format!("{DOCUMENT_PATH}\\{file_name}"));
}

fn insert_document_metadata(
    host_data: &mut impl DocumentPropertySink,
    metadata: &DocumentMetadata,
) {
    // Office VBA exposes persisted summary property-set values through
    // `Workbook.BuiltinDocumentProperties(...)` and the matching Word object
    // model property. The backing storage comes from [MS-OLEPS]
    // SummaryInformation/DocumentSummaryInformation or OOXML core/app props.
    // special case: macros can store launcher commands in metadata properties
    // and retrieve them at runtime instead of keeping payload text in modules.
    // sha256: 40c414fd75de6def664b3e953313125fc5e05628b6a2e07ded7634dc4f884666
    if let Some(value) = &metadata.title {
        host_data.insert_document_property("Title", value.clone());
    }
    if let Some(value) = &metadata.subject {
        host_data.insert_document_property("Subject", value.clone());
    }
    if let Some(value) = &metadata.author {
        host_data.insert_document_property("Author", value.clone());
    }
    if let Some(value) = &metadata.last_saved_by {
        host_data.insert_document_property("Last Author", value.clone());
    }
    if let Some(value) = &metadata.company {
        host_data.insert_document_property("Company", value.clone());
    }
    if let Some(value) = &metadata.manager {
        host_data.insert_document_property("Manager", value.clone());
    }
    if let Some(value) = &metadata.application {
        host_data.insert_document_property("Application Name", value.clone());
    }
    if let Some(value) = &metadata.created {
        host_data.insert_document_property("Creation Date", value.clone());
    }
    if let Some(value) = &metadata.modified {
        host_data.insert_document_property("Last Save Time", value.clone());
    }
}
