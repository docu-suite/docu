use std::cmp::Reverse;

pub(super) fn quote_references_requiring_quotes(formula: &str, sheet_names: &[String]) -> String {
    quote_matching_sheet_references(formula, sheet_names, needs_sheet_quotes)
}

pub(super) fn quote_references_to_listed_sheets(formula: &str, sheet_names: &[String]) -> String {
    quote_matching_sheet_references(formula, sheet_names, |_| true)
}

fn quote_matching_sheet_references(
    formula: &str,
    sheet_names: &[String],
    should_quote: impl Fn(&str) -> bool,
) -> String {
    let mut result = formula.to_string();
    let mut ordered_names = sheet_names
        .iter()
        .filter(|name| should_quote(name))
        .collect::<Vec<_>>();
    ordered_names.sort_by_key(|name| Reverse(name.len()));

    for sheet_name in ordered_names {
        let needle = format!("{sheet_name}!");
        let replacement = format!("'{}'!", sheet_name.replace('\'', "''"));
        result = result.replace(&needle, &replacement);
    }

    result
}

fn needs_sheet_quotes(sheet_name: &str) -> bool {
    !sheet_name
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

#[cfg(test)]
mod tests {
    use super::{quote_references_requiring_quotes, quote_references_to_listed_sheets};

    #[test]
    fn quotes_references_requiring_quotes_longest_name_first() {
        let names = vec![
            "Macro Sheet".to_string(),
            "Macro Sheet 2".to_string(),
            "Plain".to_string(),
        ];

        assert_eq!(
            quote_references_requiring_quotes(
                "SUM(Macro Sheet 2!A1,Macro Sheet!B1,Plain!C1)",
                &names
            ),
            "SUM('Macro Sheet 2'!A1,'Macro Sheet'!B1,Plain!C1)"
        );
    }

    #[test]
    fn quotes_listed_sheet_references_even_when_name_is_simple() {
        let names = vec!["Macro1".to_string()];

        assert_eq!(
            quote_references_to_listed_sheets("Macro1!A1+Sheet1!A1", &names),
            "'Macro1'!A1+Sheet1!A1"
        );
    }
}
