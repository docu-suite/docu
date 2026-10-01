use std::collections::BTreeMap;

use docu_core::excel::{
    CellRef, DefinedNameValue, normalize_defined_name, parse_spreadsheet_defined_name_value,
};

use crate::model::Workbook;

pub(super) fn parse_spreadsheet_defined_names(
    names: &[docu_core::ooxml::SpreadsheetDefinedName],
) -> BTreeMap<String, DefinedNameValue> {
    let mut defined_names = BTreeMap::new();
    for name in names {
        let normalized = normalize_defined_name(&name.name);
        let value = parse_spreadsheet_defined_name_value(&name.value);
        defined_names.insert(normalized, value);
    }
    defined_names
}

#[derive(Clone, Debug, Default)]
pub(super) struct BinaryDefinedNameRecovery {
    hidden_cell_targets: Vec<CellRef>,
    mangled_auto_targets: Vec<(String, CellRef)>,
}

impl BinaryDefinedNameRecovery {
    pub(super) fn observe(&mut self, raw_name: &str, value: &DefinedNameValue) {
        if !is_mangled_defined_name(raw_name) {
            return;
        }
        let DefinedNameValue::Cell(cell_ref) = value else {
            return;
        };
        self.hidden_cell_targets.push(cell_ref.clone());
        // special case: AUTO_OPEN/AUTO_CLOSE names may be padded with
        // control bytes, replacement characters, or junk text while still
        // pointing at the intended entry cell.
        // sha256: 004ac97ccd9adbe52591e371c51c732637986fc7247e90c8b2b0028fdf587573
        // sha256: 0333932e9cdbe2cb1a30e5555121bd824b27f193ac85cc8bf955ca60061827a2
        // sha256: 19223debc04da82536afb10332298f977be5a88d66631f9c75d17d22c294e4b8
        // sha256: 26eaa5cd5eecbc3758cda6ef09780584e5918f819316473475fa51f663bdb9ea
        // sha256: cf501b08f49205fb2ccecf801c87e13deecb2dd80be8729357a496ff74b5adbe
        if let Some(label) =
            prefixed_builtin_auto_label(raw_name).or_else(|| mangled_auto_label(raw_name))
        {
            self.mangled_auto_targets.push((label, cell_ref.clone()));
        }
    }

    pub(super) fn apply(self, workbook: &mut Workbook) {
        for (label, target) in &self.mangled_auto_targets {
            workbook.insert_defined_name_if_absent(label.clone(), || {
                DefinedNameValue::Cell(target.clone())
            });
        }

        if self.hidden_cell_targets.len() != 1 {
            return;
        }
        for label in ["auto_open", "auto_close"] {
            let Some(DefinedNameValue::Text(value)) = workbook.defined_name(label) else {
                continue;
            };
            let value_lower = value.to_ascii_lowercase();
            if value_lower.contains("unsupported ptg: 39")
                || value_lower.contains("unsupported biff defined-name token 0x39")
            {
                // special case: an official auto label may parse only as an
                // unsupported token marker while a single mangled/control-character
                // defined name points at the intended entry cell.
                // sha256: 6a8045bc617df5f2b8f9325ed291ef05ac027144f1fda84e78d5084d26847902
                // sha256: 8a868633be770dc26525884288c34ba0621170af62f0e18c19b25a17db36726a
                log::warn!(
                    "anomaly: defined-name: replacing unsupported {label} target with hidden cell"
                );
                workbook.insert_defined_name(
                    label.to_string(),
                    DefinedNameValue::Cell(self.hidden_cell_targets[0].clone()),
                );
            }
        }
    }
}

fn is_mangled_defined_name(name: &str) -> bool {
    let trimmed = name.trim().trim_matches('\'');
    !trimmed.is_empty()
        && trimmed
            .chars()
            .any(|ch| ch.is_control() || ch == '\u{fffd}')
}

fn mangled_auto_label(name: &str) -> Option<String> {
    let skeleton = name
        .trim()
        .trim_matches('\'')
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
        .collect::<String>()
        .to_ascii_lowercase();
    if skeleton == "auto"
        || skeleton == "auto_o"
        || skeleton.starts_with("auto_open")
        || skeleton.starts_with("autoopen")
    {
        log::warn!("anomaly: defined-name: treating {name:?} as auto_open");
        Some("auto_open".to_string())
    } else if skeleton == "auto_c"
        || skeleton.starts_with("auto_close")
        || skeleton.starts_with("autoclose")
    {
        log::warn!("anomaly: defined-name: treating {name:?} as auto_close");
        Some("auto_close".to_string())
    } else {
        None
    }
}

fn prefixed_builtin_auto_label(name: &str) -> Option<String> {
    let trimmed = name.trim().trim_matches('\'');
    let first = trimmed.chars().next()?;
    // [MS-XLS] `BuiltInName` 0x01/0x02 are Auto_Open and Auto_Close labels.
    match first as u32 {
        0x01 => Some("auto_open".to_string()),
        0x02 => Some("auto_close".to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use docu_core::excel::{DefinedNameValue, parse_cell_addr};
    use docu_core::ooxml::SpreadsheetDefinedName;

    use crate::model::Workbook;

    use super::{BinaryDefinedNameRecovery, parse_spreadsheet_defined_names};

    #[test]
    fn recovers_mangled_binary_auto_labels() {
        let mut workbook = Workbook::new("book.xls");
        let mut recovery = BinaryDefinedNameRecovery::default();
        recovery.observe(
            "\u{1}junk",
            &DefinedNameValue::Cell(parse_cell_addr("Sheet1!A1").unwrap()),
        );
        recovery.apply(&mut workbook);

        assert_eq!(
            workbook
                .defined_name("auto_open")
                .map(DefinedNameValue::display_text),
            Some("'Sheet1'!A1".to_string())
        );
    }

    #[test]
    fn parses_spreadsheet_defined_names_with_normalized_keys() {
        let names = vec![SpreadsheetDefinedName {
            name: "_xlnm.Auto_Open".to_string(),
            value: "Macro1!$A$1".to_string(),
        }];

        let parsed = parse_spreadsheet_defined_names(&names);

        assert_eq!(
            parsed.get("auto_open").map(DefinedNameValue::display_text),
            Some("'Macro1'!A1".to_string())
        );
    }
}
