use std::collections::BTreeMap;

use docu_core::biff::{BiffCellStyle, BiffFontStyle};
use docu_core::excel::{format_twips_as_quarter_points, format_twips_as_trimmed_points};

use crate::error::Result;

use super::staging::{StagedBinaryCell, staged_binary_cell_mut};

pub(super) fn set_biff_cell_metadata(
    cells: &mut BTreeMap<String, StagedBinaryCell>,
    row_zero: u32,
    col_zero: u32,
    xf_index: usize,
    xfs: &[BiffCellStyle],
    fonts: &[BiffFontStyle],
) -> Result<()> {
    let cell = staged_binary_cell_mut(cells, row_zero, col_zero, "BIFF")?;
    cell.attributes
        .insert("biff.xf_index".to_string(), xf_index.to_string());
    let Some(xf) = xfs.get(xf_index) else {
        return Ok(());
    };
    cell.attributes
        .extend(cell_attributes_for_biff_xf(xf, fonts));
    Ok(())
}

pub(super) fn default_biff_cell_attributes(
    xfs: &[BiffCellStyle],
    fonts: &[BiffFontStyle],
) -> BTreeMap<String, String> {
    // BIFF8's built-in Normal/default cell XF is conventionally index 15.
    // When the style table is absent or shorter than that, we leave default
    // GET.CELL metadata unset instead of inventing attributes from another XF.
    let xf = xfs.get(15);
    xf.map(|xf| cell_attributes_for_biff_xf(xf, fonts))
        .unwrap_or_default()
}

pub(super) fn apply_biff_row_heights(
    cells: &mut BTreeMap<String, StagedBinaryCell>,
    row_heights: &BTreeMap<u32, u16>,
    default_row_height: Option<u16>,
) {
    for cell in cells.values_mut() {
        let row_zero = cell.row.saturating_sub(1);
        let Some(height) = row_heights.get(&row_zero).copied().or(default_row_height) else {
            continue;
        };
        cell.attributes.insert(
            "get_cell.17".to_string(),
            format_twips_as_quarter_points(height),
        );
    }
}

pub(super) fn build_biff_row_attributes(
    row_heights: &BTreeMap<u32, u16>,
) -> BTreeMap<u32, BTreeMap<String, String>> {
    row_heights
        .iter()
        .map(|(row_zero, height)| {
            let mut attrs = BTreeMap::new();
            attrs.insert(
                "get_cell.17".to_string(),
                format_twips_as_quarter_points(*height),
            );
            (row_zero + 1, attrs)
        })
        .collect()
}

fn cell_attributes_for_biff_xf(
    xf: &BiffCellStyle,
    fonts: &[BiffFontStyle],
) -> BTreeMap<String, String> {
    let mut attributes = BTreeMap::new();
    // GET.CELL metadata is derived from BIFF XF/font fields used by the
    // evaluator: 8 = horizontal alignment + 1, 19 = font height in points,
    // 24 = font color index normalized by Excel's palette offset, 38 = pattern
    // foreground color when a fill pattern exists, and 50 = vertical alignment + 1.
    attributes.insert(
        "get_cell.8".to_string(),
        (u16::from(xf.hor_align) + 1).to_string(),
    );
    attributes.insert(
        "get_cell.50".to_string(),
        (u16::from(xf.vert_align) + 1).to_string(),
    );
    if let Some(font) = fonts.get(xf.font_index) {
        if font.height_twips != 0 {
            attributes.insert(
                "get_cell.19".to_string(),
                format_twips_as_trimmed_points(font.height_twips),
            );
        }
        let color = if font.color_index > 7 {
            font.color_index - 7
        } else {
            font.color_index
        };
        attributes.insert("get_cell.24".to_string(), color.to_string());
    }
    let pattern_color = if xf.fill_pattern == 0 {
        0
    } else if xf.pattern_color_index > 7 {
        xf.pattern_color_index - 7
    } else {
        xf.pattern_color_index
    };
    attributes.insert("get_cell.38".to_string(), pattern_color.to_string());
    attributes
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::build_biff_row_attributes;

    #[test]
    fn builds_biff_row_height_attributes() {
        let mut row_heights = BTreeMap::new();
        row_heights.insert(0, 255);

        let attrs = build_biff_row_attributes(&row_heights);

        assert_eq!(
            attrs
                .get(&1)
                .and_then(|row_attrs| row_attrs.get("get_cell.17"))
                .map(String::as_str),
            Some("12.75")
        );
    }
}
