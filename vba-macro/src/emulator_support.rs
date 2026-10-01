pub(crate) fn column_name(mut index: usize) -> Option<String> {
    if index == 0 {
        return None;
    }
    let mut chars = Vec::new();
    while index > 0 {
        index -= 1;
        chars.push((b'A' + (index % 26) as u8) as char);
        index /= 26;
    }
    chars.reverse();
    Some(chars.into_iter().collect())
}

pub(crate) fn split_sheet_addr(addr: &str) -> (Option<&str>, &str) {
    let trimmed = addr.trim().trim_matches('"');
    if let Some((sheet, cell)) = trimmed.rsplit_once('!') {
        (
            Some(sheet.trim_matches('\'').trim()),
            cell.trim().trim_start_matches('$'),
        )
    } else {
        (None, trimmed.trim_start_matches('$'))
    }
}

pub(crate) fn normalize_name(name: &str) -> String {
    name.trim()
        .trim_end_matches(['$', '%', '&', '!', '#', '@', '^'])
        .to_ascii_lowercase()
}
