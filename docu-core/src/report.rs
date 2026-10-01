mod summary;

pub use summary::render_document_summary;

/// Escape text for line-oriented human reports without changing the parsed model.
///
/// Office names and formulas may legally contain Unicode characters that do not
/// render visibly, such as zero-width joiners or bidi controls. Malware uses
/// them to make distinct identifiers look identical in plain text output.
/// Preserve ordinary whitespace requested by analysts, but spell out controls
/// and default-invisible formatting characters.
pub fn escape_report_text(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\n' => escaped.push_str("\\n"),
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                escaped.push_str("\\n");
            }
            '\t' => escaped.push('\t'),
            ch if ch.is_control() || is_default_invisible(ch) => {
                escaped.push_str(&format!("\\u{{{:04X}}}", ch as u32));
            }
            ch => escaped.push(ch),
        }
    }
    escaped
}

fn is_default_invisible(ch: char) -> bool {
    matches!(
        ch as u32,
        // Unicode Default_Ignorable_Code_Point characters commonly abused in
        // identifiers: CGJ, zero-width chars, bidi controls, variation
        // selectors, and tag controls.
        0x00AD
            | 0x034F
            | 0x061C
            | 0x070F
            | 0x115F..=0x1160
            | 0x17B4..=0x17B5
            | 0x180B..=0x180F
            | 0x200B..=0x200F
            | 0x202A..=0x202E
            | 0x2060..=0x206F
            | 0x3164
            | 0xFE00..=0xFE0F
            | 0xFEFF
            | 0xFFA0
            | 0xFFF0..=0xFFF8
            | 0x1BCA0..=0x1BCA3
            | 0x1D173..=0x1D17A
            | 0xE0000..=0xE0FFF
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_visible_text_and_ordinary_whitespace() {
        assert_eq!(escape_report_text("A B\ttext"), "A B\ttext");
    }

    #[test]
    fn escapes_line_breaks_controls_and_invisible_unicode() {
        assert_eq!(
            escape_report_text("v\u{200B}\u{200C}\u{200D}r\r\n\n\r\0"),
            "v\\u{200B}\\u{200C}\\u{200D}r\\n\\n\\n\\u{0000}"
        );
        assert_eq!(
            escape_report_text("v\u{034F}\u{2060}\u{034F}r"),
            "v\\u{034F}\\u{2060}\\u{034F}r"
        );
    }
}
