use docu_core::vba::{VbaModule, VbaPcodeInspection};
use vba_pcode::{PcodeLineInput, PcodeModule, PcodeModuleInput, PcodeNameMap};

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
) -> Result<PcodeModule, Box<dyn std::error::Error>> {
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
    PcodeNameMap::from_project_identifiers(&pcode.identifiers, pcode.vba_version, pcode.is_64bit)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use docu_core::vba::{VbaModuleKind, VbaPcodeLine};

    pub(crate) fn module_with_unknown_pcode() -> VbaModule {
        let bytes = vec![0xff, 0x03];
        VbaModule {
            name: "Example".into(),
            stream_name: "Example".into(),
            doc_string: None,
            kind: VbaModuleKind::Procedural,
            stream_size: bytes.len(),
            stream_sha256: String::new(),
            source_offset: bytes.len(),
            source: String::new(),
            source_bytes: Vec::new(),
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
                line_count: Some(1),
                line_table_offset: None,
                pcode_start: Some(0),
                lines: vec![VbaPcodeLine {
                    index: 0,
                    flags: 0,
                    length: 2,
                    extra: 0,
                    relative_offset: Some(0),
                    offset: Some(0),
                }],
                identifiers: Vec::new(),
                warnings: vec!["example layout warning".into()],
            }),
        }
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
