use docu_core::DocumentFormat;

use crate::error::{Result, XlmError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum WorkbookFileKind {
    Xls,
    Xlsm,
    Xlsb,
    Sylk,
}

impl WorkbookFileKind {
    fn from_document_format(format: DocumentFormat) -> Option<Self> {
        match format {
            DocumentFormat::Xls => Some(Self::Xls),
            DocumentFormat::Xlsb => Some(Self::Xlsb),
            DocumentFormat::Sylk => Some(Self::Sylk),
            DocumentFormat::Xlsm
            | DocumentFormat::Xlsx
            | DocumentFormat::Xltm
            | DocumentFormat::Xltx
            | DocumentFormat::Xlam => Some(Self::Xlsm),
            _ => None,
        }
    }
}

pub(super) fn supports_document_format(format: DocumentFormat) -> bool {
    WorkbookFileKind::from_document_format(format).is_some()
}

pub(super) fn workbook_file_kind_bytes(raw: &[u8]) -> Result<Option<WorkbookFileKind>> {
    let summary = docu_core::analyze_document_bytes("workbook", raw)
        .map_err(|error| XlmError::InvalidInput(error.to_string()))?;
    Ok(WorkbookFileKind::from_document_format(summary.format))
}

#[cfg(test)]
mod tests {
    use docu_core::DocumentFormat;

    use super::{WorkbookFileKind, supports_document_format};

    #[test]
    fn workbook_file_kind_tracks_xlm_loadable_document_formats() {
        assert_eq!(
            WorkbookFileKind::from_document_format(DocumentFormat::Xls),
            Some(WorkbookFileKind::Xls)
        );
        assert_eq!(
            WorkbookFileKind::from_document_format(DocumentFormat::Xlsb),
            Some(WorkbookFileKind::Xlsb)
        );
        assert_eq!(
            WorkbookFileKind::from_document_format(DocumentFormat::Sylk),
            Some(WorkbookFileKind::Sylk)
        );
        for format in [
            DocumentFormat::Xlsm,
            DocumentFormat::Xlsx,
            DocumentFormat::Xltm,
            DocumentFormat::Xltx,
            DocumentFormat::Xlam,
        ] {
            assert_eq!(
                WorkbookFileKind::from_document_format(format),
                Some(WorkbookFileKind::Xlsm)
            );
        }
        assert_eq!(
            WorkbookFileKind::from_document_format(DocumentFormat::Docm),
            None
        );
        assert!(supports_document_format(DocumentFormat::Xlsb));
        assert!(supports_document_format(DocumentFormat::Xlam));
        assert!(!supports_document_format(DocumentFormat::Docm));
    }
}
