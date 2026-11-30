use super::*;

const SOURCE: &[u8] = b"Attribute VB_Name = \"Sheet1\"\r\nSub Example()\r\nEnd Sub\r\n";
const HEADER: &[u8] = &[0xcc, 0x61, 0x97, 0, 0, 0, 0];

fn fixture(
    compiled: &[u8],
    header: Option<&[u8]>,
    duplicate: Option<&str>,
    orphan: bool,
) -> VbaProject {
    let mut cfb = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
    cfb.create_storage("/VBA").unwrap();
    cfb.create_stream("/PROJECT")
        .unwrap()
        .write_all(b"Document=Sheet1/&H00000000\r\n")
        .unwrap();
    cfb.create_stream("/VBA/dir")
        .unwrap()
        .write_all(&literal_compressed_vba_container(&minimal_vba_dir_at(
            compiled.len() as u32,
        )))
        .unwrap();
    if let Some(header) = header {
        cfb.create_stream("/VBA/_VBA_PROJECT")
            .unwrap()
            .write_all(header)
            .unwrap();
    }
    {
        let mut stream = cfb.create_stream("/VBA/Sheet1").unwrap();
        stream.write_all(compiled).unwrap();
        stream
            .write_all(&literal_compressed_vba_container(SOURCE))
            .unwrap();
    }
    if let Some(name) = duplicate {
        cfb.create_storage("/Other").unwrap();
        // Even an empty stream is a second directory entry with the same name.
        cfb.create_stream(format!("/Other/{name}")).unwrap();
    }
    let mut raw = cfb.into_inner().into_inner();
    if orphan {
        let dir = (read_u32_le(&raw, 48).unwrap() as usize + 1) << read_u16_le(&raw, 30).unwrap();
        raw[dir + 76..dir + 80].copy_from_slice(&u32::MAX.to_le_bytes());
    }
    let mut projects = extract_vba_projects_bytes("example.doc", &raw).unwrap();
    assert_eq!(projects.len(), 1);
    projects.remove(0)
}

#[test]
fn unique_streams_recover_the_cache_without_inventing_names() {
    let compiled = minimal_pcode_stream();
    let p = fixture(&compiled, Some(HEADER), None, true);
    let m = &p.modules[0];
    let cache = m.pcode.as_ref().unwrap();
    assert_eq!(cache.line_count, Some(1));
    assert_eq!(cache.version, Some(0x97));
    assert_eq!(cache.compiled_bytes, compiled);
    assert!(!cache.identifier_table_readable);
    assert!(cache.identifiers.is_empty());
    assert!(
        cache
            .warnings
            .iter()
            .any(|w| w.contains("identifiers remain numeric"))
    );
    assert!(p.entries.iter().any(|entry| entry.name == "Sheet1"));
    assert_eq!(m.source_bytes, SOURCE);
    assert!(
        p.warnings
            .iter()
            .any(|w| w.contains("did not establish a reachable VBA project"))
    );
}

#[test]
fn ambiguous_names_do_not_cross_storage_boundaries() {
    let compiled = minimal_pcode_stream();
    for name in ["dIR", "sHeEt1", "_VBA_Project", "PROJECT"] {
        let p = fixture(&compiled, Some(HEADER), Some(name), true);
        match name {
            "dIR" | "sHeEt1" => {
                assert!(p.modules.is_empty());
                assert!(
                    p.warnings
                        .iter()
                        .any(|w| w.contains("multiple directory entries"))
                );
            }
            "_VBA_Project" => {
                let m = &p.modules[0];
                assert_eq!(m.source_bytes, SOURCE);
                assert!(m.pcode.is_none());
                assert!(
                    m.warnings
                        .iter()
                        .any(|w| w.contains("could not be attributed"))
                );
                assert!(
                    p.warnings
                        .iter()
                        .any(|w| w.contains("multiple directory entries"))
                );
            }
            "PROJECT" => {
                assert!(p.entries.is_empty());
                assert!(
                    p.warnings
                        .iter()
                        .any(|w| w.contains("PROJECT stream not attributed"))
                );
                assert!(p.modules[0].pcode.is_some());
                assert_eq!(p.modules[0].source_bytes, SOURCE);
            }
            _ => unreachable!(),
        }
    }
    // When the directory tree is intact, only the module's own storage is relevant.
    let p = fixture(&compiled, Some(HEADER), Some("_VBA_Project"), false);
    assert!(p.modules[0].pcode.is_some());
}

#[test]
fn diagnostic_distinguishes_source_only_missing_header_and_unknown_layout() {
    for orphan in [false, true] {
        let source_only = fixture(&[], None, None, orphan);
        assert_eq!(source_only.modules[0].source_bytes, SOURCE);
        assert!(source_only.modules[0].pcode.is_none());
        assert!(source_only.modules[0].warnings.is_empty());
        for (header, prefix, reason) in [
            (None, &b"abcdefgh"[..], NO_PROJECT_STREAM),
            (
                Some(&b"abcdefgh"[..]),
                &b"abcdefgh"[..],
                "invalid _VBA_PROJECT header",
            ),
            (
                Some(&HEADER[..4]),
                &b"abcdefgh"[..],
                "truncated _VBA_PROJECT header",
            ),
            (Some(HEADER), &b"abc"[..], "compiled prefix is too short"),
            (
                Some(HEADER),
                &b"abcdefgh"[..],
                "no recognized P-code line table",
            ),
            (
                Some(&[0xcc, 0x61, 0x5d, 0, 0, 0][..]),
                &b"abcdefgh"[..],
                "unrecognized VBA5 cache layout",
            ),
        ] {
            let p = fixture(prefix, header, None, orphan);
            let m = &p.modules[0];
            assert_eq!(m.source_bytes, SOURCE);
            assert!(m.pcode.is_none());
            assert!(
                m.warnings.iter().any(|w| w.contains(reason)),
                "{:?}",
                m.warnings
            );
        }
    }
}
