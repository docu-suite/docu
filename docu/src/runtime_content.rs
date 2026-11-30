use docu_core::powerpoint::extract_powerpoint_document_text_bytes;
use docu_core::spreadsheet::{WorkbookCells, extract_workbook_cells_bytes};
use docu_core::word::extract_word_document_text_bytes;
use docu_core::{AnalysisOptions, DocumentSummary, OfficeFamily};

use crate::{DocuError, DocuResult};

pub(crate) struct DocumentRuntimeContent {
    pub(crate) worksheet_cells: WorkbookCells,
    pub(crate) document_text: Option<String>,
}

pub(crate) fn collect_document_runtime_content(
    raw: &[u8],
    summary: &DocumentSummary,
    options: &AnalysisOptions,
    password: Option<&str>,
) -> DocuResult<DocumentRuntimeContent> {
    let worksheet_cells = collect_workbook_cells(raw, summary, options, password)?;
    let document_text = collect_document_text(raw, summary, options)?;
    Ok(DocumentRuntimeContent {
        worksheet_cells,
        document_text,
    })
}

fn collect_document_text(
    raw: &[u8],
    summary: &DocumentSummary,
    options: &AnalysisOptions,
) -> DocuResult<Option<String>> {
    if summary.encrypted {
        return Ok(None);
    }
    match summary.office_family {
        OfficeFamily::Word => match extract_word_document_text_bytes(raw) {
            Ok(document_text) => {
                if options.strict && !document_text.warnings.is_empty() {
                    return Err(DocuError::Strict(format!(
                        "strict Word text extraction warning(s): {}",
                        document_text.warnings.join("; ")
                    )));
                }
                Ok(document_text.text)
            }
            Err(error)
                if options.strict && !should_tolerate_document_text_extraction_error(summary) =>
            {
                Err(DocuError::strict_failure(
                    "strict Word text extraction failed",
                    error,
                ))
            }
            Err(_) => Ok(None),
        },
        OfficeFamily::PowerPoint => match extract_powerpoint_document_text_bytes(raw) {
            Ok(text) => Ok(text),
            Err(error) if options.strict => Err(DocuError::strict_failure(
                "strict PowerPoint text extraction failed",
                error,
            )),
            Err(_) => Ok(None),
        },
        _ => Ok(None),
    }
}

fn should_tolerate_document_text_extraction_error(summary: &DocumentSummary) -> bool {
    // special case: malformed CFB directory/FAT metadata can make strict Word
    // text extraction fail after the same tolerant structure pass recovered
    // useful container metadata. Keep strict mode focused on the visible
    // recovery warning instead of aborting on unavailable document body text.
    // sha256: d6b8ce8397d06d649bca003ded54e751fb35fa1b531c95cc603a8d8f22ffe845
    summary
        .warnings
        .iter()
        .any(|warning| warning.contains("CFB strict reader rejected input"))
}

fn collect_workbook_cells(
    raw: &[u8],
    summary: &DocumentSummary,
    options: &AnalysisOptions,
    password: Option<&str>,
) -> DocuResult<WorkbookCells> {
    if summary.office_family != OfficeFamily::Excel {
        return Ok(WorkbookCells::default());
    }
    let workbook = match extract_workbook_cells_bytes(raw, summary.format, password) {
        Ok(workbook) => workbook,
        Err(error) if options.strict && workbook_cells_can_affect_emulation(summary) => {
            return Err(DocuError::strict_failure(
                "strict workbook cell extraction failed",
                error,
            ));
        }
        Err(_) => return Ok(WorkbookCells::default()),
    };
    Ok(workbook.into_value_only())
}

fn workbook_cells_can_affect_emulation(summary: &DocumentSummary) -> bool {
    summary.xlm_macros == Some(true)
}
