use docu_core::{AnalysisOptions, DocumentFormat, DocumentSummary};

use crate::file_info_model::SylkStructure;

pub(crate) fn build_sylk_structure(
    raw: &[u8],
    summary: &DocumentSummary,
    options: &AnalysisOptions,
) -> Result<Option<SylkStructure>, Box<dyn std::error::Error>> {
    if summary.format != DocumentFormat::Sylk {
        return Ok(None);
    }
    match docu_core::sylk::parse_sylk(raw) {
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
        Err(error) if options.strict => {
            Err(format!("strict SYLK structure parse failed: {error}").into())
        }
        Err(_) => Ok(None),
    }
}
