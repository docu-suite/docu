use std::fmt::Write;

use sha2::{Digest, Sha256};

use super::escape_report_text;
use crate::{DocumentMetadata, DocumentSummary};

const MAX_INLINE_METADATA_CHARS: usize = 160;

/// Render the quick summary shared by the CLI and browser adapter.
pub fn render_document_summary(file_name: &str, summary: &DocumentSummary) -> String {
    let mut output = String::new();
    writeln!(output, "Document").unwrap();
    writeln!(output, "  file: {}", file_name).unwrap();
    writeln!(output, "  size: {} bytes", summary.size).unwrap();
    writeln!(output, "  container: {}", summary.container).unwrap();
    writeln!(output, "  format: {}", summary.format).unwrap();
    writeln!(output, "  office family: {}", summary.office_family).unwrap();
    writeln!(output, "  encrypted: {}", yes_no(summary.encrypted)).unwrap();
    if let Some(count) = summary.part_count {
        writeln!(output, "  OOXML parts: {count}").unwrap();
    }
    if let Some(count) = summary.stream_count {
        writeln!(output, "  CFB streams: {count}").unwrap();
    }
    if let Some(count) = summary.storage_count {
        writeln!(output, "  CFB storages: {count}").unwrap();
    }

    write_metadata(&mut output, &summary.metadata);

    writeln!(output).unwrap();
    writeln!(output, "Features").unwrap();
    writeln!(output, "  VBA project: {}", yes_no(summary.vba_project)).unwrap();
    writeln!(
        output,
        "  XLM macros: {}",
        optional_yes_no(summary.xlm_macros)
    )
    .unwrap();
    writeln!(
        output,
        "  DDE indicators: {}",
        yes_no(summary.dde_indicators)
    )
    .unwrap();
    writeln!(
        output,
        "  exploit indicators: {}",
        yes_no(!summary.exploits.is_empty())
    )
    .unwrap();
    writeln!(output, "  embedded objects: {}", summary.embedded_objects).unwrap();
    writeln!(
        output,
        "  external relationships: {}",
        summary.external_relationships
    )
    .unwrap();
    writeln!(output).unwrap();
    writeln!(output, "Inherited features").unwrap();
    writeln!(
        output,
        "  VBA project: {}",
        yes_no(summary.recursive_signals.vba_project)
    )
    .unwrap();
    writeln!(
        output,
        "  XLM macros: {}",
        optional_yes_no(summary.recursive_signals.xlm_macros)
    )
    .unwrap();
    writeln!(
        output,
        "  DDE indicators: {}",
        yes_no(summary.recursive_signals.dde_indicators)
    )
    .unwrap();
    writeln!(
        output,
        "  exploit indicators: {}",
        yes_no(summary.recursive_signals.exploit_indicators)
    )
    .unwrap();
    writeln!(
        output,
        "  embedded objects: {}",
        summary.recursive_signals.embedded_objects
    )
    .unwrap();
    writeln!(
        output,
        "  external relationships: {}",
        summary.recursive_signals.external_relationships
    )
    .unwrap();

    if !summary.dde.is_empty() {
        writeln!(output).unwrap();
        writeln!(output, "DDE").unwrap();
        for indicator in &summary.dde {
            let mut details = format!(
                "{} at {} ({})",
                indicator.kind, indicator.location, indicator.format
            );
            if let Some(target) = &indicator.target {
                details.push_str(&format!(" target={target}"));
            }
            if let Some(expression) = &indicator.expression {
                details.push_str(&format!(" expression={expression}"));
            }
            if let Some(application) = &indicator.application {
                details.push_str(&format!(" application={application}"));
            }
            if let Some(topic) = &indicator.topic {
                details.push_str(&format!(" topic={topic}"));
            }
            if let Some(item) = &indicator.item {
                details.push_str(&format!(" item={item}"));
            }
            if let Some(auto) = indicator.auto {
                details.push_str(&format!(" auto={auto}"));
            }
            writeln!(output, "  - {details}").unwrap();
        }
    }

    if !summary.exploits.is_empty() {
        writeln!(output).unwrap();
        writeln!(output, "Exploits").unwrap();
        for exploit in &summary.exploits {
            let mut details = format!("{} at {}", exploit.cve, exploit.location);
            if !exploit.evidence.is_empty() {
                details.push_str(&format!(" evidence={}", exploit.evidence.join("; ")));
            }
            writeln!(output, "  - {details}").unwrap();
        }
    }

    if !summary.warnings.is_empty() {
        writeln!(output).unwrap();
        writeln!(output, "Warnings").unwrap();
        for warning in &summary.warnings {
            writeln!(output, "  - {warning}").unwrap();
        }
    }

    if !summary.unsupported_features.is_empty() {
        writeln!(output).unwrap();
        writeln!(output, "Unsupported features").unwrap();
        for feature in &summary.unsupported_features {
            writeln!(
                output,
                "  - {} at {}: {}",
                feature.feature, feature.location, feature.detail
            )
            .unwrap();
        }
    }

    if !summary.hints.is_empty() {
        writeln!(output).unwrap();
        writeln!(output, "Hints").unwrap();
        for hint in &summary.hints {
            writeln!(output, "  - {hint}").unwrap();
        }
    }
    output
}

fn write_metadata(output: &mut String, metadata: &DocumentMetadata) {
    if metadata.is_empty() {
        return;
    }
    writeln!(output).unwrap();
    writeln!(output, "Metadata").unwrap();
    if let Some(codepage) = metadata.codepage {
        writeln!(output, "  codepage: {codepage}").unwrap();
    }
    write_optional(output, "title", &metadata.title);
    write_optional(output, "subject", &metadata.subject);
    write_optional(output, "author", &metadata.author);
    write_optional(output, "last saved by", &metadata.last_saved_by);
    write_optional(output, "company", &metadata.company);
    write_optional(output, "manager", &metadata.manager);
    write_optional(output, "application", &metadata.application);
    write_optional(output, "created", &metadata.created);
    write_optional(output, "modified", &metadata.modified);
}

fn write_optional(output: &mut String, label: &str, value: &Option<String>) {
    if let Some(value) = value {
        writeln!(output, "  {label}: {}", render_metadata_value(value)).unwrap();
    }
}

fn render_metadata_value(value: &str) -> String {
    let escaped = escape_report_text(value);
    let char_count = escaped.chars().count();
    if char_count <= MAX_INLINE_METADATA_CHARS {
        return escaped;
    }

    let mut preview = escaped
        .chars()
        .take(MAX_INLINE_METADATA_CHARS)
        .collect::<String>();
    let digest = Sha256::digest(value.as_bytes());
    preview.push_str(&format!(
        "... [truncated, chars={}, sha256={:x}]",
        char_count, digest
    ));
    preview
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

fn optional_yes_no(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "yes",
        Some(false) => "no",
        None => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::render_metadata_value;

    #[test]
    fn metadata_renderer_keeps_visible_unicode() {
        assert_eq!(render_metadata_value("Иван Иванов"), "Иван Иванов");
    }

    #[test]
    fn metadata_renderer_escapes_invisible_unicode() {
        assert_eq!(render_metadata_value("a\u{200B}b\nc"), "a\\u{200B}b\\nc");
    }
}
