#[derive(Clone, Copy, Debug)]
pub(super) struct Xti {
    pub(super) supbook_index: Option<usize>,
    pub(super) itab_first: i16,
}

#[derive(Clone, Debug)]
pub(super) struct ExternalName {
    pub(super) supbook_index: usize,
    pub(super) name: String,
}

pub(super) fn sheet_by_index(sheets: &[String], index: usize) -> &str {
    sheets.get(index).map_or("#REF", String::as_str)
}

pub(super) fn sheet_by_xti<'a>(sheets: &'a [String], xtis: &[Xti], index: usize) -> &'a str {
    xtis.get(index)
        .and_then(|xti| usize::try_from(xti.itab_first).ok())
        .and_then(|sheet_index| sheets.get(sheet_index))
        .map_or("#REF", String::as_str)
}

pub(super) fn external_name_by_xti<'a>(
    xtis: &[Xti],
    external_names: &'a [ExternalName],
    ixti: usize,
    name_index: usize,
) -> Option<&'a str> {
    let supbook_index = xtis.get(ixti)?.supbook_index?;
    let name_index = name_index.checked_sub(1)?;
    external_names
        .iter()
        .filter(|name| name.supbook_index == supbook_index)
        .nth(name_index)
        .map(|name| name.name.as_str())
}
