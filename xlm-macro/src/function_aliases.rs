#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LocalizedFunctionAlias {
    pub(crate) localized: &'static str,
    pub(crate) canonical: &'static str,
    pub(crate) languages: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LocalizedFunctionAliasMatch {
    pub(crate) canonical: &'static str,
    pub(crate) languages: &'static [&'static str],
}

include!("function_aliases_data.rs");

pub(crate) fn localized_function_alias(name: &str) -> Option<LocalizedFunctionAliasMatch> {
    let mut candidates = localized_function_alias_candidates(name);
    let first = candidates.next()?;
    if candidates.any(|candidate| candidate.canonical != first.canonical) {
        return None;
    }
    Some(LocalizedFunctionAliasMatch {
        canonical: first.canonical,
        languages: first.languages,
    })
}

fn localized_function_alias_candidates(
    name: &str,
) -> impl Iterator<Item = &'static LocalizedFunctionAlias> {
    let (start, end) = localized_function_alias_range(name);
    LOCALIZED_FUNCTION_ALIASES[start..end].iter()
}

fn localized_function_alias_range(name: &str) -> (usize, usize) {
    let aliases = LOCALIZED_FUNCTION_ALIASES;
    let start = aliases.partition_point(|alias| alias.localized < name);
    let end = aliases[start..].partition_point(|alias| alias.localized == name) + start;
    (start, end)
}

#[cfg(test)]
mod tests {
    use super::{
        LOCALIZED_FUNCTION_ALIASES, localized_function_alias, localized_function_alias_candidates,
    };

    #[test]
    fn randbetween_localized_aliases_resolve_with_languages() {
        let alias = localized_function_alias("СЛУЧМЕЖДУ").unwrap();
        assert_eq!(alias.canonical, "RANDBETWEEN");
        assert!(alias.languages.contains(&"ru"));

        let alias = localized_function_alias("ZUFALLSBEREICH").unwrap();
        assert_eq!(alias.canonical, "RANDBETWEEN");
        assert!(alias.languages.contains(&"de"));
    }

    #[test]
    fn ambiguous_aliases_do_not_resolve_to_one_canonical_name() {
        let ambiguous = LOCALIZED_FUNCTION_ALIASES
            .windows(2)
            .find_map(|pair| {
                (pair[0].localized == pair[1].localized && pair[0].canonical != pair[1].canonical)
                    .then_some(pair[0].localized)
            })
            .expect("alias table should preserve documented ambiguous aliases");

        assert!(localized_function_alias(ambiguous).is_none());
        assert!(localized_function_alias_candidates(ambiguous).count() > 1);
    }

    #[test]
    fn alias_table_is_sorted_and_unique_for_binary_lookup() {
        for pair in LOCALIZED_FUNCTION_ALIASES.windows(2) {
            assert!(
                (pair[0].localized, pair[0].canonical) < (pair[1].localized, pair[1].canonical),
                "alias table is not sorted or has duplicates at {} / {}",
                pair[0].localized,
                pair[1].localized
            );
        }
    }

    #[test]
    fn alias_table_has_normalized_names_and_languages() {
        for alias in LOCALIZED_FUNCTION_ALIASES {
            assert_eq!(alias.localized, alias.localized.to_uppercase());
            assert_eq!(alias.canonical, alias.canonical.to_ascii_uppercase());
            assert_ne!(alias.localized, alias.canonical);
            assert!(!alias.languages.is_empty(), "{}", alias.localized);
            assert!(alias.languages.windows(2).all(|pair| pair[0] < pair[1]));
            for name in [alias.localized, alias.canonical] {
                assert!(
                    name.chars()
                        .all(|c| c.is_alphanumeric() || c == '.' || c == '_'),
                    "invalid function identifier: {name}"
                );
            }
        }
    }

    #[test]
    fn documented_sqrtpi_names_resolve() {
        for (name, language) in [
            ("NELIÖJUURI.PII", "fi"),
            ("WURZELPI", "de"),
            ("КОРЕНЬПИ", "ru"),
        ] {
            let alias = localized_function_alias(name).unwrap();
            assert_eq!(alias.canonical, "SQRTPI");
            assert!(alias.languages.contains(&language));
        }
    }

    #[test]
    fn translated_prose_is_not_a_function_alias() {
        // Microsoft's Finnish index translates ROUND as prose; its syntax uses PYÖRISTÄ.
        assert_eq!(
            localized_function_alias("PYÖRISTÄ").unwrap().canonical,
            "ROUND"
        );
        assert!(localized_function_alias("KIERROS").is_none());
        for label in [
            "FUNKTIONEN",
            "FUNCIÓN",
            "FONCTION",
            "FUNZIONE",
            "TILLID",
            "OVERSIGT",
        ] {
            assert!(localized_function_alias(label).is_none(), "{label}");
        }
    }
}
