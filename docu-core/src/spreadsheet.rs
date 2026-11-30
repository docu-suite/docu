use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::Path;

use crate::biff::{
    BiffCellStyle, BiffRecord, BiffRecordIter, BiffTextEncoding, BiffVersion, RECORD_BOOL_ERR,
    RECORD_BOUND_SHEET8, RECORD_CODE_PAGE, RECORD_DATE_MODE, RECORD_EOF, RECORD_FORMAT,
    RECORD_FORMULA, RECORD_FORMULA_STRING, RECORD_LABEL, RECORD_LABEL_SST, RECORD_MUL_RK,
    RECORD_NUMBER, RECORD_RK, RECORD_SST, RECORD_XF, biff_cell_formats, is_biff_bof_record,
    looks_like_raw_biff_workbook, parse_biff_bool_error_cell, parse_biff_bound_sheet,
    parse_biff_cell_format, parse_biff_cell_style, parse_biff_codepage, parse_biff_date_mode,
    parse_biff_formula_cell, parse_biff_label_cell, parse_biff_mul_rk_cells,
    parse_biff_number_cell, parse_biff_rk_cell, parse_biff_shared_string_cell,
    parse_biff_shared_strings, parse_biff_string, parse_biff_version,
    read_biff_workbook_stream_from_cfb,
};
use crate::crypto::{decrypt_xls_workbook_stream, xls_workbook_password_scheme};
use crate::detect::{DocuCoreError, DocumentFormat, Result, analyze_document_bytes};
use crate::excel::{Cell, CellFormat, Sheet, SheetType, index_to_column, parse_cell_addr};
use crate::ooxml::{
    OoxmlRelationship, ZIP_RECORD_PREFIX, binary_spreadsheet_workbook_path, build_zip_path_cache,
    decode_spreadsheet_escaped_text, parse_spreadsheet_sheet_metadata,
    parse_spreadsheet_workbook_metadata, read_content_types_part, read_relationships_part,
    read_spreadsheet_shared_strings_part, read_zip_bytes, read_zip_text,
    relationship_part_for_source, resolve_spreadsheet_workbook_sheets,
    xml_spreadsheet_workbook_path, zip_archive_from_bytes,
};
use crate::sylk::parse_sylk;
use crate::xlsb::{
    BRT_CELL_BOOL, BRT_CELL_ERROR, BRT_CELL_ISST, BRT_CELL_REAL, BRT_CELL_RK, BRT_CELL_ST,
    BRT_END_SHEET_DATA, BRT_FMLA_BOOL, BRT_FMLA_ERROR, BRT_FMLA_NUM, BRT_FMLA_STRING, BRT_ROW_HDR,
    XlsbMissingRelationship, XlsbRecordIter, parse_xlsb_bool_cell, parse_xlsb_error_cell,
    parse_xlsb_formula_cached_value, parse_xlsb_real_cell, parse_xlsb_rk_cell,
    parse_xlsb_row_header, parse_xlsb_shared_string_cell, parse_xlsb_string_cell,
    parse_xlsb_workbook_metadata, read_xlsb_shared_strings_part, read_xlsb_styles_part,
    resolve_xlsb_bundle_sheets,
};

// Shared spreadsheet extraction intentionally reads only flat text-like cached
// cell values and format-neutral sheet metadata for document host emulation.
// Richer workbook semantics, formula execution, and macro-sheet mutation stay
// in format/language-specific crates. Spec families include [ECMA-376] OOXML,
// [MS-XLSB], [MS-XLS], SYLK, and Excel 2003 XML Spreadsheet.
#[derive(Clone, Debug, Default)]
pub struct WorkbookCells {
    pub sheets: Vec<Sheet>,
}

impl WorkbookCells {
    pub fn value_cells(&self) -> impl Iterator<Item = (&str, &str, &str)> {
        self.sheets.iter().flat_map(|sheet| {
            sheet.cells.iter().filter_map(move |(addr, cell)| {
                cell.value
                    .as_deref()
                    .map(|value| (sheet.name.as_str(), addr.as_str(), value))
            })
        })
    }

    pub fn into_value_only(self) -> Self {
        let mut sheets = BTreeMap::<String, Sheet>::new();
        for sheet in self.sheets {
            let target = sheets
                .entry(sheet.name.clone())
                .or_insert_with(|| Sheet::new(sheet.name.clone(), sheet.sheet_type.clone()));
            for (addr, cell) in sheet.cells {
                if cell.value.is_some() {
                    target
                        .cells
                        .entry(addr.to_ascii_uppercase())
                        .or_insert(cell);
                }
            }
        }
        Self {
            sheets: sheets.into_values().collect(),
        }
    }
}

pub fn extract_workbook_cells_bytes(
    raw: &[u8],
    format: DocumentFormat,
    password: Option<&str>,
) -> Result<WorkbookCells> {
    match format {
        DocumentFormat::Xlsx
        | DocumentFormat::Xlsm
        | DocumentFormat::Xltx
        | DocumentFormat::Xltm
        | DocumentFormat::Xlam => extract_ooxml_workbook_cells_bytes(raw),
        DocumentFormat::SpreadsheetXml2003 => extract_spreadsheet_xml_2003_cells_bytes(raw),
        DocumentFormat::Xls => extract_binary_workbook_cells_bytes_with_password(raw, password),
        DocumentFormat::Xlsb => extract_xlsb_workbook_cells_bytes(raw),
        DocumentFormat::Sylk => extract_sylk_workbook_cells_bytes(raw),
        _ => Ok(WorkbookCells::default()),
    }
}

pub fn extract_workbook_cells(path: &Path, password: Option<&str>) -> Result<WorkbookCells> {
    let mut file = File::open(path)?;
    let mut raw = Vec::new();
    file.read_to_end(&mut raw)?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("workbook");
    let summary = analyze_document_bytes(file_name, &raw)?;
    extract_workbook_cells_bytes(&raw, summary.format, password)
}

pub fn extract_ooxml_workbook_cells(path: &Path) -> Result<WorkbookCells> {
    let mut file = File::open(path)?;
    let mut raw = Vec::new();
    file.read_to_end(&mut raw)?;
    extract_ooxml_workbook_cells_bytes(&raw)
}

pub fn extract_ooxml_workbook_cells_bytes(raw: &[u8]) -> Result<WorkbookCells> {
    // [ECMA-376] OOXML workbooks are OPC ZIP packages.
    if !raw.starts_with(ZIP_RECORD_PREFIX) {
        return Ok(WorkbookCells::default());
    }

    let mut archive = zip_archive_from_bytes(raw)?;
    // [ECMA-376] SpreadsheetML workbook, workbook relationships, and shared strings.
    let content_types = read_content_types_part(&mut archive)?.unwrap_or_default();
    let workbook_path = xml_spreadsheet_workbook_path(&content_types);
    let workbook_xml = read_zip_text(&mut archive, &workbook_path)?.unwrap_or_default();
    if workbook_xml.is_empty() {
        return Ok(WorkbookCells::default());
    }
    let rels_path = relationship_part_for_source(&workbook_path);
    let relationships = read_relationships_part(&mut archive, &rels_path)?.unwrap_or_default();
    let shared_strings =
        match read_spreadsheet_shared_strings_part(&mut archive, &workbook_path, &relationships) {
            Ok(strings) => strings.unwrap_or_default(),
            Err(DocuCoreError::Xml(_)) => Vec::new(),
            Err(error) => return Err(error),
        };
    let sheet_refs = parse_spreadsheet_workbook_metadata(&workbook_xml)
        .map(|metadata| resolve_spreadsheet_workbook_sheets(metadata.sheets, &relationships))
        .unwrap_or_default();

    let mut sheets = Vec::new();
    for sheet in sheet_refs {
        let Some(sheet_xml) = read_zip_text(&mut archive, &sheet.target)? else {
            continue;
        };
        let sheet_type = sheet
            .relationship_kind
            .spreadsheet_sheet_type()
            .unwrap_or_else(|| SheetType::Unknown("sheet".to_string()));
        sheets.push(parse_spreadsheet_sheet_cells(
            &sheet.name,
            sheet_type,
            &sheet_xml,
            &shared_strings,
        ));
    }

    Ok(WorkbookCells { sheets })
}

pub fn extract_binary_workbook_cells_bytes(raw: &[u8]) -> Result<WorkbookCells> {
    extract_binary_workbook_cells_bytes_with_password(raw, None)
}

pub fn extract_sylk_workbook_cells_bytes(raw: &[u8]) -> Result<WorkbookCells> {
    let sylk = parse_sylk(raw)?;
    let mut sheet = Sheet::new(
        "Sheet1",
        if sylk.macro_sheet {
            SheetType::Macro
        } else {
            SheetType::Worksheet
        },
    );
    for cell in sylk.cells {
        if let Some(value) = cell.value {
            let Some(column) = index_to_column(cell.col) else {
                return Err(DocuCoreError::InvalidInput(format!(
                    "invalid SYLK column index {}",
                    cell.col
                )));
            };
            let mut host_cell = Cell::new("Sheet1", column, cell.row);
            host_cell.value = Some(value);
            host_cell.formula = cell.formula;
            sheet.add_cell(host_cell);
        }
    }
    Ok(WorkbookCells {
        sheets: vec![sheet],
    })
}

pub fn extract_spreadsheet_xml_2003_cells_bytes(raw: &[u8]) -> Result<WorkbookCells> {
    // Excel 2003 XML Spreadsheet files are plain XML workbooks, not OPC/ZIP
    // SpreadsheetML packages. The shared runtime only needs cached cell text
    // and formula attributes for host-data projection.
    let text = String::from_utf8_lossy(raw);
    let document = roxmltree::Document::parse(&text)?;
    let mut workbook = WorkbookCells::default();
    for (sheet_index, worksheet) in document
        .descendants()
        .filter(|node| node.has_tag_name("Worksheet"))
        .enumerate()
    {
        let name = spreadsheet_xml_attr(&worksheet, "Name")
            .filter(|name| !name.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("Sheet{}", sheet_index + 1));
        let mut sheet = Sheet::new(name.clone(), SheetType::Worksheet);
        let mut next_row = 1u32;
        for row in worksheet
            .descendants()
            .filter(|node| node.has_tag_name("Row"))
        {
            let row_index = spreadsheet_xml_attr(&row, "Index")
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(next_row);
            next_row = row_index.saturating_add(1);
            let mut next_col = 1u32;
            for cell in row.children().filter(|node| node.has_tag_name("Cell")) {
                let col_index = spreadsheet_xml_attr(&cell, "Index")
                    .and_then(|value| value.parse::<u32>().ok())
                    .unwrap_or(next_col);
                next_col = col_index.saturating_add(1);
                let Some(column) = index_to_column(col_index) else {
                    continue;
                };
                let mut host_cell = Cell::new(name.clone(), column, row_index);
                host_cell.formula = spreadsheet_xml_attr(&cell, "Formula")
                    .filter(|value| !value.is_empty())
                    .map(str::to_string);
                host_cell.value = cell
                    .children()
                    .find(|node| node.has_tag_name("Data"))
                    .and_then(|node| node.text())
                    .map(str::to_string);
                if host_cell.formula.is_some() || host_cell.value.is_some() {
                    sheet.add_cell(host_cell);
                }
            }
        }
        workbook.sheets.push(sheet);
    }
    Ok(workbook)
}

fn spreadsheet_xml_attr<'a>(node: &roxmltree::Node<'a, '_>, name: &str) -> Option<&'a str> {
    const SPREADSHEET_XML_NS: &str = "urn:schemas-microsoft-com:office:spreadsheet";
    node.attribute((SPREADSHEET_XML_NS, name))
        .or_else(|| node.attribute(name))
}

pub fn extract_xlsb_workbook_cells_bytes(raw: &[u8]) -> Result<WorkbookCells> {
    // [MS-XLSB] workbooks are OPC packages with binary workbook and sheet parts.
    if !raw.starts_with(ZIP_RECORD_PREFIX) {
        return Ok(WorkbookCells::default());
    }

    let mut archive = zip_archive_from_bytes(raw)?;
    let path_cache = build_zip_path_cache(&archive);
    let content_types = read_content_types_part(&mut archive)?.unwrap_or_default();
    let workbook_path = binary_spreadsheet_workbook_path(&content_types);
    let rels_path = relationship_part_for_source(&workbook_path);
    let relationships = read_relationships_part(&mut archive, &rels_path)?.unwrap_or_default();
    let shared_strings =
        read_xlsb_shared_strings_part(&mut archive, &path_cache, &workbook_path, &relationships)?;
    let styles = read_xlsb_styles_part(&mut archive, &path_cache, &workbook_path, &relationships)?;
    let (sheet_refs, is_1904) =
        read_xlsb_workbook_sheets(&mut archive, &path_cache, &workbook_path, &relationships)?;

    let mut workbook = WorkbookCells::default();
    for sheet_ref in sheet_refs {
        workbook.sheets.push(read_xlsb_sheet_cells(
            &mut archive,
            &path_cache,
            &sheet_ref.path,
            &sheet_ref.name,
            sheet_ref.kind,
            &shared_strings,
            &styles,
            is_1904,
        )?);
    }
    Ok(workbook)
}

pub fn extract_binary_workbook_cells_bytes_with_password(
    raw: &[u8],
    password: Option<&str>,
) -> Result<WorkbookCells> {
    let stream = if looks_like_raw_biff_workbook(raw) {
        raw.to_vec()
    } else {
        read_biff_workbook_stream_from_cfb(Cursor::new(raw))?
    };
    if xls_workbook_password_scheme(&stream).is_ok() {
        return decrypt_and_parse_biff_workbook_cells(&stream, password, None);
    }
    match parse_biff_workbook_cells(&stream) {
        Ok(workbook) => Ok(workbook),
        Err(direct_error) => {
            decrypt_and_parse_biff_workbook_cells(&stream, password, Some(direct_error.to_string()))
        }
    }
}

fn decrypt_and_parse_biff_workbook_cells(
    stream: &[u8],
    password: Option<&str>,
    direct_error: Option<String>,
) -> Result<WorkbookCells> {
    let mut decrypt_errors = Vec::new();
    for candidate in xls_password_candidates(password) {
        match decrypt_xls_workbook_stream(stream, candidate) {
            Ok(decrypted) => match parse_biff_workbook_cells(&decrypted) {
                Ok(workbook) => return Ok(workbook),
                Err(error) => decrypt_errors.push(format!(
                    "decrypted XLS parse error with password candidate {candidate:?}: {error}"
                )),
            },
            Err(error) => decrypt_errors.push(error.to_string()),
        }
    }
    let prefix = direct_error
        .map(|error| format!("XLS parse error: {error}; "))
        .unwrap_or_default();
    Err(DocuCoreError::InvalidInput(format!(
        "{prefix}decryption failed: {}",
        decrypt_errors.join("; ")
    )))
}

fn xls_password_candidates(password: Option<&str>) -> Vec<&str> {
    match password {
        Some(password) => vec![password],
        None => vec!["VelvetSweatshop"],
    }
}

pub fn parse_spreadsheet_sheet_cells(
    name: &str,
    sheet_type: SheetType,
    xml: &str,
    shared_strings: &[String],
) -> Sheet {
    // [ECMA-376] Worksheet `c` cells use `r` for address and `t` for value type.
    let Ok(document) = roxmltree::Document::parse(xml) else {
        return Sheet::new(name, sheet_type);
    };
    let mut sheet = Sheet::new(name, sheet_type);
    if let Ok(metadata) = parse_spreadsheet_sheet_metadata(xml) {
        sheet.default_height = metadata.default_height;
        sheet.row_attributes = metadata.row_attributes;
    }
    for node in document.descendants().filter(|node| node.has_tag_name("c")) {
        let Some(addr) = node.attribute("r") else {
            continue;
        };
        let Some(cell_ref) = parse_cell_addr(addr) else {
            continue;
        };
        let cell_type = node.attribute("t").unwrap_or_default();
        let value = if cell_type == "inlineStr" {
            node.descendants()
                .filter(|child| child.has_tag_name("t"))
                .filter_map(|child| child.text())
                .collect::<String>()
        } else {
            let raw = node
                .children()
                .find(|child| child.has_tag_name("v"))
                .and_then(|child| child.text())
                .unwrap_or_default()
                .to_string();
            match cell_type {
                // [ECMA-376] `t="s"` indexes the Shared String Table.
                "s" => raw
                    .parse::<usize>()
                    .ok()
                    .and_then(|index| shared_strings.get(index).cloned())
                    .unwrap_or(raw),
                // [ECMA-376] `t="b"` stores boolean values as 0/1.
                "b" => {
                    if raw == "1" {
                        "TRUE".to_string()
                    } else {
                        "FALSE".to_string()
                    }
                }
                _ => raw,
            }
        };
        if !value.is_empty() {
            let mut cell = Cell::new(name, cell_ref.col, cell_ref.row);
            cell.value = Some(decode_spreadsheet_escaped_text(&value));
            sheet.add_cell(cell);
        }
    }
    sheet
}

#[derive(Clone, Debug)]
struct XlsbSheetRef {
    name: String,
    path: String,
    kind: SheetType,
}

fn read_xlsb_workbook_sheets<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    path_cache: &HashMap<String, String>,
    workbook_path: &str,
    relationships: &[OoxmlRelationship],
) -> Result<(Vec<XlsbSheetRef>, bool)> {
    let Some(bytes) = read_zip_bytes(archive, path_cache, workbook_path)? else {
        return Ok((Vec::new(), false));
    };
    let metadata = parse_xlsb_workbook_metadata(&bytes)?;
    let sheets = resolve_xlsb_bundle_sheets(
        metadata.sheets,
        relationships,
        XlsbMissingRelationship::Skip,
    )
    .into_iter()
    .map(|sheet| {
        let kind = sheet
            .path_kind
            .sheet_type()
            .unwrap_or_else(|| SheetType::Unknown("sheet".to_string()));
        XlsbSheetRef {
            name: sheet.name,
            path: sheet.path,
            kind,
        }
    })
    .collect();
    Ok((sheets, metadata.is_1904))
}

fn read_xlsb_sheet_cells<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    path_cache: &HashMap<String, String>,
    path: &str,
    name: &str,
    kind: SheetType,
    shared_strings: &[String],
    formats: &[CellFormat],
    is_1904: bool,
) -> Result<Sheet> {
    let Some(bytes) = read_zip_bytes(archive, path_cache, path)? else {
        return Ok(Sheet::new(name, kind));
    };
    parse_xlsb_sheet_cells(name, kind, &bytes, shared_strings, formats, is_1904)
}

pub fn parse_xlsb_sheet_cells(
    name: &str,
    kind: SheetType,
    bytes: &[u8],
    shared_strings: &[String],
    formats: &[CellFormat],
    is_1904: bool,
) -> Result<Sheet> {
    let mut sheet = Sheet::new(name, kind);
    let mut row = 0u32;
    for record in XlsbRecordIter::new(bytes) {
        let record = record?;
        match record.typ {
            BRT_ROW_HDR => {
                if let Some(value) = parse_xlsb_row_header(record.data) {
                    row = value;
                }
            }
            BRT_CELL_RK => {
                let cell = parse_xlsb_rk_cell(record.data, formats, is_1904)?;
                insert_cell_value(&mut sheet, row, cell.col, cell.value)?;
            }
            BRT_CELL_ERROR => {
                let cell = parse_xlsb_error_cell(record.data)?;
                insert_cell_value(&mut sheet, row, cell.col, cell.value)?;
            }
            BRT_CELL_BOOL => {
                let cell = parse_xlsb_bool_cell(record.data)?;
                insert_cell_value(&mut sheet, row, cell.col, cell.value)?;
            }
            BRT_CELL_REAL => {
                let cell = parse_xlsb_real_cell(record.data, formats, is_1904)?;
                insert_cell_value(&mut sheet, row, cell.col, cell.value)?;
            }
            BRT_CELL_ST => {
                let cell = parse_xlsb_string_cell(record.data)?;
                insert_cell_value(&mut sheet, row, cell.col, cell.value)?;
            }
            BRT_CELL_ISST => {
                let cell = parse_xlsb_shared_string_cell(record.data)?;
                insert_cell_value(
                    &mut sheet,
                    row,
                    cell.col,
                    shared_strings.get(cell.index).cloned().unwrap_or_default(),
                )?;
            }
            BRT_FMLA_STRING | BRT_FMLA_NUM | BRT_FMLA_BOOL | BRT_FMLA_ERROR => {
                let cell =
                    parse_xlsb_formula_cached_value(record.typ, record.data, formats, is_1904)?;
                if let Some(value) = cell.value {
                    insert_cell_value(&mut sheet, row, cell.col, value)?;
                }
            }
            BRT_END_SHEET_DATA => break,
            _ => {}
        }
    }
    Ok(sheet)
}

#[derive(Clone, Debug)]
struct BiffSheetRef {
    offset: usize,
    name: String,
    kind: SheetType,
}

fn parse_biff_workbook_cells(stream: &[u8]) -> Result<WorkbookCells> {
    let mut encoding = BiffTextEncoding::default();
    let mut biff = BiffVersion::Biff8;
    let mut first_record = true;
    let mut sheets = Vec::<BiffSheetRef>::new();
    let mut shared_strings = Vec::new();
    let mut custom_formats = BTreeMap::<u16, CellFormat>::new();
    let mut xfs = Vec::<BiffCellStyle>::new();
    let mut is_1904 = false;

    for record in BiffRecordIter::new(stream) {
        let mut record = record?;
        let is_first_record = first_record;
        first_record = false;
        match record.typ {
            RECORD_CODE_PAGE => {
                if let Some(value) = parse_biff_codepage(record.data) {
                    encoding = value;
                }
            }
            RECORD_DATE_MODE => {
                if let Some(value) = parse_biff_date_mode(record.data) {
                    is_1904 = value;
                }
            }
            RECORD_FORMAT => {
                if let Ok((index, format)) = parse_biff_cell_format(&mut record, encoding, biff) {
                    custom_formats.insert(index, format);
                }
            }
            RECORD_XF => {
                if let Ok(xf) = parse_biff_cell_style(record.data, biff) {
                    xfs.push(xf);
                }
            }
            RECORD_BOUND_SHEET8 => {
                if let Some(sheet) = parse_biff_sheet_ref(&mut record, encoding, biff)? {
                    sheets.push(sheet);
                }
            }
            typ if is_first_record && is_biff_bof_record(typ) => {
                biff = parse_biff_version(typ, record.data).unwrap_or(biff);
            }
            RECORD_SST => shared_strings = parse_biff_shared_strings(&mut record, encoding)?,
            RECORD_EOF => break,
            _ => {}
        }
    }

    let formats = biff_cell_formats(&xfs, &custom_formats);
    let mut workbook = WorkbookCells::default();
    for sheet_ref in sheets {
        if sheet_ref.offset >= stream.len() {
            continue;
        }
        workbook.sheets.push(parse_biff_sheet_cells(
            &stream[sheet_ref.offset..],
            &sheet_ref.name,
            sheet_ref.kind,
            &shared_strings,
            encoding,
            biff,
            &formats,
            is_1904,
        )?);
    }
    Ok(workbook)
}

fn parse_biff_sheet_ref(
    record: &mut BiffRecord<'_>,
    encoding: BiffTextEncoding,
    biff: BiffVersion,
) -> Result<Option<BiffSheetRef>> {
    let sheet = parse_biff_bound_sheet(record, encoding, biff)?;
    let Some(kind) = sheet.kind.sheet_type() else {
        return Ok(None);
    };
    Ok(Some(BiffSheetRef {
        offset: sheet.offset,
        name: sheet.name,
        kind,
    }))
}

fn parse_biff_sheet_cells(
    stream: &[u8],
    sheet_name: &str,
    kind: SheetType,
    shared_strings: &[String],
    encoding: BiffTextEncoding,
    biff: BiffVersion,
    formats: &[CellFormat],
    is_1904: bool,
) -> Result<Sheet> {
    let mut sheet = Sheet::new(sheet_name, kind);
    let mut last_formula_addr: Option<String> = None;
    // special case: valid macro sheets may be followed by a truncated
    // non-macro worksheet stream; auxiliary host-data extraction should keep
    // already decoded cells instead of failing the whole document emulation.
    // sha256: a7a22d15a935f8bb02a574a4773aa65e32e04218a07458c5fda78a22d47207b3
    for record in BiffRecordIter::new_with_truncated_tail_recovery(stream) {
        let record = record?;
        match record.typ {
            RECORD_NUMBER => {
                let cell = parse_biff_number_cell(record.data, formats, is_1904)?;
                insert_cell_value(&mut sheet, cell.row, cell.col, cell.value)?;
                last_formula_addr = None;
            }
            RECORD_LABEL => {
                let cell = parse_biff_label_cell(record.data, encoding, biff)?;
                insert_cell_value(&mut sheet, cell.row, cell.col, cell.value)?;
                last_formula_addr = None;
            }
            RECORD_BOOL_ERR => {
                let cell = parse_biff_bool_error_cell(record.data)?;
                insert_cell_value(&mut sheet, cell.row, cell.col, cell.value_text_lossy())?;
                last_formula_addr = None;
            }
            RECORD_RK => {
                let cell = parse_biff_rk_cell(record.data, formats, is_1904)?;
                insert_cell_value(&mut sheet, cell.row, cell.col, cell.value)?;
                last_formula_addr = None;
            }
            RECORD_LABEL_SST => {
                let cell = parse_biff_shared_string_cell(record.data)?;
                if let Some(value) = shared_strings.get(cell.index).cloned() {
                    insert_cell_value(&mut sheet, cell.row, cell.col, value)?;
                }
                last_formula_addr = None;
            }
            RECORD_MUL_RK => {
                for cell in parse_biff_mul_rk_cells(record.data, formats, is_1904)? {
                    insert_cell_value(&mut sheet, cell.row, cell.col, cell.value)?;
                }
                last_formula_addr = None;
            }
            RECORD_FORMULA => {
                let cell = parse_biff_formula_cell(record.data)?;
                let addr = insert_cell_value(
                    &mut sheet,
                    cell.row,
                    cell.col,
                    cell.value_text_lossy(formats, is_1904).unwrap_or_default(),
                )?;
                last_formula_addr = Some(addr);
            }
            RECORD_FORMULA_STRING => {
                if let Some(addr) = last_formula_addr.take() {
                    let value = parse_biff_string(record.data, encoding, biff)?;
                    if let Some(cell) = sheet.cells.get_mut(&addr) {
                        cell.value = Some(value);
                    }
                }
            }
            RECORD_EOF => break,
            _ => {}
        }
    }
    Ok(sheet)
}

fn insert_cell_value(sheet: &mut Sheet, row: u32, col: u32, value: String) -> Result<String> {
    let column = index_to_column(col + 1)
        .ok_or_else(|| DocuCoreError::InvalidInput(format!("invalid BIFF column index {col}")))?;
    let addr = local_cell_addr(row, &column);
    let mut cell = Cell::new(&sheet.name, column, row + 1);
    cell.value = Some(value);
    sheet.cells.insert(addr.clone(), cell);
    Ok(addr)
}

fn local_cell_addr(row: u32, column: &str) -> String {
    format!("{column}{}", row + 1)
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use super::{
        WorkbookCells, extract_ooxml_workbook_cells_bytes, extract_sylk_workbook_cells_bytes,
        extract_workbook_cells, extract_workbook_cells_bytes, extract_xlsb_workbook_cells_bytes,
        parse_biff_workbook_cells,
    };

    #[test]
    fn workbook_value_cells_iterates_only_cached_values() {
        let mut sheet = crate::excel::Sheet::new("Sheet1", crate::excel::SheetType::Worksheet);
        sheet.add_cell(crate::excel::Cell::new("Sheet1", "A", 1));
        let mut valued = crate::excel::Cell::new("Sheet1", "b", 2);
        valued.value = Some("payload".to_string());
        sheet.add_cell(valued);

        let workbook = WorkbookCells {
            sheets: vec![sheet],
        };
        let values = workbook.value_cells().collect::<Vec<_>>();

        assert_eq!(values, vec![("Sheet1", "B2", "payload")]);
    }

    #[test]
    fn workbook_value_only_projection_merges_sheets_and_keeps_cached_values() {
        let mut first = crate::excel::Sheet::new("Sheet1", crate::excel::SheetType::Worksheet);
        first.add_cell(crate::excel::Cell::new("Sheet1", "A", 1));
        let mut valued = crate::excel::Cell::new("Sheet1", "b", 2);
        valued.value = Some("first".to_string());
        first.add_cell(valued);

        let mut duplicate = crate::excel::Sheet::new("Sheet1", crate::excel::SheetType::Worksheet);
        let mut duplicate_value = crate::excel::Cell::new("Sheet1", "B", 2);
        duplicate_value.value = Some("second".to_string());
        duplicate.add_cell(duplicate_value);
        let mut other_value = crate::excel::Cell::new("Sheet1", "c", 3);
        other_value.value = Some("other".to_string());
        duplicate.add_cell(other_value);

        let projected = WorkbookCells {
            sheets: vec![first, duplicate],
        }
        .into_value_only();

        assert_eq!(projected.sheets.len(), 1);
        let sheet = &projected.sheets[0];
        assert!(!sheet.cells.contains_key("A1"));
        assert_eq!(
            sheet.cells.get("B2").and_then(|cell| cell.value.as_deref()),
            Some("first")
        );
        assert_eq!(
            sheet.cells.get("C3").and_then(|cell| cell.value.as_deref()),
            Some("other")
        );
    }

    #[test]
    fn extracts_basic_ooxml_worksheet_cells() {
        let mut raw = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut raw);
            let options = SimpleFileOptions::default();
            zip.start_file(crate::ooxml::CONTENT_TYPES_PART, options)
                .unwrap();
            zip.write_all(
                format!(
                    r#"<Types><Override PartName="/xl/custom/book.xml" ContentType="{}"/></Types>"#,
                    crate::ooxml::XLSX_WORKBOOK_CT
                )
                .as_bytes(),
            )
            .unwrap();
            zip.start_file("xl/custom/book.xml", options).unwrap();
            zip.write_all(
                br#"<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Foglio1" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
            )
            .unwrap();
            zip.start_file("xl/custom/_rels/book.xml.rels", options)
                .unwrap();
            zip.write_all(
                br#"<Relationships><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="../worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="../sharedStrings.xml"/></Relationships>"#,
            )
            .unwrap();
            zip.start_file("xl/sharedStrings.xml", options).unwrap();
            zip.write_all(br#"<sst><si><t>hello_x001F__x005F_x001F_</t></si></sst>"#)
                .unwrap();
            zip.start_file("xl/worksheets/sheet1.xml", options).unwrap();
            zip.write_all(
                br#"<worksheet><sheetFormatPr defaultRowHeight="12.75"/><sheetData><row r="1" ht="14.5" spans="1:3"><c r="A1" t="s"><v>0</v></c><c r="B1" t="inlineStr"><is><t>inline</t></is></c><c r="C1" t="b"><v>1</v></c></row></sheetData></worksheet>"#,
            )
            .unwrap();
            zip.finish().unwrap();
        }

        let workbook = extract_ooxml_workbook_cells_bytes(&raw.into_inner()).unwrap();
        assert_eq!(workbook.sheets.len(), 1);
        let sheet = &workbook.sheets[0];
        assert_eq!(sheet.name, "Foglio1");
        assert_eq!(sheet.default_height.as_deref(), Some("12.75"));
        assert_eq!(
            sheet
                .row_attributes
                .get(&1)
                .and_then(|attrs| attrs.get("Height"))
                .map(String::as_str),
            Some("14.5")
        );
        assert_eq!(
            sheet
                .row_attributes
                .get(&1)
                .and_then(|attrs| attrs.get("Spans"))
                .map(String::as_str),
            Some("1:3")
        );
        assert_eq!(
            sheet.cells.get("A1").and_then(|cell| cell.value.as_deref()),
            Some("hello\u{001f}_x001F_")
        );
        assert_eq!(
            sheet.cells.get("B1").and_then(|cell| cell.value.as_deref()),
            Some("inline")
        );
        assert_eq!(
            sheet.cells.get("C1").and_then(|cell| cell.value.as_deref()),
            Some("TRUE")
        );
    }

    #[test]
    fn extracts_basic_xlsb_cached_worksheet_cells() {
        fn var_u16(mut value: u16) -> Vec<u8> {
            let mut output = Vec::new();
            loop {
                let mut byte = (value & 0x7f) as u8;
                value >>= 7;
                if value != 0 {
                    byte |= 0x80;
                }
                output.push(byte);
                if value == 0 {
                    break;
                }
            }
            output
        }

        fn var_usize(mut value: usize) -> Vec<u8> {
            let mut output = Vec::new();
            loop {
                let mut byte = (value & 0x7f) as u8;
                value >>= 7;
                if value != 0 {
                    byte |= 0x80;
                }
                output.push(byte);
                if value == 0 {
                    break;
                }
            }
            output
        }

        fn record(typ: u16, data: &[u8]) -> Vec<u8> {
            let mut output = var_u16(typ);
            output.extend(var_usize(data.len()));
            output.extend_from_slice(data);
            output
        }

        fn wide_string(text: &str) -> Vec<u8> {
            let units = text.encode_utf16().collect::<Vec<_>>();
            let mut output = (units.len() as u32).to_le_bytes().to_vec();
            for unit in units {
                output.extend_from_slice(&unit.to_le_bytes());
            }
            output
        }

        fn cell_prefix(col_zero: u32) -> Vec<u8> {
            cell_prefix_with_style(col_zero, 0)
        }

        fn cell_prefix_with_style(col_zero: u32, style_index: u32) -> Vec<u8> {
            let mut output = col_zero.to_le_bytes().to_vec();
            let style = style_index.to_le_bytes();
            output.extend_from_slice(&style[..3]);
            output.push(0);
            output
        }

        let mut raw = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut raw);
            let options = SimpleFileOptions::default();
            zip.start_file(crate::ooxml::CONTENT_TYPES_PART, options)
                .unwrap();
            zip.write_all(
                format!(
                    r#"<Types><Override PartName="/xl/custom/book.bin" ContentType="{}"/></Types>"#,
                    crate::ooxml::XLSB_WORKBOOK_CT
                )
                .as_bytes(),
            )
            .unwrap();
            zip.start_file("xl/custom/_rels/book.bin.rels", options)
                .unwrap();
            zip.write_all(
                br#"<Relationships><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="../worksheets/sheet1.bin"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="../sharedStrings.bin"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="../styles.bin"/></Relationships>"#,
            )
            .unwrap();

            let mut workbook = Vec::new();
            let mut bundle = vec![0; 8];
            let rel_units = "rId1".encode_utf16().collect::<Vec<_>>();
            bundle.extend_from_slice(&(rel_units.len() as u32).to_le_bytes());
            for unit in rel_units {
                bundle.extend_from_slice(&unit.to_le_bytes());
            }
            bundle.extend(wide_string("Sheet1"));
            workbook.extend(record(crate::xlsb::BRT_BUNDLE_SH, &bundle));
            zip.start_file("xl/custom/book.bin", options).unwrap();
            zip.write_all(&workbook).unwrap();

            let mut strings = Vec::new();
            let mut sst_item = vec![0];
            sst_item.extend(wide_string("hello"));
            strings.extend(record(crate::xlsb::BRT_SST_ITEM, &sst_item));
            zip.start_file("xl/sharedStrings.bin", options).unwrap();
            zip.write_all(&strings).unwrap();

            let mut styles = Vec::new();
            styles.extend(record(crate::xlsb::BRT_XF, &[0, 0, 0, 0]));
            styles.extend(record(crate::xlsb::BRT_XF, &[0, 0, 14, 0]));
            zip.start_file("xl/styles.bin", options).unwrap();
            zip.write_all(&styles).unwrap();

            let mut sheet = Vec::new();
            sheet.extend(record(crate::xlsb::BRT_ROW_HDR, &0u32.to_le_bytes()));
            let mut shared = cell_prefix(0);
            shared.extend_from_slice(&0u32.to_le_bytes());
            sheet.extend(record(crate::xlsb::BRT_CELL_ISST, &shared));
            let mut number = cell_prefix(1);
            number.extend_from_slice(&42.0f64.to_le_bytes());
            sheet.extend(record(crate::xlsb::BRT_CELL_REAL, &number));
            let mut boolean = cell_prefix(2);
            boolean.push(1);
            sheet.extend(record(crate::xlsb::BRT_CELL_BOOL, &boolean));
            let mut date = cell_prefix_with_style(3, 1);
            date.extend_from_slice(&2.0f64.to_le_bytes());
            sheet.extend(record(crate::xlsb::BRT_CELL_REAL, &date));
            zip.start_file("xl/worksheets/sheet1.bin", options).unwrap();
            zip.write_all(&sheet).unwrap();
            zip.finish().unwrap();
        }

        let workbook = extract_xlsb_workbook_cells_bytes(&raw.into_inner()).unwrap();
        assert_eq!(workbook.sheets.len(), 1);
        let sheet = &workbook.sheets[0];
        assert_eq!(sheet.name, "Sheet1");
        assert_eq!(
            sheet.cells.get("A1").and_then(|cell| cell.value.as_deref()),
            Some("hello")
        );
        assert_eq!(
            sheet.cells.get("B1").and_then(|cell| cell.value.as_deref()),
            Some("42")
        );
        assert_eq!(
            sheet.cells.get("C1").and_then(|cell| cell.value.as_deref()),
            Some("true")
        );
        assert_eq!(
            sheet.cells.get("D1").and_then(|cell| cell.value.as_deref()),
            Some("1900-01-01")
        );
    }

    #[test]
    fn extracts_sylk_cached_macro_sheet_cells() {
        let raw = br#"ID;PWXL;N;E
O;L;E
C;Y1;X1;K"payload";EALERT("This is a sample Excel 4 macro")
C;Y2;KTRUE;EHALT()
E
"#;

        let workbook = extract_sylk_workbook_cells_bytes(raw).unwrap();
        assert_eq!(workbook.sheets.len(), 1);
        let sheet = &workbook.sheets[0];
        assert_eq!(sheet.sheet_type, crate::excel::SheetType::Macro);
        assert_eq!(
            sheet.cells.get("A1").and_then(|cell| cell.value.as_deref()),
            Some("payload")
        );
        assert_eq!(
            sheet
                .cells
                .get("A1")
                .and_then(|cell| cell.formula.as_deref()),
            Some("=ALERT(\"This is a sample Excel 4 macro\")")
        );
        assert_eq!(
            sheet.cells.get("A2").and_then(|cell| cell.value.as_deref()),
            Some("TRUE")
        );
    }

    #[test]
    fn dispatches_sylk_cached_cells_through_shared_workbook_extractor() {
        let raw = br#"ID;PWXL;N;E
O;L;E
C;Y1;X1;K"payload"
E
"#;

        let workbook =
            extract_workbook_cells_bytes(raw, crate::DocumentFormat::Sylk, None).unwrap();
        assert_eq!(workbook.sheets.len(), 1);
        assert_eq!(
            workbook.sheets[0]
                .cells
                .get("A1")
                .and_then(|cell| cell.value.as_deref()),
            Some("payload")
        );
    }

    #[test]
    fn dispatches_excel_2003_xml_cached_cells_through_shared_workbook_extractor() {
        let raw = br#"<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet"
 xmlns:ss="urn:schemas-microsoft-com:office:spreadsheet">
 <Worksheet ss:Name="Data">
  <Table>
   <Row ss:Index="2">
    <Cell ss:Index="2"><Data ss:Type="String">payload</Data></Cell>
    <Cell ss:Formula="=RC[-1]&quot;!&quot;"><Data ss:Type="String">payload!</Data></Cell>
   </Row>
  </Table>
 </Worksheet>
</Workbook>"#;

        let workbook =
            extract_workbook_cells_bytes(raw, crate::DocumentFormat::SpreadsheetXml2003, None)
                .unwrap();
        assert_eq!(workbook.sheets.len(), 1);
        let sheet = &workbook.sheets[0];
        assert_eq!(sheet.name, "Data");
        assert_eq!(
            sheet.cells.get("B2").and_then(|cell| cell.value.as_deref()),
            Some("payload")
        );
        assert_eq!(
            sheet.cells.get("C2").and_then(|cell| cell.value.as_deref()),
            Some("payload!")
        );
        assert_eq!(
            sheet
                .cells
                .get("C2")
                .and_then(|cell| cell.formula.as_deref()),
            Some("=RC[-1]\"!\"")
        );
    }

    #[test]
    fn path_workbook_extractor_uses_shared_format_dispatch() {
        let raw = br#"<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet"
 xmlns:ss="urn:schemas-microsoft-com:office:spreadsheet">
 <Worksheet ss:Name="Sheet1"><Table><Row><Cell><Data ss:Type="String">xml-value</Data></Cell></Row></Table></Worksheet>
</Workbook>"#;
        let path = std::env::temp_dir().join(format!(
            "docu-core-spreadsheet-xml-{}-{}.xml",
            std::process::id(),
            "path-dispatch"
        ));
        std::fs::write(&path, raw).unwrap();

        let workbook = extract_workbook_cells(&path, None).unwrap();
        std::fs::remove_file(&path).unwrap();

        assert_eq!(workbook.sheets.len(), 1);
        assert_eq!(
            workbook.sheets[0]
                .cells
                .get("A1")
                .and_then(|cell| cell.value.as_deref()),
            Some("xml-value")
        );
    }

    #[test]
    fn extracts_basic_biff_worksheet_cells() {
        fn record(typ: u16, data: &[u8]) -> Vec<u8> {
            let mut output = Vec::new();
            output.extend_from_slice(&typ.to_le_bytes());
            output.extend_from_slice(&(data.len() as u16).to_le_bytes());
            output.extend_from_slice(data);
            output
        }

        let mut global = Vec::new();
        global.extend(record(0x0809, &0x0600u16.to_le_bytes()));
        let mut format = Vec::new();
        format.extend_from_slice(&164u16.to_le_bytes());
        format.extend_from_slice(&3u16.to_le_bytes());
        format.push(0);
        format.extend_from_slice(b"m/d");
        global.extend(record(crate::biff::RECORD_FORMAT, &format));
        let mut xf = vec![0; 20];
        xf[2..4].copy_from_slice(&164u16.to_le_bytes());
        global.extend(record(crate::biff::RECORD_XF, &xf));
        let sheet_offset_pos = global.len() + 4;
        let mut bound_sheet = Vec::new();
        bound_sheet.extend_from_slice(&0u32.to_le_bytes());
        bound_sheet.push(0);
        bound_sheet.push(0);
        bound_sheet.push(6);
        bound_sheet.push(0);
        bound_sheet.extend_from_slice(b"Sheet1");
        global.extend(record(crate::biff::RECORD_BOUND_SHEET8, &bound_sheet));
        global.extend(record(crate::biff::RECORD_EOF, &[]));

        let mut sheet = Vec::new();
        sheet.extend(record(0x0809, &0x0600u16.to_le_bytes()));
        let mut label = Vec::new();
        label.extend_from_slice(&0u16.to_le_bytes());
        label.extend_from_slice(&0u16.to_le_bytes());
        label.extend_from_slice(&0u16.to_le_bytes());
        label.extend_from_slice(&5u16.to_le_bytes());
        label.push(0);
        label.extend_from_slice(b"hello");
        sheet.extend(record(crate::biff::RECORD_LABEL, &label));
        let mut number = Vec::new();
        number.extend_from_slice(&0u16.to_le_bytes());
        number.extend_from_slice(&1u16.to_le_bytes());
        number.extend_from_slice(&0u16.to_le_bytes());
        number.extend_from_slice(&2.0f64.to_le_bytes());
        sheet.extend(record(crate::biff::RECORD_NUMBER, &number));
        sheet.extend(record(crate::biff::RECORD_EOF, &[]));

        let sheet_offset = global.len() as u32;
        global[sheet_offset_pos..sheet_offset_pos + 4].copy_from_slice(&sheet_offset.to_le_bytes());
        global.extend(sheet);

        let workbook = parse_biff_workbook_cells(&global).unwrap();
        assert_eq!(workbook.sheets.len(), 1);
        assert_eq!(workbook.sheets[0].name, "Sheet1");
        assert_eq!(
            workbook.sheets[0]
                .cells
                .get("A1")
                .and_then(|cell| cell.value.as_deref()),
            Some("hello")
        );
        assert_eq!(
            workbook.sheets[0]
                .cells
                .get("B1")
                .and_then(|cell| cell.value.as_deref()),
            Some("1900-01-01")
        );
    }
}
