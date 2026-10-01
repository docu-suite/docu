use std::collections::BTreeMap;
use std::fmt;

use chrono::{Datelike, Timelike};
use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub struct CellRef {
    pub sheet: Option<String>,
    pub col: String,
    pub row: u32,
}

impl CellRef {
    pub fn new(sheet: Option<String>, col: impl Into<String>, row: u32) -> Self {
        Self {
            sheet,
            col: col.into().to_ascii_uppercase(),
            row,
        }
    }

    pub fn local_addr(&self) -> String {
        format!("{}{}", self.col, self.row)
    }

    pub fn with_sheet(&self, sheet: impl Into<String>) -> Self {
        let mut cloned = self.clone();
        cloned.sheet = Some(sheet.into());
        cloned
    }
}

pub fn format_cell_ref(cell: &CellRef) -> String {
    let local = cell.local_addr();
    match &cell.sheet {
        Some(sheet) if needs_sheet_quotes(sheet) => {
            format!("'{}'!{}", sheet.replace('\'', "''"), local)
        }
        Some(sheet) => format!("{sheet}!{local}"),
        None => local,
    }
}

impl fmt::Display for CellRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.sheet {
            Some(sheet) => write!(f, "'{}'!{}{}", sheet, self.col, self.row),
            None => write!(f, "{}{}", self.col, self.row),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RangeRef {
    pub start: CellRef,
    pub end: CellRef,
    pub selected: Option<CellRef>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SheetType {
    Macro,
    Worksheet,
    Unknown(String),
}

impl SheetType {
    pub fn from_excel_type(value: &str) -> Self {
        match value.to_ascii_lowercase().as_str() {
            "macrosheet" | "macro" => Self::Macro,
            "worksheet" | "sheet" => Self::Worksheet,
            other => Self::Unknown(other.to_string()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Macro => "Macrosheet",
            Self::Worksheet => "Worksheet",
            Self::Unknown(value) => value,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum FormulaSourcePart {
    Literal(String),
    Expression(String),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cell {
    pub sheet: String,
    pub column: String,
    pub row: u32,
    pub formula: Option<String>,
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formula_source_parts: Option<Vec<FormulaSourcePart>>,
    pub attributes: BTreeMap<String, String>,
    pub is_set: bool,
}

impl Cell {
    pub fn new(sheet: impl Into<String>, column: impl Into<String>, row: u32) -> Self {
        Self {
            sheet: sheet.into(),
            column: column.into().to_ascii_uppercase(),
            row,
            formula: None,
            value: None,
            formula_source_parts: None,
            attributes: BTreeMap::new(),
            is_set: false,
        }
    }

    pub fn local_addr(&self) -> String {
        local_addr(&self.column, self.row)
    }

    pub fn reference(&self) -> CellRef {
        CellRef::new(Some(self.sheet.clone()), self.column.clone(), self.row)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sheet {
    pub name: String,
    pub sheet_type: SheetType,
    pub cells: BTreeMap<String, Cell>,
    pub row_attributes: BTreeMap<u32, BTreeMap<String, String>>,
    pub col_attributes: BTreeMap<String, BTreeMap<String, String>>,
    pub default_cell_attributes: BTreeMap<String, String>,
    pub default_height: Option<String>,
}

impl Sheet {
    pub fn new(name: impl Into<String>, sheet_type: SheetType) -> Self {
        Self {
            name: name.into(),
            sheet_type,
            cells: BTreeMap::new(),
            row_attributes: BTreeMap::new(),
            col_attributes: BTreeMap::new(),
            default_cell_attributes: BTreeMap::new(),
            default_height: None,
        }
    }

    pub fn add_cell(&mut self, mut cell: Cell) {
        cell.sheet = self.name.clone();
        self.cells.insert(cell.local_addr(), cell);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum Value {
    Blank,
    Number(f64),
    Bool(bool),
    Text(String),
    BinaryString { text: String, bytes: Vec<u8> },
    Cell(CellRef),
    Range(RangeRef),
    Array(Vec<Value>),
    Matrix(Vec<Vec<Value>>),
    Error(String),
}

impl Default for Value {
    fn default() -> Self {
        Self::Blank
    }
}

impl Value {
    pub fn display_text(&self) -> String {
        match self {
            Self::Blank => String::new(),
            Self::Number(number) => {
                if number.is_finite()
                    && number.fract() == 0.0
                    && *number >= i64::MIN as f64
                    && *number < i64::MAX as f64
                {
                    format!("{}", *number as i64)
                } else {
                    format!("{number}")
                }
            }
            Self::Bool(value) => value.to_string(),
            Self::Text(value) => value.clone(),
            Self::BinaryString { text, .. } => text.clone(),
            Self::Cell(cell_ref) => cell_ref.to_string(),
            Self::Range(range) => format!("{}:{}", range.start, range.end),
            Self::Array(values) => {
                let parts = values.iter().map(Value::display_text).collect::<Vec<_>>();
                format!("[{}]", parts.join(", "))
            }
            Self::Matrix(rows) => {
                let rows = rows
                    .iter()
                    .map(|row| {
                        let parts = row.iter().map(Value::display_text).collect::<Vec<_>>();
                        format!("[{}]", parts.join(", "))
                    })
                    .collect::<Vec<_>>();
                format!("[{}]", rows.join(", "))
            }
            Self::Error(value) => value.clone(),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_text())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value")]
pub enum DefinedNameValue {
    Text(String),
    Cell(CellRef),
    Value(Value),
}

impl DefinedNameValue {
    pub fn display_text(&self) -> String {
        match self {
            Self::Text(value) => value.clone(),
            Self::Cell(cell_ref) => cell_ref.to_string(),
            Self::Value(value) => value.display_text(),
        }
    }
}

pub fn normalize_defined_name(name: &str) -> String {
    let trimmed = name.trim().trim_matches('\'');
    if let Some(name) = builtin_defined_name(trimmed) {
        return name.to_string();
    }
    trimmed.replace("_xlnm.", "").to_ascii_lowercase()
}

fn builtin_defined_name(name: &str) -> Option<&'static str> {
    if name.chars().count() != 1 {
        return None;
    }
    // [MS-XLS] 2.5.15 `BuiltInName` indexes for internal defined names.
    match name.as_bytes().first().copied()? {
        0x00 => Some("consolidate_area"),
        0x01 => Some("auto_open"),
        0x02 => Some("auto_close"),
        0x03 => Some("extract"),
        0x04 => Some("database"),
        0x05 => Some("criteria"),
        0x06 => Some("print_area"),
        0x07 => Some("print_titles"),
        0x08 => Some("recorder"),
        0x09 => Some("data_form"),
        0x0A => Some("auto_activate"),
        0x0B => Some("auto_deactivate"),
        0x0C => Some("sheet_title"),
        0x0D => Some("filter_database"),
        _ => None,
    }
}

pub fn parse_binary_defined_name_value(value: &str) -> DefinedNameValue {
    let trimmed = value.trim().trim_start_matches('=');
    if let Some(cell_ref) = parse_cell_addr(trimmed) {
        DefinedNameValue::Cell(cell_ref)
    } else {
        DefinedNameValue::Text(trimmed.to_string())
    }
}

pub fn parse_spreadsheet_defined_name_value(value: &str) -> DefinedNameValue {
    let trimmed = value.trim();
    if let Some(cell_ref) = parse_cell_addr(trimmed) {
        DefinedNameValue::Cell(cell_ref)
    } else {
        DefinedNameValue::Text(trimmed.to_string())
    }
}

pub fn parse_sheet_defined_name_cell(
    expression: &str,
    sheet_name: &str,
) -> Option<DefinedNameValue> {
    // SYLK `NN` and similar sheet-local name records can store formulas such as
    // `R1C1`; `parse_cell_addr` accepts both A1 and R1C1 forms and normalizes
    // to the shared Excel model.
    let expression = expression.trim_start_matches('=').trim();
    parse_cell_addr(expression).map(|cell| DefinedNameValue::Cell(cell.with_sheet(sheet_name)))
}

pub fn column_to_index(s: &str) -> Option<u32> {
    let mut number = 0u32;
    for ch in s.chars() {
        if !ch.is_ascii_alphabetic() {
            return None;
        }
        let digit = (ch.to_ascii_uppercase() as u8 - b'A' + 1) as u32;
        number = number.checked_mul(26)?.checked_add(digit)?;
    }
    Some(number)
}

pub fn index_to_column(mut n: u32) -> Option<String> {
    if n == 0 {
        return None;
    }
    let mut s = String::new();
    while n > 0 {
        let rem = (n - 1) % 26;
        s.insert(0, (b'A' + rem as u8) as char);
        n = (n - 1) / 26;
    }
    Some(s)
}

static A1_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)^(?:(?P<sheet>'[^']+'|[^!]+)!)?\$?(?P<col>[a-z]+)\$?(?P<row>\d+)$")
        .expect("valid A1 regex")
});

static R1C1_ABS_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)^(?:(?P<sheet>'[^']+'|[^!]+)!)?R(?P<row>\d+)C(?P<col>\d+)$")
        .expect("valid R1C1 regex")
});

static RANGE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?i)^(?:(?P<sheet>'[^']+'|[^!]+)!)?\$?(?P<col1>[a-z]+)\$?(?P<row1>\d+):\$?(?P<col2>[a-z]+)\$?(?P<row2>\d+)$",
    )
    .expect("valid range regex")
});

static R1C1_RANGE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?i)^(?:(?P<sheet>'[^']+'|[^!]+)!)?R(?P<row1>\d+)C(?P<col1>\d+):R(?P<row2>\d+)C(?P<col2>\d+)$",
    )
    .expect("valid R1C1 range regex")
});

pub fn strip_sheet_quotes(sheet: &str) -> String {
    let trimmed = sheet.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('\'') && trimmed.ends_with('\'') {
        trimmed[1..trimmed.len() - 1].to_string()
    } else {
        trimmed.to_string()
    }
}

fn needs_sheet_quotes(sheet_name: &str) -> bool {
    !sheet_name
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

pub fn parse_cell_addr(input: &str) -> Option<CellRef> {
    parse_r1c1_cell_addr(input).or_else(|| parse_a1_cell_addr(input))
}

pub fn parse_a1_cell_addr(input: &str) -> Option<CellRef> {
    let cleaned = input.trim().trim_matches('"');
    let caps = A1_RE.captures(cleaned)?;
    let sheet = caps.name("sheet").map(|m| strip_sheet_quotes(m.as_str()));
    let col = caps.name("col")?.as_str().to_ascii_uppercase();
    if column_to_index(&col)? > 16_384 {
        return None;
    }
    let row = caps.name("row")?.as_str().parse::<u32>().ok()?;
    Some(CellRef::new(sheet, col, row))
}

pub fn parse_r1c1_cell_addr(input: &str) -> Option<CellRef> {
    let cleaned = input.trim().trim_matches('"');
    let caps = R1C1_ABS_RE.captures(cleaned)?;
    let sheet = caps.name("sheet").map(|m| strip_sheet_quotes(m.as_str()));
    let row = caps.name("row")?.as_str().parse::<u32>().ok()?;
    let col_num = caps.name("col")?.as_str().parse::<u32>().ok()?;
    if col_num == 0 || col_num > 16_384 {
        return None;
    }
    Some(CellRef::new(sheet, index_to_column(col_num)?, row))
}

pub fn parse_range_addr(input: &str) -> Option<RangeRef> {
    parse_r1c1_range_addr(input).or_else(|| parse_a1_range_addr(input))
}

pub fn parse_a1_range_addr(input: &str) -> Option<RangeRef> {
    let cleaned = input.trim().trim_matches('"');
    let caps = RANGE_RE.captures(cleaned)?;
    let sheet = caps.name("sheet").map(|m| strip_sheet_quotes(m.as_str()));
    let col1 = caps.name("col1")?.as_str().to_ascii_uppercase();
    let col2 = caps.name("col2")?.as_str().to_ascii_uppercase();
    if column_to_index(&col1)? > 16_384 || column_to_index(&col2)? > 16_384 {
        return None;
    }
    let start = CellRef::new(
        sheet.clone(),
        col1,
        caps.name("row1")?.as_str().parse::<u32>().ok()?,
    );
    let end = CellRef::new(
        sheet,
        col2,
        caps.name("row2")?.as_str().parse::<u32>().ok()?,
    );
    Some(RangeRef {
        start,
        end,
        selected: None,
    })
}

pub fn parse_r1c1_range_addr(input: &str) -> Option<RangeRef> {
    let cleaned = input.trim().trim_matches('"');
    let caps = R1C1_RANGE_RE.captures(cleaned)?;
    let sheet = caps.name("sheet").map(|m| strip_sheet_quotes(m.as_str()));
    let col1 = caps.name("col1")?.as_str().parse::<u32>().ok()?;
    let col2 = caps.name("col2")?.as_str().parse::<u32>().ok()?;
    if col1 == 0 || col1 > 16_384 || col2 == 0 || col2 > 16_384 {
        return None;
    }
    let start = CellRef::new(
        sheet.clone(),
        index_to_column(col1)?,
        caps.name("row1")?.as_str().parse::<u32>().ok()?,
    );
    let end = CellRef::new(
        sheet,
        index_to_column(col2)?,
        caps.name("row2")?.as_str().parse::<u32>().ok()?,
    );
    Some(RangeRef {
        start,
        end,
        selected: None,
    })
}

pub fn convert_twip_to_point(twips: f64) -> f64 {
    twips * 0.05
}

pub fn format_twips_as_quarter_points(twips: u16) -> String {
    let quarters = ((u32::from(twips) * 4) + 10) / 20;
    let whole = quarters / 4;
    let frac = quarters % 4;
    if frac == 0 {
        whole.to_string()
    } else {
        let decimal = match frac {
            1 => "25",
            2 => "5",
            3 => "75",
            _ => unreachable!(),
        };
        format!("{whole}.{decimal}")
    }
}

pub fn format_twips_as_trimmed_points(twips: u16) -> String {
    let points = convert_twip_to_point(f64::from(twips));
    let mut text = format!("{points:.6}");
    while text.contains('.') && text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    text
}

pub fn local_addr(col: &str, row: u32) -> String {
    format!("{}{}", col.to_ascii_uppercase(), row)
}

pub fn parse_number_like(value: &str) -> Option<f64> {
    value.trim().trim_matches('"').parse::<f64>().ok()
}

pub fn parse_bool_like(value: &str) -> Option<bool> {
    match value.trim().trim_matches('"').to_ascii_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

pub fn excel_error_text(code: u8) -> Option<&'static str> {
    // [MS-XLS] 2.5.6 and [MS-XLSB] error-value records use the same compact
    // error-code assignments for the standard worksheet errors.
    match code {
        0x00 => Some("#NULL!"),
        0x07 => Some("#DIV/0!"),
        0x0F => Some("#VALUE!"),
        0x17 => Some("#REF!"),
        0x1D => Some("#NAME?"),
        0x24 => Some("#NUM!"),
        0x2A => Some("#N/A"),
        0x2B => Some("#GETTING_DATA"),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum CellFormat {
    Other,
    DateTime,
    TimeDelta,
}

pub fn detect_custom_number_format(format: &str) -> CellFormat {
    // [MS-XLS] Format and [MS-XLSB] BrtFmt ultimately reference Excel number
    // format strings. For analysis we only need to know whether a cached
    // numeric value should be rendered as a date/time-like value.
    let mut escaped = false;
    let mut quoted = false;
    let mut brackets = 0u8;
    let mut prev = ' ';
    let mut hms = false;
    let mut ap = false;
    for ch in format.chars() {
        match (ch, escaped, quoted, ap, brackets) {
            (_, true, ..) => escaped = false,
            ('_' | '\\', ..) => escaped = true,
            ('"', _, true, _, _) => quoted = false,
            (_, _, true, _, _) => {}
            ('"', _, _, _, _) => quoted = true,
            (';', ..) => return CellFormat::Other,
            ('[', ..) => brackets = brackets.saturating_add(1),
            (']', .., 1) if hms => return CellFormat::TimeDelta,
            (']', ..) => brackets = brackets.saturating_sub(1),
            ('a' | 'A', _, _, false, 0) => ap = true,
            ('p' | 'm' | '/' | 'P' | 'M', _, _, true, 0) => return CellFormat::DateTime,
            ('d' | 'm' | 'h' | 'y' | 's' | 'D' | 'M' | 'H' | 'Y' | 'S', _, _, false, 0) => {
                return CellFormat::DateTime;
            }
            _ => {
                if hms && ch.eq_ignore_ascii_case(&prev) {
                    // still inside [hh], [mm], or [ss]
                } else {
                    hms = prev == '[' && matches!(ch, 'm' | 'h' | 's' | 'M' | 'H' | 'S');
                }
            }
        }
        prev = ch;
    }
    CellFormat::Other
}

pub fn builtin_format_by_code(code: u16) -> CellFormat {
    // Built-in Excel number format IDs; see [MS-XLS] 2.5.161 IFmt and
    // [MS-XLSB] 2.5.178 IFmt.
    match code {
        14..=22 | 45 | 47 => CellFormat::DateTime,
        46 => CellFormat::TimeDelta,
        _ => CellFormat::Other,
    }
}

pub fn format_i64(value: i64, format: Option<&CellFormat>, is_1904: bool) -> String {
    match format {
        Some(CellFormat::DateTime) => excel_serial_to_string(value as f64, is_1904),
        Some(CellFormat::TimeDelta) => value.to_string(),
        _ => value.to_string(),
    }
}

pub fn format_f64(value: f64, format: Option<&CellFormat>, is_1904: bool) -> String {
    match format {
        Some(CellFormat::DateTime) => excel_serial_to_string(value, is_1904),
        Some(CellFormat::TimeDelta) => value.to_string(),
        _ => value.to_string(),
    }
}

pub fn format_rk_value(data: &[u8; 4], format: Option<&CellFormat>, is_1904: bool) -> String {
    // [MS-XLS] RK and [MS-XLSB] BrtCellRk encode numbers in four bytes: bit 0
    // divides by 100, bit 1 selects a signed 30-bit integer, otherwise the
    // payload is the high 30 bits of an IEEE754 double.
    let d100 = (data[0] & 1) != 0;
    let is_int = (data[0] & 2) != 0;
    if is_int {
        let value = (read_i32(data) >> 2) as i64;
        if d100 && value % 100 != 0 {
            format_f64(value as f64 / 100.0, format, is_1904)
        } else {
            format_i64(if d100 { value / 100 } else { value }, format, is_1904)
        }
    } else {
        let mut raw = [0u8; 8];
        raw[4..].copy_from_slice(data);
        raw[4] &= 0xFC;
        let value = f64::from_le_bytes(raw);
        format_f64(if d100 { value / 100.0 } else { value }, format, is_1904)
    }
}

fn excel_serial_to_string(value: f64, is_1904: bool) -> String {
    // Excel date serials are documented in MS-OI29500 / ECMA-376 and referenced
    // by [MS-XLS] DateMode and [MS-XLSB] BrtWbProp date1904. Use ISO-ish text
    // for deterministic cached-value rendering.
    if !value.is_finite() {
        return value.to_string();
    }
    let base = if is_1904 {
        chrono::NaiveDate::from_ymd_opt(1904, 1, 1)
    } else {
        chrono::NaiveDate::from_ymd_opt(1899, 12, 30)
    };
    let Some(base) = base else {
        return value.to_string();
    };
    let days = value.trunc() as i64;
    let Some(day_delta) = chrono::TimeDelta::try_days(days) else {
        return value.to_string();
    };
    let seconds = ((value.fract().abs()) * 86_400.0).round() as i64;
    let Some(second_delta) = chrono::TimeDelta::try_seconds(seconds) else {
        return value.to_string();
    };
    let Some(date) = base.checked_add_signed(day_delta) else {
        return value.to_string();
    };
    let Some(datetime) = date.and_hms_opt(0, 0, 0) else {
        return value.to_string();
    };
    let Some(datetime) = datetime.checked_add_signed(second_delta) else {
        return value.to_string();
    };
    if datetime.time().num_seconds_from_midnight() == 0 {
        format!(
            "{:04}-{:02}-{:02}",
            datetime.date().year(),
            datetime.date().month(),
            datetime.date().day()
        )
    } else {
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
            datetime.date().year(),
            datetime.date().month(),
            datetime.date().day(),
            datetime.time().hour(),
            datetime.time().minute(),
            datetime.time().second()
        )
    }
}

fn read_i32(data: &[u8; 4]) -> i32 {
    i32::from_le_bytes(*data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_round_trip() {
        for (name, idx) in [("A", 1), ("Z", 26), ("AA", 27), ("XFD", 16384)] {
            assert_eq!(column_to_index(name), Some(idx));
            assert_eq!(index_to_column(idx).as_deref(), Some(name));
        }
    }

    #[test]
    fn parses_a1_and_r1c1() {
        assert_eq!(
            parse_cell_addr("'Macro 1'!$B$12").unwrap().local_addr(),
            "B12"
        );
        assert_eq!(parse_cell_addr("R3C2").unwrap().local_addr(), "B3");
        let range = parse_range_addr("'Macro 1'!R3C2:R4C5").unwrap();
        assert_eq!(range.start.local_addr(), "B3");
        assert_eq!(range.end.local_addr(), "E4");
    }

    #[test]
    fn formats_sheet_references_like_excel() {
        assert_eq!(
            format_cell_ref(&CellRef::new(Some("Macro1".to_string()), "B", 12)),
            "Macro1!B12"
        );
        assert_eq!(
            format_cell_ref(&CellRef::new(Some("Macro 1".to_string()), "B", 12)),
            "'Macro 1'!B12"
        );
        assert_eq!(
            format_cell_ref(&CellRef::new(Some("Bob's".to_string()), "B", 12)),
            "'Bob''s'!B12"
        );
    }

    #[test]
    fn normalizes_builtin_and_ooxml_defined_names() {
        assert_eq!(normalize_defined_name("\u{1}"), "auto_open");
        assert_eq!(normalize_defined_name("'_xlnm.Auto_Open'"), "auto_open");
        assert_eq!(normalize_defined_name("MacroStart"), "macrostart");
    }

    #[test]
    fn parses_format_specific_defined_name_values() {
        assert_eq!(
            parse_binary_defined_name_value("=Sheet1!A1").display_text(),
            "'Sheet1'!A1"
        );
        assert_eq!(
            parse_binary_defined_name_value("=SUM(A1:A2)").display_text(),
            "SUM(A1:A2)"
        );
        assert_eq!(
            parse_spreadsheet_defined_name_value("=SUM(A1:A2)").display_text(),
            "=SUM(A1:A2)"
        );
        assert_eq!(
            parse_sheet_defined_name_cell("=R1C1", "Sheet1")
                .unwrap()
                .display_text(),
            "'Sheet1'!A1"
        );
    }

    #[test]
    fn formats_twips_for_excel_metadata() {
        assert_eq!(convert_twip_to_point(240.0), 12.0);
        assert_eq!(format_twips_as_quarter_points(255), "12.75");
        assert_eq!(format_twips_as_quarter_points(240), "12");
        assert_eq!(format_twips_as_trimmed_points(210), "10.5");
        assert_eq!(format_twips_as_trimmed_points(200), "10");
    }

    #[test]
    fn date_formatted_cached_number_renders_as_excel_serial_date() {
        assert_eq!(
            format_f64(2.0, Some(&CellFormat::DateTime), false),
            "1900-01-01"
        );
    }

    #[test]
    fn malformed_date_formatted_cached_number_stays_raw() {
        let value = 1.0e20;

        assert_eq!(
            format_f64(value, Some(&CellFormat::DateTime), false),
            value.to_string()
        );
    }

    #[test]
    fn formats_rk_values() {
        assert_eq!(
            format_rk_value(&[0xAA, 0x00, 0x00, 0x00], None, false),
            "42"
        );
        assert_eq!(
            format_rk_value(&[0x97, 0x01, 0x00, 0x00], None, false),
            "1.01"
        );
        assert_eq!(format_rk_value(&[0x00, 0x00, 0x00, 0x40], None, false), "2");
    }

    #[test]
    fn maps_standard_excel_error_codes() {
        assert_eq!(excel_error_text(0x1D), Some("#NAME?"));
        assert_eq!(excel_error_text(0xFF), None);
    }
}
