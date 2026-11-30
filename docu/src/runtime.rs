use std::fs;
use std::path::Path;

use docu_core::spreadsheet::WorkbookCells;
use docu_core::vba::VbaProject;
use docu_core::{AnalysisOptions, DocumentSummary};
use vba_macro::HostData;
use vba_pcode::PcodeHostData;

use crate::DocuResult;
use crate::macro_host_data::{build_pcode_host_data, build_vba_host_data};
use crate::runtime_content::collect_document_runtime_content;

#[derive(Clone, Debug)]
pub struct DocumentRuntime {
    file_name: String,
    raw: Vec<u8>,
    summary: DocumentSummary,
    worksheet_cells: WorkbookCells,
    document_text: Option<String>,
    password: Option<String>,
}

impl DocumentRuntime {
    pub fn from_path(path: &Path) -> DocuResult<Self> {
        let raw = fs::read(path)?;
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("document");
        Self::from_bytes(file_name, &raw)
    }

    pub fn from_bytes(file_name: &str, raw: &[u8]) -> DocuResult<Self> {
        Self::from_bytes_with_options(file_name, raw, &AnalysisOptions::default())
    }

    pub fn from_bytes_with_options(
        file_name: &str,
        raw: &[u8],
        options: &AnalysisOptions,
    ) -> DocuResult<Self> {
        let summary = docu_core::analyze_document_bytes_with_options(file_name, raw, options)?;
        Self::from_bytes_with_summary_and_options(file_name, raw, summary, options, None)
    }

    pub(crate) fn from_bytes_with_summary_and_options(
        file_name: &str,
        raw: impl Into<Vec<u8>>,
        summary: DocumentSummary,
        options: &AnalysisOptions,
        password: Option<&str>,
    ) -> DocuResult<Self> {
        let raw = raw.into();
        let content = collect_document_runtime_content(&raw, &summary, options, password)?;
        Ok(Self {
            file_name: file_name.to_string(),
            raw,
            summary,
            worksheet_cells: content.worksheet_cells,
            document_text: content.document_text,
            password: password.map(str::to_owned),
        })
    }

    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    pub(crate) fn raw(&self) -> &[u8] {
        &self.raw
    }

    pub(crate) fn password(&self) -> Option<&str> {
        self.password.as_deref()
    }

    pub(crate) fn summary(&self) -> &DocumentSummary {
        &self.summary
    }

    pub fn vba_host_data(&self, project: &VbaProject) -> HostData {
        build_vba_host_data(
            &self.file_name,
            &self.summary.metadata,
            &self.worksheet_cells,
            self.document_text.as_deref(),
            project,
        )
    }

    pub(crate) fn pcode_host_data_for_vba_project(&self, project: &VbaProject) -> PcodeHostData {
        build_pcode_host_data(
            &self.file_name,
            &self.summary.metadata,
            &self.worksheet_cells,
            self.document_text.as_deref(),
            Some(project),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error as _;

    use docu_core::vba::{VbaFormControlValue, VbaFormPropertyValue, VbaProject};
    use docu_core::{
        AnalysisOptions, ContainerKind, DdeIndicator, DocumentFormat, DocumentMetadata,
        DocumentSignals, DocumentSummary, OfficeFamily, UnsupportedFeature,
    };
    use vba_pcode::PcodeHostData;

    use super::DocumentRuntime;
    use crate::DocuError;

    fn excel_summary_with_macro_signals(
        vba_project: bool,
        xlm_macros: Option<bool>,
    ) -> DocumentSummary {
        DocumentSummary {
            file_name: "book.xls".to_string(),
            size: 16,
            metadata: DocumentMetadata::default(),
            container: ContainerKind::Biff,
            format: DocumentFormat::Xls,
            office_family: OfficeFamily::Excel,
            encrypted: false,
            vba_project,
            xlm_macros,
            dde_indicators: false,
            dde: Vec::<DdeIndicator>::new(),
            exploits: Vec::new(),
            embedded_objects: 0,
            external_relationships: 0,
            recursive_signals: DocumentSignals::default(),
            part_count: None,
            stream_count: None,
            storage_count: None,
            warnings: Vec::new(),
            unsupported_features: Vec::<UnsupportedFeature>::new(),
            hints: Vec::new(),
        }
    }

    #[test]
    fn strict_runtime_tolerates_cached_cell_failure_without_macro_surface() {
        let runtime = DocumentRuntime::from_bytes_with_summary_and_options(
            "book.xls",
            b"not a workbook",
            excel_summary_with_macro_signals(false, Some(false)),
            &AnalysisOptions { strict: true },
            None,
        );

        assert!(runtime.is_ok());
    }

    #[test]
    fn strict_runtime_rejects_cached_cell_failure_when_xlm_can_use_cells() {
        let error = DocumentRuntime::from_bytes_with_summary_and_options(
            "book.xls",
            b"not a workbook",
            excel_summary_with_macro_signals(false, Some(true)),
            &AnalysisOptions { strict: true },
            None,
        )
        .unwrap_err();

        assert!(
            matches!(&error, DocuError::StrictFailure { context, .. } if context == "strict workbook cell extraction failed")
        );
        assert!(error.source().is_some());
    }

    #[test]
    fn strict_runtime_tolerates_cached_cell_failure_for_vba_only_workbook() {
        let runtime = DocumentRuntime::from_bytes_with_summary_and_options(
            "book.xlsm",
            b"not a workbook",
            excel_summary_with_macro_signals(true, Some(false)),
            &AnalysisOptions { strict: true },
            None,
        );

        assert!(runtime.is_ok());
    }

    #[test]
    fn strict_runtime_tries_encrypted_xls_cached_cells_without_explicit_password() {
        let mut summary = excel_summary_with_macro_signals(false, Some(true));
        summary.encrypted = true;

        let error = DocumentRuntime::from_bytes_with_summary_and_options(
            "book.xls",
            b"not a workbook",
            summary,
            &AnalysisOptions { strict: true },
            None,
        )
        .unwrap_err()
        .to_string();

        assert!(error.contains("strict workbook cell extraction failed"));
    }

    #[test]
    fn non_strict_runtime_tolerates_encrypted_xls_cached_cell_failure() {
        let mut summary = excel_summary_with_macro_signals(false, Some(true));
        summary.encrypted = true;

        let runtime = DocumentRuntime::from_bytes_with_summary_and_options(
            "book.xls",
            b"not a workbook",
            summary,
            &AnalysisOptions { strict: false },
            None,
        );

        assert!(runtime.is_ok());
    }

    #[test]
    fn pcode_host_data_for_project_receives_document_identity_and_metadata() {
        let mut summary = excel_summary_with_macro_signals(false, Some(false));
        summary.metadata.title = Some("Quarterly Plan".to_string());
        summary.metadata.company = Some("Example Corp".to_string());
        let runtime = DocumentRuntime::from_bytes_with_summary_and_options(
            "book.xls",
            b"not a workbook",
            summary,
            &AnalysisOptions { strict: false },
            None,
        )
        .unwrap();

        let mut expected = PcodeHostData::new(
            "book.xls",
            "C:\\Users\\Public\\Documents",
            "C:\\Program Files\\Microsoft Office\\root\\Office16\\XLSTART",
        );
        expected.insert_document_property("Title", "Quarterly Plan");
        expected.insert_document_property("Company", "Example Corp");
        expected.insert_document_property("Name", "book.xls");
        expected.insert_document_property("Path", "C:\\Users\\Public\\Documents");
        expected.insert_document_property("Full Name", "C:\\Users\\Public\\Documents\\book.xls");

        assert_eq!(
            runtime.pcode_host_data_for_vba_project(&empty_vba_project()),
            expected
        );
    }

    #[test]
    fn pcode_host_data_for_project_uses_shared_form_adapter() {
        let runtime = DocumentRuntime::from_bytes_with_summary_and_options(
            "book.xls",
            b"not a workbook",
            excel_summary_with_macro_signals(false, Some(false)),
            &AnalysisOptions { strict: false },
            None,
        )
        .unwrap();
        let mut project = empty_vba_project();
        project.form_properties.push(VbaFormPropertyValue {
            form: "UserForm1".to_string(),
            property: "Caption".to_string(),
            value: "Launcher".to_string(),
        });
        project.form_controls.push(VbaFormControlValue {
            form: "UserForm1".to_string(),
            index: 0,
            name: Some("Label1".to_string()),
            property: "Caption".to_string(),
            value: "payload".to_string(),
        });

        let mut expected = PcodeHostData::new(
            "book.xls",
            "C:\\Users\\Public\\Documents",
            "C:\\Program Files\\Microsoft Office\\root\\Office16\\XLSTART",
        );
        expected.insert_document_property("Name", "book.xls");
        expected.insert_document_property("Path", "C:\\Users\\Public\\Documents");
        expected.insert_document_property("Full Name", "C:\\Users\\Public\\Documents\\book.xls");
        expected.insert_form_property("UserForm1", "Caption", "Launcher");
        expected.insert_form_control_property("UserForm1", 0, "Caption", "payload");
        expected.insert_named_form_control_property("UserForm1", "Label1", "Caption", "payload");

        assert_eq!(runtime.pcode_host_data_for_vba_project(&project), expected);
    }

    fn empty_vba_project() -> VbaProject {
        VbaProject {
            source_path: String::new(),
            source_sha256: String::new(),
            codepage: None,
            properties: Default::default(),
            entries: Vec::new(),
            host_extenders: Vec::new(),
            workspace: Vec::new(),
            references: Vec::new(),
            reference_details: Vec::new(),
            unknown_records: Vec::new(),
            protection: None,
            form_properties: Vec::new(),
            form_controls: Vec::new(),
            form_strings: Vec::new(),
            modules: Vec::new(),
            warnings: Vec::new(),
        }
    }
}
