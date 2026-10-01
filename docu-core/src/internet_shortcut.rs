#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InternetShortcut {
    fields: Vec<(String, String)>,
}

impl InternetShortcut {
    pub fn field_value(&self, wanted_key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(key, value)| key.eq_ignore_ascii_case(wanted_key) && !value.trim().is_empty())
            .map(|(_, value)| value.trim())
    }

    pub fn url(&self) -> Option<&str> {
        self.field_value("URL")
    }

    /// MHTML routing is observable in the shortcut; a remote HTA response is not.
    pub fn mhtml_targets(&self) -> Option<(&str, &str)> {
        // Check Point's July 16 update distinguishes the MHTML routing fix
        // from the separate HTA-extension spoofing fix. Their precise CVE
        // assignment remains qualified, so routing alone is not proof of
        // CVE-2024-38112. Preserve the indicator without an exact CVE claim.
        // https://research.checkpoint.com/2024/resurrecting-internet-explorer-threat-actors-using-zero-day-tricks-in-internet-shortcut-file-to-lure-victims-cve-2024-38112/
        let url = self.url()?;
        let lower = url.to_ascii_lowercase();
        if !lower.starts_with("mhtml:") {
            return None;
        }
        let split = lower.find("!x-usc:")?;
        let first = url.get(6..split)?.trim();
        let second = url.get(split + 7..)?.trim().trim_matches('"');
        let remote = |s: &str| {
            let s = s.to_ascii_lowercase();
            s.starts_with("http://") || s.starts_with("https://")
        };
        (remote(first) && remote(second)).then_some((first, second))
    }
}

pub fn parse_internet_shortcut(text: &str) -> Option<InternetShortcut> {
    let mut in_shortcut_section = false;
    let mut fields = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        let line = line.strip_prefix('\u{feff}').unwrap_or(line).trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_shortcut_section = line[1..line.len() - 1].eq_ignore_ascii_case("InternetShortcut");
            continue;
        }
        if !in_shortcut_section {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        if !value.is_empty() {
            fields.push((key.trim().to_string(), value.to_string()));
        }
    }

    let shortcut = InternetShortcut { fields };
    if shortcut.url().is_some() {
        Some(shortcut)
    } else {
        None
    }
}

pub fn looks_like_internet_shortcut_text(text: &str) -> bool {
    parse_internet_shortcut(text).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_url_field_from_internet_shortcut_section() {
        let shortcut = parse_internet_shortcut(
            "[Other]\r\nURL=https://ignored.example/\r\n[InternetShortcut]\r\nURL=https://example.test/a.url\r\n",
        )
        .expect("shortcut");

        assert_eq!(shortcut.url(), Some("https://example.test/a.url"));
    }

    #[test]
    fn rejects_ini_without_internet_shortcut_url() {
        assert!(
            parse_internet_shortcut("[InternetShortcut]\r\nIconFile=shell32.dll\r\n").is_none()
        );
    }
}
