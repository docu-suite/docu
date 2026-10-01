use crate::parser::ParsedCellRef;

pub(super) fn cell_like_defined_name(parsed: &ParsedCellRef) -> Option<String> {
    match parsed {
        ParsedCellRef::A1(cell_ref) if cell_ref.sheet.is_none() => {
            // special case: macro helper arguments may use labels that look like
            // A1 references; resolve them as runtime names when ARGUMENT/SET.NAME
            // has bound such a name.
            // sha256: 52d4dd633bc5e7ccf1f15922352099cb942ae62b14997b5f040641285adcc765
            // sha256: cab2347dd605b54ad6b2c913e6251eb0b795718dd7b8bc5d8ff0170572fb165c
            Some(cell_ref.local_addr().to_ascii_lowercase())
        }
        _ => None,
    }
}

pub(super) fn runtime_defined_name_key(name: &str) -> String {
    let trimmed = name.trim().trim_matches('"').trim_matches('\'');
    if trimmed.chars().count() == 1 {
        // Built-in BIFF `Lbl` names are stored as one-byte control codes, but
        // workbook loading installs them under their Excel labels.
        if let Some(name) = builtin_runtime_defined_name(trimmed) {
            return name.to_string();
        }
    }
    if trimmed.chars().all(char::is_control) {
        return trimmed.to_ascii_lowercase();
    }

    let mut key = String::with_capacity(trimmed.len());
    let mut chars = trimmed.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            // special case: runtime names can be padded with NUL bytes and
            // Excel-ignored format controls while formulas refer to the
            // normalized visible identifier.
            // sha256: 19223debc04da82536afb10332298f977be5a88d66631f9c75d17d22c294e4b8
            // sha256: 26eaa5cd5eecbc3758cda6ef09780584e5918f819316473475fa51f663bdb9ea
            '\0' | '\u{034f}' | '\u{200c}' | '\u{200d}' | '\u{2060}' | '\u{ffef}' => {}
            'A' | 'a' if matches!(chars.peek(), Some('\u{0325}')) => {
                chars.next();
                key.push('\u{1e01}');
            }
            _ => key.extend(ch.to_lowercase()),
        }
    }
    key
}

pub(super) fn runtime_defined_name_uses_recovery(name: &str) -> bool {
    let trimmed = name.trim().trim_matches('"').trim_matches('\'');
    if trimmed.chars().count() == 1 && builtin_runtime_defined_name(trimmed).is_some() {
        return false;
    }

    let mut chars = trimmed.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\0' | '\u{034f}' | '\u{200c}' | '\u{200d}' | '\u{2060}' | '\u{ffef}' => {
                return true;
            }
            'A' | 'a' if matches!(chars.peek(), Some('\u{0325}')) => return true,
            _ => {}
        }
    }
    false
}

fn builtin_runtime_defined_name(name: &str) -> Option<&'static str> {
    if name.chars().count() != 1 {
        return None;
    }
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

pub(super) fn defined_name_lookup_candidates(name: &str) -> Vec<String> {
    let normalized = name.trim().trim_matches('"').to_ascii_lowercase();
    let mut candidates = vec![normalized.clone()];
    if let Some((_, local)) = normalized.rsplit_once('!') {
        candidates.push(local.trim_matches('\'').to_string());
    }
    candidates
}
