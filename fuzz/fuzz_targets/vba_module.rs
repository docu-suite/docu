#![no_main]

use libfuzzer_sys::fuzz_target;

const MAX_TEXT_BYTES: usize = 64 * 1024;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_TEXT_BYTES {
        return;
    }

    let text = String::from_utf8_lossy(data);
    let text = text.as_ref();
    let module = vba_macro::parse_module(text, &vba_macro::ParseOptions::default());
    let _ = vba_macro::identifier_inventory(&module);
    let _ = vba_macro::lex(text);
    let _ = vba_macro::parse_expression(text);
});
