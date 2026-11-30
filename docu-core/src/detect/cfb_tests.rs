use std::io::Write;

use super::*;
use crate::report::render_document_summary;

const WORD6_CLSID: &str = "00020900-0000-0000-C000-000000000046";
const WORD8_CLSID: &str = "00020906-0000-0000-C000-000000000046";
const EXCEL8_CLSID: &str = "00020820-0000-0000-C000-000000000046";
const POWERPOINT_CLSID: &str = "64818D10-4F9B-11CF-86EA-00AA00B929E8";

fn compound_bytes(clsid: Option<&str>, streams: &[(&str, &[u8])]) -> Vec<u8> {
    let mut compound = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
    if let Some(clsid) = clsid {
        compound
            .set_storage_clsid("/", clsid.parse().unwrap())
            .unwrap();
    }
    for (name, bytes) in streams {
        compound
            .create_stream(name)
            .unwrap()
            .write_all(bytes)
            .unwrap();
    }
    compound.into_inner().into_inner()
}

fn biff_workbook() -> Vec<u8> {
    let mut bytes = Vec::new();
    for word in [
        0x0809u16, 16, 0x0600, 0x0005, 0x0DBB, 0x07CC, 0, 0, 6, 0, 0x000A, 0,
    ] {
        bytes.extend(word.to_le_bytes());
    }
    bytes
}

#[test]
fn cfb_root_clsid_conflicts_warn_in_both_modes_without_overriding_content() {
    let workbook = biff_workbook();
    for (clsid, stream, format, family) in [
        (
            WORD6_CLSID,
            "/Workbook",
            DocumentFormat::Xls,
            OfficeFamily::Word,
        ),
        (
            WORD8_CLSID,
            "/Book",
            DocumentFormat::Xls,
            OfficeFamily::Word,
        ),
        (
            POWERPOINT_CLSID,
            "/Workbook",
            DocumentFormat::Xls,
            OfficeFamily::PowerPoint,
        ),
        (
            EXCEL8_CLSID,
            "/WordDocument",
            DocumentFormat::Doc,
            OfficeFamily::Excel,
        ),
        (
            WORD6_CLSID,
            "/PowerPoint Document",
            DocumentFormat::Ppt,
            OfficeFamily::Word,
        ),
    ] {
        let raw = compound_bytes(Some(clsid), &[(stream, &workbook)]);
        for strict in [false, true] {
            let summary =
                analyze_document_bytes_with_options("sample", &raw, &AnalysisOptions { strict })
                    .unwrap();
            assert_eq!(summary.format, format);
            assert_eq!(summary.office_family, format.family());
            let expected = format!(
                "CFB root CLSID {clsid} identifies {family}, but container contents identify {}; using the content-based format",
                format.family(),
            );
            assert_eq!(summary.warnings.as_slice(), std::slice::from_ref(&expected));
            let report = render_document_summary("sample", &summary);
            assert!(report.contains(&format!("Warnings\n  - {expected}\n")));
        }
    }
}

#[test]
fn cfb_root_clsid_matching_unknown_or_absent_classes_do_not_warn() {
    let workbook = biff_workbook();
    for clsid in [
        Some(EXCEL8_CLSID),
        None,
        Some("11111111-2222-3333-4444-555555555555"),
        Some("0003000C-0000-0000-C000-000000000046"), // Generic OLE Package.
    ] {
        let raw = compound_bytes(clsid, &[("/Workbook", &workbook)]);
        let summary = analyze_document_bytes("sample.doc", &raw).unwrap();
        assert_eq!(summary.format, DocumentFormat::Xls);
        assert!(
            summary.warnings.is_empty(),
            "{clsid:?}: {:?}",
            summary.warnings
        );
    }
}

#[test]
fn cfb_root_clsid_same_family_addin_is_not_a_conflict() {
    let raw = compound_bytes(
        Some("817246F0-720A-11CF-8718-00AA0060263B"),
        &[("/PowerPoint Document", &[])],
    );
    let summary = analyze_document_bytes("sample.ppa", &raw).unwrap();
    assert_eq!(summary.format, DocumentFormat::Ppt);
    assert!(summary.warnings.is_empty());
}

#[test]
fn cfb_root_clsid_without_independent_content_evidence_does_not_warn() {
    let raw = compound_bytes(Some(WORD6_CLSID), &[("/Other", b"inert")]);
    let summary = analyze_document_bytes("sample.xls", &raw).unwrap();
    assert_eq!(summary.format, DocumentFormat::Doc);
    assert!(summary.warnings.is_empty());

    let mut summary = DocumentSummary::new("encrypted", &[]);
    summary.set_format(DocumentFormat::OoxmlEncrypted);
    warn_cfb_root_clsid_mismatch(Some(WORD6_CLSID), &mut summary);
    assert!(summary.warnings.is_empty());
}

#[test]
fn cfb_root_clsid_check_does_not_use_child_storage_class() {
    let raw = compound_bytes(Some(EXCEL8_CLSID), &[("/Workbook", &biff_workbook())]);
    let mut compound = cfb::CompoundFile::open(Cursor::new(raw)).unwrap();
    compound.create_storage("/Embedded").unwrap();
    compound
        .set_storage_clsid("/Embedded", WORD6_CLSID.parse().unwrap())
        .unwrap();
    let raw = compound.into_inner().into_inner();
    let summary = analyze_document_bytes("sample.xls", &raw).unwrap();
    assert_eq!(summary.format, DocumentFormat::Xls);
    assert!(summary.warnings.is_empty());
}

#[test]
fn cfb_root_clsid_check_uses_package_contents_family() {
    use zip::write::SimpleFileOptions;

    let mut package = zip::ZipWriter::new(Cursor::new(Vec::new()));
    package
        .start_file("[Content_Types].xml", SimpleFileOptions::default())
        .unwrap();
    package.write_all(br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#).unwrap();
    package
        .start_file("word/document.xml", SimpleFileOptions::default())
        .unwrap();
    package.write_all(b"<document/>").unwrap();
    let package = package.finish().unwrap().into_inner();

    for (clsid, warning_count) in [(WORD6_CLSID, 0), (EXCEL8_CLSID, 1)] {
        let raw = compound_bytes(Some(clsid), &[("/Package", &package)]);
        let summary = analyze_document_bytes("sample", &raw).unwrap();
        assert_eq!(summary.format, DocumentFormat::Docx);
        assert_eq!(summary.warnings.len(), warning_count);
        if warning_count != 0 {
            assert!(
                summary.warnings[0]
                    .contains("identifies Excel, but container contents identify Word")
            );
        }
    }
}
