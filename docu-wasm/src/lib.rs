//! Small, filesystem-free browser boundary over the same summary API as `docu`.

use docu_core::report::render_document_summary;
use docu_core::{AnalysisOptions, analyze_document_bytes_with_options};
use serde::Serialize;

pub const MAX_INPUT_BYTES: usize = 32 * 1024 * 1024;

/// Return the canonical `DocumentSummary` as JSON, or throw an error in JS.
///
/// Call from a disposable Web Worker: parsing is synchronous, so cancellation
/// and a wall-clock deadline must be enforced by terminating the worker.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn analyze_summary(file_name: &str, bytes: &[u8], strict: bool) -> Result<String, String> {
    let summary = analyze(file_name, bytes, strict)?;
    serde_json::to_string(&summary).map_err(|error| error.to_string())
}

/// Return both the canonical summary and the native CLI text without reparsing.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn analyze_report(file_name: &str, bytes: &[u8], strict: bool) -> Result<String, String> {
    #[derive(Serialize)]
    struct Report {
        summary: docu_core::DocumentSummary,
        output: String,
    }
    let summary = analyze(file_name, bytes, strict)?;
    let output = render_document_summary(file_name, &summary);
    serde_json::to_string(&Report { summary, output }).map_err(|error| error.to_string())
}

fn analyze(
    file_name: &str,
    bytes: &[u8],
    strict: bool,
) -> Result<docu_core::DocumentSummary, String> {
    if bytes.len() > MAX_INPUT_BYTES {
        return Err("The browser summary accepts files up to 32 MiB.".to_owned());
    }
    analyze_document_bytes_with_options(file_name, bytes, &AnalysisOptions { strict })
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_matches_the_native_model() {
        let bytes = br"{\rtf1\ansi Harmless document}";
        for strict in [false, true] {
            let actual: serde_json::Value =
                serde_json::from_str(&analyze_summary("example.rtf", bytes, strict).unwrap())
                    .unwrap();
            let expected = analyze_document_bytes_with_options(
                "example.rtf",
                bytes,
                &AnalysisOptions { strict },
            )
            .unwrap();
            assert_eq!(actual, serde_json::to_value(expected).unwrap());
            let report: serde_json::Value =
                serde_json::from_str(&analyze_report("example.rtf", bytes, strict).unwrap())
                    .unwrap();
            assert_eq!(report["summary"], actual);
            assert!(
                report["output"]
                    .as_str()
                    .unwrap()
                    .starts_with("Document\n  file: example.rtf\n")
            );
        }
    }

    #[test]
    fn rejects_oversized_input_before_parsing() {
        let bytes = vec![0; MAX_INPUT_BYTES + 1];
        assert!(
            analyze_summary("large.bin", &bytes, false)
                .unwrap_err()
                .contains("32 MiB")
        );
    }

    #[test]
    fn preserves_strict_parser_errors() {
        let bytes = [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];
        let error = analyze_document_bytes_with_options(
            "truncated.cfb",
            &bytes,
            &AnalysisOptions { strict: true },
        )
        .unwrap_err();
        assert_eq!(
            analyze_summary("truncated.cfb", &bytes, true).unwrap_err(),
            error.to_string()
        );
    }
}
