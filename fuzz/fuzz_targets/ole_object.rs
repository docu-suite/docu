#![no_main]

use libfuzzer_sys::fuzz_target;

const MAX_INPUT_BYTES: usize = 2 * 1024 * 1024;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }

    let _ = docu_core::ole::parse_ole_object(data);
    let _ = docu_core::ole::parse_ole_object_candidate(data);
    let _ = docu_core::ole::parse_ole_native_package(data, None, false);
    let _ = docu_core::ole::parse_ole_native_package(data, None, true);
    let _ = docu_core::ole::parse_ole_native_package_tolerant(data, None, false);
    let _ = docu_core::ole::parse_ole_native_package_tolerant(data, None, true);
});
