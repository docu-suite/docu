use super::*;

const LIBID: &str =
    r"*\G{00020430-0000-0000-C000-000000000046}#2.0#0#C:\Example\library.tlb#Example library";

fn blob(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
}

fn record(out: &mut Vec<u8>, id: u16, bytes: &[u8]) {
    out.extend_from_slice(&id.to_le_bytes());
    blob(out, bytes);
}

fn name(out: &mut Vec<u8>, value: &str) {
    record(out, REFERENCE_NAME, value.as_bytes());
    let utf16 = value
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    record(out, 0x003e, &utf16);
}

fn registered(out: &mut Vec<u8>) {
    out.extend_from_slice(&REFERENCE_REGISTERED.to_le_bytes());
    out.extend_from_slice(&u32::MAX.to_le_bytes()); // Ignored aggregate Size.
    blob(out, LIBID.as_bytes());
    out.extend_from_slice(&[0; 6]);
}

fn parse(data: &[u8]) -> (ProjectMetadata, Vec<String>) {
    let mut metadata = ProjectMetadata::default();
    let mut warnings = Vec::new();
    merge_dir_references(data, Some(1252), &mut metadata, &mut warnings);
    (metadata, warnings)
}

#[test]
fn parses_named_registered_reference_after_project_version() {
    let mut data = Vec::new();
    record(&mut data, 0x0001, &1u32.to_le_bytes());
    record(&mut data, 0x0009, &7u32.to_le_bytes());
    data.extend_from_slice(&2u16.to_le_bytes());
    name(&mut data, "ExampleLibrary");
    registered(&mut data);
    record(&mut data, 0x000f, &0u16.to_le_bytes());
    let (metadata, warnings) = parse(&data);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(metadata.references, [LIBID]);
    let reference = &metadata.reference_details[0];
    assert_eq!(reference.kind, VbaProjectReferenceKind::Registered);
    assert_eq!(reference.name.as_deref(), Some("ExampleLibrary"));
    assert_eq!(reference.path.as_deref(), Some(r"C:\Example\library.tlb"));
    assert_eq!(reference.version.as_deref(), Some("2.0"));
    assert_eq!(reference.lcid.as_deref(), Some("0"));
    assert_eq!(reference.cookie, None);
}

#[test]
fn parses_unnamed_reference_and_merges_textual_duplicate() {
    let mut data = Vec::new();
    registered(&mut data);
    name(&mut data, "ExampleLibrary");
    registered(&mut data);
    let mut metadata = super::super::parse_project_metadata(&format!("Reference={LIBID}\n"));
    let mut warnings = Vec::new();
    merge_dir_references(&data, Some(1252), &mut metadata, &mut warnings);
    assert!(warnings.is_empty());
    assert_eq!(metadata.references.len(), 1);
    assert_eq!(metadata.reference_details.len(), 1);
    assert_eq!(
        metadata.reference_details[0].name.as_deref(),
        Some("ExampleLibrary")
    );
}

#[test]
fn parses_external_project_path_and_version() {
    let mut data = Vec::new();
    name(&mut data, "Utilities");
    data.extend_from_slice(&REFERENCE_PROJECT.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    blob(&mut data, br"*\CC:\Example\utilities.dvb");
    blob(&mut data, br"*\Cutilities.dvb");
    data.extend_from_slice(&12u32.to_le_bytes());
    data.extend_from_slice(&3u16.to_le_bytes());
    let (metadata, warnings) = parse(&data);
    assert!(warnings.is_empty());
    let reference = &metadata.reference_details[0];
    assert_eq!(reference.kind, VbaProjectReferenceKind::Project);
    assert_eq!(reference.path.as_deref(), Some(r"C:\Example\utilities.dvb"));
    assert_eq!(reference.version.as_deref(), Some("12.3"));
}

fn control(out: &mut Vec<u8>, extended_name: bool) {
    out.extend_from_slice(&REFERENCE_CONTROL.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    blob(out, b"twiddled");
    out.extend_from_slice(&[0; 6]);
    if extended_name {
        name(out, "ExampleControls");
    }
    out.extend_from_slice(&0x0030u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    blob(out, LIBID.as_bytes());
    out.extend_from_slice(&[0; 26]);
}

#[test]
fn parses_control_with_optional_name_and_original_wrapper_as_one_reference() {
    for has_name in [false, true] {
        for has_original in [false, true] {
            let mut data = Vec::new();
            if has_original {
                record(&mut data, REFERENCE_ORIGINAL, LIBID.as_bytes());
            }
            control(&mut data, has_name);
            let (metadata, warnings) = parse(&data);
            assert!(warnings.is_empty(), "{warnings:?}");
            assert_eq!(metadata.reference_details.len(), 1);
            assert_eq!(
                metadata.reference_details[0].kind,
                VbaProjectReferenceKind::Control
            );
            assert_eq!(metadata.reference_details[0].raw_value, LIBID);
            assert_eq!(metadata.reference_details[0].lcid.as_deref(), Some("0"));
            assert_eq!(metadata.reference_details[0].cookie.as_deref(), Some("0"));
            assert_eq!(
                metadata.reference_details[0].name.as_deref(),
                has_name.then_some("ExampleControls")
            );
        }
    }
}

#[test]
fn does_not_scan_record_payloads_or_modules_for_references() {
    let mut fake_reference = Vec::new();
    name(&mut fake_reference, "NotAReference");
    registered(&mut fake_reference);
    let mut data = Vec::new();
    record(&mut data, 0x0004, &fake_reference);
    record(&mut data, 0x000f, &0u16.to_le_bytes());
    data.extend_from_slice(&fake_reference);
    let (metadata, warnings) = parse(&data);
    assert!(warnings.is_empty());
    assert!(metadata.references.is_empty());
}

#[test]
fn truncated_records_warn_without_accepting_partial_references() {
    let mut data = Vec::new();
    name(&mut data, "ExampleControls");
    control(&mut data, true);
    for end in 1..data.len() {
        let (metadata, warnings) = parse(&data[..end]);
        assert!(metadata.reference_details.is_empty(), "end={end}");
        assert_eq!(warnings.len(), 1, "end={end}");
    }
    let mut oversized = Vec::new();
    oversized.extend_from_slice(&REFERENCE_NAME.to_le_bytes());
    oversized.extend_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(parse(&oversized).1.len(), 1);
}

#[test]
fn preserves_prior_references_when_later_record_is_invalid() {
    let mut data = Vec::new();
    registered(&mut data);
    record(&mut data, REFERENCE_ORIGINAL, LIBID.as_bytes());
    data.extend_from_slice(&REFERENCE_REGISTERED.to_le_bytes());
    let (metadata, warnings) = parse(&data);
    assert_eq!(metadata.references.len(), 1);
    assert!(warnings[0].contains("missing its REFERENCECONTROL"));
}

#[test]
fn uses_unicode_name_and_rejects_odd_length() {
    let mut data = Vec::new();
    record(&mut data, REFERENCE_NAME, b"Fallback");
    record(&mut data, 0x003e, &[0xa9, 0x03]);
    registered(&mut data);
    let (metadata, warnings) = parse(&data);
    assert!(warnings.is_empty());
    assert_eq!(
        metadata.reference_details[0].name.as_deref(),
        Some("\u{3a9}")
    );
    let mut invalid = Vec::new();
    record(&mut invalid, REFERENCE_NAME, b"Fallback");
    record(&mut invalid, 0x003e, &[1]);
    assert!(parse(&invalid).1[0].contains("odd UTF-16"));
}

#[test]
fn recovers_mac_codepage_name_without_unicode_companion_with_warning() {
    let mut data = Vec::new();
    record(&mut data, REFERENCE_NAME, b"ExampleLibrary");
    registered(&mut data);
    let mut metadata = ProjectMetadata::default();
    let mut warnings = Vec::new();
    merge_dir_references(&data, Some(10000), &mut metadata, &mut warnings);
    assert_eq!(metadata.reference_details.len(), 1);
    assert_eq!(
        metadata.reference_details[0].name.as_deref(),
        Some("ExampleLibrary")
    );
    assert_eq!(
        warnings,
        ["VBA dir reference name has no Unicode companion; used codepage 10000 text"]
    );
    assert!(parse(&data).0.reference_details.is_empty());
}
