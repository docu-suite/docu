use docu_core::excel::{CellRef, column_to_index, format_cell_ref, index_to_column};

pub(super) fn format_relative_cell_ref(current: &CellRef, target: &CellRef) -> String {
    if target.sheet == current.sheet {
        target.local_addr()
    } else {
        format_cell_ref(target)
    }
}

pub(super) fn expand_range(start: &CellRef, end: &CellRef) -> Vec<CellRef> {
    let Some(start_col) = column_to_index(&start.col) else {
        return Vec::new();
    };
    let Some(end_col) = column_to_index(&end.col) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for row in start.row.min(end.row)..=start.row.max(end.row) {
        for col in start_col.min(end_col)..=start_col.max(end_col) {
            if let Some(col_name) = index_to_column(col) {
                result.push(CellRef::new(
                    start.sheet.clone().or_else(|| end.sheet.clone()),
                    col_name,
                    row,
                ));
            }
        }
    }
    result
}
