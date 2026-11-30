use std::fs::read;
use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use docu_core::excel::{DefinedNameValue, Value};
use docu_core::report::escape_report_text;
use docu_win_rt::MemoryRecord;
use md5::{Digest as Md5Digest, Md5};
use serde_json::{Value as JsonValue, json};
use sha2::Sha256;
use xlm_macro::{AnalysisDiagnostics, ExtractRecord, FileRecord, InterpretationRecord, Workbook};

const REPORT_ANALYZED_BY: &str = "docu-xlm";
const REPORT_LINK: &str = env!("CARGO_PKG_REPOSITORY");
const REPORT_FORMAT_VERSION: u8 = 1;

pub(crate) fn format_interpretation_record(
    record: &InterpretationRecord,
    format: &str,
    with_indent: bool,
) -> String {
    let indent = if with_indent {
        "\t".repeat(record.indent())
    } else {
        String::new()
    };
    let formula = escape_report_text(record.formula());
    format
        .replace(
            "[[CELL-ADDR]]",
            &format!("{:10}", record.cell().local_addr()),
        )
        .replace("[[STATUS]]", &format!("{:20}", record.status().name()))
        .replace("[[INT-FORMULA]]", &format!("{indent}{formula}"))
}

pub(crate) fn format_extract_record(record: &ExtractRecord, format: &str) -> Option<String> {
    match record.cell_addr() {
        None => Some(format!(
            "SHEET: {}, {}",
            record.sheet(),
            record.sheet_type()
        )),
        Some(cell_addr) => Some(
            format
                .replace("[[CELL-ADDR]]", cell_addr)
                .replace(
                    "[[CELL-FORMULA]]",
                    &escape_report_text(record.formula().unwrap_or("")),
                )
                .replace(
                    "[[CELL-VALUE]]",
                    &escape_report_text(record.value().unwrap_or("")),
                ),
        ),
    }
}

pub(crate) fn json_report(
    file: &Path,
    workbook: &Workbook,
    records: &[InterpretationRecord],
    memory: &[MemoryRecord],
    files: &std::collections::BTreeMap<String, FileRecord>,
    diagnostics: &AnalysisDiagnostics,
) -> std::io::Result<JsonValue> {
    let bytes = read(file)?;
    let md5_hash = format!("{:x}", Md5::digest(&bytes));
    let sha256_hash = format!("{:x}", Sha256::digest(&bytes));

    let defined_names = workbook
        .defined_names()
        .map(|(key, value)| (key.to_string(), defined_name_json(value)))
        .collect::<serde_json::Map<_, _>>();

    let record_values = records
        .iter()
        .enumerate()
        .map(|(index, record)| {
            json!({
                "index": index,
                "sheet": record.cell().sheet.clone().unwrap_or_default(),
                "cell_add": record.cell().local_addr(),
                "status": format!("{:?}", record.status()),
                "formula": record.formula(),
            })
        })
        .collect::<Vec<_>>();

    let memory_records = memory
        .iter()
        .map(|record| {
            json!({
                "base": record.base,
                "size": record.size,
                "data_base64": hex_string(&record.data),
            })
        })
        .collect::<Vec<_>>();

    let file_records = files
        .iter()
        .filter(|(_, file)| !file.content().is_empty())
        .map(|(path, file)| {
            json!({
                "path": path,
                "access": file.access(),
                "content_base64": BASE64.encode(file.content().as_bytes()),
            })
        })
        .collect::<Vec<_>>();

    Ok(json!({
        "file_path": file.display().to_string(),
        "md5_hash": md5_hash,
        "sha256_hash": sha256_hash,
        "analysis_timestamp": chrono::Utc::now().timestamp(),
        "format_version": REPORT_FORMAT_VERSION,
        "analyzed_by": REPORT_ANALYZED_BY,
        "link": REPORT_LINK,
        "defined_names": defined_names,
        "diagnostics": diagnostics_json(diagnostics),
        "records": record_values,
        "memory_records": memory_records,
        "files": file_records,
    }))
}

pub(crate) fn extract_json_report(
    file: &Path,
    workbook: &Workbook,
    records: &[ExtractRecord],
) -> std::io::Result<JsonValue> {
    let bytes = read(file)?;
    let md5_hash = format!("{:x}", Md5::digest(&bytes));
    let sha256_hash = format!("{:x}", Sha256::digest(&bytes));
    let defined_names = workbook
        .defined_names()
        .map(|(key, value)| (key.to_string(), defined_name_json(value)))
        .collect::<serde_json::Map<_, _>>();
    let record_values = records
        .iter()
        .enumerate()
        .filter_map(|(index, record)| {
            record.cell_addr().map(|cell_addr| {
                json!({
                    "index": index,
                    "sheet": record.sheet(),
                    "cell_add": cell_addr,
                    "status": "EXTRACTED",
                    "formula": record.formula().unwrap_or_default(),
                    "value": record.value().unwrap_or_default(),
                })
            })
        })
        .collect::<Vec<_>>();

    Ok(json!({
        "file_path": file.display().to_string(),
        "md5_hash": md5_hash,
        "sha256_hash": sha256_hash,
        "analysis_timestamp": chrono::Utc::now().timestamp(),
        "format_version": REPORT_FORMAT_VERSION,
        "analyzed_by": REPORT_ANALYZED_BY,
        "link": REPORT_LINK,
        "defined_names": defined_names,
        "records": record_values,
        "memory_records": [],
        "files": [],
    }))
}

fn defined_name_json(value: &DefinedNameValue) -> JsonValue {
    match value {
        DefinedNameValue::Text(value) => json!(value),
        DefinedNameValue::Cell(cell_ref) => json!(cell_ref.to_string()),
        DefinedNameValue::Value(value) => value_json(value),
    }
}

fn value_json(value: &Value) -> JsonValue {
    match value {
        Value::Blank => json!(""),
        Value::Number(number) => json!(number),
        Value::Bool(value) => json!(value),
        Value::Text(value) => json!(value),
        Value::BinaryString { text, bytes } => json!({
            "text": text,
            "bytes": bytes,
        }),
        Value::Cell(cell_ref) => json!(cell_ref.to_string()),
        Value::Range(range) => json!(format!("{}:{}", range.start, range.end)),
        Value::Array(values) => json!(values.iter().map(value_json).collect::<Vec<_>>()),
        Value::Matrix(rows) => json!(
            rows.iter()
                .map(|row| row.iter().map(value_json).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        ),
        Value::Error(value) => json!(value),
    }
}

fn diagnostics_json(diagnostics: &AnalysisDiagnostics) -> JsonValue {
    json!({
        "flags": diagnostics
            .flags()
            .iter()
            .map(|flag| flag.name())
            .collect::<Vec<_>>(),
        "warnings": diagnostics.warnings(),
    })
}

fn hex_string(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;

    use xlm_macro::{AnalysisDiagnostics, Workbook};

    use super::{
        REPORT_ANALYZED_BY, REPORT_FORMAT_VERSION, REPORT_LINK, extract_json_report, json_report,
    };

    #[test]
    fn json_report_metadata_identifies_docu_xlm_cli() {
        assert_eq!(REPORT_ANALYZED_BY, "docu-xlm");
        assert_eq!(REPORT_FORMAT_VERSION, 1);
        assert_eq!(REPORT_LINK, env!("CARGO_PKG_REPOSITORY"));

        let path = std::env::temp_dir().join(format!(
            "docu-xlm-report-metadata-{}.bin",
            std::process::id()
        ));
        fs::write(&path, b"fixture").expect("write report fixture");
        let workbook = Workbook::default();
        let diagnostics = AnalysisDiagnostics::default();
        let report = json_report(&path, &workbook, &[], &[], &BTreeMap::new(), &diagnostics)
            .expect("build trace json report");
        let extract_report =
            extract_json_report(&path, &workbook, &[]).expect("build extract json report");
        fs::remove_file(&path).expect("remove report fixture");

        for report in [report, extract_report] {
            assert_eq!(report["analyzed_by"], REPORT_ANALYZED_BY);
            assert_eq!(report["format_version"], REPORT_FORMAT_VERSION);
            assert_eq!(report["link"], REPORT_LINK);
        }
    }
}
