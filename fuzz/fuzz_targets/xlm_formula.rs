#![no_main]

use libfuzzer_sys::fuzz_target;

const MAX_TEXT_BYTES: usize = 16 * 1024;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_TEXT_BYTES {
        return;
    }

    let text = String::from_utf8_lossy(data);
    let text = text.as_ref();

    let _ = xlm_macro::parse_formula(text);
    let _ = docu_core::excel::parse_cell_addr(text);
    let _ = docu_core::excel::parse_a1_cell_addr(text);
    let _ = docu_core::excel::parse_r1c1_cell_addr(text);
    let _ = docu_core::excel::parse_range_addr(text);
    let _ = docu_core::excel::parse_a1_range_addr(text);
    let _ = docu_core::excel::parse_r1c1_range_addr(text);
});
