use docu_core::vba::{VbaModule, VbaPcodeInspection};
use vba_pcode::{PcodeLineInput, PcodeModule, PcodeModuleInput, PcodeNameMap};

use crate::DocuResult;

pub(crate) fn pcode_decode_warnings(decoded: &PcodeModule) -> Vec<String> {
    decoded
        .diagnostics
        .iter()
        .map(|diagnostic| match diagnostic.offset {
            Some(offset) => format!("0x{offset:08x}: {}", diagnostic.message),
            None => diagnostic.message.clone(),
        })
        .collect()
}

pub(crate) fn decode_module_pcode(
    module: &VbaModule,
    pcode: &VbaPcodeInspection,
    codepage: Option<u16>,
) -> DocuResult<PcodeModule> {
    let module_kind = module.kind.label().to_string();
    let line_inputs = pcode
        .lines
        .iter()
        .map(|line| PcodeLineInput {
            index: line.index,
            flags: line.flags,
            length: line.length,
            offset: line.offset,
        })
        .collect::<Vec<_>>();
    Ok(PcodeModule::decode(PcodeModuleInput {
        module_name: &module.name,
        module_kind: &module_kind,
        stream_name: &module.stream_name,
        codepage,
        version: pcode.version,
        vba_version: pcode.vba_version,
        big_endian: pcode.big_endian,
        is_64bit: pcode.is_64bit,
        line_count: pcode.line_count,
        pcode_start: pcode.pcode_start,
        lines: &line_inputs,
        compiled: &pcode.compiled_bytes,
    })?)
}

pub(crate) fn name_map_for_pcode(pcode: &VbaPcodeInspection) -> PcodeNameMap {
    PcodeNameMap::from_project_identifier_table(
        &pcode.identifiers,
        pcode.identifier_base,
        pcode.vba_version,
        pcode.is_64bit,
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use docu_core::vba::{VbaModuleKind, VbaPcodeLine};

    use super::*;

    pub(crate) fn module_with_unknown_pcode() -> VbaModule {
        let mut module = module_with_pcode("Example", "", &[], &[&[0xff, 0x03]]);
        module
            .pcode
            .as_mut()
            .unwrap()
            .warnings
            .push("example layout warning".into());
        module
    }

    pub(crate) fn module_with_pcode(
        name: &str,
        source: &str,
        identifiers: &[&str],
        body: &[&[u8]],
    ) -> VbaModule {
        let mut bytes = Vec::new();
        let lines = body
            .iter()
            .enumerate()
            .map(|(index, line)| {
                let offset = Some(bytes.len());
                bytes.extend_from_slice(line);
                VbaPcodeLine {
                    index,
                    flags: 0,
                    length: line.len(),
                    extra: 0,
                    relative_offset: offset,
                    offset,
                }
            })
            .collect();
        VbaModule {
            name: name.into(),
            stream_name: name.into(),
            doc_string: None,
            kind: VbaModuleKind::Procedural,
            stream_size: bytes.len(),
            stream_sha256: String::new(),
            source_offset: bytes.len(),
            source: source.into(),
            source_bytes: source.as_bytes().to_vec(),
            warnings: Vec::new(),
            pcode: Some(VbaPcodeInspection {
                stream_size: bytes.len(),
                stream_sha256: String::new(),
                source_offset: bytes.len(),
                compiled_size: bytes.len(),
                compiled_sha256: String::new(),
                compiled_bytes: bytes,
                version: Some(0x6d),
                vba_version: Some(6),
                big_endian: false,
                is_64bit: false,
                line_count: Some(body.len()),
                line_table_offset: None,
                pcode_start: Some(0),
                lines,
                identifier_table_readable: true,
                identifier_base: None,
                identifiers: identifiers.iter().map(|name| name.to_string()).collect(),
                warnings: Vec::new(),
            }),
        }
    }

    #[test]
    fn project_table_base_reaches_the_suite_name_map() {
        let mut cache = module_with_unknown_pcode().pcode.unwrap();
        cache.identifiers = vec!["ExampleName".into()];
        cache.identifier_base = Some(0x107);
        assert_eq!(
            name_map_for_pcode(&cache).render_identifier_name(0x20e),
            "ExampleName"
        );
        cache.identifier_base = None;
        assert_eq!(
            name_map_for_pcode(&cache).render_identifier_name(0x200),
            "ExampleName"
        );
    }

    #[test]
    fn decode_warning_keeps_offset_and_message() {
        let module = module_with_unknown_pcode();
        let decoded =
            decode_module_pcode(&module, module.pcode.as_ref().unwrap(), Some(1252)).unwrap();
        assert_eq!(
            pcode_decode_warnings(&decoded),
            ["0x00000000: some p-code bytes are not decoded yet"]
        );
    }
}
