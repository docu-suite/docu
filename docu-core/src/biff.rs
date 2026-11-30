use std::collections::BTreeMap;
use std::io::{Read, Seek};

use encoding_rs::{Encoding as RsEncoding, UTF_16LE, WINDOWS_1252};

use crate::detect::{DocuCoreError, Result};
use crate::excel::{
    CellFormat, SheetType, builtin_format_by_code, detect_custom_number_format, excel_error_text,
    format_f64, format_rk_value,
};

// [MS-XLS] 2.4 record sections define BIFF record SIDs. Keep shared
// container, workbook-global, style, sheet, and cached-cell identifiers here so
// document extraction and XLM workbook loading dispatch on one vocabulary.
pub const RECORD_FORMULA: u16 = 0x0006;
pub const RECORD_EOF: u16 = 0x000A;
pub const RECORD_EXTERN_SHEET: u16 = 0x0017;
pub const RECORD_LBL: u16 = 0x0018;
pub const RECORD_EXTERN_NAME: u16 = 0x0023;
pub const RECORD_DATE_MODE: u16 = 0x0022;
pub const RECORD_FILE_PASS: u16 = 0x002F;
pub const RECORD_FONT: u16 = 0x0031;
pub const RECORD_CONTINUE: u16 = 0x003C;
pub const RECORD_CODE_PAGE: u16 = 0x0042;
pub const RECORD_BOUND_SHEET8: u16 = 0x0085;
pub const RECORD_SHEETS_OFFSET: u16 = 0x008e;
pub const RECORD_SHEET_HDR: u16 = 0x008f;
pub const RECORD_MUL_RK: u16 = 0x00BD;
pub const RECORD_MUL_BLANK: u16 = 0x00BE;
pub const RECORD_SX_VIEW: u16 = 0x00B0;
pub const RECORD_SX_STREAM_ID: u16 = 0x00D5;
pub const RECORD_SST: u16 = 0x00FC;
pub const RECORD_LABEL_SST: u16 = 0x00FD;
pub const RECORD_REAL_TIME_DATA: u16 = 0x0813;
pub const RECORD_RRD_HEAD: u16 = 0x0138;
pub const RECORD_USR_EXCL: u16 = 0x0194;
pub const RECORD_FILE_LOCK: u16 = 0x0195;
pub const RECORD_RRD_INFO: u16 = 0x0196;
pub const RECORD_DIMENSIONS: u16 = 0x0200;
pub const RECORD_BLANK: u16 = 0x0201;
pub const RECORD_NUMBER: u16 = 0x0203;
pub const RECORD_LABEL: u16 = 0x0204;
pub const RECORD_BOOL_ERR: u16 = 0x0205;
pub const RECORD_FORMULA_STRING: u16 = 0x0207;
pub const RECORD_OBJ: u16 = 0x005D;
pub const RECORD_ROW: u16 = 0x0208;
pub const RECORD_DEFAULT_ROW_HEIGHT: u16 = 0x0225;
pub const RECORD_RK: u16 = 0x027E;
pub const RECORD_XF: u16 = 0x00E0;
pub const RECORD_INTERFACE_HDR: u16 = 0x00E1;
pub const RECORD_SUPBOOK: u16 = 0x01AE;
pub const RECORD_FORMAT: u16 = 0x041E;
pub const RECORD_BOF_BIFF2: u16 = 0x0009;
pub const RECORD_BOF_BIFF3: u16 = 0x0209;
pub const RECORD_BOF_BIFF4: u16 = 0x0409;
pub const RECORD_BOF_BIFF5_OR_8: u16 = 0x0809;
pub const RECORD_FEAT_HDR: u16 = 0x0867;
const BIFF_WORKBOOK_STREAM_NAMES: &[&str] = &["/Workbook", "/Book", "/WORKBOOK", "/BOOK"];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BiffVersion {
    Biff2,
    Biff3,
    Biff4,
    Biff5,
    Biff8,
}

impl BiffVersion {
    pub fn is_pre_biff8(self) -> bool {
        !matches!(self, Self::Biff8)
    }
}

pub fn is_biff_bof_record(typ: u16) -> bool {
    matches!(
        typ,
        RECORD_BOF_BIFF2 | RECORD_BOF_BIFF3 | RECORD_BOF_BIFF4 | RECORD_BOF_BIFF5_OR_8
    )
}

pub fn has_biff_workbook_stream<R: Read + Seek>(input: &cfb::CompoundFile<R>) -> bool {
    BIFF_WORKBOOK_STREAM_NAMES
        .iter()
        .any(|name| input.is_stream(name))
}

pub fn read_biff_workbook_stream_from_cfb<R: Read + Seek>(reader: R) -> Result<Vec<u8>> {
    let mut input = cfb::CompoundFile::open(reader)
        .map_err(|error| DocuCoreError::InvalidInput(format!("CFB open error: {error}")))?;
    read_biff_workbook_stream(&mut input)
}

pub fn read_biff_workbook_stream<R: Read + Seek>(
    input: &mut cfb::CompoundFile<R>,
) -> Result<Vec<u8>> {
    // [MS-XLS] workbook globals live in `/Workbook`; older BIFF files can use
    // `/Book`. Some damaged or producer-specific CFBs preserve uppercase names.
    for name in BIFF_WORKBOOK_STREAM_NAMES {
        if !input.is_stream(name) {
            continue;
        }
        let mut stream = Vec::new();
        input
            .open_stream(name)
            .map_err(|error| {
                DocuCoreError::InvalidInput(format!("CFB workbook stream open error: {error}"))
            })?
            .read_to_end(&mut stream)?;
        return Ok(stream);
    }
    Err(DocuCoreError::InvalidInput(
        "CFB workbook stream not found".to_string(),
    ))
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BiffWorkbookStreamFlags {
    pub has_filepass: bool,
    pub has_xlm_macros: bool,
}

pub fn scan_biff_workbook_stream_flags(bytes: &[u8]) -> BiffWorkbookStreamFlags {
    let mut flags = BiffWorkbookStreamFlags::default();
    let mut offset = 0usize;
    while offset + 4 <= bytes.len() {
        // [MS-XLS] BIFF record header: 2-byte record id followed by 2-byte
        // payload length. This scanner is intentionally shallow and tolerant:
        // it is used for document detection, not strict workbook parsing.
        let record_id = read_u16(&bytes[offset..]);
        let size = read_u16(&bytes[offset + 2..]) as usize;
        let data_start = offset + 4;
        let Some(data_end) = data_start.checked_add(size) else {
            break;
        };
        if data_end > bytes.len() {
            break;
        }
        if record_id == RECORD_FILE_PASS {
            flags.has_filepass = true;
        } else if record_id == RECORD_BOUND_SHEET8 && size >= 6 && bytes[data_start + 5] == 0x01 {
            flags.has_xlm_macros = true;
        }
        offset = data_end;
    }
    flags
}

pub fn looks_like_raw_biff_workbook(bytes: &[u8]) -> bool {
    if bytes.len() < 4 {
        return false;
    }
    let record_id = read_u16(bytes);
    let size = read_u16(&bytes[2..]) as usize;
    // [MS-XLS] BIFF2/3/4/5/8 workbook and worksheet streams begin with BOF.
    // A top-level file that starts with BOF is an old raw BIFF workbook stream
    // rather than the later CFB-hosted `/Book` or `/Workbook` stream.
    is_biff_bof_record(record_id)
        && size >= 4
        && 4usize
            .checked_add(size)
            .is_some_and(|end| end <= bytes.len())
}

pub fn looks_like_biff_workbook_stream(bytes: &[u8]) -> bool {
    const MAX_BIFF_PROBE_RECORDS: usize = 4096;

    for (index, record) in BiffRecordIter::new(bytes)
        .take(MAX_BIFF_PROBE_RECORDS)
        .enumerate()
    {
        let Ok(record) = record else {
            return false;
        };
        if index == 0 && !is_biff_bof_record(record.typ) {
            return false;
        }
        if record.typ == RECORD_EOF {
            return true;
        }
    }
    false
}

pub fn parse_biff_version(typ: u16, data: &[u8]) -> Option<BiffVersion> {
    match typ {
        RECORD_BOF_BIFF2 => return Some(BiffVersion::Biff2),
        RECORD_BOF_BIFF3 => return Some(BiffVersion::Biff3),
        RECORD_BOF_BIFF4 => return Some(BiffVersion::Biff4),
        _ => {}
    }
    if typ != RECORD_BOF_BIFF5_OR_8 || data.len() < 2 {
        return None;
    }
    match read_u16(data) {
        0x0200 => Some(BiffVersion::Biff2),
        0x0300 => Some(BiffVersion::Biff3),
        0x0400 => Some(BiffVersion::Biff4),
        0x0500 => Some(BiffVersion::Biff5),
        0x0600 => Some(BiffVersion::Biff8),
        _ => None,
    }
}

pub fn parse_biff_codepage(data: &[u8]) -> Option<BiffTextEncoding> {
    if data.len() < 2 {
        return None;
    }
    // [MS-XLS] 2.4.52 CodePage: the first WORD is the workbook stream's text
    // codepage; callers decide whether a truncated record is recoverable.
    Some(BiffTextEncoding::from_codepage(read_u16(data)))
}

pub fn parse_biff_date_mode(data: &[u8]) -> Option<bool> {
    if data.len() < 2 {
        return None;
    }
    // [MS-XLS] 2.4.77 Date1904: value 1 selects the 1904 date system, and any
    // other WORD value leaves the workbook in the 1900 date system.
    Some(read_u16(data) == 1)
}

pub fn parse_biff_default_row_height(data: &[u8]) -> Option<u16> {
    // [MS-XLS] DefaultRowHeight records store the default row height in twips;
    // BIFF2/3 payloads can contain just the height, while later records include
    // an option word before the height.
    match data.len() {
        2 => Some(read_u16(data)),
        len if len >= 4 => Some(read_u16(&data[2..])),
        _ => None,
    }
}

pub fn parse_biff_row_height(data: &[u8]) -> Option<(u32, u16)> {
    if data.len() < 16 {
        return None;
    }
    // [MS-XLS] Row records store the zero-based row index first and the row
    // height in the low 15 bits of the miyRw field.
    let row = read_u16(data) as u32;
    let miy_rw = read_u16(&data[6..]);
    Some((row, miy_rw & 0x7FFF))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BiffDimensions {
    pub first_row: u32,
    pub last_row: u32,
    pub first_col: u32,
    pub last_col: u32,
}

pub fn parse_biff_dimensions(data: &[u8]) -> Result<BiffDimensions> {
    // [MS-XLS] 2.4.90 Dimensions uses 16-bit row bounds before BIFF8 and
    // 32-bit row bounds in BIFF8; column bounds remain 16-bit.
    let dimensions = match data.len() {
        10 => BiffDimensions {
            first_row: read_u16(data) as u32,
            last_row: read_u16(&data[2..]) as u32,
            first_col: read_u16(&data[4..]) as u32,
            last_col: read_u16(&data[6..]) as u32,
        },
        14 => BiffDimensions {
            first_row: read_u32(data),
            last_row: read_u32(&data[4..]),
            first_col: read_u16(&data[8..]) as u32,
            last_col: read_u16(&data[10..]) as u32,
        },
        _ => {
            return Err(DocuCoreError::InvalidInput(format!(
                "invalid Dimensions length {}",
                data.len()
            )));
        }
    };
    let version_name = if data.len() == 10 {
        "pre-BIFF8"
    } else {
        "BIFF8"
    };
    if dimensions.first_col > 0xFF || dimensions.last_col < dimensions.first_col {
        return Err(DocuCoreError::InvalidInput(format!(
            "invalid {version_name} Dimensions column bounds"
        )));
    }
    Ok(dimensions)
}

#[derive(Clone, Copy, Debug)]
pub struct BiffTextEncoding {
    single_byte: &'static RsEncoding,
}

impl Default for BiffTextEncoding {
    fn default() -> Self {
        Self::from_codepage(1200)
    }
}

impl BiffTextEncoding {
    pub fn from_codepage(codepage: u16) -> Self {
        // [MS-XLS] 2.4.52 CodePage stores Windows codepage IDs. BIFF8 strings
        // are normally Unicode, but malformed or mixed-version workbooks can
        // still expose byte strings in the workbook stream.
        let single_byte = match codepage {
            65001 => encoding_rs::UTF_8,
            932 => encoding_rs::SHIFT_JIS,
            936 => encoding_rs::GBK,
            949 => encoding_rs::EUC_KR,
            950 => encoding_rs::BIG5,
            1250 => encoding_rs::WINDOWS_1250,
            1251 => encoding_rs::WINDOWS_1251,
            1252 | 1200 => WINDOWS_1252,
            1253 => encoding_rs::WINDOWS_1253,
            1254 => encoding_rs::WINDOWS_1254,
            1255 => encoding_rs::WINDOWS_1255,
            1256 => encoding_rs::WINDOWS_1256,
            1257 => encoding_rs::WINDOWS_1257,
            1258 => encoding_rs::WINDOWS_1258,
            _ => WINDOWS_1252,
        };
        Self { single_byte }
    }

    pub fn decode_bytes(self, bytes: &[u8], char_count: usize) -> (String, usize) {
        let count = char_count.min(bytes.len());
        let (text, _, _) = self.single_byte.decode(&bytes[..count]);
        (text.into_owned(), count)
    }

    pub fn decode_excel_string(
        self,
        bytes: &[u8],
        char_count: usize,
        high_byte: Option<bool>,
    ) -> Result<(String, usize)> {
        match high_byte {
            Some(true) => decode_biff_utf16_units(bytes, char_count),
            Some(false) | None => Ok(self.decode_bytes(bytes, char_count)),
        }
    }
}

pub fn decode_biff_utf16_units(bytes: &[u8], char_count: usize) -> Result<(String, usize)> {
    let byte_count = char_count
        .checked_mul(2)
        .ok_or_else(|| DocuCoreError::InvalidInput("UTF-16 string length overflow".to_string()))?;
    if bytes.len() < byte_count {
        return Err(DocuCoreError::InvalidInput(format!(
            "truncated UTF-16 string: need {byte_count} bytes, have {}",
            bytes.len()
        )));
    }
    let (text, _, _) = UTF_16LE.decode(&bytes[..byte_count]);
    Ok((text.into_owned(), byte_count))
}

pub fn decode_biff_unicode_string_no_cch(
    encoding: BiffTextEncoding,
    data: &[u8],
    char_count: usize,
) -> Result<(String, usize)> {
    // [MS-XLS] XLUnicodeStringNoCch stores option flags before string bytes.
    ensure_len(data, 1, "XLUnicodeString flags")?;
    let high_byte = data[0] & 0x01 != 0;
    let (text, used) = encoding.decode_excel_string(&data[1..], char_count, Some(high_byte))?;
    Ok((text, 1 + used))
}

pub fn parse_biff_short_string(
    record: &mut BiffRecord<'_>,
    encoding: BiffTextEncoding,
    biff: BiffVersion,
) -> Result<String> {
    // [MS-XLS] ShortXLUnicodeString stores one byte of character count; BIFF8
    // adds option flags before the string data.
    ensure_len(
        record.data,
        if biff.is_pre_biff8() { 1 } else { 2 },
        "ShortXLUnicodeString",
    )?;
    let char_count = record.data[0] as usize;
    record.data = &record.data[1..];
    let high_byte = if biff.is_pre_biff8() {
        None
    } else {
        let high_byte = record.data[0] & 0x01 != 0;
        record.data = &record.data[1..];
        Some(high_byte)
    };
    Ok(encoding
        .decode_excel_string(record.data, char_count, high_byte)?
        .0)
}

pub fn parse_biff_string(
    data: &[u8],
    encoding: BiffTextEncoding,
    biff: BiffVersion,
) -> Result<String> {
    // [MS-XLS] XLUnicodeString stores a 2-byte character count; BIFF8 adds
    // option flags before the string data.
    let expected = if biff.is_pre_biff8() { 2 } else { 3 };
    if data.len() < expected && data.len() == 2 && read_u16(data) == 0 {
        return Ok(String::new());
    }
    ensure_len(data, expected, "XLUnicodeString")?;
    let char_count = read_u16(data) as usize;
    if biff.is_pre_biff8() {
        Ok(encoding
            .decode_excel_string(&data[2..], char_count, None)?
            .0)
    } else {
        let high_byte = data[2] & 0x01 != 0;
        Ok(encoding
            .decode_excel_string(&data[3..], char_count, Some(high_byte))?
            .0)
    }
}

pub fn parse_biff_shared_strings(
    record: &mut BiffRecord<'_>,
    encoding: BiffTextEncoding,
) -> Result<Vec<String>> {
    // [MS-XLS] 2.4.272 SST stores total and unique counts followed by
    // XLUnicodeRichExtendedString records, which may span Continue records.
    ensure_len(record.data, 8, "SST")?;
    let unique_count = read_u32(&record.data[4..]) as usize;
    record.data = &record.data[8..];
    let remaining_bytes = record.remaining_len();
    if unique_count > remaining_bytes / 3 {
        return Err(DocuCoreError::InvalidInput(format!(
            "invalid SST unique string count {unique_count} for {remaining_bytes} remaining bytes"
        )));
    }
    let mut strings = Vec::new();
    for _ in 0..unique_count {
        if record.data.is_empty() {
            record.continue_record();
        }
        strings.push(read_biff_rich_extended_string(record, encoding)?);
    }
    Ok(strings)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BiffSheetKind {
    Worksheet,
    Macro,
    Chart,
    Vba,
    Unknown(u8),
}

impl BiffSheetKind {
    pub fn sheet_type(self) -> Option<SheetType> {
        match self {
            Self::Worksheet => Some(SheetType::Worksheet),
            Self::Macro => Some(SheetType::Macro),
            Self::Chart => Some(SheetType::Unknown("chart".to_string())),
            Self::Vba => Some(SheetType::Unknown("vba".to_string())),
            Self::Unknown(_) => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BiffSheetInfo {
    pub offset: usize,
    pub visibility: u8,
    pub kind: BiffSheetKind,
    pub name: String,
}

pub fn parse_biff_bound_sheet(
    record: &mut BiffRecord<'_>,
    encoding: BiffTextEncoding,
    biff: BiffVersion,
) -> Result<BiffSheetInfo> {
    // [MS-XLS] 2.4.28 BoundSheet8: lbPlyPos, hsState, dt, and sheet name.
    ensure_len(record.data, 6, "BoundSheet8")?;
    let offset = read_u32(record.data) as usize;
    let visibility = record.data[4] & 0b0011_1111;
    let kind = match record.data[5] {
        0x00 => BiffSheetKind::Worksheet,
        0x01 => BiffSheetKind::Macro,
        0x02 => BiffSheetKind::Chart,
        0x06 => BiffSheetKind::Vba,
        other => BiffSheetKind::Unknown(other),
    };
    record.data = &record.data[6..];
    let mut name = parse_biff_short_string(record, encoding, biff)?;
    name.retain(|ch| ch != '\0');
    Ok(BiffSheetInfo {
        offset,
        visibility,
        kind,
        name,
    })
}

pub fn parse_biff4_workbook_sheets(
    stream: &[u8],
    first_header: usize,
    encoding: BiffTextEncoding,
) -> Result<Vec<BiffSheetInfo>> {
    // BIFF4W SHEETHDR stores a sheet substream length followed by its name.
    // https://www.openoffice.org/sc/excelfileformat.pdf sections 10.1.1, 10.4, 10.5.
    let mut sheets = Vec::new();
    let mut cursor = first_header;
    loop {
        let remaining = stream.get(cursor..).ok_or_else(|| {
            DocuCoreError::InvalidInput("BIFF4 sheet header outside stream".into())
        })?;
        ensure_len(remaining, 4, "BIFF4 sheet header")?;
        let typ = read_u16(remaining);
        let length = read_u16(&remaining[2..]) as usize;
        if typ == RECORD_EOF && length == 0 {
            break;
        }
        if typ != RECORD_SHEET_HDR {
            return Err(DocuCoreError::InvalidInput(
                "expected BIFF4 SHEETHDR".into(),
            ));
        }
        ensure_len(remaining, 4 + length, "BIFF4 SHEETHDR body")?;
        ensure_len(&remaining[4..4 + length], 5, "BIFF4 SHEETHDR fields")?;
        let sheet_length = read_u32(&remaining[4..]) as usize;
        let sheet_start = cursor + 4 + length;
        let sheet_end = sheet_start
            .checked_add(sheet_length)
            .filter(|end| *end <= stream.len())
            .ok_or_else(|| DocuCoreError::InvalidInput("BIFF4 sheet extends past stream".into()))?;
        let body = &stream[sheet_start..sheet_end];
        ensure_len(body, 8, "BIFF4 sheet BOF")?;
        if read_u16(body) != RECORD_BOF_BIFF4 {
            return Err(DocuCoreError::InvalidInput(
                "expected BIFF4 sheet BOF".into(),
            ));
        }
        let kind = match read_u16(&body[6..]) {
            0x10 => BiffSheetKind::Worksheet,
            0x20 => BiffSheetKind::Chart,
            0x40 => BiffSheetKind::Macro,
            _ => {
                return Err(DocuCoreError::InvalidInput(
                    "unknown BIFF4 sheet kind".into(),
                ));
            }
        };
        if !body.ends_with(&[0x0a, 0, 0, 0]) {
            return Err(DocuCoreError::InvalidInput(
                "missing BIFF4 sheet EOF".into(),
            ));
        }
        let mut name_record = BiffRecord {
            typ,
            data: &remaining[8..4 + length],
            cont: Vec::new(),
        };
        let name = parse_biff_short_string(&mut name_record, encoding, BiffVersion::Biff4)?;
        sheets.push(BiffSheetInfo {
            offset: sheet_start,
            visibility: 0,
            kind,
            name,
        });
        cursor = sheet_end;
    }
    Ok(sheets)
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BiffFontStyle {
    pub height_twips: u16,
    pub color_index: u16,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BiffCellStyle {
    pub format_index: u16,
    pub font_index: usize,
    pub hor_align: u8,
    pub vert_align: u8,
    pub fill_pattern: u16,
    pub pattern_color_index: u16,
}

pub fn parse_biff_cell_format(
    record: &mut BiffRecord<'_>,
    encoding: BiffTextEncoding,
    biff: BiffVersion,
) -> Result<(u16, CellFormat)> {
    // [MS-XLS] 2.4.126 Format: number-format id plus format string. The
    // resulting classification is neutral and can format cached numeric values.
    ensure_len(record.data, 2, "Format")?;
    let format_index = read_u16(record.data);
    let text = parse_biff_string(&record.data[2..], encoding, biff)?;
    Ok((format_index, detect_custom_number_format(&text)))
}

pub fn parse_biff_font_style(data: &[u8], biff: BiffVersion) -> BiffFontStyle {
    let height_twips = if matches!(biff, BiffVersion::Biff2) || data.len() < 2 {
        0
    } else {
        read_u16(data)
    };
    let color_index = if matches!(biff, BiffVersion::Biff2) {
        0x7FFF
    } else if data.len() >= 6 {
        read_u16(&data[4..])
    } else {
        0
    };
    BiffFontStyle {
        height_twips,
        color_index,
    }
}

pub fn parse_biff_cell_style(data: &[u8], biff: BiffVersion) -> Result<BiffCellStyle> {
    ensure_len(data, 4, "XF")?;
    let font_index = read_u16(data) as usize;
    let format_index = read_u16(&data[2..]);
    let align = data.get(6).copied().unwrap_or(0);
    let vert_mask = if matches!(biff, BiffVersion::Biff3 | BiffVersion::Biff4) {
        0x30
    } else {
        0x70
    };
    // XF layout: BIFF8 stores the fill-pattern bits in the attrs word and
    // pattern/background color in the final brdbkg word; BIFF5 stores color in
    // the first brdbkg dword; BIFF3/4 keep it in the background word. See
    // [MS-XLS] ExtendedFormat/XF records:
    // https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-xls/
    let fill_pattern = match biff {
        BiffVersion::Biff8 if data.len() >= 18 => (read_u16(&data[16..]) >> 10) & 0x003F,
        _ => 1,
    };
    let pattern_color_index = match biff {
        BiffVersion::Biff8 if data.len() >= 20 => read_u16(&data[18..]) & 0x007F,
        BiffVersion::Biff5 if data.len() >= 16 => read_u32(&data[8..]) as u16 & 0x007F,
        BiffVersion::Biff3 | BiffVersion::Biff4 if data.len() >= 12 => {
            (read_u16(&data[10..]) & 0x07C0) >> 6
        }
        _ => 0,
    };
    Ok(BiffCellStyle {
        format_index,
        font_index,
        hor_align: align & 0x07,
        vert_align: (align & vert_mask) >> 4,
        fill_pattern,
        pattern_color_index,
    })
}

pub fn biff_cell_formats(
    styles: &[BiffCellStyle],
    custom_formats: &BTreeMap<u16, CellFormat>,
) -> Vec<CellFormat> {
    styles
        .iter()
        .map(|style| {
            custom_formats
                .get(&style.format_index)
                .copied()
                .unwrap_or_else(|| builtin_format_by_code(style.format_index))
        })
        .collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BiffCachedCell {
    pub row: u32,
    pub col: u32,
    pub xf_index: usize,
    pub value: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BiffBlankCell {
    pub row: u32,
    pub col: u32,
    pub xf_index: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BiffSharedStringCell {
    pub row: u32,
    pub col: u32,
    pub xf_index: usize,
    pub index: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BiffBoolErrorCell {
    pub row: u32,
    pub col: u32,
    pub xf_index: usize,
    pub value: u8,
    pub is_error: bool,
    pub kind: u8,
}

impl BiffBoolErrorCell {
    pub fn value_text(self) -> Result<String> {
        match self.kind {
            0x00 => Ok((self.value != 0).to_string()),
            0x01 => biff_error_text(self.value).map(str::to_string),
            other => Err(DocuCoreError::InvalidInput(format!(
                "unsupported BoolErr fError value 0x{other:02X}"
            ))),
        }
    }

    pub fn value_text_lossy(self) -> String {
        match self.kind {
            0x00 => (self.value != 0).to_string(),
            0x01 => excel_error_text(self.value)
                .unwrap_or("#VALUE!")
                .to_string(),
            _ => String::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BiffFormulaCachedValue {
    Number,
    StringRecord,
    Boolean(u8),
    Error(u8),
    EmptyString,
    UnsupportedSpecial(u8),
}

impl BiffFormulaCachedValue {
    pub fn value_text(
        self,
        raw_value: &[u8],
        format: Option<&CellFormat>,
        is_1904: bool,
    ) -> Result<Option<String>> {
        match self {
            Self::Number => Ok(Some(format_f64(read_f64(raw_value), format, is_1904))),
            Self::StringRecord => Ok(None),
            Self::Boolean(value) => Ok(Some((value != 0).to_string())),
            Self::Error(code) => biff_error_text(code).map(|text| Some(text.to_string())),
            Self::EmptyString => Ok(Some(String::new())),
            Self::UnsupportedSpecial(kind) => Err(DocuCoreError::InvalidInput(format!(
                "unsupported FormulaValue special type 0x{kind:02X}"
            ))),
        }
    }

    pub fn value_text_lossy(
        self,
        raw_value: &[u8],
        format: Option<&CellFormat>,
        is_1904: bool,
    ) -> Option<String> {
        match self {
            Self::Number => Some(format_f64(read_f64(raw_value), format, is_1904)),
            Self::StringRecord => None,
            Self::Boolean(value) => Some((value != 0).to_string()),
            Self::Error(code) => Some(excel_error_text(code).unwrap_or("#VALUE!").to_string()),
            Self::EmptyString => Some(String::new()),
            Self::UnsupportedSpecial(_) => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BiffFormulaCell<'a> {
    pub row: u32,
    pub col: u32,
    pub xf_index: usize,
    pub value_kind: BiffFormulaCachedValue,
    pub raw_value: &'a [u8],
    pub formula_data: &'a [u8],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BiffCellParsedFormula<'a> {
    pub token_data: &'a [u8],
    pub extra_data: &'a [u8],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BiffDefinedName<'a> {
    pub name: String,
    pub formula_data: &'a [u8],
    pub extra_data: &'a [u8],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BiffExternSheetRef {
    pub supbook_index: usize,
    pub itab_first: i16,
}

impl<'a> BiffFormulaCell<'a> {
    pub fn value_text(&self, formats: &[CellFormat], is_1904: bool) -> Result<Option<String>> {
        self.value_kind
            .value_text(self.raw_value, formats.get(self.xf_index), is_1904)
    }

    pub fn value_text_lossy(&self, formats: &[CellFormat], is_1904: bool) -> Option<String> {
        self.value_kind
            .value_text_lossy(self.raw_value, formats.get(self.xf_index), is_1904)
    }
}

pub fn parse_biff_number_cell(
    data: &[u8],
    formats: &[CellFormat],
    is_1904: bool,
) -> Result<BiffCachedCell> {
    // [MS-XLS] 2.4.183 Number: row, column, XF, IEEE754 value.
    ensure_len(data, 14, "Number")?;
    let row = read_u16(data) as u32;
    let col = read_u16(&data[2..]) as u32;
    let xf_index = read_u16(&data[4..]) as usize;
    let value = format_f64(read_f64(&data[6..]), formats.get(xf_index), is_1904);
    Ok(BiffCachedCell {
        row,
        col,
        xf_index,
        value,
    })
}

pub fn parse_biff_label_cell(
    data: &[u8],
    encoding: BiffTextEncoding,
    biff: BiffVersion,
) -> Result<BiffCachedCell> {
    // [MS-XLS] 2.4.148 Label: row, column, XF, and an XLUnicodeString value.
    ensure_len(data, 6, "Label")?;
    let row = read_u16(data) as u32;
    let col = read_u16(&data[2..]) as u32;
    let xf_index = read_u16(&data[4..]) as usize;
    let value = parse_biff_string(&data[6..], encoding, biff)?;
    Ok(BiffCachedCell {
        row,
        col,
        xf_index,
        value,
    })
}

pub fn parse_biff_bool_error_cell(data: &[u8]) -> Result<BiffBoolErrorCell> {
    // [MS-XLS] 2.4.24 BoolErr stores either a Boolean or error code.
    ensure_len(data, 8, "BoolErr")?;
    let kind = data[7];
    Ok(BiffBoolErrorCell {
        row: read_u16(data) as u32,
        col: read_u16(&data[2..]) as u32,
        xf_index: read_u16(&data[4..]) as usize,
        value: data[6],
        is_error: kind == 0x01,
        kind,
    })
}

pub fn parse_biff_rk_cell(
    data: &[u8],
    formats: &[CellFormat],
    is_1904: bool,
) -> Result<BiffCachedCell> {
    // [MS-XLS] 2.4.220 RK compresses a numeric value into four bytes.
    ensure_len(data, 10, "RK")?;
    parse_biff_rk_payload(data, &data[4..10], formats, is_1904)
}

pub fn parse_biff_mul_rk_cells(
    data: &[u8],
    formats: &[CellFormat],
    is_1904: bool,
) -> Result<Vec<BiffCachedCell>> {
    // [MS-XLS] 2.4.178 MulRk stores adjacent RK cells on one row.
    ensure_len(data, 6, "MulRK")?;
    let row = read_u16(data) as u32;
    let col_first = read_u16(&data[2..]) as u32;
    let col_last = read_u16(&data[data.len() - 2..]) as u32;
    let count = col_last
        .checked_sub(col_first)
        .and_then(|delta| delta.checked_add(1))
        .ok_or_else(|| DocuCoreError::InvalidInput("invalid MulRK column range".to_string()))?;
    let expected = 6 + 6 * count as usize;
    if data.len() != expected {
        return Err(DocuCoreError::InvalidInput(format!(
            "invalid MulRK length: expected {expected}, found {}",
            data.len()
        )));
    }
    data[4..data.len() - 2]
        .chunks_exact(6)
        .enumerate()
        .map(|(index, rk)| {
            let mut cell = parse_biff_rk_payload(data, rk, formats, is_1904)?;
            cell.row = row;
            cell.col = col_first + index as u32;
            Ok(cell)
        })
        .collect()
}

fn parse_biff_rk_payload(
    base_cell: &[u8],
    rk: &[u8],
    formats: &[CellFormat],
    is_1904: bool,
) -> Result<BiffCachedCell> {
    let xf_index = read_u16(rk) as usize;
    Ok(BiffCachedCell {
        row: read_u16(base_cell) as u32,
        col: read_u16(&base_cell[2..]) as u32,
        xf_index,
        value: format_rk_value(
            rk[2..6].try_into().expect("caller checked length"),
            formats.get(xf_index),
            is_1904,
        ),
    })
}

pub fn parse_biff_shared_string_cell(data: &[u8]) -> Result<BiffSharedStringCell> {
    // [MS-XLS] 2.4.150 LabelSst indexes the workbook Shared String Table.
    ensure_len(data, 10, "LabelSst")?;
    Ok(BiffSharedStringCell {
        row: read_u16(data) as u32,
        col: read_u16(&data[2..]) as u32,
        xf_index: read_u16(&data[4..]) as usize,
        index: read_u32(&data[6..]) as usize,
    })
}

pub fn parse_biff_blank_cell(data: &[u8]) -> Result<BiffBlankCell> {
    ensure_len(data, 6, "Blank")?;
    Ok(BiffBlankCell {
        row: read_u16(data) as u32,
        col: read_u16(&data[2..]) as u32,
        xf_index: read_u16(&data[4..]) as usize,
    })
}

pub fn parse_biff_mul_blank_cells(data: &[u8]) -> Result<Vec<BiffBlankCell>> {
    ensure_len(data, 6, "MulBlank")?;
    let row = read_u16(data) as u32;
    let col_first = read_u16(&data[2..]) as u32;
    let col_last = read_u16(&data[data.len() - 2..]) as u32;
    let count = col_last
        .checked_sub(col_first)
        .and_then(|delta| delta.checked_add(1))
        .ok_or_else(|| DocuCoreError::InvalidInput("invalid MulBlank column range".to_string()))?;
    let expected = 6 + 2 * count as usize;
    if data.len() != expected {
        return Err(DocuCoreError::InvalidInput(format!(
            "invalid MulBlank length: expected {expected}, found {}",
            data.len()
        )));
    }
    Ok(data[4..data.len() - 2]
        .chunks_exact(2)
        .enumerate()
        .map(|(index, xf)| BiffBlankCell {
            row,
            col: col_first + index as u32,
            xf_index: read_u16(xf) as usize,
        })
        .collect())
}

pub fn parse_biff_formula_cell(data: &[u8]) -> Result<BiffFormulaCell<'_>> {
    // [MS-XLS] 2.4.127 Formula: first 8 bytes after the cell header are the
    // cached result; formulas whose cached result is text are followed by String.
    ensure_len(data, 20, "Formula")?;
    let raw_value = &data[6..14];
    let value_kind = if raw_value[6] == 0xFF && raw_value[7] == 0xFF {
        match raw_value[0] {
            0x00 => BiffFormulaCachedValue::StringRecord,
            0x01 => BiffFormulaCachedValue::Boolean(raw_value[2]),
            0x02 => BiffFormulaCachedValue::Error(raw_value[2]),
            0x03 => BiffFormulaCachedValue::EmptyString,
            other => BiffFormulaCachedValue::UnsupportedSpecial(other),
        }
    } else {
        BiffFormulaCachedValue::Number
    };
    Ok(BiffFormulaCell {
        row: read_u16(data) as u32,
        col: read_u16(&data[2..]) as u32,
        xf_index: read_u16(&data[4..]) as usize,
        value_kind,
        raw_value,
        formula_data: &data[20..],
    })
}

pub fn parse_biff_cell_parsed_formula(data: &[u8]) -> Result<BiffCellParsedFormula<'_>> {
    // [MS-XLS] 2.5.198.3 CellParsedFormula stores a byte count (`cce`), the
    // RPN token stream (`rgce`), then optional token-specific trailing bytes.
    ensure_len(data, 2, "CellParsedFormula.cce")?;
    let token_len = read_u16(data) as usize;
    ensure_len(&data[2..], token_len, "CellParsedFormula.rgce")?;
    Ok(BiffCellParsedFormula {
        token_data: &data[2..2 + token_len],
        extra_data: &data[2 + token_len..],
    })
}

pub fn biff_cell_formula_tokens_hex_lossy(data: &[u8]) -> String {
    if data.len() < 2 {
        return String::new();
    }
    let token_len = read_u16(data) as usize;
    let end = 2 + token_len.min(data.len().saturating_sub(2));
    data[2..end]
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn parse_biff_defined_name_record<'a>(
    data: &'a [u8],
    encoding: BiffTextEncoding,
    biff: BiffVersion,
) -> Result<BiffDefinedName<'a>> {
    // [MS-XLS] 2.4.149 Lbl stores option flags/scope metadata, name character
    // count, formula byte count, the encoded name, then rgce/rgcb formula data.
    ensure_len(data, 14, "Lbl")?;
    let char_count = data[3] as usize;
    let formula_len = read_u16(&data[4..]) as usize;
    let (name, name_len) = if biff.is_pre_biff8() {
        encoding.decode_excel_string(&data[14..], char_count, None)?
    } else {
        decode_biff_unicode_string_no_cch(encoding, &data[14..], char_count)?
    };
    let formula_start = 14 + name_len;
    let formula_end = formula_start
        .checked_add(formula_len)
        .ok_or_else(|| DocuCoreError::InvalidInput("invalid Lbl formula length".to_string()))?;
    ensure_len(data, formula_end, "Lbl.rgce")?;
    Ok(BiffDefinedName {
        name,
        formula_data: &data[formula_start..formula_end],
        extra_data: &data[formula_end..],
    })
}

pub fn parse_biff_extern_sheet_refs(data: &[u8], biff: BiffVersion) -> Vec<BiffExternSheetRef> {
    if biff.is_pre_biff8() || data.len() < 2 {
        return Vec::new();
    }
    // [MS-XLS] ExternSheet stores a count followed by BIFF8 XTI structures.
    // Formula rendering owns the policy for mapping these indexes to names.
    let count = read_u16(data) as usize;
    data[2..]
        .chunks_exact(6)
        .take(count)
        .map(|xti| BiffExternSheetRef {
            supbook_index: read_u16(xti) as usize,
            itab_first: read_i16(&xti[2..4]),
        })
        .collect()
}

pub fn parse_biff_extern_name_record(
    data: &[u8],
    encoding: BiffTextEncoding,
    biff: BiffVersion,
) -> Result<Option<String>> {
    if biff.is_pre_biff8() {
        return Ok(None);
    }
    // [MS-XLS] ExternName stores the short name length at offset 6, followed
    // by an XLUnicodeStringNoCch name payload.
    ensure_len(data, 8, "ExternName")?;
    let char_count = data[6] as usize;
    if char_count == 0 {
        return Ok(None);
    }
    let (name, _) = decode_biff_unicode_string_no_cch(encoding, &data[7..], char_count)?;
    Ok((!name.is_empty()).then_some(name))
}

pub fn biff_error_text(code: u8) -> Result<&'static str> {
    excel_error_text(code).ok_or_else(|| {
        DocuCoreError::InvalidInput(format!("unsupported BIFF error code 0x{code:02X}"))
    })
}

fn read_biff_rich_extended_string(
    record: &mut BiffRecord<'_>,
    encoding: BiffTextEncoding,
) -> Result<String> {
    // [MS-XLS] 2.5.293 XLUnicodeRichExtendedString.
    if record.data.is_empty() {
        return Ok(String::new());
    }
    ensure_len(record.data, 3, "XLUnicodeRichExtendedString")?;
    let char_count = read_u16(record.data) as usize;
    let flags = record.data[2];
    record.data = &record.data[3..];
    let high_byte = flags & 0x01 != 0;
    let rich_runs = if flags & 0x08 != 0 {
        ensure_len(record.data, 2, "rich string run count")?;
        let count = read_u16(record.data) as usize;
        record.data = &record.data[2..];
        count
    } else {
        0
    };
    let ext_size = if flags & 0x04 != 0 {
        ensure_len(record.data, 4, "rich string ExtRst size")?;
        let size = read_i32(record.data).max(0) as usize;
        record.data = &record.data[4..];
        size
    } else {
        0
    };
    let text = read_biff_dbcs(record, encoding, char_count, high_byte)?;
    record.skip(rich_runs * 4)?;
    record.skip(ext_size)?;
    Ok(text)
}

fn read_biff_dbcs(
    record: &mut BiffRecord<'_>,
    encoding: BiffTextEncoding,
    mut char_count: usize,
    mut high_byte: bool,
) -> Result<String> {
    let mut output = String::new();
    while char_count > 0 {
        let available_chars = if high_byte {
            record.data.len() / 2
        } else {
            record.data.len()
        }
        .min(char_count);
        let (chunk, used) =
            encoding.decode_excel_string(record.data, available_chars, Some(high_byte))?;
        output.push_str(&chunk);
        record.data = &record.data[used..];
        char_count = char_count.saturating_sub(available_chars);
        if char_count > 0 {
            if !record.continue_record() {
                return Err(DocuCoreError::InvalidInput(
                    "continued BIFF string ended early".to_string(),
                ));
            }
            ensure_len(record.data, 1, "continued BIFF string flags")?;
            high_byte = record.data[0] & 0x01 != 0;
            record.data = &record.data[1..];
        }
    }
    Ok(output)
}

#[derive(Debug)]
pub struct BiffRecord<'a> {
    pub typ: u16,
    pub data: &'a [u8],
    cont: Vec<&'a [u8]>,
}

impl<'a> BiffRecord<'a> {
    pub fn continue_record(&mut self) -> bool {
        if self.cont.is_empty() {
            false
        } else {
            self.data = self.cont.remove(0);
            true
        }
    }

    pub fn skip(&mut self, mut len: usize) -> Result<()> {
        while len > 0 {
            if self.data.is_empty() && !self.continue_record() {
                return Err(DocuCoreError::InvalidInput(
                    "continued BIFF record ended early".to_string(),
                ));
            }
            let count = len.min(self.data.len());
            self.data = &self.data[count..];
            len -= count;
        }
        Ok(())
    }

    pub fn remaining_len(&self) -> usize {
        self.data.len() + self.cont.iter().map(|record| record.len()).sum::<usize>()
    }
}

pub struct BiffRecordIter<'a> {
    stream: &'a [u8],
    recover_truncated_tail: bool,
}

impl<'a> BiffRecordIter<'a> {
    pub fn new(stream: &'a [u8]) -> Self {
        Self {
            stream,
            recover_truncated_tail: false,
        }
    }

    pub fn new_with_truncated_tail_recovery(stream: &'a [u8]) -> Self {
        Self {
            stream,
            recover_truncated_tail: true,
        }
    }
}

impl<'a> Iterator for BiffRecordIter<'a> {
    type Item = Result<BiffRecord<'a>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.stream.is_empty() {
            return None;
        }
        if self.stream.len() < 4 {
            self.stream = &[];
            return Some(Err(DocuCoreError::InvalidInput(
                "truncated BIFF record header".to_string(),
            )));
        }
        let typ = read_u16(self.stream);
        let len = read_u16(&self.stream[2..]) as usize;
        if self.stream.len() < 4 + len {
            self.stream = &[];
            if self.recover_truncated_tail {
                return None;
            }
            return Some(Err(DocuCoreError::InvalidInput(format!(
                "BIFF record 0x{typ:04X} length extends past stream"
            ))));
        }
        let data = &self.stream[4..4 + len];
        self.stream = &self.stream[4 + len..];
        let mut cont = Vec::new();
        while self.stream.len() >= 4 && read_u16(self.stream) == RECORD_CONTINUE {
            let cont_len = read_u16(&self.stream[2..]) as usize;
            if self.stream.len() < 4 + cont_len {
                self.stream = &[];
                return Some(Err(DocuCoreError::InvalidInput(
                    "BIFF Continue record length extends past stream".to_string(),
                )));
            }
            cont.push(&self.stream[4..4 + cont_len]);
            self.stream = &self.stream[4 + cont_len..];
        }
        Some(Ok(BiffRecord { typ, data, cont }))
    }
}

pub fn is_truncated_biff_record_error(error: &DocuCoreError) -> bool {
    matches!(
        error,
        DocuCoreError::InvalidInput(message) if is_truncated_biff_record_error_message(message)
    )
}

pub fn is_truncated_biff_record_error_message(message: &str) -> bool {
    // These strings are emitted by `BiffRecordIter` for structurally truncated
    // BIFF record framing; callers own policy for whether recovery is allowed.
    message == "truncated BIFF record header"
        || message == "BIFF Continue record length extends past stream"
        || (message.starts_with("BIFF record 0x")
            && message.ends_with(" length extends past stream"))
}

fn read_u16(bytes: &[u8]) -> u16 {
    u16::from_le_bytes(bytes[..2].try_into().expect("caller checked length"))
}

fn read_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[..4].try_into().expect("caller checked length"))
}

fn read_i16(bytes: &[u8]) -> i16 {
    i16::from_le_bytes(bytes[..2].try_into().expect("caller checked length"))
}

fn read_i32(bytes: &[u8]) -> i32 {
    i32::from_le_bytes(bytes[..4].try_into().expect("caller checked length"))
}

fn read_f64(bytes: &[u8]) -> f64 {
    f64::from_le_bytes(bytes[..8].try_into().expect("caller checked length"))
}

fn ensure_len(bytes: &[u8], len: usize, context: &str) -> Result<()> {
    if bytes.len() < len {
        return Err(DocuCoreError::InvalidInput(format!(
            "truncated {context}: need {len} bytes, have {}",
            bytes.len()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::io::{Cursor, Write};

    use super::{
        BiffCellStyle, BiffFormulaCachedValue, BiffRecord, BiffRecordIter, BiffSheetKind,
        BiffTextEncoding, BiffVersion, BiffWorkbookStreamFlags, RECORD_BOF_BIFF4,
        RECORD_BOUND_SHEET8, RECORD_EOF, RECORD_FILE_PASS, RECORD_FORMAT, biff_cell_formats,
        biff_cell_formula_tokens_hex_lossy, decode_biff_unicode_string_no_cch,
        decode_biff_utf16_units, has_biff_workbook_stream, is_truncated_biff_record_error,
        is_truncated_biff_record_error_message, looks_like_biff_workbook_stream,
        looks_like_raw_biff_workbook, parse_biff_bool_error_cell, parse_biff_bound_sheet,
        parse_biff_cell_format, parse_biff_cell_parsed_formula, parse_biff_cell_style,
        parse_biff_codepage, parse_biff_date_mode, parse_biff_default_row_height,
        parse_biff_defined_name_record, parse_biff_dimensions, parse_biff_extern_name_record,
        parse_biff_extern_sheet_refs, parse_biff_font_style, parse_biff_formula_cell,
        parse_biff_mul_blank_cells, parse_biff_mul_rk_cells, parse_biff_number_cell,
        parse_biff_row_height, parse_biff_shared_string_cell, parse_biff_shared_strings,
        parse_biff_string, parse_biff_version, read_biff_workbook_stream_from_cfb,
        scan_biff_workbook_stream_flags,
    };
    use crate::excel::{CellFormat, SheetType};

    #[test]
    fn reads_biff_workbook_stream_from_cfb_aliases() {
        let payload = [0x09, 0x08, 0x04, 0x00, 0x00, 0x06, 0x10, 0x00];
        let mut compound = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
        compound
            .create_stream("/BOOK")
            .unwrap()
            .write_all(&payload)
            .unwrap();

        assert!(has_biff_workbook_stream(&compound));
        let raw = compound.into_inner().into_inner();

        assert_eq!(
            read_biff_workbook_stream_from_cfb(Cursor::new(raw)).unwrap(),
            payload
        );
    }

    #[test]
    fn scans_biff_workbook_stream_flags_and_raw_magic() {
        let mut workbook = Vec::new();
        workbook.extend_from_slice(&RECORD_BOF_BIFF4.to_le_bytes());
        workbook.extend_from_slice(&6u16.to_le_bytes());
        workbook.extend_from_slice(&0x0400u16.to_le_bytes());
        workbook.extend_from_slice(&0x0100u16.to_le_bytes());
        workbook.extend_from_slice(&0x113Du16.to_le_bytes());
        workbook.extend_from_slice(&RECORD_BOUND_SHEET8.to_le_bytes());
        workbook.extend_from_slice(&6u16.to_le_bytes());
        workbook.extend_from_slice(&0u32.to_le_bytes());
        workbook.push(0);
        workbook.push(0x01);
        workbook.extend_from_slice(&RECORD_FILE_PASS.to_le_bytes());
        workbook.extend_from_slice(&4u16.to_le_bytes());
        workbook.extend_from_slice(&[0x59, 0xB3, 0x0A, 0x9A]);

        assert!(looks_like_raw_biff_workbook(&workbook));
        assert_eq!(
            scan_biff_workbook_stream_flags(&workbook),
            BiffWorkbookStreamFlags {
                has_filepass: true,
                has_xlm_macros: true,
            }
        );
        assert_eq!(
            scan_biff_workbook_stream_flags(&workbook[..workbook.len() - 1]),
            BiffWorkbookStreamFlags {
                has_filepass: false,
                has_xlm_macros: true,
            }
        );
        assert!(!looks_like_raw_biff_workbook(&workbook[..3]));
    }

    #[test]
    fn validates_biff_workbook_stream_shape() {
        let mut workbook = Vec::new();
        workbook.extend_from_slice(&RECORD_BOF_BIFF4.to_le_bytes());
        workbook.extend_from_slice(&6u16.to_le_bytes());
        workbook.extend_from_slice(&0x0400u16.to_le_bytes());
        workbook.extend_from_slice(&0x0100u16.to_le_bytes());
        workbook.extend_from_slice(&0x113Du16.to_le_bytes());
        workbook.extend_from_slice(&RECORD_EOF.to_le_bytes());
        workbook.extend_from_slice(&0u16.to_le_bytes());

        assert!(looks_like_biff_workbook_stream(&workbook));
        assert!(!looks_like_biff_workbook_stream(&workbook[4..]));

        let mut truncated = Vec::new();
        truncated.extend_from_slice(&RECORD_BOF_BIFF4.to_le_bytes());
        truncated.extend_from_slice(&6u16.to_le_bytes());
        truncated.extend_from_slice(&0x0400u16.to_le_bytes());
        truncated.extend_from_slice(&0x0100u16.to_le_bytes());
        truncated.extend_from_slice(&0x113Du16.to_le_bytes());
        truncated.extend_from_slice(&RECORD_FORMAT.to_le_bytes());
        truncated.extend_from_slice(&10u16.to_le_bytes());
        truncated.push(0);
        assert!(!looks_like_biff_workbook_stream(&truncated));
    }

    #[test]
    fn decodes_single_byte_codepage_strings() {
        let (text, used) = BiffTextEncoding::from_codepage(1252)
            .decode_excel_string(b"\x48\xe9!", 2, Some(false))
            .unwrap();

        assert_eq!(text, "H\u{00e9}");
        assert_eq!(used, 2);
    }

    #[test]
    fn decodes_biff_utf16_units() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&('O' as u16).to_le_bytes());
        bytes.extend_from_slice(&('K' as u16).to_le_bytes());
        bytes.extend_from_slice(&('!' as u16).to_le_bytes());

        assert_eq!(
            decode_biff_utf16_units(&bytes, 2).unwrap(),
            ("OK".to_string(), 4)
        );
    }

    #[test]
    fn biff_sheet_kinds_project_to_shared_sheet_types() {
        assert_eq!(
            BiffSheetKind::Worksheet.sheet_type(),
            Some(SheetType::Worksheet)
        );
        assert_eq!(BiffSheetKind::Macro.sheet_type(), Some(SheetType::Macro));
        assert_eq!(
            BiffSheetKind::Chart.sheet_type(),
            Some(SheetType::Unknown("chart".to_string()))
        );
        assert_eq!(
            BiffSheetKind::Vba.sheet_type(),
            Some(SheetType::Unknown("vba".to_string()))
        );
        assert_eq!(BiffSheetKind::Unknown(0xff).sheet_type(), None);
    }

    #[test]
    fn iterates_biff_records_with_continue_payloads() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x00fcu16.to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(b"ab");
        bytes.extend_from_slice(&0x003cu16.to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(b"cd");

        let mut records = BiffRecordIter::new(&bytes);
        let mut record = records.next().unwrap().unwrap();
        assert_eq!(record.typ, 0x00fc);
        assert_eq!(record.data, b"ab");
        assert!(record.continue_record());
        assert_eq!(record.data, b"cd");
        assert!(records.next().is_none());
    }

    #[test]
    fn parses_bof_record_versions() {
        assert_eq!(parse_biff_version(0x0009, &[]), Some(BiffVersion::Biff2));
        assert_eq!(
            parse_biff_version(0x0809, &0x0600u16.to_le_bytes()),
            Some(BiffVersion::Biff8)
        );
        assert_eq!(parse_biff_version(0x0809, &[]), None);
    }

    #[test]
    fn parses_biff_codepage_and_date_mode_records() {
        let (text, used) = parse_biff_codepage(&1252u16.to_le_bytes())
            .unwrap()
            .decode_excel_string(b"\xe9!", 1, Some(false))
            .unwrap();
        assert_eq!(text, "\u{00e9}");
        assert_eq!(used, 1);

        assert!(parse_biff_codepage(&[]).is_none());
        assert_eq!(parse_biff_date_mode(&1u16.to_le_bytes()), Some(true));
        assert_eq!(parse_biff_date_mode(&0u16.to_le_bytes()), Some(false));
        assert_eq!(parse_biff_date_mode(&[]), None);
    }

    #[test]
    fn parses_biff_default_and_explicit_row_heights() {
        let mut default_with_options = 1u16.to_le_bytes().to_vec();
        default_with_options.extend_from_slice(&255u16.to_le_bytes());
        assert_eq!(
            parse_biff_default_row_height(&240u16.to_le_bytes()),
            Some(240)
        );
        assert_eq!(
            parse_biff_default_row_height(&default_with_options),
            Some(255)
        );
        assert_eq!(parse_biff_default_row_height(&[]), None);

        let mut row = vec![0u8; 16];
        row[0..2].copy_from_slice(&3u16.to_le_bytes());
        row[6..8].copy_from_slice(&0x80ffu16.to_le_bytes());
        assert_eq!(parse_biff_row_height(&row), Some((3, 255)));
        assert_eq!(parse_biff_row_height(&row[..15]), None);
    }

    #[test]
    fn parses_biff_dimensions_records() {
        let mut pre_biff8 = Vec::new();
        pre_biff8.extend_from_slice(&1u16.to_le_bytes());
        pre_biff8.extend_from_slice(&3u16.to_le_bytes());
        pre_biff8.extend_from_slice(&2u16.to_le_bytes());
        pre_biff8.extend_from_slice(&4u16.to_le_bytes());
        pre_biff8.extend_from_slice(&0u16.to_le_bytes());
        let dimensions = parse_biff_dimensions(&pre_biff8).unwrap();
        assert_eq!(dimensions.first_row, 1);
        assert_eq!(dimensions.last_row, 3);
        assert_eq!(dimensions.first_col, 2);
        assert_eq!(dimensions.last_col, 4);

        let mut biff8 = Vec::new();
        biff8.extend_from_slice(&1u32.to_le_bytes());
        biff8.extend_from_slice(&4u32.to_le_bytes());
        biff8.extend_from_slice(&3u16.to_le_bytes());
        biff8.extend_from_slice(&5u16.to_le_bytes());
        biff8.extend_from_slice(&0u16.to_le_bytes());
        let dimensions = parse_biff_dimensions(&biff8).unwrap();
        assert_eq!(dimensions.first_row, 1);
        assert_eq!(dimensions.last_row, 4);
        assert_eq!(dimensions.first_col, 3);
        assert_eq!(dimensions.last_col, 5);

        biff8[8..10].copy_from_slice(&0x0100u16.to_le_bytes());
        assert!(parse_biff_dimensions(&biff8).is_err());
        assert!(parse_biff_dimensions(&[]).is_err());
    }

    #[test]
    fn parses_biff_strings() {
        assert_eq!(
            parse_biff_string(
                &[2, 0, b'O', b'K'],
                BiffTextEncoding::default(),
                BiffVersion::Biff5
            )
            .unwrap(),
            "OK"
        );
        assert_eq!(
            parse_biff_string(
                &[2, 0, 0, b'O', b'K'],
                BiffTextEncoding::default(),
                BiffVersion::Biff8
            )
            .unwrap(),
            "OK"
        );
    }

    #[test]
    fn parses_biff_bound_sheet_metadata() {
        let mut data = Vec::new();
        data.extend_from_slice(&0x1234u32.to_le_bytes());
        data.push(0x41);
        data.push(0x01);
        data.push(7);
        data.push(0);
        data.extend_from_slice(b"Macro\0!");
        let mut record = BiffRecord {
            typ: 0x0085,
            data: &data,
            cont: Vec::new(),
        };

        let sheet =
            parse_biff_bound_sheet(&mut record, BiffTextEncoding::default(), BiffVersion::Biff8)
                .unwrap();
        assert_eq!(sheet.offset, 0x1234);
        assert_eq!(sheet.visibility, 0x01);
        assert_eq!(sheet.kind, BiffSheetKind::Macro);
        assert_eq!(sheet.name, "Macro!");
    }

    #[test]
    fn parses_biff_format_font_and_xf_styles() {
        let mut format_payload = Vec::new();
        format_payload.extend_from_slice(&164u16.to_le_bytes());
        format_payload.extend_from_slice(&3u16.to_le_bytes());
        format_payload.push(0);
        format_payload.extend_from_slice(b"m/d");
        let mut record = BiffRecord {
            typ: 0x041e,
            data: &format_payload,
            cont: Vec::new(),
        };

        assert_eq!(
            parse_biff_cell_format(&mut record, BiffTextEncoding::default(), BiffVersion::Biff8)
                .unwrap(),
            (164, CellFormat::DateTime)
        );

        let mut font_payload = Vec::new();
        font_payload.extend_from_slice(&240u16.to_le_bytes());
        font_payload.extend_from_slice(&0u16.to_le_bytes());
        font_payload.extend_from_slice(&10u16.to_le_bytes());
        let font = parse_biff_font_style(&font_payload, BiffVersion::Biff8);
        assert_eq!(font.height_twips, 240);
        assert_eq!(font.color_index, 10);

        let mut xf_payload = vec![0; 20];
        xf_payload[0..2].copy_from_slice(&1u16.to_le_bytes());
        xf_payload[2..4].copy_from_slice(&164u16.to_le_bytes());
        xf_payload[6] = 0x21;
        xf_payload[16..18].copy_from_slice(&(2u16 << 10).to_le_bytes());
        xf_payload[18..20].copy_from_slice(&12u16.to_le_bytes());
        let style = parse_biff_cell_style(&xf_payload, BiffVersion::Biff8).unwrap();
        assert_eq!(
            style,
            BiffCellStyle {
                format_index: 164,
                font_index: 1,
                hor_align: 1,
                vert_align: 2,
                fill_pattern: 2,
                pattern_color_index: 12,
            }
        );

        let mut custom_formats = BTreeMap::new();
        custom_formats.insert(164, CellFormat::DateTime);
        assert_eq!(
            biff_cell_formats(&[style], &custom_formats),
            vec![CellFormat::DateTime]
        );
    }

    #[test]
    fn decodes_unicode_string_without_character_count() {
        assert_eq!(
            decode_biff_unicode_string_no_cch(BiffTextEncoding::default(), &[0, b'O', b'K'], 2)
                .unwrap(),
            ("OK".to_string(), 3)
        );
    }

    #[test]
    fn parses_sst_strings_across_continue_records() {
        let mut sst = Vec::new();
        sst.extend_from_slice(&1u32.to_le_bytes());
        sst.extend_from_slice(&1u32.to_le_bytes());
        sst.extend_from_slice(&4u16.to_le_bytes());
        sst.push(0);
        sst.extend_from_slice(b"ab");

        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x00fcu16.to_le_bytes());
        bytes.extend_from_slice(&(sst.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&sst);
        bytes.extend_from_slice(&0x003cu16.to_le_bytes());
        bytes.extend_from_slice(&3u16.to_le_bytes());
        bytes.push(0);
        bytes.extend_from_slice(b"cd");

        let mut records = BiffRecordIter::new(&bytes);
        let mut record = records.next().unwrap().unwrap();
        assert_eq!(
            parse_biff_shared_strings(&mut record, BiffTextEncoding::default()).unwrap(),
            vec!["abcd".to_string()]
        );
    }

    #[test]
    fn parses_biff_cached_cell_payloads() {
        let mut number = Vec::new();
        number.extend_from_slice(&2u16.to_le_bytes());
        number.extend_from_slice(&3u16.to_le_bytes());
        number.extend_from_slice(&0u16.to_le_bytes());
        number.extend_from_slice(&42.0f64.to_le_bytes());

        let cell = parse_biff_number_cell(&number, &[], false).unwrap();
        assert_eq!(
            (cell.row, cell.col, cell.xf_index, cell.value.as_str()),
            (2, 3, 0, "42")
        );

        let bool_err = [2, 0, 4, 0, 0, 0, 1, 0];
        let cell = parse_biff_bool_error_cell(&bool_err).unwrap();
        assert_eq!(
            (cell.row, cell.col, cell.value_text().unwrap()),
            (2, 4, "true".to_string())
        );

        let label_sst = [2, 0, 5, 0, 0, 0, 7, 0, 0, 0];
        let cell = parse_biff_shared_string_cell(&label_sst).unwrap();
        assert_eq!((cell.row, cell.col, cell.index), (2, 5, 7));
    }

    #[test]
    fn parses_biff_rk_and_blank_runs() {
        let mut mul_rk = Vec::new();
        mul_rk.extend_from_slice(&1u16.to_le_bytes());
        mul_rk.extend_from_slice(&2u16.to_le_bytes());
        mul_rk.extend_from_slice(&0u16.to_le_bytes());
        mul_rk.extend_from_slice(&((42i32 << 2) as u32 | 0x02).to_le_bytes());
        mul_rk.extend_from_slice(&0u16.to_le_bytes());
        mul_rk.extend_from_slice(&((7i32 << 2) as u32 | 0x02).to_le_bytes());
        mul_rk.extend_from_slice(&3u16.to_le_bytes());

        let cells = parse_biff_mul_rk_cells(&mul_rk, &[], false).unwrap();
        assert_eq!(cells.len(), 2);
        assert_eq!(
            (cells[0].row, cells[0].col, cells[0].value.as_str()),
            (1, 2, "42")
        );
        assert_eq!(
            (cells[1].row, cells[1].col, cells[1].value.as_str()),
            (1, 3, "7")
        );

        let mut mul_blank = Vec::new();
        mul_blank.extend_from_slice(&4u16.to_le_bytes());
        mul_blank.extend_from_slice(&1u16.to_le_bytes());
        mul_blank.extend_from_slice(&8u16.to_le_bytes());
        mul_blank.extend_from_slice(&9u16.to_le_bytes());
        mul_blank.extend_from_slice(&2u16.to_le_bytes());

        let blanks = parse_biff_mul_blank_cells(&mul_blank).unwrap();
        assert_eq!(blanks.len(), 2);
        assert_eq!(
            (blanks[0].row, blanks[0].col, blanks[0].xf_index),
            (4, 1, 8)
        );
        assert_eq!(
            (blanks[1].row, blanks[1].col, blanks[1].xf_index),
            (4, 2, 9)
        );
    }

    #[test]
    fn splits_biff_formula_cached_value_from_formula_payload() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&6u16.to_le_bytes());
        formula.extend_from_slice(&1u16.to_le_bytes());
        formula.extend_from_slice(&0u16.to_le_bytes());
        formula.extend_from_slice(&[0x01, 0x00, 0x01, 0x00, 0, 0, 0xff, 0xff]);
        formula.extend_from_slice(&0u16.to_le_bytes());
        formula.extend_from_slice(&0u32.to_le_bytes());
        formula.extend_from_slice(&2u16.to_le_bytes());
        formula.extend_from_slice(&[0xac, 0x00]);

        let cell = parse_biff_formula_cell(&formula).unwrap();
        assert_eq!((cell.row, cell.col, cell.xf_index), (6, 1, 0));
        assert_eq!(cell.value_kind, BiffFormulaCachedValue::Boolean(1));
        assert_eq!(
            cell.value_text(&[], false).unwrap(),
            Some("true".to_string())
        );
        assert_eq!(cell.formula_data, &[2, 0, 0xac, 0x00]);
    }

    #[test]
    fn parses_biff_cell_formula_framing() {
        let data = [3, 0, 0xAA, 0xBB, 0xCC, 0xDD];
        let parsed = parse_biff_cell_parsed_formula(&data).unwrap();

        assert_eq!(parsed.token_data, &[0xAA, 0xBB, 0xCC]);
        assert_eq!(parsed.extra_data, &[0xDD]);
        assert_eq!(biff_cell_formula_tokens_hex_lossy(&data), "AA BB CC");
        assert_eq!(biff_cell_formula_tokens_hex_lossy(&[1]), "");
        assert_eq!(biff_cell_formula_tokens_hex_lossy(&[3, 0, 0xAA]), "AA");
        assert!(parse_biff_cell_parsed_formula(&[1]).is_err());
        assert!(parse_biff_cell_parsed_formula(&[3, 0, 0xAA]).is_err());
    }

    #[test]
    fn classifies_biff_record_truncation_errors() {
        let header_error = BiffRecordIter::new(&[0x09, 0x08, 0x04])
            .next()
            .unwrap()
            .unwrap_err();
        assert!(is_truncated_biff_record_error(&header_error));

        let length_error = BiffRecordIter::new(&[0x06, 0x00, 0x04, 0x00, 0xAA])
            .next()
            .unwrap()
            .unwrap_err();
        assert!(is_truncated_biff_record_error(&length_error));

        assert!(is_truncated_biff_record_error_message(
            "BIFF Continue record length extends past stream"
        ));
        assert!(!is_truncated_biff_record_error_message(
            "invalid Dimensions length 1"
        ));
    }

    #[test]
    fn parses_biff_defined_name_record_shells() {
        let mut biff8 = vec![0; 14];
        biff8[3] = 4;
        biff8[4..6].copy_from_slice(&3u16.to_le_bytes());
        biff8.push(0);
        biff8.extend_from_slice(b"Auto");
        biff8.extend_from_slice(&[0xAA, 0xBB, 0xCC, 0xDD]);

        let parsed =
            parse_biff_defined_name_record(&biff8, BiffTextEncoding::default(), BiffVersion::Biff8)
                .unwrap();

        assert_eq!(parsed.name, "Auto");
        assert_eq!(parsed.formula_data, &[0xAA, 0xBB, 0xCC]);
        assert_eq!(parsed.extra_data, &[0xDD]);

        let mut biff5 = vec![0; 14];
        biff5[3] = 2;
        biff5[4..6].copy_from_slice(&1u16.to_le_bytes());
        biff5.extend_from_slice(b"NM");
        biff5.extend_from_slice(&[0x42]);

        let parsed =
            parse_biff_defined_name_record(&biff5, BiffTextEncoding::default(), BiffVersion::Biff5)
                .unwrap();

        assert_eq!(parsed.name, "NM");
        assert_eq!(parsed.formula_data, &[0x42]);
        assert!(
            parse_biff_defined_name_record(
                &biff8[..biff8.len() - 2],
                BiffTextEncoding::default(),
                BiffVersion::Biff8
            )
            .is_err()
        );
    }

    #[test]
    fn parses_biff_extern_sheet_refs() {
        let mut data = 3u16.to_le_bytes().to_vec();
        data.extend_from_slice(&2u16.to_le_bytes());
        data.extend_from_slice(&(-1i16).to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&5u16.to_le_bytes());
        data.extend_from_slice(&3i16.to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&[0xAA, 0xBB]);

        let refs = parse_biff_extern_sheet_refs(&data, BiffVersion::Biff8);

        assert_eq!(refs.len(), 2);
        assert_eq!(refs[0].supbook_index, 2);
        assert_eq!(refs[0].itab_first, -1);
        assert_eq!(refs[1].supbook_index, 5);
        assert_eq!(refs[1].itab_first, 3);
        assert!(parse_biff_extern_sheet_refs(&data, BiffVersion::Biff5).is_empty());
        assert!(parse_biff_extern_sheet_refs(&[1], BiffVersion::Biff8).is_empty());
    }

    #[test]
    fn parses_biff_extern_name_record() {
        let mut data = vec![0; 7];
        data[6] = 3;
        data.push(0);
        data.extend_from_slice(b"Run");

        assert_eq!(
            parse_biff_extern_name_record(&data, BiffTextEncoding::default(), BiffVersion::Biff8)
                .unwrap()
                .as_deref(),
            Some("Run")
        );

        let mut empty = vec![0; 8];
        empty[6] = 0;
        assert!(
            parse_biff_extern_name_record(&empty, BiffTextEncoding::default(), BiffVersion::Biff8)
                .unwrap()
                .is_none()
        );
        assert!(
            parse_biff_extern_name_record(&data, BiffTextEncoding::default(), BiffVersion::Biff5)
                .unwrap()
                .is_none()
        );
        assert!(
            parse_biff_extern_name_record(
                &data[..7],
                BiffTextEncoding::default(),
                BiffVersion::Biff8
            )
            .is_err()
        );
    }
}
