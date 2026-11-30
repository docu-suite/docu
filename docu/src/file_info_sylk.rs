use docu_core::sylk::parse_sylk;
use docu_core::{AnalysisOptions, DocumentFormat, DocumentSummary};

use crate::file_info_model::SylkStructure;
use crate::{DocuError, DocuResult};

pub(crate) fn build_sylk_structure(
    raw: &[u8],
    summary: &DocumentSummary,
    options: &AnalysisOptions,
) -> DocuResult<Option<SylkStructure>> {
    if summary.format != DocumentFormat::Sylk {
        return Ok(None);
    }
    match parse_sylk(raw) {
        Ok(workbook) => Ok(Some(SylkStructure {
            creator: workbook.creator,
            macro_sheet: workbook.macro_sheet,
            rows: workbook.max_row,
            columns: workbook.max_col,
            cells: workbook.cells.len(),
            formulas: workbook
                .cells
                .iter()
                .filter(|cell| cell.formula.is_some())
                .count(),
            names: workbook.names.len(),
            record_counts: workbook.record_counts,
        })),
        Err(error) if options.strict => Err(DocuError::strict_failure(
            "strict SYLK structure parse failed",
            error,
        )),
        Err(_) => Ok(None),
    }
}
