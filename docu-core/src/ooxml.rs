use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::io::{Cursor, Read, Seek};

use flate2::read::DeflateDecoder;
use serde::Serialize;
use zip::ZipArchive;

use crate::detect::Result;
use crate::excel::SheetType;
use crate::{DocuCoreError, DocumentFormat};

/// Common prefix of ZIP record signatures. This alone does not identify a ZIP archive.
pub const ZIP_RECORD_PREFIX: &[u8; 2] = b"PK";

// ZIP APPNOTE 4.3.7 and 4.3.16: fixed portions of the local header and end record.
pub(crate) const ZIP_LOCAL_FILE_HEADER_SIGNATURE: &[u8; 4] = b"PK\x03\x04";
pub(crate) const ZIP_END_OF_CENTRAL_DIRECTORY_SIGNATURE: &[u8; 4] = b"PK\x05\x06";
const ZIP_LOCAL_FILE_HEADER_BYTES: usize = 30;
pub(crate) const ZIP_END_OF_CENTRAL_DIRECTORY_BYTES: usize = 22;

// ZIP APPNOTE 4.4.4 and 4.4.5: general purpose bits and compression methods.
const ZIP_FLAG_ENCRYPTED: u16 = 1 << 0;
const ZIP_FLAG_DATA_DESCRIPTOR: u16 = 1 << 3;
const ZIP_METHOD_STORED: u16 = 0;
const ZIP_METHOD_DEFLATE: u16 = 8;

// [ECMA-376] OPC packages carry a root `[Content_Types].xml` part whose
// Default and Override elements bind package part names to MIME content types.
pub const CONTENT_TYPES_PART: &str = "[Content_Types].xml";
pub const CONTENT_TYPES_CT: &str = "application/vnd.openxmlformats-package.content-types+xml";
pub const RELATIONSHIPS_CT: &str = "application/vnd.openxmlformats-package.relationships+xml";

// [ECMA-376] Office Open XML main-part content types.
pub const XLSM_WORKBOOK_CT: &str = "application/vnd.ms-excel.sheet.macroEnabled.main+xml";
pub const XLSB_WORKBOOK_CT: &str = "application/vnd.ms-excel.sheet.binary.macroEnabled.main";
pub const XLSX_WORKBOOK_CT: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml";
pub const XLTM_WORKBOOK_CT: &str = "application/vnd.ms-excel.template.macroEnabled.main+xml";
pub const XLTX_WORKBOOK_CT: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.template.main+xml";
pub const XLAM_WORKBOOK_CT: &str = "application/vnd.ms-excel.addin.macroEnabled.main+xml";
pub const DOCM_DOCUMENT_CT: &str = "application/vnd.ms-word.document.macroEnabled.main+xml";
pub const DOCX_DOCUMENT_CT: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml";
pub const DOTM_DOCUMENT_CT: &str = "application/vnd.ms-word.template.macroEnabledTemplate.main+xml";
pub const DOTX_DOCUMENT_CT: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.template.main+xml";
pub const PPTM_PRESENTATION_CT: &str =
    "application/vnd.ms-powerpoint.presentation.macroEnabled.main+xml";
pub const PPTX_PRESENTATION_CT: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml";
pub const PPSM_PRESENTATION_CT: &str =
    "application/vnd.ms-powerpoint.slideshow.macroEnabled.main+xml";
pub const PPSX_PRESENTATION_CT: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.slideshow.main+xml";
pub const POTM_PRESENTATION_CT: &str =
    "application/vnd.ms-powerpoint.template.macroEnabled.main+xml";
pub const POTX_PRESENTATION_CT: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.template.main+xml";
pub const PPAM_PRESENTATION_CT: &str = "application/vnd.ms-powerpoint.addin.macroEnabled.main+xml";

// [ECMA-376] and Office extension content types that often appear as embedded
// package fragments rather than top-level documents.
pub const OFFICE_THEME_CT: &str = "application/vnd.openxmlformats-officedocument.theme+xml";
pub const OFFICE_THEME_MANAGER_CT: &str =
    "application/vnd.openxmlformats-officedocument.themeManager+xml";
pub const OFFICE_THEME_OVERRIDE_CT: &str =
    "application/vnd.openxmlformats-officedocument.themeOverride+xml";
pub const OFFICE_DRS_SHAPE_CT: &str = "application/vnd.ms-office.DrsShape+xml";
pub const OFFICE_DRS_DOWNREV_CT: &str = "application/vnd.ms-office.DrsDownRev+xml";
pub const OFFICE_DRS_E2O_DOC_CT: &str = "application/vnd.ms-office.DrsE2oDoc+xml";
pub const OFFICE_CHART_LEGACY_PB_CT: &str = "application/vnd.ms-office.chartlegacypb+xml";
pub const PPT_TABLE_STYLES_CT: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.tableStyles+xml";
pub const PPT_SLIDE_MASTER_CT: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml";
pub const PPT_SLIDE_LAYOUT_CT: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml";
// [MS-XPS] XPS is also OPC, but not an Office document.
pub const XPS_FIXED_DOCUMENT_SEQUENCE_CT: &str =
    "application/vnd.ms-package.xps-fixeddocumentsequence+xml";

#[derive(Clone, Debug, Default)]
pub struct OoxmlContentTypes {
    defaults: BTreeMap<String, String>,
    overrides: BTreeMap<String, String>,
}

impl OoxmlContentTypes {
    pub fn for_part(&self, part_name: &str) -> Option<&str> {
        if part_name.eq_ignore_ascii_case(CONTENT_TYPES_PART) {
            return Some(CONTENT_TYPES_CT);
        }
        let normalized = format!("/{}", part_name.trim_start_matches('/'));
        if let Some(content_type) = self.overrides.get(&normalized) {
            return Some(content_type);
        }
        part_name
            .rsplit_once('.')
            .and_then(|(_, extension)| self.defaults.get(&extension.to_ascii_lowercase()))
            .map(String::as_str)
    }

    pub fn part_for_content_type(&self, content_type: &str) -> Option<&str> {
        self.overrides
            .iter()
            .find(|(_, candidate)| candidate.eq_ignore_ascii_case(content_type))
            .map(|(part_name, _)| part_name.as_str())
    }
}

pub fn xml_spreadsheet_workbook_part(content_types: &OoxmlContentTypes) -> Option<&str> {
    [
        XLSX_WORKBOOK_CT,
        XLSM_WORKBOOK_CT,
        XLTX_WORKBOOK_CT,
        XLTM_WORKBOOK_CT,
        XLAM_WORKBOOK_CT,
    ]
    .into_iter()
    .find_map(|content_type| content_types.part_for_content_type(content_type))
}

pub fn binary_spreadsheet_workbook_part(content_types: &OoxmlContentTypes) -> Option<&str> {
    content_types.part_for_content_type(XLSB_WORKBOOK_CT)
}

pub fn xml_spreadsheet_workbook_path(content_types: &OoxmlContentTypes) -> String {
    xml_spreadsheet_workbook_part(content_types)
        .unwrap_or("xl/workbook.xml")
        .trim_start_matches('/')
        .to_string()
}

pub fn binary_spreadsheet_workbook_path(content_types: &OoxmlContentTypes) -> String {
    binary_spreadsheet_workbook_part(content_types)
        .unwrap_or("xl/workbook.bin")
        .trim_start_matches('/')
        .to_string()
}

pub fn read_content_types_part<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
) -> Result<Option<OoxmlContentTypes>> {
    // [ECMA-376] OPC packages store content-type defaults and overrides in the
    // root `[Content_Types].xml` part.
    Ok(read_zip_text(archive, CONTENT_TYPES_PART)?.map(|xml| parse_content_types(&xml)))
}

pub fn zip_archive_from_bytes(raw: &[u8]) -> Result<ZipArchive<Cursor<&[u8]>>> {
    Ok(ZipArchive::new(Cursor::new(raw))?)
}

pub fn read_zip_text<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    name: &str,
) -> Result<Option<String>> {
    let normalized = name.trim_start_matches('/');
    if let Some(text) = read_single_zip_text(archive, normalized)? {
        return Ok(Some(text));
    }
    let alternate = normalized.replace('/', "\\");
    read_single_zip_text(archive, &alternate)
}

fn read_single_zip_text<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    name: &str,
) -> Result<Option<String>> {
    match archive.by_name(name) {
        Ok(mut file) => {
            let mut text = String::new();
            file.read_to_string(&mut text)?;
            Ok(Some(text))
        }
        Err(zip::result::ZipError::FileNotFound) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub fn read_zip_bytes<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    path_cache: &HashMap<String, String>,
    name: &str,
) -> Result<Option<Vec<u8>>> {
    let zip_name = cached_zip_path(path_cache, name);
    let mut bytes = Vec::new();
    match archive.by_name(zip_name) {
        Ok(mut file) => {
            file.read_to_end(&mut bytes)?;
            Ok(Some(bytes))
        }
        Err(zip::result::ZipError::FileNotFound) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub fn build_zip_path_cache<R: Read + Seek>(archive: &ZipArchive<R>) -> HashMap<String, String> {
    let mut cache = HashMap::with_capacity(archive.len());
    for name in archive.file_names() {
        cache.insert(
            name.replace('\\', "/").to_ascii_lowercase(),
            name.to_string(),
        );
    }
    cache
}

pub fn cached_zip_path<'a>(cache: &'a HashMap<String, String>, path: &'a str) -> &'a str {
    cache
        .get(&path.replace('\\', "/").to_ascii_lowercase())
        .map(String::as_str)
        .unwrap_or(path)
}

pub fn is_zip_checksum_error(error: &std::io::Error) -> bool {
    error.to_string().contains("Invalid checksum")
}

pub fn is_zip_read_recoverable_as_missing(error: &std::io::Error) -> bool {
    let text = error.to_string();
    text.contains("corrupt deflate stream") || text.contains("Invalid argument")
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OoxmlPackageEntries {
    pub entries: Vec<OoxmlPackageEntry>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OoxmlPackageEntry {
    pub name: String,
    pub bytes: Vec<u8>,
}

impl OoxmlPackageEntries {
    pub fn entry_text(&self, name: &str) -> Option<String> {
        let bytes = self
            .entries
            .iter()
            .find(|entry| entry.name == name)?
            .bytes
            .as_slice();
        Some(String::from_utf8_lossy(bytes).into_owned())
    }
}

pub fn read_ooxml_package_entries(raw: &[u8]) -> Result<OoxmlPackageEntries> {
    match ZipArchive::new(Cursor::new(raw)) {
        Ok(mut archive) => {
            let mut entries = Vec::new();
            for index in 0..archive.len() {
                let mut file = archive.by_index(index)?;
                let name = file.name().replace('\\', "/");
                if file.is_dir() {
                    continue;
                }
                let mut bytes = Vec::new();
                if let Err(error) = file.read_to_end(&mut bytes) {
                    if is_zip_checksum_error(&error) && !bytes.is_empty() {
                        // Malformed OOXML entries can stream bytes successfully
                        // and fail only at checksum validation. Keep the bytes
                        // so callers can still classify parts and recover VBA.
                        // special case: checksum failure after successful streaming can hide VBA.
                        // sha256: 055b347321cd4f49e250c4c7c400e880c8aa5b4037f54ff49437c21e64192f96
                    } else if is_zip_read_recoverable_as_missing(&error) || bytes.is_empty() {
                        continue;
                    } else {
                        return Err(error.into());
                    }
                }
                entries.push(OoxmlPackageEntry { name, bytes });
            }
            Ok(OoxmlPackageEntries { entries })
        }
        Err(_) => Ok(OoxmlPackageEntries {
            entries: recover_zip_local_file_entries(raw, None)
                .into_iter()
                .map(|entry| OoxmlPackageEntry {
                    name: entry.name,
                    bytes: entry.bytes,
                })
                .collect(),
        }),
    }
}

/// Read complete embedded parts from an indexed package without inflating unrelated members.
pub fn embedded_package_parts(raw: &[u8]) -> Result<Vec<OoxmlPackageEntry>> {
    fn bounded<R: Read>(reader: R, limit: usize) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        reader.take(limit as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() > limit {
            return Err(DocuCoreError::InvalidInput(
                "embedded package extraction limit exceeded".into(),
            ));
        }
        Ok(bytes)
    }
    let mut zip = ZipArchive::new(Cursor::new(raw))?;
    let types = match zip.by_name(CONTENT_TYPES_PART) {
        Ok(part) => parse_content_types(&String::from_utf8_lossy(&bounded(part, 4 * 1024 * 1024)?)),
        Err(zip::result::ZipError::FileNotFound) => OoxmlContentTypes::default(),
        Err(e) => return Err(e.into()),
    };
    let mut remaining = 64 * 1024 * 1024;
    let mut children = Vec::new();
    for i in 0..zip.len() {
        let info = zip.by_index_raw(i)?;
        let name = info.name().replace('\\', "/");
        if info.is_dir() || !is_embedded_document_part(&name, &types) {
            continue;
        }
        drop(info);
        let bytes = bounded(zip.by_index(i)?, remaining)?;
        remaining -= bytes.len();
        children.push(OoxmlPackageEntry { name, bytes });
    }
    Ok(children)
}

pub fn is_embedded_document_part(path: &str, content_types: &OoxmlContentTypes) -> bool {
    let lower_path = path.replace('\\', "/").to_ascii_lowercase();
    if lower_path.ends_with(".rtf") {
        return true;
    }
    // [ECMA-376] `/embeddings/` parts can be complete Office documents,
    // including binary CFB payloads and nested OOXML packages.
    if lower_path.contains("/embeddings/")
        && matches!(
            lower_path.rsplit_once('.').map(|(_, extension)| extension),
            Some(
                "doc"
                    | "dot"
                    | "xls"
                    | "xlt"
                    | "ppt"
                    | "pot"
                    | "pps"
                    | "docx"
                    | "docm"
                    | "dotx"
                    | "dotm"
                    | "xlsx"
                    | "xlsm"
                    | "xlsb"
                    | "xltx"
                    | "xltm"
                    | "pptx"
                    | "pptm"
                    | "ppsx"
                    | "ppsm"
                    | "potx"
                    | "potm"
            )
        )
    {
        return true;
    }
    let Some(content_type) = content_types.for_part(path) else {
        return false;
    };
    // [ECMA-376] Office packages store embedded OLE/package payloads under
    // `/embeddings/`; the content type tells whether the bytes are an OLE
    // object, nested package, or another embedded document.
    matches!(
        content_type.to_ascii_lowercase().as_str(),
        "application/rtf"
            | "text/rtf"
            | "application/vnd.openxmlformats-officedocument.oleobject"
            | "application/vnd.openxmlformats-officedocument.package"
    )
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ZipLocalFileEntry {
    pub name: String,
    pub bytes: Vec<u8>,
}

pub fn recover_zip_local_file_entries(
    raw: &[u8],
    max_entry_bytes: Option<usize>,
) -> Vec<ZipLocalFileEntry> {
    let mut entries = Vec::new();
    let mut offset = 0usize;
    while raw.len() - offset >= ZIP_LOCAL_FILE_HEADER_BYTES {
        if !raw[offset..].starts_with(ZIP_LOCAL_FILE_HEADER_SIGNATURE) {
            offset += 1;
            continue;
        }
        let flags = read_u16_at(raw, offset + 6).unwrap_or_default();
        let method = read_u16_at(raw, offset + 8).unwrap_or_default();
        let compressed_size = read_u32_at(raw, offset + 18).unwrap_or_default() as usize;
        let name_len = read_u16_at(raw, offset + 26).unwrap_or_default() as usize;
        let extra_len = read_u16_at(raw, offset + 28).unwrap_or_default() as usize;
        let name_start = offset + ZIP_LOCAL_FILE_HEADER_BYTES;
        let Some(name_end) = name_start.checked_add(name_len) else {
            break;
        };
        let Some(data_start) = name_end.checked_add(extra_len) else {
            break;
        };
        let Some(data_end) = data_start.checked_add(compressed_size) else {
            break;
        };
        if data_end > raw.len() {
            break;
        }
        if flags & (ZIP_FLAG_ENCRYPTED | ZIP_FLAG_DATA_DESCRIPTOR) != 0 {
            offset = data_start;
            continue;
        }
        let name = String::from_utf8_lossy(&raw[name_start..name_end]).replace('\\', "/");
        let data = &raw[data_start..data_end];
        let bytes = match method {
            ZIP_METHOD_STORED => truncate_local_entry_bytes(data.to_vec(), max_entry_bytes),
            ZIP_METHOD_DEFLATE => {
                let mut decoder = DeflateDecoder::new(data);
                let mut bytes = Vec::new();
                let read = match max_entry_bytes {
                    Some(limit) => decoder.by_ref().take(limit as u64).read_to_end(&mut bytes),
                    None => decoder.read_to_end(&mut bytes),
                };
                if read.is_err() {
                    offset = data_end;
                    continue;
                }
                bytes
            }
            _ => Vec::new(),
        };
        if !name.is_empty() {
            entries.push(ZipLocalFileEntry { name, bytes });
        }
        offset = data_end;
    }
    entries
}

fn truncate_local_entry_bytes(mut bytes: Vec<u8>, max_entry_bytes: Option<usize>) -> Vec<u8> {
    if let Some(limit) = max_entry_bytes {
        bytes.truncate(limit);
    }
    bytes
}

fn read_u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

pub fn parse_content_types(text: &str) -> OoxmlContentTypes {
    let mut content_types = OoxmlContentTypes::default();
    let Ok(document) = roxmltree::Document::parse(text) else {
        return content_types;
    };
    for node in document.descendants().filter(|node| node.is_element()) {
        match node.tag_name().name() {
            "Default" => {
                let Some(extension) = node.attribute("Extension") else {
                    continue;
                };
                let Some(content_type) = node.attribute("ContentType") else {
                    continue;
                };
                content_types
                    .defaults
                    .insert(extension.to_ascii_lowercase(), content_type.to_string());
            }
            "Override" => {
                let Some(part_name) = node.attribute("PartName") else {
                    continue;
                };
                let Some(content_type) = node.attribute("ContentType") else {
                    continue;
                };
                content_types
                    .overrides
                    .insert(part_name.to_string(), content_type.to_string());
            }
            _ => {}
        }
    }
    content_types
}

pub fn parse_spreadsheet_shared_strings(
    text: &str,
) -> std::result::Result<Vec<String>, roxmltree::Error> {
    // [ECMA-376] SpreadsheetML Shared String Table stores `si` items as plain
    // text or rich-text runs. The neutral value needed by loaders is the
    // concatenated text across all descendant `t` elements.
    let document = roxmltree::Document::parse(text)?;
    Ok(document
        .descendants()
        .filter(|node| node.has_tag_name("si"))
        .map(|si| {
            si.descendants()
                .filter(|node| node.has_tag_name("t"))
                .filter_map(|node| node.text())
                .collect::<String>()
        })
        .collect())
}

pub fn read_spreadsheet_shared_strings_part<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    workbook_path: &str,
    relationships: &[OoxmlRelationship],
) -> Result<Option<Vec<String>>> {
    // [ECMA-376] SpreadsheetML stores shared strings in a workbook relationship
    // target; callers decide whether malformed XML is fatal for their path.
    let shared_path = relationship_target_for_kind(
        workbook_path,
        relationships,
        OoxmlRelationshipKind::SharedStrings,
        "sharedStrings.xml",
    );
    read_zip_text(archive, shared_path.as_ref())?
        .map(|xml| parse_spreadsheet_shared_strings(&xml))
        .transpose()
        .map_err(Into::into)
}

pub fn decode_spreadsheet_escaped_text(value: &str) -> String {
    // [ECMA-376] SpreadsheetML escapes control characters as `_xHHHH_`;
    // `_x005F_` is the escape for a literal underscore before another escape.
    let mut output = String::with_capacity(value.len());
    let mut chars = value.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '_'
            && value
                .get(index..index + 7)
                .is_some_and(|candidate| is_spreadsheet_escape(candidate))
        {
            let escape = &value[index + 2..index + 6];
            let code = u32::from_str_radix(escape, 16).unwrap_or('_' as u32);
            if code == 0x005f
                && value
                    .get(index + 7..index + 14)
                    .is_some_and(|candidate| is_spreadsheet_escape(candidate))
            {
                output.push('_');
            } else if let Some(decoded) = char::from_u32(code) {
                output.push(decoded);
            }
            while chars
                .peek()
                .is_some_and(|(next_index, _)| *next_index < index + 7)
            {
                chars.next();
            }
        } else {
            output.push(ch);
        }
    }
    output
}

fn is_spreadsheet_escape(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7
        && bytes[0] == b'_'
        && bytes[1] == b'x'
        && bytes[6] == b'_'
        && bytes[2..6].iter().all(u8::is_ascii_hexdigit)
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SpreadsheetSheetMetadata {
    pub default_height: Option<String>,
    pub row_attributes: BTreeMap<u32, BTreeMap<String, String>>,
}

pub fn parse_spreadsheet_sheet_metadata(
    text: &str,
) -> std::result::Result<SpreadsheetSheetMetadata, roxmltree::Error> {
    // [ECMA-376] worksheet and macrosheet parts share row/default-height
    // attributes that feed the shared Excel `Sheet` model.
    let document = roxmltree::Document::parse(text)?;
    let mut metadata = SpreadsheetSheetMetadata::default();
    if let Some(format_pr) = document
        .descendants()
        .find(|node| node.has_tag_name("sheetFormatPr"))
    {
        metadata.default_height = format_pr.attribute("defaultRowHeight").map(str::to_string);
    }
    for row in document
        .descendants()
        .filter(|node| node.has_tag_name("row"))
    {
        let row_index = row
            .attribute("r")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or_default();
        if row_index == 0 {
            continue;
        }
        let mut row_attrs = BTreeMap::new();
        if let Some(height) = row.attribute("ht") {
            row_attrs.insert("Height".to_string(), height.to_string());
        }
        if let Some(spans) = row.attribute("spans") {
            row_attrs.insert("Spans".to_string(), spans.to_string());
        }
        if !row_attrs.is_empty() {
            metadata.row_attributes.insert(row_index, row_attrs);
        }
    }
    Ok(metadata)
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SpreadsheetWorkbookMetadata {
    pub sheets: Vec<SpreadsheetWorkbookSheet>,
    pub defined_names: Vec<SpreadsheetDefinedName>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpreadsheetWorkbookSheet {
    pub name: String,
    pub rel_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpreadsheetResolvedSheet {
    pub rel_id: String,
    pub name: String,
    pub target: String,
    pub relationship_kind: OoxmlRelationshipKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpreadsheetDefinedName {
    pub name: String,
    pub value: String,
}

pub fn parse_spreadsheet_workbook_metadata(
    text: &str,
) -> std::result::Result<SpreadsheetWorkbookMetadata, roxmltree::Error> {
    // [ECMA-376] SpreadsheetML workbook parts carry sheet display names and
    // relationship ids, plus workbook-scoped defined names.
    let document = roxmltree::Document::parse(text)?;
    let mut metadata = SpreadsheetWorkbookMetadata::default();
    for node in document
        .descendants()
        .filter(|node| node.has_tag_name("sheet"))
    {
        let Some(name) = node.attribute("name") else {
            continue;
        };
        let rel_id = node
            .attribute((
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                "id",
            ))
            .or_else(|| node.attribute("r:id"))
            .or_else(|| node.attribute("id"));
        let Some(rel_id) = rel_id else {
            continue;
        };
        metadata.sheets.push(SpreadsheetWorkbookSheet {
            name: name.to_string(),
            rel_id: rel_id.to_string(),
        });
    }
    for node in document
        .descendants()
        .filter(|node| node.has_tag_name("definedName"))
    {
        let Some(name) = node.attribute("name") else {
            continue;
        };
        metadata.defined_names.push(SpreadsheetDefinedName {
            name: name.to_string(),
            value: node.text().unwrap_or_default().trim().to_string(),
        });
    }
    Ok(metadata)
}

pub fn resolve_spreadsheet_workbook_sheets(
    sheets: impl IntoIterator<Item = SpreadsheetWorkbookSheet>,
    relationships: &[OoxmlRelationship],
) -> Vec<SpreadsheetResolvedSheet> {
    let relationship_targets = relationships
        .iter()
        .map(|relationship| (relationship.id.as_str(), relationship))
        .collect::<HashMap<_, _>>();

    sheets
        .into_iter()
        .filter_map(|sheet| {
            let relationship = relationship_targets.get(sheet.rel_id.as_str())?;
            Some(SpreadsheetResolvedSheet {
                rel_id: sheet.rel_id,
                name: sheet.name,
                target: relationship.target.clone(),
                relationship_kind: relationship.kind,
            })
        })
        .collect()
}

pub fn format_from_content_types(content_types: &str, names: &[String]) -> DocumentFormat {
    // [ECMA-376] main-part content types identify the Office family and macro kind.
    let has_name = |path: &str| names.iter().any(|name| name.eq_ignore_ascii_case(path));
    let has_suffix = |suffix: &str| {
        names
            .iter()
            .any(|name| name.to_ascii_lowercase().ends_with(suffix))
    };
    if content_types.contains(XLSB_WORKBOOK_CT) {
        DocumentFormat::Xlsb
    } else if content_types.contains(XLSM_WORKBOOK_CT) {
        DocumentFormat::Xlsm
    } else if content_types.contains(XLSX_WORKBOOK_CT) {
        DocumentFormat::Xlsx
    } else if content_types.contains(XLTM_WORKBOOK_CT) {
        DocumentFormat::Xltm
    } else if content_types.contains(XLTX_WORKBOOK_CT) {
        DocumentFormat::Xltx
    } else if content_types.contains(XLAM_WORKBOOK_CT) {
        DocumentFormat::Xlam
    } else if content_types.contains(DOCM_DOCUMENT_CT) {
        DocumentFormat::Docm
    } else if content_types.contains(DOCX_DOCUMENT_CT) {
        DocumentFormat::Docx
    } else if content_types.contains(DOTM_DOCUMENT_CT) {
        DocumentFormat::Dotm
    } else if content_types.contains(DOTX_DOCUMENT_CT) {
        DocumentFormat::Dotx
    } else if content_types.contains(PPSM_PRESENTATION_CT) {
        DocumentFormat::Ppsm
    } else if content_types.contains(PPSX_PRESENTATION_CT) {
        DocumentFormat::Ppsx
    } else if content_types.contains(POTM_PRESENTATION_CT) {
        DocumentFormat::Potm
    } else if content_types.contains(POTX_PRESENTATION_CT) {
        DocumentFormat::Potx
    } else if content_types.contains(PPTM_PRESENTATION_CT) {
        DocumentFormat::Pptm
    } else if content_types.contains(PPTX_PRESENTATION_CT) {
        DocumentFormat::Pptx
    } else if content_types.contains(PPAM_PRESENTATION_CT) {
        DocumentFormat::Ppam
    } else if content_types.contains(XPS_FIXED_DOCUMENT_SEQUENCE_CT)
        || names
            .iter()
            .any(|name| name.eq_ignore_ascii_case("FixedDocSeq.fdseq"))
    {
        DocumentFormat::Xps
    } else if content_types.contains(OFFICE_THEME_MANAGER_CT)
        || (content_types.contains(OFFICE_THEME_CT)
            && names.iter().any(|name| {
                name.eq_ignore_ascii_case("theme/theme/themeManager.xml")
                    || name.eq_ignore_ascii_case("theme/theme/theme1.xml")
            }))
    {
        DocumentFormat::OfficeTheme
    } else if content_types.contains(OFFICE_THEME_OVERRIDE_CT) {
        DocumentFormat::OfficeThemeOverride
    } else if content_types.contains(OFFICE_DRS_SHAPE_CT)
        || content_types.contains(OFFICE_DRS_DOWNREV_CT)
        || content_types.contains(OFFICE_DRS_E2O_DOC_CT)
        || names.iter().any(|name| {
            name.eq_ignore_ascii_case("drs/shapexml.xml")
                || name.eq_ignore_ascii_case("drs/e2odoc.xml")
                || name.eq_ignore_ascii_case("drs/downrev.xml")
        })
    {
        DocumentFormat::OfficeDrawingRestore
    } else if content_types.contains(OFFICE_CHART_LEGACY_PB_CT)
        || names
            .iter()
            .any(|name| name.eq_ignore_ascii_case("chartLegacyPb.xml"))
    {
        DocumentFormat::OfficeChartLegacy
    } else if content_types.contains(PPT_TABLE_STYLES_CT)
        || content_types.contains(PPT_SLIDE_MASTER_CT)
        || content_types.contains(PPT_SLIDE_LAYOUT_CT)
        || names.iter().any(|name| {
            name.eq_ignore_ascii_case("tableStyles.xml")
                || name.eq_ignore_ascii_case("drs/slideMasters/slideMaster1.xml")
                || name.eq_ignore_ascii_case("drs/slideLayouts/slideLayout1.xml")
        })
    {
        DocumentFormat::OfficePresentationAuxiliary
    } else if names
        .iter()
        .any(|name| name.eq_ignore_ascii_case("xl/workbook.bin"))
    {
        DocumentFormat::Xlsb
    } else if has_name("xl/workbook.xml") && has_suffix("vbaproject.bin") {
        DocumentFormat::Xlsm
    } else if has_name("xl/workbook.xml") {
        DocumentFormat::Xlsx
    } else if has_name("word/document.xml") && has_suffix("vbaproject.bin") {
        DocumentFormat::Docm
    } else if has_name("word/document.xml") {
        DocumentFormat::Docx
    } else if has_name("ppt/presentation.xml") && has_suffix("vbaproject.bin") {
        DocumentFormat::Pptm
    } else if has_name("ppt/presentation.xml") {
        DocumentFormat::Pptx
    } else {
        DocumentFormat::Unknown
    }
}

pub fn has_office_main_part(names: &[String]) -> bool {
    names.iter().any(|name| {
        name.eq_ignore_ascii_case("word/document.xml")
            || name.eq_ignore_ascii_case("xl/workbook.xml")
            || name.eq_ignore_ascii_case("xl/workbook.bin")
            || name.eq_ignore_ascii_case("ppt/presentation.xml")
            || name.eq_ignore_ascii_case("FixedDocSeq.fdseq")
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OoxmlPartKind {
    ContentTypes,
    Relationships,
    CoreProperties,
    ExtendedProperties,
    MainDocument,
    Workbook,
    Worksheet,
    MacroSheet,
    SharedStrings,
    Table,
    Styles,
    Theme,
    Comments,
    Drawing,
    Chart,
    ChartStyle,
    Pivot,
    Slide,
    SlideLayout,
    SlideMaster,
    HandoutMaster,
    Notes,
    UserDefinedTags,
    HeaderFooter,
    Numbering,
    GlossaryDocument,
    People,
    Settings,
    CalcChain,
    BinaryIndex,
    PrinterSettings,
    FontTable,
    Font,
    VmlDrawing,
    SheetMetadata,
    AttachedToolbars,
    CustomProperties,
    VbaData,
    Xps,
    VbaProject,
    OleObject,
    ActiveX,
    CustomUi,
    EmbeddedPackage,
    ExternalLink,
    CustomXml,
    AlternativeFormatImport,
    Image,
    Rtf,
    Xml,
    Unknown,
}

impl OoxmlPartKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::ContentTypes => "content-types",
            Self::Relationships => "relationships",
            Self::CoreProperties => "core-properties",
            Self::ExtendedProperties => "extended-properties",
            Self::MainDocument => "main-document",
            Self::Workbook => "workbook",
            Self::Worksheet => "worksheet",
            Self::MacroSheet => "macro-sheet",
            Self::SharedStrings => "shared-strings",
            Self::Table => "table",
            Self::Styles => "styles",
            Self::Theme => "theme",
            Self::Comments => "comments",
            Self::Drawing => "drawing",
            Self::Chart => "chart",
            Self::ChartStyle => "chart-style",
            Self::Pivot => "pivot",
            Self::Slide => "slide",
            Self::SlideLayout => "slide-layout",
            Self::SlideMaster => "slide-master",
            Self::HandoutMaster => "handout-master",
            Self::Notes => "notes",
            Self::UserDefinedTags => "user-defined-tags",
            Self::HeaderFooter => "header-footer",
            Self::Numbering => "numbering",
            Self::GlossaryDocument => "glossary-document",
            Self::People => "people",
            Self::Settings => "settings",
            Self::CalcChain => "calc-chain",
            Self::BinaryIndex => "binary-index",
            Self::PrinterSettings => "printer-settings",
            Self::FontTable => "font-table",
            Self::Font => "font",
            Self::VmlDrawing => "vml-drawing",
            Self::SheetMetadata => "sheet-metadata",
            Self::AttachedToolbars => "attached-toolbars",
            Self::CustomProperties => "custom-properties",
            Self::VbaData => "vba-data",
            Self::Xps => "xps",
            Self::VbaProject => "vba-project",
            Self::OleObject => "ole-object",
            Self::ActiveX => "activex",
            Self::CustomUi => "custom-ui",
            Self::EmbeddedPackage => "embedded-package",
            Self::ExternalLink => "external-link",
            Self::CustomXml => "custom-xml",
            Self::AlternativeFormatImport => "altchunk",
            Self::Image => "image",
            Self::Rtf => "rtf",
            Self::Xml => "xml",
            Self::Unknown => "unknown",
        }
    }

    pub fn is_known(self) -> bool {
        self != Self::Unknown
    }
}

pub fn classify_part(path: &str, content_type: Option<&str>) -> OoxmlPartKind {
    let lower_path = path.replace('\\', "/").to_ascii_lowercase();
    let lower_ct = content_type.map(str::to_ascii_lowercase);
    if lower_path == "[content_types].xml" {
        return OoxmlPartKind::ContentTypes;
    }
    if lower_path.ends_with(".rels") {
        return OoxmlPartKind::Relationships;
    }
    if lower_path.ends_with("/vbaproject.bin") {
        return OoxmlPartKind::VbaProject;
    }
    if lower_path.contains("/activex/") || lower_path.contains("/controls/") {
        return OoxmlPartKind::ActiveX;
    }
    if lower_path.starts_with("customui/") {
        return OoxmlPartKind::CustomUi;
    }
    // [ECMA-376] Office embedding parts can store a complete binary or OOXML
    // document as the payload. Classify the containing package part as an
    // embedded package; recursive structure analysis can classify the payload.
    if lower_path.contains("/embeddings/")
        && matches!(
            lower_path.rsplit_once('.').map(|(_, extension)| extension),
            Some(
                "doc"
                    | "dot"
                    | "xls"
                    | "xlt"
                    | "ppt"
                    | "pot"
                    | "pps"
                    | "docx"
                    | "docm"
                    | "dotx"
                    | "dotm"
                    | "xlsx"
                    | "xlsm"
                    | "xlsb"
                    | "xltx"
                    | "xltm"
                    | "pptx"
                    | "pptm"
                    | "ppsx"
                    | "ppsm"
                    | "potx"
                    | "potm"
            )
        )
    {
        return OoxmlPartKind::EmbeddedPackage;
    }
    if matches!(
        lower_path.rsplit_once('.').map(|(_, extension)| extension),
        Some("png" | "jpg" | "jpeg" | "gif" | "bmp" | "tif" | "tiff" | "emf" | "wmf")
    ) {
        return OoxmlPartKind::Image;
    }
    let Some(lower_ct) = lower_ct else {
        if lower_path.contains("/embeddings/") {
            return OoxmlPartKind::EmbeddedPackage;
        }
        return OoxmlPartKind::Unknown;
    };
    match lower_ct.as_str() {
        CONTENT_TYPES_CT => OoxmlPartKind::ContentTypes,
        RELATIONSHIPS_CT => OoxmlPartKind::Relationships,
        "application/vnd.openxmlformats-package.core-properties+xml" => {
            OoxmlPartKind::CoreProperties
        }
        "application/vnd.openxmlformats-officedocument.extended-properties+xml" => {
            OoxmlPartKind::ExtendedProperties
        }
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"
        | "application/vnd.ms-word.document.macroenabled.main+xml"
        | "application/vnd.openxmlformats-officedocument.wordprocessingml.template.main+xml"
        | "application/vnd.ms-word.template.macroenabledtemplate.main+xml"
        | "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"
        | "application/vnd.openxmlformats-officedocument.presentationml.slideshow.main+xml"
        | "application/vnd.openxmlformats-officedocument.presentationml.template.main+xml"
        | "application/vnd.ms-powerpoint.presentation.macroenabled.main+xml"
        | "application/vnd.ms-powerpoint.slideshow.macroenabled.main+xml"
        | "application/vnd.ms-powerpoint.template.macroenabled.main+xml"
        | "application/vnd.ms-powerpoint.addin.macroenabled.main+xml" => {
            OoxmlPartKind::MainDocument
        }
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"
        | "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        | "application/vnd.ms-excel.sheet.macroenabled.main+xml"
        | "application/vnd.ms-excel.sheet.binary.macroenabled.main"
        | "application/vnd.openxmlformats-officedocument.spreadsheetml.template.main+xml"
        | "application/vnd.ms-excel.template.macroenabled.main+xml"
        | "application/vnd.ms-excel.addin.macroenabled.main+xml" => OoxmlPartKind::Workbook,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml" => {
            OoxmlPartKind::Worksheet
        }
        "application/vnd.ms-excel.worksheet" => OoxmlPartKind::Worksheet,
        "application/vnd.ms-excel.macrosheet+xml"
        | "application/vnd.ms-excel.macrosheet"
        | "application/vnd.ms-excel.intlmacrosheet+xml"
        | "application/vnd.ms-excel.intlmacrosheet" => OoxmlPartKind::MacroSheet,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sharedstrings+xml" => {
            OoxmlPartKind::SharedStrings
        }
        "application/vnd.ms-excel.sharedstrings" => OoxmlPartKind::SharedStrings,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.table+xml" => {
            OoxmlPartKind::Table
        }
        "application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml" => {
            OoxmlPartKind::Styles
        }
        "application/vnd.ms-excel.styles" => OoxmlPartKind::Styles,
        "application/vnd.openxmlformats-officedocument.theme+xml"
        | "application/vnd.openxmlformats-officedocument.thememanager+xml"
        | "application/vnd.openxmlformats-officedocument.themeoverride+xml" => OoxmlPartKind::Theme,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml"
        | "application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml" => {
            OoxmlPartKind::Comments
        }
        "application/vnd.openxmlformats-officedocument.drawing+xml" => OoxmlPartKind::Drawing,
        "application/vnd.openxmlformats-officedocument.drawingml.chart+xml"
        | "application/vnd.ms-office.chartlegacypb+xml" => OoxmlPartKind::Chart,
        "application/vnd.ms-office.chartex+xml"
        | "application/vnd.ms-office.chartstyle+xml"
        | "application/vnd.ms-office.chartcolorstyle+xml" => OoxmlPartKind::ChartStyle,
        "application/vnd.ms-office.drsshape+xml"
        | "application/vnd.ms-office.drse2odoc+xml"
        | "application/vnd.ms-office.drsdownrev+xml" => OoxmlPartKind::Drawing,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.pivottable+xml"
        | "application/vnd.openxmlformats-officedocument.spreadsheetml.pivotcachedefinition+xml"
        | "application/vnd.openxmlformats-officedocument.spreadsheetml.pivotcacherecords+xml" => {
            OoxmlPartKind::Pivot
        }
        "application/vnd.openxmlformats-officedocument.presentationml.slide+xml" => {
            OoxmlPartKind::Slide
        }
        "application/vnd.openxmlformats-officedocument.presentationml.slidelayout+xml" => {
            OoxmlPartKind::SlideLayout
        }
        "application/vnd.openxmlformats-officedocument.presentationml.slidemaster+xml" => {
            OoxmlPartKind::SlideMaster
        }
        "application/vnd.openxmlformats-officedocument.presentationml.handoutmaster+xml" => {
            OoxmlPartKind::HandoutMaster
        }
        "application/vnd.openxmlformats-officedocument.presentationml.notesslide+xml"
        | "application/vnd.openxmlformats-officedocument.presentationml.notesmaster+xml" => {
            OoxmlPartKind::Notes
        }
        // [ISO/IEC 29500-1] PresentationML User Defined Tags Part uses this
        // content type with the `.../relationships/tags` source relationship.
        "application/vnd.openxmlformats-officedocument.presentationml.tags+xml" => {
            OoxmlPartKind::UserDefinedTags
        }
        "application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml"
        | "application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml"
        | "application/vnd.openxmlformats-officedocument.wordprocessingml.footnotes+xml"
        | "application/vnd.openxmlformats-officedocument.wordprocessingml.endnotes+xml" => {
            OoxmlPartKind::HeaderFooter
        }
        "application/vnd.openxmlformats-officedocument.wordprocessingml.fonttable+xml" => {
            OoxmlPartKind::FontTable
        }
        // [ECMA-376] font table relationships can point at embedded font
        // resources. Producers use both OPC font content types and older
        // `application/x-font-*` MIME names.
        "application/vnd.openxmlformats-officedocument.obfuscatedfont"
        | "application/x-font-ttf"
        | "application/font-sfnt"
        | "font/ttf"
        | "font/otf" => OoxmlPartKind::Font,
        "application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml" => {
            OoxmlPartKind::Numbering
        }
        // [ECMA-376] WordprocessingML glossary/document part stores building
        // blocks and autotext-like entries separately from the main document.
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document.glossary+xml" => {
            OoxmlPartKind::GlossaryDocument
        }
        "application/vnd.openxmlformats-officedocument.wordprocessingml.people+xml" => {
            OoxmlPartKind::People
        }
        "application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml"
        | "application/vnd.openxmlformats-officedocument.presentationml.viewprops+xml"
        | "application/vnd.openxmlformats-officedocument.presentationml.presprops+xml"
        | "application/vnd.ms-powerpoint.pmprsettings+xml"
        | "application/vnd.openxmlformats-officedocument.presentationml.tablestyles+xml" => {
            OoxmlPartKind::Settings
        }
        "application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"
        | "application/vnd.ms-word.styleswitheffects+xml" => OoxmlPartKind::Styles,
        "application/vnd.openxmlformats-officedocument.wordprocessingml.websettings+xml" => {
            OoxmlPartKind::Settings
        }
        "application/vnd.openxmlformats-officedocument.spreadsheetml.calcchain+xml"
        | "application/vnd.ms-excel.calcchain" => OoxmlPartKind::CalcChain,
        "application/vnd.ms-excel.binindexws" | "application/vnd.ms-excel.binindexms" => {
            OoxmlPartKind::BinaryIndex
        }
        "application/vnd.openxmlformats-officedocument.spreadsheetml.printersettings"
        | "application/vnd.ms-excel.printersettings" => OoxmlPartKind::PrinterSettings,
        "application/vnd.openxmlformats-officedocument.vmldrawing" => OoxmlPartKind::VmlDrawing,
        "application/vnd.ms-excel.sheetmetadata" => OoxmlPartKind::SheetMetadata,
        "application/vnd.ms-excel.attachedtoolbars" => OoxmlPartKind::AttachedToolbars,
        "application/vnd.openxmlformats-officedocument.custom-properties+xml" => {
            OoxmlPartKind::CustomProperties
        }
        "application/vnd.ms-word.vbadata+xml" => OoxmlPartKind::VbaData,
        "application/vnd.ms-office.vbaproject" => OoxmlPartKind::VbaProject,
        "application/vnd.openxmlformats-officedocument.oleobject" => OoxmlPartKind::OleObject,
        "application/vnd.ms-office.activecontrol+xml"
        | "application/vnd.ms-office.activecontrolproperties+xml"
        | "application/vnd.ms-excel.controlproperties+xml" => OoxmlPartKind::ActiveX,
        "application/vnd.openxmlformats-officedocument.package" => OoxmlPartKind::EmbeddedPackage,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.externallink+xml" => {
            OoxmlPartKind::ExternalLink
        }
        "application/vnd.ms-excel.externallink" => OoxmlPartKind::ExternalLink,
        "application/vnd.openxmlformats-officedocument.customxmlproperties+xml" => {
            OoxmlPartKind::CustomXml
        }
        "application/vnd.openxmlformats-officedocument.spreadsheetml.dialogsheet+xml" => {
            OoxmlPartKind::Worksheet
        }
        "application/vnd.ms-package.xps-fixedpage+xml"
        | "application/vnd.ms-package.xps-fixeddocument+xml"
        | "application/vnd.ms-package.xps-fixeddocumentsequence+xml"
        | "application/vnd.ms-package.xps-documentstructure+xml"
        | "application/vnd.ms-package.xps-storyfragments+xml"
        | "application/vnd.ms-package.obfuscated-opentype" => OoxmlPartKind::Xps,
        "application/xml" => OoxmlPartKind::Xml,
        "application/rtf" | "text/rtf" => OoxmlPartKind::Rtf,
        content_type if content_type.starts_with("image/") => OoxmlPartKind::Image,
        _ => OoxmlPartKind::Unknown,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OoxmlRelationshipKind {
    OfficeDocument,
    CoreProperties,
    ExtendedProperties,
    Workbook,
    Worksheet,
    MacroSheet,
    VbaProject,
    Styles,
    Settings,
    Theme,
    SharedStrings,
    Table,
    Comments,
    Drawing,
    Chart,
    ChartStyle,
    ChartEx,
    Image,
    Hyperlink,
    Pivot,
    ExternalLink,
    MailMergeSource,
    OleObject,
    Package,
    ActiveX,
    CustomUi,
    AlternativeFormatImport,
    DdeLink,
    Slide,
    SlideLayout,
    SlideMaster,
    HandoutMaster,
    Notes,
    UserDefinedTags,
    HeaderFooter,
    Numbering,
    GlossaryDocument,
    People,
    CustomXml,
    PrinterSettings,
    BinaryIndex,
    CalcChain,
    FontTable,
    Font,
    VmlDrawing,
    SheetMetadata,
    AttachedToolbars,
    VbaData,
    CustomProperties,
    ThemeOverride,
    DrawingRestore,
    DialogSheet,
    XpsResource,
    Thumbnail,
    Unknown,
}

impl OoxmlRelationshipKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::OfficeDocument => "office-document",
            Self::CoreProperties => "core-properties",
            Self::ExtendedProperties => "extended-properties",
            Self::Workbook => "workbook",
            Self::Worksheet => "worksheet",
            Self::MacroSheet => "macro-sheet",
            Self::VbaProject => "vba-project",
            Self::Styles => "styles",
            Self::Settings => "settings",
            Self::Theme => "theme",
            Self::SharedStrings => "shared-strings",
            Self::Table => "table",
            Self::Comments => "comments",
            Self::Drawing => "drawing",
            Self::Chart => "chart",
            Self::ChartStyle => "chart-style",
            Self::ChartEx => "chart-ex",
            Self::Image => "image",
            Self::Hyperlink => "hyperlink",
            Self::Pivot => "pivot",
            Self::ExternalLink => "external-link",
            Self::MailMergeSource => "mail-merge-source",
            Self::OleObject => "ole-object",
            Self::Package => "package",
            Self::ActiveX => "activex",
            Self::CustomUi => "custom-ui",
            Self::AlternativeFormatImport => "altchunk",
            Self::DdeLink => "dde-link",
            Self::Slide => "slide",
            Self::SlideLayout => "slide-layout",
            Self::SlideMaster => "slide-master",
            Self::HandoutMaster => "handout-master",
            Self::Notes => "notes",
            Self::UserDefinedTags => "user-defined-tags",
            Self::HeaderFooter => "header-footer",
            Self::Numbering => "numbering",
            Self::GlossaryDocument => "glossary-document",
            Self::People => "people",
            Self::CustomXml => "custom-xml",
            Self::PrinterSettings => "printer-settings",
            Self::BinaryIndex => "binary-index",
            Self::CalcChain => "calc-chain",
            Self::FontTable => "font-table",
            Self::Font => "font",
            Self::VmlDrawing => "vml-drawing",
            Self::SheetMetadata => "sheet-metadata",
            Self::AttachedToolbars => "attached-toolbars",
            Self::VbaData => "vba-data",
            Self::CustomProperties => "custom-properties",
            Self::ThemeOverride => "theme-override",
            Self::DrawingRestore => "drawing-restore",
            Self::DialogSheet => "dialog-sheet",
            Self::XpsResource => "xps-resource",
            Self::Thumbnail => "thumbnail",
            Self::Unknown => "unknown",
        }
    }

    pub fn is_known(self) -> bool {
        self != Self::Unknown
    }

    pub fn is_xlm_macro(self) -> bool {
        self == Self::MacroSheet
    }

    pub fn spreadsheet_sheet_type(self) -> Option<SheetType> {
        match self {
            Self::MacroSheet => Some(SheetType::Macro),
            Self::Worksheet => Some(SheetType::Worksheet),
            Self::DialogSheet => Some(SheetType::Unknown("dialog".to_string())),
            _ => None,
        }
    }

    pub fn is_embedded_object(self) -> bool {
        matches!(
            self,
            Self::OleObject
                | Self::Package
                | Self::ActiveX
                | Self::AlternativeFormatImport
                | Self::ExternalLink
        )
    }

    pub fn is_dde_related(self) -> bool {
        self == Self::DdeLink
    }
}

pub fn classify_relationship_type(rel_type: &str) -> OoxmlRelationshipKind {
    let lower = rel_type.to_ascii_lowercase();
    let tail = lower.rsplit('/').next().unwrap_or(lower.as_str());
    match tail {
        "officedocument" => OoxmlRelationshipKind::OfficeDocument,
        "metadata/core-properties" | "core-properties" => OoxmlRelationshipKind::CoreProperties,
        "extended-properties" => OoxmlRelationshipKind::ExtendedProperties,
        "workbook" => OoxmlRelationshipKind::Workbook,
        "worksheet" => OoxmlRelationshipKind::Worksheet,
        "xlmacrosheet" | "xlintlmacrosheet" => OoxmlRelationshipKind::MacroSheet,
        "vbaproject" => OoxmlRelationshipKind::VbaProject,
        "styles" => OoxmlRelationshipKind::Styles,
        // [ECMA-376] Office document relationships include Word settings,
        // attached template, frame, and PowerPoint view/presentation props.
        "settings" | "websettings" | "viewprops" | "presprops" | "pmprsettings" | "tablestyles"
        | "attachedtemplate" | "frame" => OoxmlRelationshipKind::Settings,
        "theme" => OoxmlRelationshipKind::Theme,
        "sharedstrings" => OoxmlRelationshipKind::SharedStrings,
        "table" => OoxmlRelationshipKind::Table,
        "comments" => OoxmlRelationshipKind::Comments,
        "drawing" => OoxmlRelationshipKind::Drawing,
        "chart" | "chartlegacypb" => OoxmlRelationshipKind::Chart,
        "chartstyle" | "chartcolorstyle" => OoxmlRelationshipKind::ChartStyle,
        "chartex" => OoxmlRelationshipKind::ChartEx,
        "image" => OoxmlRelationshipKind::Image,
        "hyperlink" => OoxmlRelationshipKind::Hyperlink,
        "pivotcachedefinition" | "pivotcacherecords" | "pivottable" => OoxmlRelationshipKind::Pivot,
        "externallink" => OoxmlRelationshipKind::ExternalLink,
        "mailmergesource" => OoxmlRelationshipKind::MailMergeSource,
        "oleobject" => OoxmlRelationshipKind::OleObject,
        "package" => OoxmlRelationshipKind::Package,
        "control" | "ctrlprop" | "activexcontrol" | "activexcontrolbinary" => {
            OoxmlRelationshipKind::ActiveX
        }
        // [MS-CUSTOMUI] Office UI extensibility relationships target
        // `customUI/customUI.xml` ribbon/customization parts.
        "extensibility" => OoxmlRelationshipKind::CustomUi,
        "afchunk" => OoxmlRelationshipKind::AlternativeFormatImport,
        "ddeserver" | "ddeservice" | "ddelink" => OoxmlRelationshipKind::DdeLink,
        "slide" => OoxmlRelationshipKind::Slide,
        "slidelayout" => OoxmlRelationshipKind::SlideLayout,
        "slidemaster" => OoxmlRelationshipKind::SlideMaster,
        "handoutmaster" => OoxmlRelationshipKind::HandoutMaster,
        "notesslide" | "notesmaster" => OoxmlRelationshipKind::Notes,
        // [ISO/IEC 29500-1] PresentationML User Defined Tags Part:
        // `.../officeDocument/2006/relationships/tags` targets name/value
        // properties attached to presentations, slides, or objects.
        "tags" => OoxmlRelationshipKind::UserDefinedTags,
        "header" | "footer" | "footnotes" | "endnotes" => OoxmlRelationshipKind::HeaderFooter,
        "numbering" => OoxmlRelationshipKind::Numbering,
        // [ECMA-376] WordprocessingML glossaryDocument relationship targets
        // the glossary document part under `word/glossary/`.
        "glossarydocument" => OoxmlRelationshipKind::GlossaryDocument,
        // Office 2011+ Word people parts store author/person metadata for
        // comments and modern collaboration features.
        "people" => OoxmlRelationshipKind::People,
        "customxml" | "customxmlprops" => OoxmlRelationshipKind::CustomXml,
        "printersettings" => OoxmlRelationshipKind::PrinterSettings,
        "xlbinaryindex" => OoxmlRelationshipKind::BinaryIndex,
        "calcchain" => OoxmlRelationshipKind::CalcChain,
        "fonttable" => OoxmlRelationshipKind::FontTable,
        // [ECMA-376] Package relationships from a font table part can target
        // embedded font data with the `.../relationships/font` relationship.
        "font" => OoxmlRelationshipKind::Font,
        "vmldrawing" => OoxmlRelationshipKind::VmlDrawing,
        "sheetmetadata" => OoxmlRelationshipKind::SheetMetadata,
        "attachedtoolbars" => OoxmlRelationshipKind::AttachedToolbars,
        "wordvbadata" => OoxmlRelationshipKind::VbaData,
        "custom-properties" => OoxmlRelationshipKind::CustomProperties,
        "styleswitheffects" => OoxmlRelationshipKind::Styles,
        "themeoverride" => OoxmlRelationshipKind::ThemeOverride,
        // Office extension relationships used by PowerPoint drawing restore
        // and graphic-frame document fragments.
        "shapexml" | "downrev" | "graphicframedoc" => OoxmlRelationshipKind::DrawingRestore,
        "dialogsheet" => OoxmlRelationshipKind::DialogSheet,
        // [MS-XLSB] 2.1.10.1 External Workbook Base Paths and
        // [MS-OI29500] Part 1 Section 12.4: Excel uses these relationship
        // tails to describe how external workbook link targets are rooted.
        "externallinkpath" | "xlstartup" | "xlalternatestartup" | "xllibrary" | "xlpathmissing" => {
            OoxmlRelationshipKind::ExternalLink
        }
        "fixedrepresentation" | "documentstructure" | "required-resource" | "storyfragments" => {
            OoxmlRelationshipKind::XpsResource
        }
        "thumbnail" => OoxmlRelationshipKind::Thumbnail,
        _ => OoxmlRelationshipKind::Unknown,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OoxmlRelationship {
    pub source: String,
    pub id: String,
    pub relationship_type: String,
    pub kind: OoxmlRelationshipKind,
    pub target: String,
    pub target_mode: Option<String>,
}

impl OoxmlRelationship {
    pub fn is_external(&self) -> bool {
        self.target_mode
            .as_deref()
            .is_some_and(|mode| mode.eq_ignore_ascii_case("External"))
    }
}

pub fn parse_relationships(rels_name: &str, text: &str) -> Vec<OoxmlRelationship> {
    let Ok(document) = roxmltree::Document::parse(text) else {
        return Vec::new();
    };
    let source = relationship_source(rels_name);
    document
        .descendants()
        .filter(|node| node.has_tag_name("Relationship"))
        .filter_map(|node| {
            let id = node.attribute("Id")?;
            // [ECMA-376] Relationship Type is required, but shallow structure
            // extraction can still use id/target edges from malformed parts.
            let rel_type = node.attribute("Type").unwrap_or_default();
            let target = node.attribute("Target")?;
            Some(OoxmlRelationship {
                source: source.clone(),
                id: id.to_string(),
                relationship_type: rel_type.to_string(),
                kind: classify_relationship_type(rel_type),
                target: resolve_relationship_target(&source, target),
                target_mode: node.attribute("TargetMode").map(str::to_string),
            })
        })
        .collect()
}

pub fn read_relationships_part<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    rels_name: &str,
) -> Result<Option<Vec<OoxmlRelationship>>> {
    // [ECMA-376] OPC relationship parts are optional package parts. Callers
    // decide whether a missing `.rels` part is tolerated for their format path.
    Ok(read_zip_text(archive, rels_name)?.map(|xml| parse_relationships(rels_name, &xml)))
}

pub fn relationship_source(rels_name: &str) -> String {
    let normalized = rels_name.replace('\\', "/");
    if normalized == "_rels/.rels" {
        return "/".to_string();
    }
    let Some((base_dir, file_name)) = normalized.rsplit_once("/_rels/") else {
        return normalized;
    };
    let source_file = file_name.strip_suffix(".rels").unwrap_or(file_name);
    if base_dir.is_empty() {
        source_file.to_string()
    } else {
        format!("{base_dir}/{source_file}")
    }
}

pub fn relationship_part_for_source(source: &str) -> String {
    let normalized = normalize_package_path(source);
    if normalized.is_empty() || normalized == "/" {
        return "_rels/.rels".to_string();
    }
    let Some((base_dir, file_name)) = normalized.rsplit_once('/') else {
        return format!("_rels/{normalized}.rels");
    };
    if base_dir.is_empty() {
        format!("_rels/{file_name}.rels")
    } else {
        format!("{base_dir}/_rels/{file_name}.rels")
    }
}

pub fn resolve_relationship_target(source: &str, target: &str) -> String {
    if target.contains("://") || target.starts_with('/') {
        return target.trim_start_matches('/').to_string();
    }
    let combined = if source == "/" {
        target.to_string()
    } else {
        let Some((base_dir, _)) = source.rsplit_once('/') else {
            return normalize_package_path(target);
        };
        if base_dir.is_empty() {
            target.to_string()
        } else {
            format!("{base_dir}/{target}")
        }
    };
    normalize_package_path(&combined)
}

pub fn relationship_target_for_kind<'a>(
    source_part: &str,
    relationships: &'a [OoxmlRelationship],
    kind: OoxmlRelationshipKind,
    conventional_target: &str,
) -> Cow<'a, str> {
    relationships
        .iter()
        .find(|rel| rel.kind == kind && !rel.is_external())
        .map(|rel| Cow::Borrowed(rel.target.as_str()))
        .unwrap_or_else(|| {
            Cow::Owned(resolve_relationship_target(
                source_part,
                conventional_target,
            ))
        })
}

pub fn normalize_package_path(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    let mut parts = Vec::new();
    for part in normalized.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use zip::ZipArchive;
    use zip::write::SimpleFileOptions;

    use super::{
        CONTENT_TYPES_PART, OoxmlContentTypes, OoxmlPartKind, OoxmlRelationshipKind,
        XLSB_WORKBOOK_CT, XLSM_WORKBOOK_CT, binary_spreadsheet_workbook_path, classify_part,
        classify_relationship_type, decode_spreadsheet_escaped_text, is_embedded_document_part,
        is_zip_checksum_error, is_zip_read_recoverable_as_missing, normalize_package_path,
        parse_content_types, parse_relationships, parse_spreadsheet_shared_strings,
        parse_spreadsheet_sheet_metadata, parse_spreadsheet_workbook_metadata,
        read_content_types_part, read_ooxml_package_entries, read_relationships_part,
        read_spreadsheet_shared_strings_part, recover_zip_local_file_entries,
        relationship_part_for_source, relationship_target_for_kind, resolve_relationship_target,
        resolve_spreadsheet_workbook_sheets, xml_spreadsheet_workbook_path,
    };
    use crate::excel::SheetType;

    fn local_zip_entry(name: &str, payload: &[u8]) -> Vec<u8> {
        let mut entry = Vec::new();
        entry.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        entry.extend_from_slice(&20u16.to_le_bytes());
        entry.extend_from_slice(&0u16.to_le_bytes());
        entry.extend_from_slice(&0u16.to_le_bytes());
        entry.extend_from_slice(&0u16.to_le_bytes());
        entry.extend_from_slice(&0u16.to_le_bytes());
        entry.extend_from_slice(&0u32.to_le_bytes());
        entry.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        entry.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        entry.extend_from_slice(&(name.len() as u16).to_le_bytes());
        entry.extend_from_slice(&0u16.to_le_bytes());
        entry.extend_from_slice(name.as_bytes());
        entry.extend_from_slice(payload);
        entry
    }

    #[test]
    fn classifies_zip_read_errors_used_by_recovery_paths() {
        let checksum = std::io::Error::other("Invalid checksum");
        let corrupt_deflate = std::io::Error::other("corrupt deflate stream");
        let invalid_argument = std::io::Error::other("Invalid argument");
        let other = std::io::Error::other("unexpected end of file");

        assert!(is_zip_checksum_error(&checksum));
        assert!(is_zip_read_recoverable_as_missing(&corrupt_deflate));
        assert!(is_zip_read_recoverable_as_missing(&invalid_argument));
        assert!(!is_zip_checksum_error(&other));
        assert!(!is_zip_read_recoverable_as_missing(&other));
    }

    #[test]
    fn ooxml_relationship_kinds_project_to_shared_sheet_types() {
        assert_eq!(
            OoxmlRelationshipKind::MacroSheet.spreadsheet_sheet_type(),
            Some(SheetType::Macro)
        );
        assert_eq!(
            OoxmlRelationshipKind::Worksheet.spreadsheet_sheet_type(),
            Some(SheetType::Worksheet)
        );
        assert_eq!(
            OoxmlRelationshipKind::DialogSheet.spreadsheet_sheet_type(),
            Some(SheetType::Unknown("dialog".to_string()))
        );
        assert_eq!(OoxmlRelationshipKind::Chart.spreadsheet_sheet_type(), None);
    }

    #[test]
    fn local_entry_recovery_requires_a_local_header_with_inline_unencrypted_data() {
        let entry = local_zip_entry("a", b"abc");
        let mut end_record = entry.clone();
        end_record[..4].copy_from_slice(b"PK\x05\x06");
        assert!(recover_zip_local_file_entries(&end_record, None).is_empty());

        for flags in [0x0001u16, 0x0008] {
            let mut flagged = entry.clone();
            flagged[6..8].copy_from_slice(&flags.to_le_bytes());
            flagged.extend_from_slice(&entry);
            let recovered = recover_zip_local_file_entries(&flagged, None);
            assert_eq!(recovered.len(), 1);
            assert_eq!(recovered[0].bytes, b"abc");
        }
    }

    #[test]
    fn recovers_zip_entries_from_local_file_headers() {
        let mut raw = b"prefix".to_vec();
        raw.extend(local_zip_entry("xl\\workbook.xml", b"abcdef"));

        let entries = recover_zip_local_file_entries(&raw, Some(3));

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "xl/workbook.xml");
        assert_eq!(entries[0].bytes, b"abc");
    }

    #[test]
    fn reads_ooxml_entries_with_local_header_fallback() {
        let mut raw = b"not a central-directory zip".to_vec();
        raw.extend(local_zip_entry("[Content_Types].xml", b"<Types/>"));
        raw.extend(local_zip_entry("word\\vbaProject.bin", b"vba"));

        let entries = read_ooxml_package_entries(&raw).unwrap();

        assert_eq!(entries.entries.len(), 2);
        assert_eq!(entries.entries[1].name, "word/vbaProject.bin");
        assert_eq!(
            entries.entry_text("[Content_Types].xml").as_deref(),
            Some("<Types/>")
        );
    }

    #[test]
    fn identifies_embedded_document_parts_for_recursive_analysis() {
        let content_types = parse_content_types(
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
                <Override PartName="/word/embeddings/oleObject1.bin" ContentType="application/vnd.openxmlformats-officedocument.oleObject"/>
                <Override PartName="/word/embeddings/package1.bin" ContentType="application/vnd.openxmlformats-officedocument.package"/>
                <Override PartName="/word/embeddings/text.rtf" ContentType="application/rtf"/>
            </Types>"#,
        );

        assert!(is_embedded_document_part(
            "word/embeddings/Microsoft_Office_Excel_Worksheet1.xlsx",
            &content_types
        ));
        assert!(is_embedded_document_part(
            "word/embeddings/Microsoft_Excel_97-2003_Worksheet5.xls",
            &content_types
        ));
        assert!(is_embedded_document_part(
            "word/embeddings/oleObject1.bin",
            &content_types
        ));
        assert!(is_embedded_document_part(
            "word/embeddings/package1.bin",
            &content_types
        ));
        assert!(is_embedded_document_part(
            "word/embeddings/text.rtf",
            &content_types
        ));
        assert!(!is_embedded_document_part(
            "word/embeddings/image1.png",
            &content_types
        ));
        assert!(!is_embedded_document_part(
            "word/media/image1.png",
            &content_types
        ));
    }

    #[test]
    fn parses_spreadsheet_shared_strings_from_plain_and_rich_runs() {
        let strings = parse_spreadsheet_shared_strings(
            r#"<sst>
                <si><t>plain</t></si>
                <si><r><t>rich</t></r><r><t> text</t></r></si>
            </sst>"#,
        )
        .unwrap();

        assert_eq!(strings, vec!["plain".to_string(), "rich text".to_string()]);
    }

    #[test]
    fn decodes_spreadsheet_escaped_text() {
        assert_eq!(
            decode_spreadsheet_escaped_text("hello_x001F__x005F_x001F_"),
            "hello\u{001f}_x001F_"
        );
        assert_eq!(
            decode_spreadsheet_escaped_text("literal_x005F_text"),
            "literal_text"
        );
        assert_eq!(
            decode_spreadsheet_escaped_text("not_escape_x12_"),
            "not_escape_x12_"
        );
    }

    #[test]
    fn parses_spreadsheet_sheet_row_metadata() {
        let metadata = parse_spreadsheet_sheet_metadata(
            r#"<worksheet>
                <sheetFormatPr defaultRowHeight="12.75"/>
                <sheetData>
                    <row r="2" ht="14.5" spans="1:3"/>
                    <row r="0" ht="99"/>
                    <row r="3"/>
                </sheetData>
            </worksheet>"#,
        )
        .unwrap();

        assert_eq!(metadata.default_height.as_deref(), Some("12.75"));
        assert_eq!(
            metadata
                .row_attributes
                .get(&2)
                .and_then(|attrs| attrs.get("Height"))
                .map(String::as_str),
            Some("14.5")
        );
        assert_eq!(
            metadata
                .row_attributes
                .get(&2)
                .and_then(|attrs| attrs.get("Spans"))
                .map(String::as_str),
            Some("1:3")
        );
        assert!(!metadata.row_attributes.contains_key(&0));
        assert!(!metadata.row_attributes.contains_key(&3));
    }

    #[test]
    fn reads_spreadsheet_shared_strings_part_through_relationships() {
        let mut raw = Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut raw);
            let options = SimpleFileOptions::default();
            zip.start_file("xl/custom/sharedStrings.xml", options)
                .unwrap();
            zip.write_all(br#"<sst><si><t>OK</t></si></sst>"#).unwrap();
            zip.finish().unwrap();
        }
        raw.set_position(0);
        let mut archive = ZipArchive::new(raw).unwrap();
        let relationships = parse_relationships(
            "xl/_rels/workbook.xml.rels",
            r#"<Relationships>
                <Relationship
                    Id="rIdShared"
                    Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings"
                    Target="custom/sharedStrings.xml"/>
            </Relationships>"#,
        );

        let strings =
            read_spreadsheet_shared_strings_part(&mut archive, "xl/workbook.xml", &relationships)
                .unwrap()
                .unwrap();

        assert_eq!(strings, vec!["OK".to_string()]);
    }

    #[test]
    fn spreadsheet_shared_strings_part_is_optional_but_strict_when_present() {
        let mut missing_raw = Cursor::new(Vec::new());
        {
            let zip = zip::ZipWriter::new(&mut missing_raw);
            zip.finish().unwrap();
        }
        missing_raw.set_position(0);
        let mut missing_archive = ZipArchive::new(missing_raw).unwrap();
        assert!(
            read_spreadsheet_shared_strings_part(&mut missing_archive, "xl/workbook.xml", &[])
                .unwrap()
                .is_none()
        );

        let mut malformed_raw = Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut malformed_raw);
            let options = SimpleFileOptions::default();
            zip.start_file("xl/sharedStrings.xml", options).unwrap();
            zip.write_all(br#"<sst><si><t>broken"#).unwrap();
            zip.finish().unwrap();
        }
        malformed_raw.set_position(0);
        let mut malformed_archive = ZipArchive::new(malformed_raw).unwrap();

        assert!(
            read_spreadsheet_shared_strings_part(&mut malformed_archive, "xl/workbook.xml", &[])
                .is_err()
        );
    }

    #[test]
    fn parses_spreadsheet_workbook_metadata() {
        let metadata = parse_spreadsheet_workbook_metadata(
            r#"<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
                <sheets>
                    <sheet name="Macro 1" sheetId="1" r:id="rId1"/>
                    <sheet name="Sheet2" sheetId="2" id="rId2"/>
                </sheets>
                <definedNames>
                    <definedName name="_xlnm.Auto_Open">Macro 1!A1</definedName>
                </definedNames>
            </workbook>"#,
        )
        .unwrap();

        assert_eq!(metadata.sheets.len(), 2);
        assert_eq!(metadata.sheets[0].name, "Macro 1");
        assert_eq!(metadata.sheets[0].rel_id, "rId1");
        assert_eq!(metadata.sheets[1].rel_id, "rId2");
        assert_eq!(metadata.defined_names.len(), 1);
        assert_eq!(metadata.defined_names[0].name, "_xlnm.Auto_Open");
        assert_eq!(metadata.defined_names[0].value, "Macro 1!A1");
    }

    #[test]
    fn resolves_spreadsheet_workbook_sheets_through_relationships() {
        let metadata = parse_spreadsheet_workbook_metadata(
            r#"<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
                <sheets>
                    <sheet name="Macro 1" sheetId="1" r:id="rId1"/>
                    <sheet name="Missing" sheetId="2" r:id="rIdMissing"/>
                </sheets>
            </workbook>"#,
        )
        .unwrap();
        let relationships = parse_relationships(
            "xl/_rels/workbook.xml.rels",
            r#"<Relationships>
                <Relationship
                    Id="rId1"
                    Type="http://schemas.microsoft.com/office/2006/relationships/xlMacrosheet"
                    Target="macrosheets/sheet1.xml"/>
            </Relationships>"#,
        );

        let sheets = resolve_spreadsheet_workbook_sheets(metadata.sheets, &relationships);

        assert_eq!(sheets.len(), 1);
        assert_eq!(sheets[0].rel_id, "rId1");
        assert_eq!(sheets[0].name, "Macro 1");
        assert_eq!(sheets[0].target, "xl/macrosheets/sheet1.xml");
        assert_eq!(
            sheets[0].relationship_kind,
            OoxmlRelationshipKind::MacroSheet
        );
    }

    #[test]
    fn relationship_targets_are_resolved_against_source_part() {
        assert_eq!(
            resolve_relationship_target(
                "xl/pivotTables/pivotTable1.xml",
                "../pivotCache/pivotCacheDefinition1.xml"
            ),
            "xl/pivotCache/pivotCacheDefinition1.xml"
        );
    }

    #[test]
    fn content_types_expose_package_parts_by_content_type() {
        let content_types = parse_content_types(
            r#"<Types>
                <Override PartName="/xl/workbook.xml" ContentType="application/vnd.ms-excel.sheet.macroEnabled.main+xml"/>
            </Types>"#,
        );

        assert_eq!(
            content_types.part_for_content_type(XLSM_WORKBOOK_CT),
            Some("/xl/workbook.xml")
        );
        assert_eq!(
            normalize_package_path("xl/worksheets/../macrosheets/sheet1.xml"),
            "xl/macrosheets/sheet1.xml"
        );
    }

    #[test]
    fn relationship_part_paths_follow_source_part_location() {
        assert_eq!(
            relationship_part_for_source("xl/workbook.xml"),
            "xl/_rels/workbook.xml.rels"
        );
        assert_eq!(
            relationship_part_for_source("custom/workbooks/book1.xml"),
            "custom/workbooks/_rels/book1.xml.rels"
        );
        assert_eq!(relationship_part_for_source("/"), "_rels/.rels");
    }

    #[test]
    fn reads_content_types_and_resolves_spreadsheet_workbook_paths() {
        let mut raw = Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut raw);
            let options = SimpleFileOptions::default();
            zip.start_file(CONTENT_TYPES_PART, options).unwrap();
            zip.write_all(
                format!(
                    r#"<Types>
                        <Override PartName="/custom/book.xml" ContentType="{}"/>
                        <Override PartName="/custom/book.bin" ContentType="{}"/>
                    </Types>"#,
                    XLSM_WORKBOOK_CT, XLSB_WORKBOOK_CT
                )
                .as_bytes(),
            )
            .unwrap();
            zip.finish().unwrap();
        }
        raw.set_position(0);
        let mut archive = ZipArchive::new(raw).unwrap();

        let content_types = read_content_types_part(&mut archive).unwrap().unwrap();
        let empty = OoxmlContentTypes::default();

        assert_eq!(
            xml_spreadsheet_workbook_path(&content_types),
            "custom/book.xml"
        );
        assert_eq!(
            binary_spreadsheet_workbook_path(&content_types),
            "custom/book.bin"
        );
        assert_eq!(xml_spreadsheet_workbook_path(&empty), "xl/workbook.xml");
        assert_eq!(binary_spreadsheet_workbook_path(&empty), "xl/workbook.bin");
    }

    #[test]
    fn reads_optional_relationship_parts() {
        let mut raw = Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut raw);
            let options = SimpleFileOptions::default();
            zip.start_file("xl/_rels/workbook.xml.rels", options)
                .unwrap();
            zip.write_all(
                br#"<Relationships>
                    <Relationship
                        Id="rId1"
                        Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet"
                        Target="worksheets/sheet1.xml"/>
                </Relationships>"#,
            )
            .unwrap();
            zip.finish().unwrap();
        }
        raw.set_position(0);
        let mut archive = ZipArchive::new(raw).unwrap();

        let relationships =
            read_relationships_part(&mut archive, "xl/_rels/workbook.xml.rels").unwrap();
        let missing = read_relationships_part(&mut archive, "xl/_rels/missing.xml.rels").unwrap();

        let relationships = relationships.unwrap();
        assert_eq!(relationships.len(), 1);
        assert_eq!(relationships[0].id, "rId1");
        assert_eq!(relationships[0].target, "xl/worksheets/sheet1.xml");
        assert!(missing.is_none());
    }

    #[test]
    fn relationship_target_for_kind_prefers_internal_relationships() {
        let relationships = parse_relationships(
            "xl/custom/_rels/book.xml.rels",
            r#"<Relationships>
                <Relationship
                    Id="rIdExternal"
                    Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings"
                    Target="https://example.invalid/sharedStrings.xml"
                    TargetMode="External"/>
                <Relationship
                    Id="rIdStyles"
                    Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles"
                    Target="../styles/custom.bin"/>
            </Relationships>"#,
        );

        assert_eq!(
            relationship_target_for_kind(
                "xl/custom/book.xml",
                &relationships,
                OoxmlRelationshipKind::Styles,
                "styles.bin",
            )
            .as_ref(),
            "xl/styles/custom.bin"
        );
        assert_eq!(
            relationship_target_for_kind(
                "xl/custom/book.xml",
                &relationships,
                OoxmlRelationshipKind::SharedStrings,
                "sharedStrings.xml",
            )
            .as_ref(),
            "xl/custom/sharedStrings.xml"
        );
    }

    #[test]
    fn classifies_office_extension_parts_and_relationships_seen_in_corpus() {
        assert_eq!(
            classify_part(
                "xl/worksheets/binaryIndex1.bin",
                Some("application/vnd.ms-excel.binIndexWs")
            ),
            OoxmlPartKind::BinaryIndex
        );
        assert_eq!(
            classify_part(
                "xl/tables/table1.xml",
                Some("application/vnd.openxmlformats-officedocument.spreadsheetml.table+xml")
            ),
            OoxmlPartKind::Table
        );
        assert_eq!(
            classify_part(
                "xl/printerSettings/printerSettings1.bin",
                Some("application/vnd.openxmlformats-officedocument.spreadsheetml.printerSettings")
            ),
            OoxmlPartKind::PrinterSettings
        );
        assert_eq!(
            classify_part(
                "drs/shapexml.xml",
                Some("application/vnd.ms-office.DrsShape+xml")
            ),
            OoxmlPartKind::Drawing
        );
        assert_eq!(
            classify_part(
                "drs/e2oDoc.xml",
                Some("application/vnd.ms-office.DrsE2oDoc+xml")
            ),
            OoxmlPartKind::Drawing
        );
        assert_eq!(
            classify_part(
                "ppt/embeddings/oleObject1.bin",
                Some("application/vnd.openxmlformats-officedocument.oleObject")
            ),
            OoxmlPartKind::OleObject
        );
        assert_eq!(
            classify_part(
                "ppt/handoutMasters/handoutMaster1.xml",
                Some(
                    "application/vnd.openxmlformats-officedocument.presentationml.handoutMaster+xml"
                )
            ),
            OoxmlPartKind::HandoutMaster
        );
        assert_eq!(
            classify_part(
                "ppt/pmPRSettings.xml",
                Some("application/vnd.ms-powerpoint.pmPRSettings+xml")
            ),
            OoxmlPartKind::Settings
        );
        assert_eq!(
            classify_part(
                "word/embeddings/Microsoft_Office_Excel_Worksheet1.xlsx",
                Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
            ),
            OoxmlPartKind::EmbeddedPackage
        );
        assert_eq!(
            classify_part(
                "ppt/embeddings/Microsoft_Excel_97-2003_Worksheet5.xls",
                Some("application/vnd.ms-excel")
            ),
            OoxmlPartKind::EmbeddedPackage
        );
        assert_eq!(
            classify_part(
                "word/people.xml",
                Some("application/vnd.openxmlformats-officedocument.wordprocessingml.people+xml")
            ),
            OoxmlPartKind::People
        );
        assert_eq!(
            classify_part(
                "word/fonts/AtkinsonHyperlegible-bold.ttf",
                Some("application/x-font-ttf")
            ),
            OoxmlPartKind::Font
        );
        assert_eq!(
            classify_part(
                "word/glossary/document.xml",
                Some(
                    "application/vnd.openxmlformats-officedocument.wordprocessingml.document.glossary+xml"
                )
            ),
            OoxmlPartKind::GlossaryDocument
        );
        assert_eq!(
            classify_part("customUI/customUI.xml", Some("application/xml")),
            OoxmlPartKind::CustomUi
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.microsoft.com/office/2006/relationships/activeXControlBinary"
            ),
            OoxmlRelationshipKind::ActiveX
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.microsoft.com/office/2006/relationships/xlExternalLinkPath/xlPathMissing"
            ),
            OoxmlRelationshipKind::ExternalLink
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.microsoft.com/office/2006/relationships/xlBinaryIndex"
            ),
            OoxmlRelationshipKind::BinaryIndex
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.microsoft.com/office/2006/relationships/shapeXml"
            ),
            OoxmlRelationshipKind::DrawingRestore
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.microsoft.com/office/2006/relationships/graphicFrameDoc"
            ),
            OoxmlRelationshipKind::DrawingRestore
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/attachedTemplate"
            ),
            OoxmlRelationshipKind::Settings
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/mailMergeSource"
            ),
            OoxmlRelationshipKind::MailMergeSource
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/frame"
            ),
            OoxmlRelationshipKind::Settings
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/pmPRSettings"
            ),
            OoxmlRelationshipKind::Settings
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/handoutMaster"
            ),
            OoxmlRelationshipKind::HandoutMaster
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/font"
            ),
            OoxmlRelationshipKind::Font
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.microsoft.com/office/2011/relationships/people"
            ),
            OoxmlRelationshipKind::People
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/glossaryDocument"
            ),
            OoxmlRelationshipKind::GlossaryDocument
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.microsoft.com/office/2006/relationships/ui/extensibility"
            ),
            OoxmlRelationshipKind::CustomUi
        );
        assert_eq!(
            classify_relationship_type(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/table"
            ),
            OoxmlRelationshipKind::Table
        );
    }
}
