use std::collections::HashMap;
use std::io::{Read, Seek};

use crate::detect::{DocuCoreError, Result};
use crate::excel::{
    CellFormat, SheetType, builtin_format_by_code, detect_custom_number_format, excel_error_text,
    format_f64, format_rk_value,
};
use crate::ooxml::{
    OoxmlRelationship, OoxmlRelationshipKind, read_zip_bytes, relationship_target_for_kind,
};

// [MS-XLSB] record streams encode the record type and byte length as compact
// variable-length integers before each payload.
pub const BRT_ROW_HDR: u16 = 0x0000;
pub const BRT_CELL_RK: u16 = 0x0002;
pub const BRT_CELL_ERROR: u16 = 0x0003;
pub const BRT_CELL_BOOL: u16 = 0x0004;
pub const BRT_CELL_REAL: u16 = 0x0005;
pub const BRT_CELL_ST: u16 = 0x0006;
pub const BRT_CELL_ISST: u16 = 0x0007;
pub const BRT_FMLA_STRING: u16 = 0x0008;
pub const BRT_FMLA_NUM: u16 = 0x0009;
pub const BRT_FMLA_BOOL: u16 = 0x000A;
pub const BRT_FMLA_ERROR: u16 = 0x000B;
pub const BRT_SST_ITEM: u16 = 0x0013;
pub const BRT_FRT_BEGIN: u16 = 0x0023;
pub const BRT_NAME: u16 = 0x0027;
pub const BRT_FMT: u16 = 0x002C;
pub const BRT_XF: u16 = 0x002F;
pub const BRT_DVAL: u16 = 0x0040;
pub const BRT_END_SHEET_DATA: u16 = 0x0092;
pub const BRT_WB_PROP: u16 = 0x0099;
pub const BRT_BUNDLE_SH: u16 = 0x009C;
pub const BRT_EXTERN_SHEET: u16 = 0x016A;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct XlsbRecord<'a> {
    pub typ: u16,
    pub data: &'a [u8],
}

pub struct XlsbRecordIter<'a> {
    data: &'a [u8],
    offset: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XlsbBundleSheet {
    pub rel_id: String,
    pub name: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XlsbResolvedSheet {
    pub rel_id: String,
    pub name: String,
    pub path: String,
    pub path_kind: XlsbSheetPathKind,
    pub relationship_missing: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XlsbMissingRelationship {
    Skip,
    UseRelationshipIdAsPath,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct XlsbWorkbookMetadata {
    pub sheets: Vec<XlsbBundleSheet>,
    pub is_1904: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum XlsbSheetPathKind {
    Worksheet,
    Macro,
    Dialog,
    Chart,
    Unknown(Option<String>),
}

impl XlsbSheetPathKind {
    pub fn sheet_type(&self) -> Option<SheetType> {
        match self {
            Self::Worksheet => Some(SheetType::Worksheet),
            Self::Macro => Some(SheetType::Macro),
            Self::Dialog => Some(SheetType::Unknown("dialog".to_string())),
            Self::Chart => Some(SheetType::Unknown("chart".to_string())),
            Self::Unknown(_) => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XlsbCachedCell {
    pub col: u32,
    pub value: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XlsbSharedStringCell {
    pub col: u32,
    pub index: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XlsbFormulaCell<'a> {
    pub col: u32,
    pub value: Option<String>,
    pub formula_data: &'a [u8],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XlsbDefinedName<'a> {
    pub name: String,
    pub formula_data: &'a [u8],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct XlsbExternSheetRef {
    pub itab_first: i32,
}

pub fn parse_xlsb_row_header(data: &[u8]) -> Option<u32> {
    if data.len() < 4 {
        return None;
    }
    // [MS-XLSB] BrtRowHdr begins with the zero-based row index (`rw`).
    Some(read_u32(data))
}

pub fn parse_xlsb_extern_sheet_refs(data: &[u8]) -> Vec<XlsbExternSheetRef> {
    if data.len() < 4 {
        return Vec::new();
    }
    // [MS-XLSB] BrtExternSheet starts with a count, followed by 12-byte XTI
    // records. XLM formula rendering only needs each XTI's itabFirst field.
    let count = read_u32(data) as usize;
    data[4..]
        .chunks_exact(12)
        .take(count)
        .map(|xti| XlsbExternSheetRef {
            itab_first: read_i32(&xti[4..8]),
        })
        .collect()
}

pub fn parse_xlsb_defined_name(data: &[u8]) -> Result<Option<XlsbDefinedName<'_>>> {
    if data.len() < 9 {
        return Ok(None);
    }
    // [MS-XLSB] BrtName stores flags/scope metadata before the XLWideString
    // name, followed by the formula byte count and formula token bytes.
    let (name, name_len) = decode_xlsb_wide_string(&data[9..])?;
    ensure_len(data, 13 + name_len, "BrtName formula length")?;
    let formula_len = read_u32(&data[9 + name_len..]) as usize;
    let formula_start = 13 + name_len;
    ensure_len(data, formula_start + formula_len, "BrtName formula bytes")?;
    Ok(Some(XlsbDefinedName {
        name,
        formula_data: &data[formula_start..formula_start + formula_len],
    }))
}

impl<'a> XlsbRecordIter<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0 }
    }

    fn read_var_u16(&mut self) -> Result<Option<u16>> {
        if self.offset >= self.data.len() {
            return Ok(None);
        }
        let first = self.data[self.offset];
        self.offset += 1;
        if first & 0x80 == 0 {
            return Ok(Some(first as u16));
        }
        ensure_len(&self.data[self.offset..], 1, "XLSB record type")?;
        let second = self.data[self.offset];
        self.offset += 1;
        Ok(Some(
            ((first & 0x7F) as u16) + (((second & 0x7F) as u16) << 7),
        ))
    }

    fn read_var_usize(&mut self) -> Result<usize> {
        let mut shift = 0usize;
        let mut value = 0usize;
        for _ in 0..4 {
            ensure_len(&self.data[self.offset..], 1, "XLSB record length")?;
            let byte = self.data[self.offset];
            self.offset += 1;
            value += ((byte & 0x7F) as usize) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
            shift += 7;
        }
        Ok(value)
    }
}

impl<'a> Iterator for XlsbRecordIter<'a> {
    type Item = Result<XlsbRecord<'a>>;

    fn next(&mut self) -> Option<Self::Item> {
        let typ = match self.read_var_u16() {
            Ok(Some(value)) => value,
            Ok(None) => return None,
            Err(error) => return Some(Err(error)),
        };
        let len = match self.read_var_usize() {
            Ok(value) => value,
            Err(error) => return Some(Err(error)),
        };
        if self.data.len() < self.offset + len {
            return Some(Err(DocuCoreError::InvalidInput(format!(
                "XLSB record 0x{typ:04X} length extends past stream"
            ))));
        }
        let data = &self.data[self.offset..self.offset + len];
        self.offset += len;
        Some(Ok(XlsbRecord { typ, data }))
    }
}

pub fn decode_xlsb_wide_string(bytes: &[u8]) -> Result<(String, usize)> {
    ensure_len(bytes, 4, "XLSB wide string length")?;
    let char_count = u32::from_le_bytes(bytes[..4].try_into().expect("caller checked length"));
    decode_xlsb_utf16_units(&bytes[4..], char_count as usize).map(|(text, used)| (text, used + 4))
}

pub fn decode_xlsb_utf16_units(bytes: &[u8], char_count: usize) -> Result<(String, usize)> {
    let byte_count = char_count
        .checked_mul(2)
        .ok_or_else(|| DocuCoreError::InvalidInput("UTF-16 string length overflow".to_string()))?;
    ensure_len(bytes, byte_count, "UTF-16 string")?;
    let (text, _, _) = encoding_rs::UTF_16LE.decode(&bytes[..byte_count]);
    Ok((text.into_owned(), byte_count))
}

pub fn parse_xlsb_shared_strings(bytes: &[u8]) -> Result<Vec<String>> {
    let mut strings = Vec::new();
    for record in XlsbRecordIter::new(bytes) {
        let record = record?;
        if record.typ == BRT_SST_ITEM && record.data.len() > 1 {
            // [MS-XLSB] BrtSSTItem starts with a flags byte, followed by an
            // XLWideString payload.
            let (text, _) = decode_xlsb_wide_string(&record.data[1..])?;
            strings.push(text);
        }
    }
    Ok(strings)
}

pub fn parse_xlsb_styles(bytes: &[u8]) -> Result<Vec<CellFormat>> {
    let mut formats = Vec::new();
    let mut number_formats = std::collections::HashMap::new();
    for record in XlsbRecordIter::new(bytes) {
        let record = record?;
        match record.typ {
            BRT_FMT => {
                if record.data.len() >= 2 {
                    // [MS-XLSB] BrtFmt stores the custom number-format id
                    // followed by an XLWideString format code.
                    if let Ok((text, _)) = decode_xlsb_wide_string(&record.data[2..]) {
                        number_formats
                            .insert(read_u16(record.data), detect_custom_number_format(&text));
                    }
                }
            }
            BRT_XF => {
                if record.data.len() >= 4 {
                    // [MS-XLSB] BrtXF stores the number-format id at offset 2.
                    let format_code = read_u16(&record.data[2..4]);
                    let format = match builtin_format_by_code(format_code) {
                        CellFormat::Other => number_formats
                            .get(&format_code)
                            .copied()
                            .unwrap_or(CellFormat::Other),
                        value => value,
                    };
                    formats.push(format);
                }
            }
            _ => {}
        }
    }
    Ok(formats)
}

pub fn read_xlsb_shared_strings_part<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    path_cache: &HashMap<String, String>,
    workbook_path: &str,
    relationships: &[OoxmlRelationship],
) -> Result<Vec<String>> {
    let shared_path = relationship_target_for_kind(
        workbook_path,
        relationships,
        OoxmlRelationshipKind::SharedStrings,
        "sharedStrings.bin",
    );
    let Some(bytes) = read_zip_bytes(archive, path_cache, shared_path.as_ref())? else {
        return Ok(Vec::new());
    };
    parse_xlsb_shared_strings(&bytes)
}

pub fn read_xlsb_styles_part<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    path_cache: &HashMap<String, String>,
    workbook_path: &str,
    relationships: &[OoxmlRelationship],
) -> Result<Vec<CellFormat>> {
    let styles_path = relationship_target_for_kind(
        workbook_path,
        relationships,
        OoxmlRelationshipKind::Styles,
        "styles.bin",
    );
    let Some(bytes) = read_zip_bytes(archive, path_cache, styles_path.as_ref())? else {
        return Ok(Vec::new());
    };
    parse_xlsb_styles(&bytes)
}

pub fn parse_xlsb_bundle_sheet(data: &[u8]) -> Result<Option<XlsbBundleSheet>> {
    // [MS-XLSB] BrtBundleSh stores relationship id length at offset 0x08,
    // followed by a UTF-16 relationship id and XLWideString sheet name.
    ensure_len(data, 12, "BrtBundleSh")?;
    let rel_char_count = read_u32(&data[8..12]);
    if rel_char_count == 0xFFFF_FFFF {
        return Ok(None);
    }
    let rel_byte_count = (rel_char_count as usize).checked_mul(2).ok_or_else(|| {
        DocuCoreError::InvalidInput("BrtBundleSh relationship id length overflow".to_string())
    })?;
    let name_start = 12usize.checked_add(rel_byte_count).ok_or_else(|| {
        DocuCoreError::InvalidInput("BrtBundleSh relationship id length overflow".to_string())
    })?;
    ensure_len(data, name_start, "BrtBundleSh relationship id")?;
    let (rel_id, _) = decode_xlsb_utf16_units(&data[12..name_start], rel_char_count as usize)?;
    let (name, _) = decode_xlsb_wide_string(&data[name_start..])?;
    Ok(Some(XlsbBundleSheet { rel_id, name }))
}

pub fn parse_xlsb_workbook_metadata(bytes: &[u8]) -> Result<XlsbWorkbookMetadata> {
    let mut metadata = XlsbWorkbookMetadata::default();
    for record in XlsbRecordIter::new(bytes) {
        let record = record?;
        match record.typ {
            BRT_WB_PROP if !record.data.is_empty() => {
                // [MS-XLSB] BrtWbProp f1904DateSystem flag is bit 0.
                metadata.is_1904 = record.data[0] & 0x01 != 0;
            }
            BRT_BUNDLE_SH => {
                if let Some(sheet) = parse_xlsb_bundle_sheet(record.data)? {
                    metadata.sheets.push(sheet);
                }
            }
            _ => {}
        }
    }
    Ok(metadata)
}

pub fn classify_xlsb_sheet_path(path: &str) -> XlsbSheetPathKind {
    // [MS-XLSB] sheet relationship targets conventionally live below
    // xl/worksheets, xl/macrosheets, xl/dialogsheets, or xl/chartsheets.
    match path.split('/').nth(1) {
        Some("worksheets") => XlsbSheetPathKind::Worksheet,
        Some("macrosheets") => XlsbSheetPathKind::Macro,
        Some("dialogsheets") => XlsbSheetPathKind::Dialog,
        Some("chartsheets") => XlsbSheetPathKind::Chart,
        other => XlsbSheetPathKind::Unknown(other.map(str::to_string)),
    }
}

pub fn resolve_xlsb_bundle_sheets(
    sheets: impl IntoIterator<Item = XlsbBundleSheet>,
    relationships: &[OoxmlRelationship],
    missing_relationship: XlsbMissingRelationship,
) -> Vec<XlsbResolvedSheet> {
    let relationship_targets = relationships
        .iter()
        .map(|rel| (rel.id.as_str(), rel.target.as_str()))
        .collect::<HashMap<_, _>>();

    sheets
        .into_iter()
        .filter_map(|sheet| {
            let (path, relationship_missing) = match relationship_targets.get(sheet.rel_id.as_str())
            {
                Some(path) => ((*path).to_string(), false),
                None if missing_relationship == XlsbMissingRelationship::Skip => return None,
                None => (sheet.rel_id.clone(), true),
            };
            Some(XlsbResolvedSheet {
                rel_id: sheet.rel_id,
                name: sheet.name,
                path_kind: classify_xlsb_sheet_path(&path),
                path,
                relationship_missing,
            })
        })
        .collect()
}

pub fn parse_xlsb_rk_cell(
    data: &[u8],
    formats: &[CellFormat],
    is_1904: bool,
) -> Result<XlsbCachedCell> {
    ensure_len(data, 12, "BrtCellRk")?;
    Ok(XlsbCachedCell {
        col: read_u32(data),
        value: format_rk_value(
            data[8..12].try_into().expect("caller checked length"),
            xlsb_cell_format(formats, data),
            is_1904,
        ),
    })
}

pub fn parse_xlsb_error_cell(data: &[u8]) -> Result<XlsbCachedCell> {
    ensure_len(data, 9, "BrtCellError")?;
    Ok(XlsbCachedCell {
        col: read_u32(data),
        value: xlsb_error_text(data[8])?.to_string(),
    })
}

pub fn parse_xlsb_bool_cell(data: &[u8]) -> Result<XlsbCachedCell> {
    ensure_len(data, 9, "BrtCellBool")?;
    Ok(XlsbCachedCell {
        col: read_u32(data),
        value: (data[8] != 0).to_string(),
    })
}

pub fn parse_xlsb_real_cell(
    data: &[u8],
    formats: &[CellFormat],
    is_1904: bool,
) -> Result<XlsbCachedCell> {
    ensure_len(data, 16, "BrtCellReal")?;
    Ok(XlsbCachedCell {
        col: read_u32(data),
        value: format_f64(
            read_f64(&data[8..16]),
            xlsb_cell_format(formats, data),
            is_1904,
        ),
    })
}

pub fn parse_xlsb_string_cell(data: &[u8]) -> Result<XlsbCachedCell> {
    ensure_len(data, 12, "BrtCellSt")?;
    let (value, _) = decode_xlsb_wide_string(&data[8..])?;
    Ok(XlsbCachedCell {
        col: read_u32(data),
        value,
    })
}

pub fn parse_xlsb_shared_string_cell(data: &[u8]) -> Result<XlsbSharedStringCell> {
    ensure_len(data, 12, "BrtCellIsst")?;
    Ok(XlsbSharedStringCell {
        col: read_u32(data),
        index: read_u32(&data[8..12]) as usize,
    })
}

pub fn parse_xlsb_formula_cached_value<'a>(
    typ: u16,
    data: &'a [u8],
    formats: &[CellFormat],
    is_1904: bool,
) -> Result<XlsbFormulaCell<'a>> {
    ensure_len(data, 4, "XLSB formula cell column")?;
    let col = read_u32(data);
    let (value, formula_data) = match typ {
        BRT_FMLA_STRING => {
            ensure_len(data, 14, "BrtFmlaString")?;
            let char_count = read_u32(&data[8..]) as usize;
            let formula_offset = 14usize
                .checked_add(char_count.checked_mul(2).ok_or_else(|| {
                    DocuCoreError::InvalidInput("BrtFmlaString length overflow".to_string())
                })?)
                .ok_or_else(|| {
                    DocuCoreError::InvalidInput("BrtFmlaString length overflow".to_string())
                })?;
            ensure_len(data, formula_offset, "BrtFmlaString formula offset")?;
            let (value, _) = decode_xlsb_wide_string(&data[8..])?;
            (Some(value), &data[formula_offset..])
        }
        BRT_FMLA_NUM => {
            ensure_len(data, 18, "BrtFmlaNum")?;
            (
                Some(format_f64(
                    read_f64(&data[8..16]),
                    xlsb_cell_format(formats, data),
                    is_1904,
                )),
                &data[18..],
            )
        }
        BRT_FMLA_BOOL => {
            ensure_len(data, 11, "BrtFmlaBool")?;
            (Some((data[8] != 0).to_string()), &data[11..])
        }
        BRT_FMLA_ERROR => {
            ensure_len(data, 11, "BrtFmlaError")?;
            (Some(xlsb_error_text(data[8])?.to_string()), &data[11..])
        }
        other => {
            return Err(DocuCoreError::InvalidInput(format!(
                "unsupported XLSB formula cached-value record 0x{other:04X}"
            )));
        }
    };
    Ok(XlsbFormulaCell {
        col,
        value,
        formula_data,
    })
}

pub fn parse_xlsb_formula_token_bytes(data: &[u8]) -> Result<&[u8]> {
    // [MS-XLSB] formula cached-value records store a 4-byte formula byte count
    // before the RPN token bytes.
    ensure_len(data, 4, "XLSB formula length")?;
    let formula_len = read_u32(data) as usize;
    ensure_len(&data[4..], formula_len, "XLSB formula bytes")?;
    Ok(&data[4..4 + formula_len])
}

pub fn xlsb_cell_format<'a>(formats: &'a [CellFormat], data: &[u8]) -> Option<&'a CellFormat> {
    if data.len() < 7 {
        return None;
    }
    let style_ref = u32::from_le_bytes([data[4], data[5], data[6], 0]);
    formats.get(style_ref as usize)
}

pub fn xlsb_error_text(code: u8) -> Result<&'static str> {
    excel_error_text(code).ok_or_else(|| {
        DocuCoreError::InvalidInput(format!("unsupported XLSB error code 0x{code:02X}"))
    })
}

fn ensure_len(data: &[u8], needed: usize, context: &str) -> Result<()> {
    if data.len() < needed {
        return Err(DocuCoreError::InvalidInput(format!(
            "truncated {context}: need {needed} bytes, have {}",
            data.len()
        )));
    }
    Ok(())
}

fn read_u16(data: &[u8]) -> u16 {
    u16::from_le_bytes(data[..2].try_into().expect("caller checked length"))
}

fn read_u32(data: &[u8]) -> u32 {
    u32::from_le_bytes(data[..4].try_into().expect("caller checked length"))
}

fn read_i32(data: &[u8]) -> i32 {
    i32::from_le_bytes(data[..4].try_into().expect("caller checked length"))
}

fn read_f64(data: &[u8]) -> f64 {
    f64::from_le_bytes(data[..8].try_into().expect("caller checked length"))
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use zip::write::SimpleFileOptions;
    use zip::{ZipArchive, ZipWriter};

    use super::{
        BRT_BUNDLE_SH, BRT_CELL_RK, BRT_FMLA_NUM, BRT_SST_ITEM, BRT_WB_PROP, BRT_XF,
        XlsbBundleSheet, XlsbMissingRelationship, XlsbRecordIter, classify_xlsb_sheet_path,
        decode_xlsb_utf16_units, decode_xlsb_wide_string, parse_xlsb_bool_cell,
        parse_xlsb_bundle_sheet, parse_xlsb_defined_name, parse_xlsb_extern_sheet_refs,
        parse_xlsb_formula_cached_value, parse_xlsb_formula_token_bytes, parse_xlsb_real_cell,
        parse_xlsb_row_header, parse_xlsb_shared_string_cell, parse_xlsb_shared_strings,
        parse_xlsb_styles, parse_xlsb_workbook_metadata, read_xlsb_shared_strings_part,
        read_xlsb_styles_part, resolve_xlsb_bundle_sheets,
    };
    use crate::excel::{CellFormat, SheetType};
    use crate::ooxml::{build_zip_path_cache, parse_relationships, relationship_part_for_source};
    use crate::xlsb::XlsbSheetPathKind;

    #[test]
    fn iterates_variable_length_xlsb_records() {
        let bytes = [0x02, 0x01, 0xAA, 0x9C, 0x01, 0x02, 0xBB, 0xCC];
        let records = XlsbRecordIter::new(&bytes)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        assert_eq!(records.len(), 2);
        assert_eq!(records[0].typ, BRT_CELL_RK);
        assert_eq!(records[0].data, &[0xAA]);
        assert_eq!(records[1].typ, BRT_BUNDLE_SH);
        assert_eq!(records[1].data, &[0xBB, 0xCC]);
    }

    #[test]
    fn decodes_xlsb_wide_strings() {
        let mut bytes = 2u32.to_le_bytes().to_vec();
        bytes.extend_from_slice(&('O' as u16).to_le_bytes());
        bytes.extend_from_slice(&('K' as u16).to_le_bytes());

        assert_eq!(
            decode_xlsb_wide_string(&bytes).unwrap(),
            ("OK".to_string(), 8)
        );
    }

    #[test]
    fn decodes_fixed_count_xlsb_utf16_units() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&('r' as u16).to_le_bytes());
        bytes.extend_from_slice(&('1' as u16).to_le_bytes());
        bytes.extend_from_slice(&('!' as u16).to_le_bytes());

        assert_eq!(
            decode_xlsb_utf16_units(&bytes, 2).unwrap(),
            ("r1".to_string(), 4)
        );
    }

    #[test]
    fn parses_xlsb_shared_string_items() {
        let mut item = vec![0];
        item.extend_from_slice(&2u32.to_le_bytes());
        item.extend_from_slice(&('O' as u16).to_le_bytes());
        item.extend_from_slice(&('K' as u16).to_le_bytes());

        let mut record = vec![BRT_SST_ITEM as u8, item.len() as u8];
        record.extend_from_slice(&item);

        assert_eq!(
            parse_xlsb_shared_strings(&record).unwrap(),
            vec!["OK".to_string()]
        );
    }

    #[test]
    fn parses_xlsb_custom_and_builtin_styles() {
        fn record(typ: u8, data: &[u8]) -> Vec<u8> {
            let mut record = vec![typ, data.len() as u8];
            record.extend_from_slice(data);
            record
        }

        let mut custom_format = 165u16.to_le_bytes().to_vec();
        custom_format.extend_from_slice(&10u32.to_le_bytes());
        for unit in "yyyy-mm-dd".encode_utf16() {
            custom_format.extend_from_slice(&unit.to_le_bytes());
        }

        let mut bytes = record(0x2C, &custom_format);
        bytes.extend(record(BRT_XF as u8, &[0, 0, 165, 0]));
        bytes.extend(record(BRT_XF as u8, &[0, 0, 46, 0]));
        bytes.extend(record(BRT_XF as u8, &[0, 0, 0, 0]));

        assert_eq!(
            parse_xlsb_styles(&bytes).unwrap(),
            vec![
                CellFormat::DateTime,
                CellFormat::TimeDelta,
                CellFormat::Other,
            ]
        );
    }

    #[test]
    fn reads_xlsb_related_shared_string_and_style_parts() {
        fn record(typ: u8, data: &[u8]) -> Vec<u8> {
            let mut record = vec![typ, data.len() as u8];
            record.extend_from_slice(data);
            record
        }

        let workbook_path = "xl/custom/book.bin";
        let rels_path = relationship_part_for_source(workbook_path);
        let rels_xml = r#"
            <Relationships>
              <Relationship Id="rId1"
                Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings"
                Target="../sharedStrings.bin"/>
              <Relationship Id="rId2"
                Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles"
                Target="../styles.bin"/>
            </Relationships>
        "#;

        let mut shared_item = vec![0];
        shared_item.extend_from_slice(&2u32.to_le_bytes());
        shared_item.extend_from_slice(&('O' as u16).to_le_bytes());
        shared_item.extend_from_slice(&('K' as u16).to_le_bytes());

        let mut raw = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut raw);
            let options = SimpleFileOptions::default();
            zip.start_file("xl/sharedStrings.bin", options).unwrap();
            zip.write_all(&record(BRT_SST_ITEM as u8, &shared_item))
                .unwrap();
            zip.start_file("xl/styles.bin", options).unwrap();
            zip.write_all(&record(BRT_XF as u8, &[0, 0, 14, 0]))
                .unwrap();
            zip.finish().unwrap();
        }
        raw.set_position(0);
        let mut archive = ZipArchive::new(raw).unwrap();
        let path_cache = build_zip_path_cache(&archive);
        let relationships = parse_relationships(&rels_path, rels_xml);

        assert_eq!(
            read_xlsb_shared_strings_part(&mut archive, &path_cache, workbook_path, &relationships)
                .unwrap(),
            vec!["OK".to_string()]
        );
        assert_eq!(
            read_xlsb_styles_part(&mut archive, &path_cache, workbook_path, &relationships)
                .unwrap(),
            vec![CellFormat::DateTime]
        );
    }

    #[test]
    fn parses_xlsb_bundle_sheet_relationship_and_name() {
        let mut data = vec![0; 8];
        data.extend_from_slice(&4u32.to_le_bytes());
        for unit in "rId1".encode_utf16() {
            data.extend_from_slice(&unit.to_le_bytes());
        }
        data.extend_from_slice(&5u32.to_le_bytes());
        for unit in "Macro".encode_utf16() {
            data.extend_from_slice(&unit.to_le_bytes());
        }

        let sheet = parse_xlsb_bundle_sheet(&data).unwrap().unwrap();

        assert_eq!(sheet.rel_id, "rId1");
        assert_eq!(sheet.name, "Macro");
    }

    #[test]
    fn parses_xlsb_workbook_metadata() {
        fn record(typ: u16, data: &[u8]) -> Vec<u8> {
            let mut record = if typ < 0x80 {
                vec![typ as u8]
            } else {
                vec![(typ as u8 & 0x7F) | 0x80, (typ >> 7) as u8]
            };
            record.push(data.len() as u8);
            record.extend_from_slice(data);
            record
        }

        let mut bundle = vec![0; 8];
        bundle.extend_from_slice(&4u32.to_le_bytes());
        for unit in "rId1".encode_utf16() {
            bundle.extend_from_slice(&unit.to_le_bytes());
        }
        bundle.extend_from_slice(&5u32.to_le_bytes());
        for unit in "Macro".encode_utf16() {
            bundle.extend_from_slice(&unit.to_le_bytes());
        }

        let mut bytes = record(BRT_WB_PROP, &[1]);
        bytes.extend(record(BRT_BUNDLE_SH, &bundle));

        let metadata = parse_xlsb_workbook_metadata(&bytes).unwrap();

        assert!(metadata.is_1904);
        assert_eq!(metadata.sheets.len(), 1);
        assert_eq!(metadata.sheets[0].rel_id, "rId1");
        assert_eq!(metadata.sheets[0].name, "Macro");
    }

    #[test]
    fn classifies_xlsb_sheet_paths() {
        assert_eq!(
            classify_xlsb_sheet_path("xl/worksheets/sheet1.bin"),
            XlsbSheetPathKind::Worksheet
        );
        assert_eq!(
            classify_xlsb_sheet_path("xl/macrosheets/sheet1.bin"),
            XlsbSheetPathKind::Macro
        );
        assert_eq!(
            classify_xlsb_sheet_path("xl/dialogsheets/sheet1.bin"),
            XlsbSheetPathKind::Dialog
        );
        assert_eq!(
            classify_xlsb_sheet_path("xl/chartsheets/sheet1.bin"),
            XlsbSheetPathKind::Chart
        );
        assert_eq!(
            classify_xlsb_sheet_path("xl/custom/sheet1.bin"),
            XlsbSheetPathKind::Unknown(Some("custom".to_string()))
        );
    }

    #[test]
    fn xlsb_sheet_path_kinds_project_to_shared_sheet_types() {
        assert_eq!(
            XlsbSheetPathKind::Worksheet.sheet_type(),
            Some(SheetType::Worksheet)
        );
        assert_eq!(
            XlsbSheetPathKind::Macro.sheet_type(),
            Some(SheetType::Macro)
        );
        assert_eq!(
            XlsbSheetPathKind::Dialog.sheet_type(),
            Some(SheetType::Unknown("dialog".to_string()))
        );
        assert_eq!(
            XlsbSheetPathKind::Chart.sheet_type(),
            Some(SheetType::Unknown("chart".to_string()))
        );
        assert_eq!(
            XlsbSheetPathKind::Unknown(Some("custom".to_string())).sheet_type(),
            None
        );
    }

    #[test]
    fn resolves_xlsb_bundle_sheets_through_workbook_relationships() {
        let sheets = vec![
            XlsbBundleSheet {
                rel_id: "rId1".to_string(),
                name: "Sheet1".to_string(),
            },
            XlsbBundleSheet {
                rel_id: "missing".to_string(),
                name: "Ghost".to_string(),
            },
        ];
        let relationships = parse_relationships(
            "xl/_rels/workbook.bin.rels",
            r#"<Relationships>
                <Relationship
                    Id="rId1"
                    Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet"
                    Target="worksheets/sheet1.bin"/>
            </Relationships>"#,
        );

        let resolved = resolve_xlsb_bundle_sheets(
            sheets.clone(),
            &relationships,
            XlsbMissingRelationship::Skip,
        );
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].name, "Sheet1");
        assert_eq!(resolved[0].path, "xl/worksheets/sheet1.bin");
        assert_eq!(resolved[0].path_kind, XlsbSheetPathKind::Worksheet);

        let fallback = resolve_xlsb_bundle_sheets(
            sheets,
            &relationships,
            XlsbMissingRelationship::UseRelationshipIdAsPath,
        );
        assert_eq!(fallback.len(), 2);
        assert_eq!(fallback[1].rel_id, "missing");
        assert_eq!(fallback[1].path, "missing");
        assert_eq!(fallback[1].path_kind, XlsbSheetPathKind::Unknown(None));
        assert!(fallback[1].relationship_missing);
    }

    #[test]
    fn parses_xlsb_cached_cell_payloads() {
        let mut boolean = vec![2, 0, 0, 0, 0, 0, 0, 0];
        boolean.push(1);
        assert_eq!(parse_xlsb_bool_cell(&boolean).unwrap().col, 2);
        assert_eq!(parse_xlsb_bool_cell(&boolean).unwrap().value, "true");

        let mut real = vec![3, 0, 0, 0, 1, 0, 0, 0];
        real.extend_from_slice(&2.0f64.to_le_bytes());
        assert_eq!(
            parse_xlsb_real_cell(&real, &[CellFormat::Other, CellFormat::DateTime], false)
                .unwrap()
                .value,
            "1900-01-01"
        );

        let mut shared = vec![4, 0, 0, 0, 0, 0, 0, 0];
        shared.extend_from_slice(&7u32.to_le_bytes());
        assert_eq!(parse_xlsb_shared_string_cell(&shared).unwrap().index, 7);
    }

    #[test]
    fn parses_xlsb_row_header() {
        assert_eq!(parse_xlsb_row_header(&9u32.to_le_bytes()), Some(9));
        assert_eq!(parse_xlsb_row_header(&[1, 2, 3]), None);
    }

    #[test]
    fn parses_xlsb_extern_sheet_xti_refs() {
        let mut data = 3u32.to_le_bytes().to_vec();
        data.extend_from_slice(&[0, 0, 0, 0]);
        data.extend_from_slice(&(-2i32).to_le_bytes());
        data.extend_from_slice(&[0, 0, 0, 0]);
        data.extend_from_slice(&[0, 0, 0, 0]);
        data.extend_from_slice(&5i32.to_le_bytes());
        data.extend_from_slice(&[0, 0, 0, 0]);
        data.extend_from_slice(&[0xAA, 0xBB]);

        let refs = parse_xlsb_extern_sheet_refs(&data);

        assert_eq!(refs.len(), 2);
        assert_eq!(refs[0].itab_first, -2);
        assert_eq!(refs[1].itab_first, 5);
        assert!(parse_xlsb_extern_sheet_refs(&[1, 2, 3]).is_empty());
    }

    #[test]
    fn parses_xlsb_defined_name_shell() {
        let mut data = vec![0; 9];
        data.extend_from_slice(&5u32.to_le_bytes());
        for unit in "Auto1".encode_utf16() {
            data.extend_from_slice(&unit.to_le_bytes());
        }
        data.extend_from_slice(&3u32.to_le_bytes());
        data.extend_from_slice(&[0xAA, 0xBB, 0xCC]);

        let parsed = parse_xlsb_defined_name(&data).unwrap().unwrap();

        assert_eq!(parsed.name, "Auto1");
        assert_eq!(parsed.formula_data, &[0xAA, 0xBB, 0xCC]);
        assert!(parse_xlsb_defined_name(&[0; 8]).unwrap().is_none());
        assert!(parse_xlsb_defined_name(&data[..data.len() - 1]).is_err());
    }

    #[test]
    fn splits_xlsb_formula_cached_value_from_formula_payload() {
        let mut data = vec![1, 0, 0, 0, 0, 0, 0, 0];
        data.extend_from_slice(&42.0f64.to_le_bytes());
        data.extend_from_slice(&[0, 0]);
        data.extend_from_slice(&3u32.to_le_bytes());
        data.extend_from_slice(&[0xAA, 0xBB, 0xCC]);

        let parsed = parse_xlsb_formula_cached_value(BRT_FMLA_NUM, &data, &[], false).unwrap();

        assert_eq!(parsed.col, 1);
        assert_eq!(parsed.value.as_deref(), Some("42"));
        assert_eq!(parsed.formula_data, &[3, 0, 0, 0, 0xAA, 0xBB, 0xCC]);
        assert_eq!(
            parse_xlsb_formula_token_bytes(parsed.formula_data).unwrap(),
            &[0xAA, 0xBB, 0xCC]
        );
        assert!(parse_xlsb_formula_token_bytes(&[1, 2, 3]).is_err());
        assert!(parse_xlsb_formula_token_bytes(&[3, 0, 0, 0, 0xAA]).is_err());
    }
}
