use std::collections::BTreeMap;
use std::str::from_utf8;

use crate::detect::{DocuCoreError, Result};
use crate::excel::{CellRef, index_to_column};

// Microsoft has not published a modern normative SYLK specification. The
// grammar is stable enough for defensive parsing: records are line based,
// fields are semicolon-delimited, `ID` is the first record, `O;...;E` marks a
// macro sheet, `NN` defines names, and `C` stores cell values/formulas. See
// public Microsoft SYLK summaries and malware writeups:
// https://www.fileformat.info/format/sylk/egff.htm
// https://www.outflank.nl/blog/2019/10/30/abusing-the-sylk-file-format/

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SylkWorkbook {
    pub creator: Option<String>,
    pub macro_sheet: bool,
    pub record_counts: BTreeMap<String, usize>,
    pub names: Vec<SylkName>,
    pub cells: Vec<SylkCell>,
    pub max_row: u32,
    pub max_col: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SylkName {
    pub name: String,
    pub expression: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SylkCell {
    pub row: u32,
    pub col: u32,
    pub address: String,
    pub value: Option<String>,
    pub formula: Option<String>,
}

pub fn looks_like_sylk(raw: &[u8]) -> bool {
    raw.starts_with(b"ID;")
}

pub fn parse_sylk(raw: &[u8]) -> Result<SylkWorkbook> {
    let text = decode_sylk_text(raw);
    let mut lines = text.lines();
    let Some(first) = lines.next() else {
        return Err(DocuCoreError::InvalidInput("empty SYLK file".to_string()));
    };
    let first_fields = split_fields(first);
    if first_fields.first().map(String::as_str) != Some("ID") {
        return Err(DocuCoreError::InvalidInput(
            "SYLK file does not start with ID record".to_string(),
        ));
    }

    let mut workbook = SylkWorkbook::default();
    count_record(&mut workbook, "ID");
    workbook.creator = first_fields
        .iter()
        .skip(1)
        .find_map(|field| field.strip_prefix('P').map(ToOwned::to_owned));

    let mut current_row = 1u32;
    let mut current_col = 1u32;
    for line in lines {
        let fields = split_fields(line);
        let Some(record) = fields.first().map(String::as_str) else {
            continue;
        };
        count_record(&mut workbook, record);
        match record {
            "O" => {
                if fields.iter().skip(1).any(|field| field == "E") {
                    workbook.macro_sheet = true;
                }
            }
            "NN" => {
                if let Some(name) = parse_name_record(&fields) {
                    workbook.names.push(name);
                }
            }
            "C" => {
                if let Some(cell) = parse_cell_record(&fields, &mut current_row, &mut current_col)?
                {
                    workbook.max_row = workbook.max_row.max(cell.row);
                    workbook.max_col = workbook.max_col.max(cell.col);
                    workbook.cells.push(cell);
                }
            }
            "E" => break,
            _ => {}
        }
    }
    Ok(workbook)
}

fn decode_sylk_text(raw: &[u8]) -> String {
    // SYLK is an old line-oriented text interchange format. Most macro samples
    // are ASCII/UTF-8, but older workbooks may contain Windows ANSI bytes.
    match from_utf8(raw) {
        Ok(text) => text.to_string(),
        Err(_) => {
            let (text, _, _) = encoding_rs::WINDOWS_1252.decode(raw);
            text.into_owned()
        }
    }
}

fn count_record(workbook: &mut SylkWorkbook, record: &str) {
    *workbook
        .record_counts
        .entry(record.to_string())
        .or_default() += 1;
}

fn parse_name_record(fields: &[String]) -> Option<SylkName> {
    let mut name = None;
    let mut expression = None;
    for field in fields.iter().skip(1) {
        if let Some(value) = field.strip_prefix('N') {
            name = Some(unescape_value(value));
        } else if let Some(value) = field.strip_prefix('E') {
            expression = Some(unescape_value(value));
        }
    }
    Some(SylkName {
        name: name?,
        expression: expression?,
    })
}

fn parse_cell_record(
    fields: &[String],
    current_row: &mut u32,
    current_col: &mut u32,
) -> Result<Option<SylkCell>> {
    let mut row = None;
    let mut col = None;
    let mut value = None;
    let mut formula = None;

    for field in fields.iter().skip(1) {
        if let Some(number) = field.strip_prefix('Y') {
            row = Some(parse_u32(number, "SYLK cell row")?);
        } else if let Some(number) = field.strip_prefix('X') {
            col = Some(parse_u32(number, "SYLK cell column")?);
        } else if let Some(text) = field.strip_prefix('K') {
            value = Some(unescape_value(text));
        } else if let Some(text) = field.strip_prefix('E') {
            formula = Some(canonical_formula(text));
        }
    }

    // `C` records may omit row/column fields and continue from the last
    // explicit coordinate; Excel-produced SYLK commonly stores `C;Y2;...` for
    // the next cell in the same column.
    let row = row.unwrap_or(*current_row);
    *current_row = row;
    let col = col.unwrap_or(*current_col);
    *current_col = col;
    let Some(col_name) = index_to_column(col) else {
        return Err(DocuCoreError::InvalidInput(format!(
            "invalid SYLK column index {col}"
        )));
    };
    Ok(Some(SylkCell {
        row,
        col,
        address: CellRef::new(None, col_name, row).local_addr(),
        value,
        formula,
    }))
}

fn parse_u32(text: &str, context: &str) -> Result<u32> {
    text.parse::<u32>()
        .map_err(|error| DocuCoreError::InvalidInput(format!("{context} is invalid: {error}")))
}

fn canonical_formula(text: &str) -> String {
    let text = unescape_value(text);
    if text.trim_start().starts_with('=') {
        text
    } else {
        format!("={text}")
    }
}

fn unescape_value(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed[1..trimmed.len() - 1].replace("\"\"", "\"")
    } else {
        trimmed.to_string()
    }
}

fn split_fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = line.trim_end_matches('\r').chars().peekable();
    let mut in_string = false;

    while let Some(ch) = chars.next() {
        if ch == '"' {
            current.push(ch);
            if in_string && matches!(chars.peek(), Some('"')) {
                current.push(chars.next().expect("peeked"));
            } else {
                in_string = !in_string;
            }
        } else if ch == ';' && !in_string {
            fields.push(current);
            current = String::new();
        } else {
            current.push(ch);
        }
    }
    fields.push(current);
    fields
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_sylk_magic() {
        assert!(looks_like_sylk(b"ID;PWXL;N;E\r\n"));
        assert!(!looks_like_sylk(b"Id,ordinary,csv\r\n"));
    }

    #[test]
    fn parses_macro_name_and_cells() {
        let raw = br#"ID;PWXL;N;E
O;L;E;D;V0;K47;G100 0.001
NN;NAuto_Open;ER1C1
C;Y1;X1;KFALSE;EALERT("This is a sample Excel 4 macro")
C;Y2;KTRUE;EHALT()
E
"#;
        let workbook = parse_sylk(raw).unwrap();

        assert!(workbook.macro_sheet);
        assert_eq!(workbook.creator.as_deref(), Some("WXL"));
        assert_eq!(workbook.names[0].name, "Auto_Open");
        assert_eq!(workbook.names[0].expression, "R1C1");
        assert_eq!(workbook.cells[0].address, "A1");
        assert_eq!(
            workbook.cells[0].formula.as_deref(),
            Some("=ALERT(\"This is a sample Excel 4 macro\")")
        );
        assert_eq!(workbook.cells[1].address, "A2");
        assert_eq!(workbook.cells[1].formula.as_deref(), Some("=HALT()"));
    }
}
