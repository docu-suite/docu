#![no_main]

use libfuzzer_sys::fuzz_target;

const MAX_INPUT_BYTES: usize = 4 * 1024 * 1024;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }

    let _ = docu_core::analyze_document_bytes("fuzz-input", data);
    let _ = docu_core::analyze_document_bytes_with_options(
        "fuzz-input",
        data,
        &docu_core::AnalysisOptions { strict: true },
    );
});
