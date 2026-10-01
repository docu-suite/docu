use docu_core::ooxml::{
    is_embedded_document_part, parse_content_types, read_ooxml_package_entries,
};
use docu_core::{DocumentSummary, ooxml};
use std::collections::BTreeMap;

use crate::document_input::{effective_document, emulation_analysis_options};
use crate::passwords::password_for_bytes;
use crate::runtime::DocumentRuntime;
use crate::trace_model::{Trace, TraceStatus as DocTraceStatus};
use crate::xlm_runtime::supports_xlm_runtime;

pub(crate) const MAX_EMBEDDED_EMULATION_DEPTH: usize = 8;

#[derive(Clone, Copy)]
pub(crate) struct EmbeddedEmulationOptions<'a> {
    pub(crate) strict: bool,
    pub(crate) fallback_password: Option<&'a str>,
    pub(crate) passwords: &'a BTreeMap<String, String>,
    pub(crate) max_depth: usize,
}

pub(crate) fn embedded_package_bytes(raw: &[u8]) -> Option<Vec<u8>> {
    docu_core::cfb::analyze_cfb(raw)
        .and_then(|analysis| analysis.embedded_package.map(|package| package.data))
}

pub(crate) fn embedded_cfb_payload(bytes: &[u8]) -> Option<(usize, &[u8])> {
    const CFB_MAGIC: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    let offset = find_subslice(bytes, CFB_MAGIC)?;
    Some((offset, &bytes[offset..]))
}

pub(crate) fn has_emulatable_surface(summary: &DocumentSummary) -> bool {
    summary.vba_project
        || supports_xlm_runtime(summary)
        || summary.recursive_signals.vba_project
        || summary.recursive_signals.xlm_macros == Some(true)
        || summary.recursive_signals.embedded_objects > 0
}

pub(crate) fn emulate_embedded_documents<F>(
    output: &mut Trace,
    raw: &[u8],
    options: EmbeddedEmulationOptions<'_>,
    depth: usize,
    macro_emulator: &mut F,
) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnMut(&mut Trace, &DocumentRuntime, &str) -> Result<(), Box<dyn std::error::Error>>,
{
    if depth >= options.max_depth {
        return Ok(());
    }
    if docu_core::rtf::analyze_rtf_bytes(raw).is_some() {
        for object in docu_core::rtf::extract_objdata(raw) {
            let parsed_ole = docu_core::ole::parse_ole_object(&object.bytes);
            let payload = parsed_ole
                .as_ref()
                .map(|ole| ole.data.as_slice())
                .unwrap_or(object.bytes.as_slice());
            let Some((_, cfb_payload)) = embedded_cfb_payload(payload) else {
                continue;
            };
            emulate_embedded_document_payload(
                output,
                "",
                cfb_payload,
                options,
                depth + 1,
                macro_emulator,
            )?;
        }
    }
    if raw.starts_with(b"PK") {
        let ooxml_entries = read_ooxml_package_entries(raw)?;
        let content_types = ooxml_entries
            .entry_text(ooxml::CONTENT_TYPES_PART)
            .map(|text| parse_content_types(&text))
            .unwrap_or_default();
        for entry in &ooxml_entries.entries {
            if is_embedded_document_part(&entry.name, &content_types) {
                emulate_embedded_document_payload(
                    output,
                    &entry.name,
                    &entry.bytes,
                    options,
                    depth + 1,
                    macro_emulator,
                )?;
            }
        }
    }
    Ok(())
}

fn emulate_embedded_document_payload<F>(
    output: &mut Trace,
    name: &str,
    raw: &[u8],
    options: EmbeddedEmulationOptions<'_>,
    depth: usize,
    macro_emulator: &mut F,
) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnMut(&mut Trace, &DocumentRuntime, &str) -> Result<(), Box<dyn std::error::Error>>,
{
    let analysis_options = emulation_analysis_options(options.strict);
    let Ok(summary) = docu_core::analyze_document_bytes_with_options(name, raw, &analysis_options)
    else {
        // Static embedded-object recovery belongs in file-info.yml. The dynamic
        // trace should only describe child documents that can be identified
        // and emulated.
        return Ok(());
    };
    if !has_emulatable_surface(&summary) {
        return Ok(());
    }
    let password = password_for_bytes(options.passwords, raw).or(options.fallback_password);
    let effective = effective_document(name, raw, &summary, &analysis_options, password)?;
    let runtime = DocumentRuntime::from_bytes_with_summary_and_options(
        &effective.file_name,
        &effective.raw,
        effective.summary,
        &analysis_options,
        password,
    )?;
    let doc_label = format!("DOC:{name}");
    let mut child_trace = Trace::document();
    macro_emulator(&mut child_trace, &runtime, &doc_label)?;
    emulate_embedded_documents(
        &mut child_trace,
        runtime.raw(),
        options,
        depth,
        macro_emulator,
    )?;
    if child_trace.is_empty() {
        return Ok(());
    }
    output.push_document_load_event_at(
        &doc_label,
        format!(
            "embedded {}; container: {}",
            runtime.summary().format,
            runtime.summary().container
        ),
        runtime.summary().format,
        runtime.summary().container,
        None,
    );
    for warning in &runtime.summary().warnings {
        output.push_document_event_at(
            &doc_label,
            DocTraceStatus::RuntimeWarning,
            format!("summary warning: {warning}"),
        );
    }
    output.append(child_trace);
    Ok(())
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use docu_core::{
        ContainerKind, DocumentFormat, DocumentMetadata, DocumentSignals, DocumentSummary,
    };

    use super::{embedded_cfb_payload, has_emulatable_surface};

    fn summary(format: DocumentFormat) -> DocumentSummary {
        DocumentSummary {
            file_name: "sample".to_string(),
            size: 0,
            metadata: DocumentMetadata::default(),
            container: ContainerKind::Unknown,
            format,
            office_family: format.family(),
            encrypted: false,
            vba_project: false,
            xlm_macros: Some(false),
            dde_indicators: false,
            dde: Vec::new(),
            exploits: Vec::new(),
            embedded_objects: 0,
            external_relationships: 0,
            recursive_signals: DocumentSignals::default(),
            part_count: None,
            stream_count: None,
            storage_count: None,
            warnings: Vec::new(),
            unsupported_features: Vec::new(),
            hints: Vec::new(),
        }
    }

    #[test]
    fn embedded_runtime_surface_includes_recursive_macro_and_object_signals() {
        let mut document = summary(DocumentFormat::Doc);
        assert!(!has_emulatable_surface(&document));

        document.recursive_signals.vba_project = true;
        assert!(has_emulatable_surface(&document));

        let mut document = summary(DocumentFormat::Doc);
        document.recursive_signals.embedded_objects = 1;
        assert!(has_emulatable_surface(&document));

        let mut workbook = summary(DocumentFormat::Xls);
        workbook.xlm_macros = None;
        assert!(has_emulatable_surface(&workbook));
    }

    #[test]
    fn embedded_cfb_payload_finds_nested_compound_file_magic() {
        let bytes = [
            b"prefix".as_slice(),
            &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1],
            b"payload".as_slice(),
        ]
        .concat();
        let (offset, payload) = embedded_cfb_payload(&bytes).expect("expected nested CFB magic");

        assert_eq!(offset, 6);
        assert_eq!(payload, &bytes[6..]);
    }
}
