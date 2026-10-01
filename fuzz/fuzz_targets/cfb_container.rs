#![no_main]

use libfuzzer_sys::fuzz_target;

const MAX_INPUT_BYTES: usize = 4 * 1024 * 1024;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }

    let _ = docu_core::cfb::analyze_cfb(data);
    let _ = docu_core::cfb::analyze_cfb_with_options(
        data,
        docu_core::cfb::CfbAnalysisOptions { strict: true },
    );
    let _ = docu_core::cfb::recover_cfb_streams(data);
});
