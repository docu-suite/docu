use std::fs::File;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use encoding_rs::Encoding;
use flate2::read::ZlibDecoder;
use serde::Serialize;
use sha2::{Digest, Sha256};
use zip::ZipArchive;

use crate::detect::{DocuCoreError, Result};
use crate::ooxml::is_zip_checksum_error;

mod references;

// VBA module source streams use the compressed container described in [MS-OVBA]:
// https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-ovba/4742b896-b32b-4eb0-8372-fbf01e3c65fd
// [MS-CFB] 2.2 Compound File Header signature.
const CFB_MAGIC: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
// [ECMA-376] OOXML packages are ZIP/OPC containers.
const ZIP_MAGIC: &[u8] = &[0x50, 0x4B];
// [MS-OVBA] compressed container signature byte.
const VBA_COMPRESSION_SIGNATURE: u8 = 0x01;
// [MS-PPT] 2.3.1 RecordHeader stores recVer in the low 4 bits and
// recInstance in the high 12 bits of the first WORD.
const PPT_RECORD_HEADER_LEN: usize = 8;
// [MS-PPT] 2.10.41/2.10.42 VbaProjectStg*Atom records use recType 0x1011.
const PPT_VBA_PROJECT_STG_RECORD_TYPE: u16 = 0x1011;
const PPT_STORAGE_UNCOMPRESSED_INSTANCE: u16 = 0;
const PPT_STORAGE_COMPRESSED_INSTANCE: u16 = 1;
const MAX_EMBEDDED_VBA_RECURSION: usize = 4;

// [MS-OVBA] 2.3.4.2 `dir` stream record ids used to locate module streams.
const PROJECT_SYSKIND: u16 = 0x0001;
const PROJECT_CODEPAGE: u16 = 0x0003;
const MODULE_NAME: u16 = 0x0019;
const MODULE_STREAM_NAME: u16 = 0x001A;
const MODULE_DOC_STRING: u16 = 0x001C;
const MODULE_TYPE_PROCEDURAL: u16 = 0x0021;
const MODULE_TYPE_DOCUMENT: u16 = 0x0022;
const MODULE_TERMINATOR: u16 = 0x002B;
const MODULE_OFFSET: u16 = 0x0031;
const MODULE_STREAM_NAME_UNICODE: u16 = 0x0032;
const MODULE_NAME_UNICODE: u16 = 0x0047;
const MODULE_DOC_STRING_UNICODE: u16 = 0x0048;

#[derive(Clone, Debug)]
pub struct VbaProject {
    pub source_path: String,
    pub source_sha256: String,
    pub codepage: Option<u16>,
    pub properties: VbaProjectProperties,
    pub entries: Vec<VbaProjectEntry>,
    pub host_extenders: Vec<VbaProjectHostExtender>,
    pub workspace: Vec<VbaProjectWorkspaceEntry>,
    pub references: Vec<String>,
    pub reference_details: Vec<VbaProjectReference>,
    pub unknown_records: Vec<VbaProjectUnknownRecord>,
    pub protection: Option<VbaProjectProtection>,
    pub form_properties: Vec<VbaFormPropertyValue>,
    pub form_controls: Vec<VbaFormControlValue>,
    pub form_strings: Vec<VbaFormString>,
    pub modules: Vec<VbaModule>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct VbaExtractionOptions {
    pub project_codepage_hint: Option<u16>,
}

#[derive(Clone, Debug)]
pub struct VbaPcodeInspection {
    pub stream_size: usize,
    pub stream_sha256: String,
    pub source_offset: usize,
    pub compiled_size: usize,
    pub compiled_sha256: String,
    pub compiled_bytes: Vec<u8>,
    pub version: Option<u16>,
    pub vba_version: Option<u8>,
    pub big_endian: bool,
    pub is_64bit: bool,
    pub line_count: Option<usize>,
    pub line_table_offset: Option<usize>,
    pub pcode_start: Option<usize>,
    pub lines: Vec<VbaPcodeLine>,
    pub identifier_table_readable: bool,
    pub identifier_base: Option<u16>,
    pub identifiers: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VbaPcodeLine {
    pub index: usize,
    pub flags: u32,
    pub length: usize,
    pub extra: u16,
    pub relative_offset: Option<usize>,
    pub offset: Option<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct VbaFormControlValue {
    pub form: String,
    pub index: usize,
    pub name: Option<String>,
    pub property: String,
    pub value: String,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct VbaFormPropertyValue {
    pub form: String,
    pub property: String,
    pub value: String,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct VbaFormString {
    pub form: String,
    pub index: usize,
    pub value: String,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct VbaProjectUnknownRecord {
    pub key: String,
    pub value: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct VbaProjectReference {
    pub kind: VbaProjectReferenceKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub raw_value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lcid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cookie: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VbaProjectReferenceKind {
    Reference,
    Object,
    Registered,
    Project,
    Control,
}

impl VbaProjectReferenceKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Reference => "reference",
            Self::Object => "object",
            Self::Registered => "registered",
            Self::Project => "project",
            Self::Control => "control",
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize)]
pub struct VbaProjectProperties {
    pub id: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub help_file: Option<String>,
    pub help_context_id: Option<String>,
    pub version_compatible32: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct VbaProjectEntry {
    pub kind: VbaProjectEntryKind,
    pub name: String,
    pub raw_value: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VbaProjectEntryKind {
    Document,
    Module,
    Class,
    BaseClass,
    Package,
}

impl VbaProjectEntryKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Module => "module",
            Self::Class => "class",
            Self::BaseClass => "base-class",
            Self::Package => "package",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct VbaProjectWorkspaceEntry {
    pub name: String,
    pub raw_value: String,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct VbaProjectHostExtender {
    pub id: String,
    pub guid: Option<String>,
    pub name: Option<String>,
    pub raw_value: String,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct VbaProjectProtection {
    pub cmg_len: usize,
    pub dpb_len: usize,
    pub gc_len: usize,
}

#[derive(Clone, Debug)]
pub struct VbaModule {
    pub name: String,
    pub stream_name: String,
    pub doc_string: Option<String>,
    pub kind: VbaModuleKind,
    pub stream_size: usize,
    pub stream_sha256: String,
    pub source_offset: usize,
    pub source: String,
    pub source_bytes: Vec<u8>,
    pub pcode: Option<VbaPcodeInspection>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VbaModuleKind {
    Procedural,
    DocumentOrClass,
    Unknown,
}

impl VbaModuleKind {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Procedural => "bas",
            Self::DocumentOrClass => "cls",
            Self::Unknown => "bas",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Procedural => "procedural",
            Self::DocumentOrClass => "document/class",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Clone, Debug, Default)]
struct DirModule {
    name: Option<String>,
    stream_name: Option<String>,
    doc_string: Option<String>,
    offset: Option<usize>,
    kind: VbaModuleKind,
}

impl Default for VbaModuleKind {
    fn default() -> Self {
        Self::Unknown
    }
}

pub fn extract_vba_projects(path: &Path) -> Result<Vec<VbaProject>> {
    extract_vba_projects_with_options(path, &VbaExtractionOptions::default())
}

pub fn extract_vba_projects_with_options(
    path: &Path,
    options: &VbaExtractionOptions,
) -> Result<Vec<VbaProject>> {
    let mut raw = Vec::new();
    File::open(path)?.read_to_end(&mut raw)?;
    extract_vba_projects_bytes_with_options(
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("document"),
        &raw,
        options,
    )
}

pub fn extract_vba_projects_bytes(name: &str, raw: &[u8]) -> Result<Vec<VbaProject>> {
    extract_vba_projects_bytes_with_options(name, raw, &VbaExtractionOptions::default())
}

pub fn extract_vba_projects_bytes_with_options(
    name: &str,
    raw: &[u8],
    options: &VbaExtractionOptions,
) -> Result<Vec<VbaProject>> {
    extract_vba_projects_bytes_with_options_depth(name, raw, options, 0)
}

fn extract_vba_projects_bytes_with_options_depth(
    name: &str,
    raw: &[u8],
    options: &VbaExtractionOptions,
    depth: usize,
) -> Result<Vec<VbaProject>> {
    if raw.starts_with(CFB_MAGIC) {
        let mut projects = extract_cfb_vba_projects(name, raw, options)?;
        if projects.is_empty() {
            projects = extract_powerpoint_vba_projects_bytes(name, raw, options)?;
        }
        Ok(projects)
    } else if raw.starts_with(ZIP_MAGIC) {
        extract_ooxml_vba_projects(raw, options, depth)
    } else {
        Ok(Vec::new())
    }
}

pub fn extract_powerpoint_vba_projects_bytes(
    source_path: &str,
    raw: &[u8],
    options: &VbaExtractionOptions,
) -> Result<Vec<VbaProject>> {
    if !raw.starts_with(CFB_MAGIC) {
        return Ok(Vec::new());
    }
    let mut compound = cfb::CompoundFile::open(Cursor::new(raw))
        .map_err(|error| DocuCoreError::InvalidInput(format!("CFB open error: {error}")))?;
    if !compound.is_stream("/PowerPoint Document") {
        return Ok(Vec::new());
    }
    let power_point_document = read_cfb_stream(&mut compound, "/PowerPoint Document")?;
    let mut projects = Vec::new();
    for storage in extract_powerpoint_vba_storage_blobs(&power_point_document) {
        for mut project in extract_cfb_vba_projects(&storage.source, &storage.data, options)? {
            project.warnings.insert(
                0,
                format!(
                    "extracted VBA project from PowerPoint Document {} at offset 0x{:x}",
                    storage.record_kind, storage.offset
                ),
            );
            project.source_path = format!("{}:{}", source_path, storage.source);
            projects.push(project);
        }
    }
    Ok(projects)
}

pub fn powerpoint_cfb_has_vba_project(raw: &[u8]) -> bool {
    extract_powerpoint_vba_projects_bytes(
        "PowerPoint Document",
        raw,
        &VbaExtractionOptions::default(),
    )
    .is_ok_and(|projects| !projects.is_empty())
}

fn extract_ooxml_vba_projects(
    raw: &[u8],
    options: &VbaExtractionOptions,
    depth: usize,
) -> Result<Vec<VbaProject>> {
    let mut archive = match ZipArchive::new(Cursor::new(raw)) {
        Ok(archive) => archive,
        Err(_) => return extract_ooxml_vba_projects_from_local_headers(raw, options, depth),
    };
    let mut projects = Vec::new();
    for index in 0..archive.len() {
        let mut file = archive.by_index(index)?;
        let raw_name = file.name().to_string();
        let name = raw_name.replace('\\', "/");
        // [MS-OVBA] OOXML projects are stored as CFB `vbaProject.bin` parts.
        // OPC part names are slash-separated, but ZIP containers encountered in
        // the wild may use backslashes. Read matching entries by index so lookup
        // does not depend on zip-rs name normalization.
        // special case: OOXML ZIP entries may use backslashes for VBA project parts.
        // sha256: 031b486981fb8797ae204b3ff84c9c9d4dc82082f9857d320d3c553f8f61fc6a
        let lower = name.to_ascii_lowercase();
        let direct_vba_project = lower.ends_with("vbaproject.bin");
        let embedded_document = is_ooxml_embedded_document_name(&lower);
        if !direct_vba_project && !(embedded_document && depth < MAX_EMBEDDED_VBA_RECURSION) {
            continue;
        }
        let mut bytes = Vec::new();
        if let Err(error) = file.read_to_end(&mut bytes) {
            if bytes.is_empty() || !is_zip_checksum_error(&error) {
                return Err(error.into());
            }
            // special case: malformed OOXML ZIP entries can stream the VBA CFB
            // bytes and then fail checksum validation.
            // sha256: 055b347321cd4f49e250c4c7c400e880c8aa5b4037f54ff49437c21e64192f96
        }
        if direct_vba_project {
            for mut project in extract_cfb_vba_projects(&name, &bytes, options)? {
                project.source_path = name.clone();
                projects.push(project);
            }
        } else {
            // [ECMA-376] embedded package relationships may point to binary
            // Office documents below `/embeddings/`. Recurse so wrapper
            // documents expose macro projects stored in embedded payloads.
            for project in
                extract_vba_projects_bytes_with_options_depth(&name, &bytes, options, depth + 1)?
            {
                projects.push(project);
            }
        }
    }
    Ok(projects)
}

fn extract_ooxml_vba_projects_from_local_headers(
    raw: &[u8],
    options: &VbaExtractionOptions,
    depth: usize,
) -> Result<Vec<VbaProject>> {
    let mut projects = Vec::new();
    for (name, bytes) in local_zip_entries(raw) {
        let lower = name.to_ascii_lowercase();
        let direct_vba_project = lower.ends_with("vbaproject.bin");
        let embedded_document = is_ooxml_embedded_document_name(&lower);
        if !direct_vba_project && !(embedded_document && depth < MAX_EMBEDDED_VBA_RECURSION) {
            continue;
        }
        if direct_vba_project {
            // APPNOTE local headers may be the only usable ZIP structure in
            // malformed OOXML samples.
            // special case: central-directory corruption can hide readable VBA project parts.
            // sha256: 108519732a9e9c01e4a708c97c016ce31704178648b74b3155a8b91cd7fdde07
            for mut project in extract_cfb_vba_projects(&name, &bytes, options)? {
                project.source_path = name.clone();
                projects.push(project);
            }
        } else {
            for project in
                extract_vba_projects_bytes_with_options_depth(&name, &bytes, options, depth + 1)?
            {
                projects.push(project);
            }
        }
    }
    Ok(projects)
}

pub(crate) fn is_ooxml_embedded_document_name(lower_name: &str) -> bool {
    (lower_name.contains("/embeddings/") || lower_name.starts_with("embeddings/"))
        && (lower_name.ends_with(".ppt")
            || lower_name.ends_with(".pps")
            || lower_name.ends_with(".pot")
            || lower_name.ends_with(".doc")
            || lower_name.ends_with(".dot")
            || lower_name.ends_with(".xls")
            || lower_name.ends_with(".xlt")
            || lower_name.ends_with(".pptm")
            || lower_name.ends_with(".pptx")
            || lower_name.ends_with(".docm")
            || lower_name.ends_with(".docx")
            || lower_name.ends_with(".xlsm")
            || lower_name.ends_with(".xlsx")
            || lower_name.ends_with(".bin"))
}

fn local_zip_entries(raw: &[u8]) -> Vec<(String, Vec<u8>)> {
    crate::ooxml::recover_zip_local_file_entries(raw, None)
        .into_iter()
        .map(|entry| (entry.name, entry.bytes))
        .collect()
}

struct PowerPointVbaStorage {
    offset: usize,
    record_kind: &'static str,
    source: String,
    data: Vec<u8>,
}

fn extract_powerpoint_vba_storage_blobs(power_point_document: &[u8]) -> Vec<PowerPointVbaStorage> {
    let mut storages = Vec::new();
    let mut offset = 0usize;
    while offset + PPT_RECORD_HEADER_LEN <= power_point_document.len() {
        let version_instance = read_u16_le(power_point_document, offset).unwrap_or_default();
        let rec_ver = version_instance & 0x000F;
        let rec_instance = version_instance >> 4;
        let rec_type = read_u16_le(power_point_document, offset + 2).unwrap_or_default();
        let rec_len = read_u32_le(power_point_document, offset + 4).unwrap_or_default() as usize;
        if rec_type != PPT_VBA_PROJECT_STG_RECORD_TYPE || rec_ver != 0 {
            offset += 1;
            continue;
        }
        let Some(record_data_start) = offset.checked_add(PPT_RECORD_HEADER_LEN) else {
            break;
        };
        let Some(record_end) = record_data_start.checked_add(rec_len) else {
            break;
        };
        if record_end > power_point_document.len() {
            offset += 1;
            continue;
        }
        let storage = match rec_instance {
            PPT_STORAGE_COMPRESSED_INSTANCE if rec_len >= 4 => {
                // [MS-PPT] 2.10.42 `VbaProjectStgCompressedAtom` stores a
                // 4-byte uncompressed size followed by zlib-compressed CFB
                // bytes containing the real VBA project storage.
                let compressed = &power_point_document[record_data_start + 4..record_end];
                best_effort_zlib_decode(compressed).map(|data| PowerPointVbaStorage {
                    offset,
                    record_kind: "VbaProjectStgCompressedAtom",
                    source: format!("PowerPoint Document/VbaProjectStgCompressedAtom@0x{offset:x}"),
                    data,
                })
            }
            PPT_STORAGE_UNCOMPRESSED_INSTANCE => {
                // [MS-PPT] 2.10.41 `VbaProjectStgUncompressedAtom` stores the
                // embedded VBA CFB bytes directly in the record payload.
                let data = power_point_document[record_data_start..record_end].to_vec();
                data.starts_with(CFB_MAGIC).then_some(PowerPointVbaStorage {
                    offset,
                    record_kind: "VbaProjectStgUncompressedAtom",
                    source: format!(
                        "PowerPoint Document/VbaProjectStgUncompressedAtom@0x{offset:x}"
                    ),
                    data,
                })
            }
            _ => None,
        };
        if let Some(storage) = storage {
            storages.push(storage);
        }
        offset = record_end.max(offset + 1);
    }
    storages
}

fn best_effort_zlib_decode(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut decoder = ZlibDecoder::new(bytes);
    let mut decoded = Vec::new();
    match decoder.read_to_end(&mut decoded) {
        Ok(_) => decoded.starts_with(CFB_MAGIC).then_some(decoded),
        Err(_) if decoded.starts_with(CFB_MAGIC) => {
            // special case: some binary PowerPoint samples contain a zlib
            // stream that reaches the expected VBA CFB size but lacks a clean
            // zlib end marker. Keep the produced CFB bytes only after the CFB
            // header validates the recovered payload type.
            // sha256: 2027a5acbfea586f2d814fb57a97dcfce6c9d85c2a18a0df40811006d74aa7e3
            Some(decoded)
        }
        Err(_) => None,
    }
}

fn extract_cfb_vba_projects(
    source_path: &str,
    raw: &[u8],
    options: &VbaExtractionOptions,
) -> Result<Vec<VbaProject>> {
    let source_sha256 = sha256_hex(raw);
    let mut compound = match cfb::CompoundFile::open(Cursor::new(raw)) {
        Ok(compound) => compound,
        Err(error) => {
            let projects = extract_orphaned_cfb_vba_projects(source_path, raw, options);
            if !projects.is_empty() {
                // special case: malformed FAT/directory metadata can break the
                // strict CFB reader while the VBA `dir`, module, and PROJECT
                // streams remain recoverable from the directory sectors.
                // sha256: d6b8ce8397d06d649bca003ded54e751fb35fa1b531c95cc603a8d8f22ffe845
                return Ok(projects);
            }
            return Err(DocuCoreError::InvalidInput(format!(
                "CFB open error: {error}"
            )));
        }
    };
    let mut vba_dirs = Vec::new();
    let stream_paths = compound
        .walk()
        .filter(|entry| entry.is_stream())
        .map(|entry| entry.path().to_string_lossy().replace('\\', "/"))
        .collect::<Vec<_>>();
    let has_root_vba_project = stream_paths
        .iter()
        .any(|path| path.eq_ignore_ascii_case("/_VBA_PROJECT"));
    for path in stream_paths {
        // [MS-OVBA] VBA storage contains compressed `dir` stream metadata.
        let lower_path = path.to_ascii_lowercase();
        if lower_path.ends_with("/vba/dir") {
            vba_dirs.push(path);
        } else if lower_path == "/dir" && has_root_vba_project {
            // special case: malformed CFB directory parent links can flatten
            // a valid VBA project storage into root-level `dir`,
            // `_VBA_PROJECT`, and module streams.
            // sha256: d6b8ce8397d06d649bca003ded54e751fb35fa1b531c95cc603a8d8f22ffe845
            vba_dirs.push(path);
        }
    }
    if vba_dirs.is_empty() {
        let projects = extract_orphaned_cfb_vba_projects(source_path, raw, options);
        if !projects.is_empty() {
            return Ok(projects);
        }
    }

    let mut projects = Vec::new();
    for dir_path in vba_dirs {
        let base = dir_path
            .rsplit_once('/')
            .map(|(base, _)| base.to_string())
            .unwrap_or_default();
        let mut warnings = Vec::new();
        let dir_raw = read_cfb_stream(&mut compound, &dir_path)?;
        let dir = match decompress_vba_stream(&dir_raw) {
            Ok(dir) => dir,
            Err(error) => {
                let mut warnings = vec![format!("dir stream decompression failed: {error}")];
                // [MS-OVBA] 2.3.1 PROJECT text is MBCS encoded with the VBA
                // project codepage. If malformed `dir` data hides
                // PROJECTCODEPAGE, use the surrounding document property-set
                // codepage as a narrow fallback for the textual PROJECT stream.
                // special case: malformed `dir` can coexist with valid non-ASCII PROJECT names.
                // sha256: da9186dd6d8e9e9ff8c9347517f08eebcd0f00da544377a758ffa25d30d77b83
                let fallback_codepage = options.project_codepage_hint;
                let project_metadata =
                    read_project_metadata(&mut compound, &dir_path, fallback_codepage)?;
                let modules = recover_project_entry_modules_from_orphaned_sources(
                    &mut compound,
                    &base,
                    &project_metadata.entries,
                    fallback_codepage,
                    &mut warnings,
                );
                projects.push(VbaProject {
                    source_path: source_path.to_string(),
                    source_sha256: source_sha256.clone(),
                    codepage: fallback_codepage,
                    properties: project_metadata.properties,
                    entries: project_metadata.entries,
                    host_extenders: project_metadata.host_extenders,
                    workspace: project_metadata.workspace,
                    references: project_metadata.references,
                    reference_details: project_metadata.reference_details,
                    unknown_records: project_metadata.unknown_records,
                    protection: project_metadata.protection,
                    form_properties: Vec::new(),
                    form_controls: Vec::new(),
                    form_strings: Vec::new(),
                    modules,
                    warnings,
                });
                continue;
            }
        };
        let (modules, codepage, is_64bit) = parse_dir_stream(&dir);
        let mut project_metadata = read_project_metadata(&mut compound, &dir_path, codepage)?;
        references::merge_dir_references(&dir, codepage, &mut project_metadata, &mut warnings);
        let vba_project_raw = read_cfb_stream(&mut compound, &format!("{base}/_VBA_PROJECT")).ok();
        let form_properties = extract_form_properties(&mut compound, &dir_path);
        let form_controls = extract_form_control_values(&mut compound, &dir_path);
        let form_strings = extract_form_strings(&mut compound, &dir_path);
        let mut extracted = Vec::new();
        for module in modules {
            let Some(stream_name) = module.stream_name.clone().or_else(|| module.name.clone())
            else {
                warnings.push("module without stream name skipped".to_string());
                continue;
            };
            let Some(offset) = module.offset else {
                warnings.push(format!(
                    "module {stream_name:?} without source offset skipped"
                ));
                continue;
            };
            let stream_path = format!("{base}/{stream_name}");
            let stream_raw = match read_cfb_stream(&mut compound, &stream_path) {
                Ok(bytes) => bytes,
                Err(error) => {
                    warnings.push(format!(
                        "module stream {stream_path:?} read failed: {error}"
                    ));
                    continue;
                }
            };
            if offset > stream_raw.len() {
                warnings.push(format!(
                    "module stream {stream_path:?} source offset {offset} is past stream length {}",
                    stream_raw.len()
                ));
                continue;
            }
            let mut module_warnings = Vec::new();
            let compressed = &stream_raw[offset..];
            let source_bytes = match decompress_vba_stream(compressed) {
                Ok(bytes) => bytes,
                Err(error) => {
                    module_warnings.push(format!(
                        "source decompression failed at offset {offset} in {stream_path:?}: {error}; bytes: {}",
                        hex_preview(compressed, 16)
                    ));
                    Vec::new()
                }
            };
            let source = decode_vba_text(&source_bytes, codepage);
            let pcode = report_module_pcode(
                inspect_pcode_module(
                    &stream_raw,
                    offset,
                    vba_project_raw.as_deref().ok_or(NO_PROJECT_STREAM),
                    is_64bit,
                    codepage,
                ),
                &mut module_warnings,
            );
            extracted.push(VbaModule {
                name: module.name.unwrap_or_else(|| stream_name.clone()),
                stream_name,
                doc_string: module.doc_string,
                kind: module.kind,
                stream_size: stream_raw.len(),
                stream_sha256: sha256_hex(&stream_raw),
                source_offset: offset,
                source,
                source_bytes,
                pcode,
                warnings: module_warnings,
            });
        }
        append_project_entry_pcode_modules(
            &mut compound,
            &base,
            &project_metadata.entries,
            vba_project_raw.as_deref(),
            is_64bit,
            codepage,
            &mut extracted,
            &mut warnings,
        );
        projects.push(VbaProject {
            source_path: source_path.to_string(),
            source_sha256: source_sha256.clone(),
            codepage,
            properties: project_metadata.properties,
            entries: project_metadata.entries,
            host_extenders: project_metadata.host_extenders,
            workspace: project_metadata.workspace,
            references: project_metadata.references,
            reference_details: project_metadata.reference_details,
            unknown_records: project_metadata.unknown_records,
            protection: project_metadata.protection,
            form_properties,
            form_controls,
            form_strings,
            modules: extracted,
            warnings,
        });
    }
    Ok(projects)
}

fn extract_orphaned_cfb_vba_projects(
    source_path: &str,
    raw: &[u8],
    options: &VbaExtractionOptions,
) -> Vec<VbaProject> {
    let Some(streams) = crate::cfb::FlatCfbStreams::open(raw) else {
        return Vec::new();
    };
    // special case: VBA project CFB directory tree may orphan valid VBA streams.
    // sha256: 42c9491a576ec29dac88698fd62972d6f42fb7286bd9e62d12b2a86f3e8b7634
    let dir = match streams.read("dir") {
        Ok(None) => return Vec::new(),
        Ok(Some(bytes)) => decompress_vba_stream(&bytes)
            .map_err(|error| format!("orphaned dir stream decompression failed: {error}")),
        Err(reason) => Err(format!("orphaned dir stream not attributed: {reason}")),
    };
    let dir = match dir {
        Ok(dir) => dir,
        Err(warning) => {
            return vec![VbaProject {
                source_path: source_path.to_string(),
                source_sha256: sha256_hex(raw),
                codepage: options.project_codepage_hint,
                properties: VbaProjectProperties::default(),
                entries: Vec::new(),
                host_extenders: Vec::new(),
                workspace: Vec::new(),
                references: Vec::new(),
                reference_details: Vec::new(),
                unknown_records: Vec::new(),
                protection: None,
                form_properties: Vec::new(),
                form_controls: Vec::new(),
                form_strings: Vec::new(),
                modules: Vec::new(),
                warnings: vec![warning],
            }];
        }
    };
    let (modules, codepage, is_64bit) = parse_dir_stream(&dir);
    let metadata_codepage = codepage.or(options.project_codepage_hint);
    let mut warnings =
        vec!["recovered VBA project from orphaned CFB directory streams; normal storage traversal did not establish a reachable VBA project".to_string()];
    let mut project_metadata = match streams.read("PROJECT") {
        Ok(bytes) => bytes
            .map(|data| parse_project_metadata(&decode_vba_text(&data, metadata_codepage)))
            .unwrap_or_default(),
        Err(reason) => {
            warnings.push(format!("orphaned PROJECT stream not attributed: {reason}"));
            Default::default()
        }
    };
    let cache = streams.read("_VBA_PROJECT");
    let project_header = match &cache {
        Ok(data) => data.as_deref().ok_or(NO_PROJECT_STREAM),
        Err(_) => Err("_VBA_PROJECT could not be attributed or read"),
    };
    if let Err(reason) = cache.as_ref() {
        warnings.push(format!(
            "orphaned _VBA_PROJECT stream not attributed: {reason}"
        ));
    }
    references::merge_dir_references(
        &dir,
        metadata_codepage,
        &mut project_metadata,
        &mut warnings,
    );
    let mut extracted = Vec::new();
    for module in modules {
        let Some(stream_name) = module.stream_name.clone().or_else(|| module.name.clone()) else {
            warnings.push("orphaned module without stream name skipped".to_string());
            continue;
        };
        let Some(offset) = module.offset else {
            warnings.push(format!(
                "orphaned module {stream_name:?} without source offset skipped"
            ));
            continue;
        };
        let stream = match streams.read(&stream_name) {
            Ok(Some(data)) => data,
            Ok(None) => {
                warnings.push(format!("orphaned module stream {stream_name:?} not found"));
                continue;
            }
            Err(reason) => {
                warnings.push(format!("orphaned module {stream_name:?} skipped: {reason}"));
                continue;
            }
        };
        if offset > stream.len() {
            warnings.push(format!(
                "orphaned module stream {stream_name:?} source offset {offset} is past stream length {}",
                stream.len()
            ));
            continue;
        }
        let mut module_warnings = Vec::new();
        let compressed = &stream[offset..];
        let source_bytes = match decompress_vba_stream(compressed) {
            Ok(bytes) => bytes,
            Err(error) => {
                module_warnings.push(format!(
                    "source decompression failed at offset {offset} in orphaned stream {stream_name:?}: {error}; bytes: {}",
                    hex_preview(compressed, 16)
                ));
                Vec::new()
            }
        };
        let source = decode_vba_text(&source_bytes, codepage);
        let pcode = report_module_pcode(
            inspect_pcode_module(&stream, offset, project_header, is_64bit, codepage),
            &mut module_warnings,
        );
        extracted.push(VbaModule {
            name: module.name.unwrap_or_else(|| stream_name.clone()),
            stream_name,
            doc_string: module.doc_string,
            kind: module.kind,
            stream_size: stream.len(),
            stream_sha256: sha256_hex(&stream),
            source_offset: offset,
            source,
            source_bytes,
            pcode,
            warnings: module_warnings,
        });
    }
    vec![VbaProject {
        source_path: source_path.to_string(),
        source_sha256: sha256_hex(raw),
        codepage: metadata_codepage,
        properties: project_metadata.properties,
        entries: project_metadata.entries,
        host_extenders: project_metadata.host_extenders,
        workspace: project_metadata.workspace,
        references: project_metadata.references,
        reference_details: project_metadata.reference_details,
        unknown_records: project_metadata.unknown_records,
        protection: project_metadata.protection,
        form_properties: Vec::new(),
        form_controls: Vec::new(),
        form_strings: Vec::new(),
        modules: extracted,
        warnings,
    }]
}

fn read_cfb_stream(compound: &mut cfb::CompoundFile<Cursor<&[u8]>>, path: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    compound
        .open_stream(Path::new(path))
        .map_err(|error| {
            DocuCoreError::InvalidInput(format!("CFB stream {path:?} open error: {error}"))
        })?
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn append_project_entry_pcode_modules(
    compound: &mut cfb::CompoundFile<Cursor<&[u8]>>,
    base: &str,
    entries: &[VbaProjectEntry],
    vba_project_raw: Option<&[u8]>,
    is_64bit: bool,
    codepage: Option<u16>,
    extracted: &mut Vec<VbaModule>,
    warnings: &mut Vec<String>,
) {
    if entries.is_empty() {
        return;
    }

    for entry in entries {
        if entry.kind == VbaProjectEntryKind::Package
            || extracted
                .iter()
                .any(|module| module.stream_name.eq_ignore_ascii_case(&entry.name))
        {
            continue;
        }
        let stream_name = entry.name.clone();
        let stream_path = format!("{base}/{stream_name}");
        let Ok(stream_raw) = read_cfb_stream(compound, &stream_path) else {
            continue;
        };
        let orphan_source = recover_orphaned_vba_source(&stream_raw);
        let (source_offset, source_bytes, source) =
            if let Some((offset, source_bytes)) = orphan_source {
                let source = decode_vba_text(&source_bytes, codepage);
                (offset, source_bytes, source)
            } else {
                (stream_raw.len(), Vec::new(), String::new())
            };
        let mut pcode = inspect_pcode_module(
            &stream_raw,
            source_offset,
            vba_project_raw.ok_or(NO_PROJECT_STREAM),
            is_64bit,
            codepage,
        )
        .unwrap_or_else(|reason| {
            warnings.push(format!(
                "module {stream_name:?}: P-code inspection skipped: {reason}"
            ));
            None
        });
        let Some(pcode_inspection) = pcode.as_mut() else {
            continue;
        };
        // special case: some protected or malformed VBA projects omit a `dir`
        // MODULE block for a PROJECT-listed component while the component
        // stream still contains a valid compiled P-code line table. Some such
        // streams also carry an orphan compressed source container that can be
        // found by its MS-OVBA `Attribute VB_Name` source prelude.
        // sha256: b0b472740b65d95b58fb9f5d559e6e3db57f45a461abcea4595541d59274b5b7
        if source_bytes.is_empty() {
            pcode_inspection.warnings.push(
                "module recovered from PROJECT entry without dir MODULEOFFSET; treated stream as compiled-only P-code"
                    .to_string(),
            );
            warnings.push(format!(
                "module {stream_name:?} recovered from PROJECT entry without dir MODULEOFFSET"
            ));
        } else {
            pcode_inspection.warnings.push(format!(
                "module recovered from PROJECT entry without dir MODULEOFFSET; recovered orphan compressed source at offset {source_offset}"
            ));
            warnings.push(format!(
                "module {stream_name:?} recovered from PROJECT entry without dir MODULEOFFSET using orphan compressed source at offset {source_offset}"
            ));
        }
        extracted.push(VbaModule {
            name: entry.name.clone(),
            stream_name,
            doc_string: None,
            kind: vba_module_kind_from_project_entry(entry.kind),
            source,
            source_bytes,
            stream_size: stream_raw.len(),
            stream_sha256: sha256_hex(&stream_raw),
            source_offset,
            pcode,
            warnings: Vec::new(),
        });
    }
}

fn recover_project_entry_modules_from_orphaned_sources(
    compound: &mut cfb::CompoundFile<Cursor<&[u8]>>,
    base: &str,
    entries: &[VbaProjectEntry],
    codepage: Option<u16>,
    warnings: &mut Vec<String>,
) -> Vec<VbaModule> {
    if entries.is_empty() {
        return Vec::new();
    }

    let mut modules = Vec::new();
    for entry in entries {
        if entry.kind == VbaProjectEntryKind::Package {
            continue;
        }
        let stream_name = entry.name.clone();
        let stream_path = format!("{base}/{stream_name}");
        let stream_raw = match read_cfb_stream(compound, &stream_path) {
            Ok(bytes) => bytes,
            Err(error) => {
                warnings.push(format!(
                    "orphan source stream {stream_path:?} read failed: {error}"
                ));
                continue;
            }
        };
        let Some((offset, source_bytes)) = recover_orphaned_vba_source(&stream_raw) else {
            continue;
        };
        // special case: malformed VBA project metadata can hide a valid
        // compressed source container inside a module stream even when `dir`
        // cannot provide MODULEOFFSET records.
        // sha256: b047c4e4fcdcac2dc022c7abd1fdfe5948c79e41131ccaf0fcabb22d513f2194
        warnings.push(format!(
            "recovered orphan VBA source from {stream_path:?} at offset {offset}"
        ));
        modules.push(VbaModule {
            name: entry.name.clone(),
            stream_name,
            doc_string: None,
            kind: vba_module_kind_from_project_entry(entry.kind),
            source: decode_vba_text(&source_bytes, codepage),
            source_bytes,
            stream_size: stream_raw.len(),
            stream_sha256: sha256_hex(&stream_raw),
            source_offset: offset,
            pcode: None,
            warnings: if offset == 0 {
                Vec::new()
            } else {
                vec![
                    "P-code inspection skipped: unreadable dir stream; project platform is unknown"
                        .into(),
                ]
            },
        });
    }
    modules
}

fn recover_orphaned_vba_source(stream: &[u8]) -> Option<(usize, Vec<u8>)> {
    for offset in orphaned_vba_source_offsets(stream) {
        let source = decompress_vba_stream(&stream[offset..]).ok()?;
        if looks_like_vba_source(&source) {
            return Some((offset, source));
        }
    }
    None
}

fn orphaned_vba_source_offsets(stream: &[u8]) -> Vec<usize> {
    stream
        .windows(10)
        .enumerate()
        .filter_map(|(index, window)| {
            if window[0] == 0
                && window[1..9].eq_ignore_ascii_case(b"Attribut")
                && !matches!(window[9], b'e' | b'E')
            {
                let offset = index.checked_sub(3)?;
                (stream.get(offset) == Some(&VBA_COMPRESSION_SIGNATURE)).then_some(offset)
            } else {
                None
            }
        })
        .collect()
}

fn looks_like_vba_source(source: &[u8]) -> bool {
    let lower = String::from_utf8_lossy(source).to_ascii_lowercase();
    lower.contains("attribute vb_name")
        && (lower.contains("sub ") || lower.contains("function ") || lower.contains("declare "))
}

fn vba_module_kind_from_project_entry(kind: VbaProjectEntryKind) -> VbaModuleKind {
    match kind {
        VbaProjectEntryKind::Module => VbaModuleKind::Procedural,
        VbaProjectEntryKind::Document
        | VbaProjectEntryKind::Class
        | VbaProjectEntryKind::BaseClass => VbaModuleKind::DocumentOrClass,
        VbaProjectEntryKind::Package => VbaModuleKind::Unknown,
    }
}

#[derive(Clone, Debug, Default)]
struct ProjectMetadata {
    properties: VbaProjectProperties,
    entries: Vec<VbaProjectEntry>,
    host_extenders: Vec<VbaProjectHostExtender>,
    workspace: Vec<VbaProjectWorkspaceEntry>,
    references: Vec<String>,
    reference_details: Vec<VbaProjectReference>,
    unknown_records: Vec<VbaProjectUnknownRecord>,
    protection: Option<VbaProjectProtection>,
}

impl ProjectMetadata {
    fn is_empty(&self) -> bool {
        self.properties == VbaProjectProperties::default()
            && self.entries.is_empty()
            && self.host_extenders.is_empty()
            && self.workspace.is_empty()
            && self.references.is_empty()
            && self.reference_details.is_empty()
            && self.unknown_records.is_empty()
            && self.protection.is_none()
    }
}

fn read_project_metadata(
    compound: &mut cfb::CompoundFile<Cursor<&[u8]>>,
    dir_path: &str,
    codepage: Option<u16>,
) -> Result<ProjectMetadata> {
    let mut candidates = Vec::new();
    if let Some(path) = project_stream_path(dir_path) {
        candidates.push(path);
    }
    for path in project_stream_paths(compound) {
        if !candidates.contains(&path) {
            candidates.push(path);
        }
    }

    for project_path in candidates {
        let Ok(bytes) = read_cfb_stream(compound, &project_path) else {
            continue;
        };
        let metadata = parse_project_metadata(&decode_vba_text(&bytes, codepage));
        if !metadata.is_empty() {
            return Ok(metadata);
        }
    }
    Ok(ProjectMetadata::default())
}

fn project_stream_path(dir_path: &str) -> Option<String> {
    // [MS-OVBA] the textual `PROJECT` stream is a sibling of the `VBA` storage.
    let (vba_storage, _) = dir_path.rsplit_once('/')?;
    let parent = vba_storage
        .rsplit_once('/')
        .map(|(parent, _)| parent)
        .unwrap_or("");
    if parent.is_empty() {
        Some("/PROJECT".to_string())
    } else {
        Some(format!("{parent}/PROJECT"))
    }
}

fn project_stream_paths(compound: &cfb::CompoundFile<Cursor<&[u8]>>) -> Vec<String> {
    compound
        .walk()
        .filter(|entry| entry.is_stream())
        .map(|entry| entry.path().to_string_lossy().replace('\\', "/"))
        .filter(|path| path.to_ascii_uppercase().ends_with("/PROJECT"))
        .collect()
}

fn extract_form_control_values(
    compound: &mut cfb::CompoundFile<Cursor<&[u8]>>,
    dir_path: &str,
) -> Vec<VbaFormControlValue> {
    // [MS-OFORMS] Office Forms controls live in sibling CFB storages beside the
    // VBA storage. A full property parser is still future work; this
    // conservative pass recovers likely payload values from common `f`
    // control-list and `o` object-data streams, including nested controls.
    let Some(parent) = vba_project_parent_storage(dir_path) else {
        return Vec::new();
    };
    let mut form_storages = compound
        .walk()
        .filter(|entry| entry.is_stream())
        .map(|entry| entry.path().to_string_lossy().replace('\\', "/"))
        .filter_map(|path| {
            let storage = path.strip_suffix("/f")?;
            (is_form_storage_under_project_parent(parent, storage)
                && compound.is_stream(format!("{storage}/o")))
            .then(|| storage.to_string())
        })
        .collect::<Vec<_>>();
    form_storages.sort();
    form_storages.dedup();

    let mut controls = Vec::new();
    for storage in form_storages {
        let form = storage
            .rsplit_once('/')
            .map(|(_, name)| name)
            .unwrap_or(&storage)
            .to_string();
        let f_path = format!("{storage}/f");
        let o_path = format!("{storage}/o");
        let Ok(f_stream) = read_cfb_stream(compound, &f_path) else {
            continue;
        };
        let Ok(o_stream) = read_cfb_stream(compound, &o_path) else {
            continue;
        };
        let names = extract_form_control_record_names(&f_stream);
        controls.extend(extract_form_control_tag_values(&form, &f_stream));
        let values = extract_form_control_payload_values(&o_stream);
        controls.extend(match_form_control_payload_values(&form, &names, values));
    }
    controls
}

fn extract_form_properties(
    compound: &mut cfb::CompoundFile<Cursor<&[u8]>>,
    dir_path: &str,
) -> Vec<VbaFormPropertyValue> {
    let Some(parent) = vba_project_parent_storage(dir_path) else {
        return Vec::new();
    };
    let mut properties = Vec::new();
    for storage in form_storages_with_object_streams(compound, parent) {
        let form = storage
            .rsplit_once('/')
            .map(|(_, name)| name)
            .unwrap_or(&storage)
            .to_string();
        let frame_path = format!("{storage}/\u{3}VBFrame");
        let Ok(frame_stream) = read_cfb_stream(compound, &frame_path) else {
            continue;
        };
        properties.extend(
            extract_form_designer_properties(&decode_vba_text(&frame_stream, None))
                .into_iter()
                .map(|(property, value)| VbaFormPropertyValue {
                    form: form.clone(),
                    property,
                    value,
                }),
        );
    }
    properties
}

fn extract_form_strings(
    compound: &mut cfb::CompoundFile<Cursor<&[u8]>>,
    dir_path: &str,
) -> Vec<VbaFormString> {
    let Some(parent) = vba_project_parent_storage(dir_path) else {
        return Vec::new();
    };
    let mut form_storages = form_storages_with_object_streams(compound, parent);
    form_storages.sort();
    form_storages.dedup();

    let mut strings = Vec::new();
    for storage in form_storages {
        let form = storage.trim_start_matches('/').to_string();
        let o_path = format!("{storage}/o");
        let Ok(o_stream) = read_cfb_stream(compound, &o_path) else {
            continue;
        };
        strings.extend(
            extract_form_text_strings(&o_stream)
                .into_iter()
                .enumerate()
                .map(|(index, value)| VbaFormString {
                    form: form.clone(),
                    index,
                    value,
                }),
        );
    }
    strings
}

fn form_storages_with_object_streams(
    compound: &cfb::CompoundFile<Cursor<&[u8]>>,
    parent: &str,
) -> Vec<String> {
    compound
        .walk()
        .filter(|entry| entry.is_stream())
        .map(|entry| entry.path().to_string_lossy().replace('\\', "/"))
        .filter_map(|path| {
            let storage = path.strip_suffix("/f")?;
            (is_form_storage_under_project_parent(parent, storage)
                && compound.is_stream(format!("{storage}/o")))
            .then(|| storage.to_string())
        })
        .collect()
}

fn is_form_storage_under_project_parent(parent: &str, storage: &str) -> bool {
    let parent = parent.trim_matches('/');
    let storage = storage.trim_matches('/');
    if storage.is_empty() {
        return false;
    }
    let upper_storage = storage.to_ascii_uppercase();
    if parent.is_empty() {
        return !upper_storage.starts_with("VBA/");
    }
    let Some(relative) = storage.strip_prefix(parent) else {
        return false;
    };
    let relative = relative.trim_start_matches('/');
    !relative.is_empty() && !relative.to_ascii_uppercase().starts_with("VBA/")
}

fn vba_project_parent_storage(dir_path: &str) -> Option<&str> {
    let (vba_storage, _) = dir_path.rsplit_once('/')?;
    vba_storage
        .rsplit_once('/')
        .map(|(parent, _)| parent)
        .or(Some(""))
}

fn extract_form_control_record_names(stream: &[u8]) -> Vec<String> {
    ascii_strings(stream, 3)
        .into_iter()
        .filter(|value| is_plausible_form_control_name(value))
        .collect()
}

fn extract_form_control_tag_values(form: &str, stream: &[u8]) -> Vec<VbaFormControlValue> {
    // special case: some malicious MSForms designer streams keep a control
    // name followed immediately by the value later read through `.Tag`.
    // sha256: 42519a27edcb13b911602eb0014228b40962bc13fa8120b5aacbd09cbab387d8
    let strings = ascii_strings(stream, 3);
    let mut controls = Vec::new();
    let mut index = 0usize;
    let mut position = 0usize;
    while position < strings.len() {
        let name = &strings[position];
        if !is_plausible_form_control_name(name) {
            position += 1;
            continue;
        }
        if let Some(value) = strings
            .get(position + 1)
            .map(|value| clean_form_tag_value(value))
            .filter(|value| looks_like_form_control_payload_value(value))
        {
            controls.push(VbaFormControlValue {
                form: form.to_string(),
                index,
                name: Some(name.clone()),
                property: "Tag".to_string(),
                value,
            });
            position += 2;
        } else {
            position += 1;
        }
        index += 1;
    }
    controls
}

fn match_form_control_payload_values(
    form: &str,
    names: &[String],
    values: Vec<String>,
) -> Vec<VbaFormControlValue> {
    // special case: MSForms object streams can store a single caption/value
    // payload separately from the control-name list; malware reads it through
    // the default property of a visible text control.
    // sha256: 42519a27edcb13b911602eb0014228b40962bc13fa8120b5aacbd09cbab387d8
    if values.len() == 1
        && let Some((index, name)) = names
            .iter()
            .enumerate()
            .rev()
            .find(|(_, name)| form_control_uses_visible_text(name))
    {
        return vec![VbaFormControlValue {
            form: form.to_string(),
            index,
            name: Some(name.clone()),
            property: "Value".to_string(),
            value: values.into_iter().next().unwrap(),
        }];
    }
    values
        .into_iter()
        .enumerate()
        .map(|(index, value)| VbaFormControlValue {
            form: form.to_string(),
            index,
            name: names.get(index).cloned(),
            property: "Value".to_string(),
            value,
        })
        .collect()
}

fn form_control_uses_visible_text(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with("label")
        || lower.starts_with("textbox")
        || lower.starts_with("commandbutton")
        || lower.starts_with("checkbox")
        || lower.starts_with("optionbutton")
}

fn extract_form_designer_properties(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let (property, value) = line.split_once('=')?;
            let property = property.trim();
            let value = strip_vba_form_comment(value).trim();
            let Some(value) = value
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
            else {
                return None;
            };
            let value = value.to_string();
            (!property.is_empty() && !value.is_empty()).then(|| (property.to_string(), value))
        })
        .collect()
}

fn strip_vba_form_comment(value: &str) -> &str {
    value
        .split_once('\'')
        .map(|(head, _)| head)
        .unwrap_or(value)
}

fn is_plausible_form_control_name(value: &str) -> bool {
    if !is_plausible_vba_identifier(value) {
        return false;
    }
    let lower = value.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        name if name.starts_with("frame")
            || name.starts_with("label")
            || name.starts_with("textbox")
            || name.starts_with("togglebutton")
            || name.starts_with("commandbutton")
            || name.starts_with("combobox")
            || name.starts_with("listbox")
            || name.starts_with("checkbox")
            || name.starts_with("optionbutton")
            || name.starts_with("multipage")
    )
}

fn clean_form_tag_value(value: &str) -> String {
    value
        .trim()
        .trim_end_matches(|ch: char| {
            !ch.is_ascii_alphanumeric() && !matches!(ch, '/' | '\\' | '.' | ':' | '-' | '_' | '=')
        })
        .to_string()
}

fn extract_form_control_payload_values(stream: &[u8]) -> Vec<String> {
    ascii_strings(stream, 4)
        .into_iter()
        .filter(|value| looks_like_form_control_payload_value(value))
        .collect()
}

fn extract_form_text_strings(stream: &[u8]) -> Vec<String> {
    ascii_strings(stream, 3)
        .into_iter()
        .filter(|value| looks_like_form_text_value(value))
        .collect()
}

fn ascii_strings(stream: &[u8], min_len: usize) -> Vec<String> {
    let mut strings = Vec::new();
    let mut current = Vec::new();
    for byte in stream {
        if matches!(byte, 0x20..=0x7e) {
            current.push(*byte);
        } else {
            push_ascii_candidate(&mut strings, &mut current, min_len);
        }
    }
    push_ascii_candidate(&mut strings, &mut current, min_len);
    strings
}

fn hex_preview(bytes: &[u8], max_len: usize) -> String {
    bytes
        .iter()
        .take(max_len)
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn push_ascii_candidate(strings: &mut Vec<String>, current: &mut Vec<u8>, min_len: usize) {
    if current.len() >= min_len {
        strings.push(String::from_utf8_lossy(current).to_string());
    }
    current.clear();
}

fn looks_like_form_text_value(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() || is_common_form_font_name(trimmed) {
        return false;
    }
    trimmed.chars().any(|ch| ch.is_ascii_alphabetic())
}

fn looks_like_form_control_payload_value(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() || is_common_form_font_name(trimmed) {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    lower.contains("new:")
        || lower.contains("powershell")
        || lower.contains("cmd")
        || lower.contains("http")
        || lower.contains(".exe")
        || lower.contains("wscript")
        || (trimmed.len() > 80 && is_mostly_base64_text(trimmed))
}

fn is_common_form_font_name(value: &str) -> bool {
    matches!(
        value.to_ascii_lowercase().as_str(),
        "arial" | "calibri" | "courier new" | "ms sans serif" | "tahoma" | "times new roman"
    )
}

fn is_mostly_base64_text(value: &str) -> bool {
    let base64_chars = value
        .bytes()
        .filter(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'='))
        .count();
    base64_chars * 100 / value.len().max(1) >= 95
}

fn parse_project_references(project_text: &str) -> Vec<String> {
    // [MS-OVBA] PROJECT stream `Reference=` and `Object=` lines declare libraries.
    project_text
        .lines()
        .map(str::trim)
        .filter(|line| {
            line.to_ascii_uppercase().starts_with("REFERENCE=")
                || line.to_ascii_uppercase().starts_with("OBJECT=")
        })
        .map(ToString::to_string)
        .collect()
}

fn parse_project_reference_details(project_text: &str) -> Vec<VbaProjectReference> {
    project_text
        .lines()
        .filter_map(|line| {
            let (key, value) = line.trim().split_once('=')?;
            let kind = match key.trim().to_ascii_uppercase().as_str() {
                "REFERENCE" => VbaProjectReferenceKind::Reference,
                "OBJECT" => VbaProjectReferenceKind::Object,
                _ => return None,
            };
            Some(parse_project_reference_value(kind, value.trim()))
        })
        .collect()
}

fn parse_project_reference_value(
    kind: VbaProjectReferenceKind,
    raw_value: &str,
) -> VbaProjectReference {
    let mut parts = raw_value.split('#');
    let first = parts.next().unwrap_or_default().trim();
    let version = non_empty(parts.next().unwrap_or_default().trim().to_string());
    let rest = parts.collect::<Vec<_>>();
    let guid = extract_braced_guid(first);
    let mut lcid = None;
    let mut cookie = None;
    let mut path = None;
    let mut description = None;

    if kind == VbaProjectReferenceKind::Object {
        if let Some((left, right)) = rest.join("#").split_once(';') {
            cookie = non_empty(left.trim().to_string());
            description = non_empty(right.trim().to_string());
        } else if let Some(value) = rest.first() {
            cookie = non_empty(value.trim().to_string());
        }
    } else {
        if let Some(value) = rest.first() {
            // [MS-OVBA] LibidReference: GUID#version#LCID#path#registered name.
            // https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-ovba/5552ca88-b611-415f-910a-11d47b5a0737
            lcid = non_empty(value.trim().to_string());
        }
        if let Some(value) = rest.get(1) {
            path = non_empty(value.trim().to_string());
        }
        if rest.len() > 2 {
            description = non_empty(rest[2..].join("#").trim().to_string());
        }
    }

    VbaProjectReference {
        kind,
        name: None,
        raw_value: raw_value.to_string(),
        guid,
        version,
        lcid,
        cookie,
        path,
        description,
    }
}

fn extract_braced_guid(value: &str) -> Option<String> {
    let start = value.find('{')?;
    let end = value[start + 1..].find('}')? + start + 1;
    non_empty(value[start + 1..end].to_string())
}

fn parse_project_metadata(project_text: &str) -> ProjectMetadata {
    ProjectMetadata {
        properties: parse_project_properties(project_text),
        entries: parse_project_entries(project_text),
        host_extenders: parse_project_host_extenders(project_text),
        workspace: parse_project_workspace(project_text),
        references: parse_project_references(project_text),
        reference_details: parse_project_reference_details(project_text),
        unknown_records: parse_project_unknown_records(project_text),
        protection: parse_project_protection(project_text),
    }
}

fn parse_project_properties(project_text: &str) -> VbaProjectProperties {
    // [MS-OVBA] PROJECT stream top-level key/value records describe the project.
    let mut properties = VbaProjectProperties::default();
    for line in project_text.lines().map(str::trim) {
        if line.starts_with('[') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"').to_string();
        match key.trim().to_ascii_uppercase().as_str() {
            "ID" => properties.id = non_empty(value),
            "NAME" => properties.name = non_empty(value),
            "DESCRIPTION" => properties.description = non_empty(value),
            "HELPFILE" => properties.help_file = Some(value),
            "HELPCONTEXTID" => properties.help_context_id = non_empty(value),
            "VERSIONCOMPATIBLE32" => properties.version_compatible32 = non_empty(value),
            _ => {}
        }
    }
    properties
}

fn parse_project_entries(project_text: &str) -> Vec<VbaProjectEntry> {
    // [MS-OVBA] PROJECT stream component records map modules/classes/documents.
    project_text
        .lines()
        .filter_map(|line| {
            let (key, value) = line.trim().split_once('=')?;
            let kind = match key.trim().to_ascii_uppercase().as_str() {
                "DOCUMENT" => VbaProjectEntryKind::Document,
                "MODULE" => VbaProjectEntryKind::Module,
                "CLASS" => VbaProjectEntryKind::Class,
                "BASECLASS" => VbaProjectEntryKind::BaseClass,
                "PACKAGE" => VbaProjectEntryKind::Package,
                _ => return None,
            };
            let raw_value = value.trim().to_string();
            let name = raw_value
                .split_once('/')
                .map(|(name, _)| name)
                .unwrap_or(&raw_value)
                .trim()
                .trim_matches('"')
                .to_string();
            (!name.is_empty()).then_some(VbaProjectEntry {
                kind,
                name,
                raw_value,
            })
        })
        .collect()
}

fn parse_project_protection(project_text: &str) -> Option<VbaProjectProtection> {
    // [MS-OVBA] PROJECT protection metadata uses CMG/DPB/GC records.
    let mut cmg_len = 0;
    let mut dpb_len = 0;
    let mut gc_len = 0;
    for line in project_text.lines().map(str::trim) {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"');
        match key.trim().to_ascii_uppercase().as_str() {
            "CMG" => cmg_len = value.len(),
            "DPB" => dpb_len = value.len(),
            "GC" => gc_len = value.len(),
            _ => {}
        }
    }
    (cmg_len > 0 || dpb_len > 0 || gc_len > 0).then_some(VbaProjectProtection {
        cmg_len,
        dpb_len,
        gc_len,
    })
}

fn parse_project_host_extenders(project_text: &str) -> Vec<VbaProjectHostExtender> {
    // [MS-OVBA] PROJECT `[Host Extender Info]` section stores host extender ids.
    parse_project_section_entries(project_text, "Host Extender Info")
        .into_iter()
        .filter_map(|(id, raw_value)| {
            let id = id.trim();
            if id.is_empty() {
                return None;
            }
            let mut parts = raw_value.split(';').map(str::trim);
            let guid = parts
                .next()
                .map(|value| value.trim_matches('{').trim_matches('}').to_string())
                .filter(|value| !value.is_empty());
            let name = parts
                .next()
                .map(ToString::to_string)
                .filter(|value| !value.is_empty());
            Some(VbaProjectHostExtender {
                id: id.to_string(),
                guid,
                name,
                raw_value,
            })
        })
        .collect()
}

fn parse_project_workspace(project_text: &str) -> Vec<VbaProjectWorkspaceEntry> {
    // [MS-OVBA] PROJECT `[Workspace]` section stores persisted module window layout.
    parse_project_section_entries(project_text, "Workspace")
        .into_iter()
        .filter_map(|(name, raw_value)| {
            let name = name.trim();
            (!name.is_empty()).then_some(VbaProjectWorkspaceEntry {
                name: name.to_string(),
                raw_value,
            })
        })
        .collect()
}

fn parse_project_section_entries(project_text: &str, section_name: &str) -> Vec<(String, String)> {
    let mut in_section = false;
    let mut entries = Vec::new();
    for line in project_text.lines().map(str::trim) {
        if line.starts_with('[') && line.ends_with(']') {
            in_section = line[1..line.len() - 1].eq_ignore_ascii_case(section_name);
            continue;
        }
        if !in_section {
            continue;
        }
        let Some((name, raw_value)) = line.split_once('=') else {
            continue;
        };
        entries.push((name.trim().to_string(), raw_value.trim().to_string()));
    }
    entries
}

fn parse_project_unknown_records(project_text: &str) -> Vec<VbaProjectUnknownRecord> {
    let mut in_section = false;
    let mut records = Vec::new();
    for line in project_text.lines().map(str::trim) {
        if line.starts_with('[') && line.ends_with(']') {
            in_section = true;
            continue;
        }
        if in_section {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if is_known_project_record_key(key) {
            continue;
        }
        records.push(VbaProjectUnknownRecord {
            key: key.to_string(),
            value: value.trim().to_string(),
        });
    }
    records
}

fn is_known_project_record_key(key: &str) -> bool {
    matches!(
        key.to_ascii_uppercase().as_str(),
        "ID" | "NAME"
            | "DESCRIPTION"
            | "HELPFILE"
            | "HELPCONTEXTID"
            | "VERSIONCOMPATIBLE32"
            | "DOCUMENT"
            | "MODULE"
            | "CLASS"
            | "BASECLASS"
            | "PACKAGE"
            | "REFERENCE"
            | "OBJECT"
            | "CMG"
            | "DPB"
            | "GC"
    )
}

fn parse_dir_stream(data: &[u8]) -> (Vec<DirModule>, Option<u16>, bool) {
    // [MS-OVBA] compressed `dir` stream includes PROJECTCODEPAGE and MODULE blocks.
    let codepage = find_project_codepage(data);
    let is_64bit = find_project_syskind(data) == Some(3);
    let starts = find_module_starts(data, codepage);
    let mut modules = Vec::new();
    for (index, start) in starts.iter().copied().enumerate() {
        let end = starts.get(index + 1).copied().unwrap_or(data.len());
        if let Some(module) = parse_module_block(&data[start..end], codepage) {
            modules.push(module);
        }
    }
    (modules, codepage, is_64bit)
}

fn find_project_syskind(data: &[u8]) -> Option<u32> {
    if data.len() < 10 {
        return None;
    }
    for pos in 0..=data.len() - 10 {
        let Some((PROJECT_SYSKIND, value)) = record_at(data, pos) else {
            continue;
        };
        if value.len() == 4 {
            return Some(u32::from_le_bytes([value[0], value[1], value[2], value[3]]));
        }
    }
    None
}

fn find_project_codepage(data: &[u8]) -> Option<u16> {
    if data.len() < 8 {
        return None;
    }
    for pos in 0..=data.len() - 8 {
        let Some((PROJECT_CODEPAGE, value)) = record_at(data, pos) else {
            continue;
        };
        if value.len() == 2 {
            return Some(u16::from_le_bytes([value[0], value[1]]));
        }
    }
    None
}

fn find_module_starts(data: &[u8], codepage: Option<u16>) -> Vec<usize> {
    let mut starts = Vec::new();
    if data.len() < 6 {
        return starts;
    }
    for pos in 0..=data.len() - 6 {
        let Some((MODULE_NAME, value)) = record_at(data, pos) else {
            continue;
        };
        if value.is_empty() || value.len() > 255 {
            continue;
        }
        let name = decode_vba_text(value, codepage);
        if is_plausible_vba_identifier(&name)
            || corroborated_module_name(data, pos + record_total_size(value.len()), value, &name)
        {
            starts.push(pos);
        }
    }
    starts
}

fn corroborated_module_name(data: &[u8], next: usize, ansi: &[u8], name: &str) -> bool {
    // special case: the module-start scan normally requires a VBA identifier.
    // Accept spaces or lossy ANSI names only when the stream records corroborate them.
    // sha256: 2872142e625a14976128d49e5af9ffd5a623b8829539d85fdb82b1a4cbac729c
    // sha256: b0b472740b65d95b58fb9f5d559e6e3db57f45a461abcea4595541d59274b5b7
    let (module_unicode, stream_pos) = match record_at(data, next) {
        Some((MODULE_NAME_UNICODE, wide)) => (Some(wide), next + record_total_size(wide.len())),
        Some((MODULE_STREAM_NAME, _)) => (None, next),
        _ => return false,
    };
    let Some((MODULE_STREAM_NAME, stream)) = record_at(data, stream_pos) else {
        return false;
    };
    let stream_unicode = match record_at(data, stream_pos + record_total_size(stream.len())) {
        Some((MODULE_STREAM_NAME_UNICODE, wide)) => Some(wide),
        _ => None,
    };
    // Excel 97 can omit MODULENAMEUNICODE but retain the Unicode stream name.
    let Some(wide) = module_unicode.or(stream_unicode) else {
        return false;
    };
    let unicode = decode_utf16le(wide);
    if stream != ansi || !unicode.split(' ').all(is_plausible_vba_identifier) {
        return false;
    }
    if unicode == name {
        return true;
    }
    name.contains('?')
        && name.chars().count() == unicode.chars().count()
        && name
            .chars()
            .zip(unicode.chars())
            .all(|(a, u)| a == '?' || a == u)
        && module_unicode.is_some()
        && stream_unicode == Some(wide)
}

fn parse_module_block(block: &[u8], codepage: Option<u16>) -> Option<DirModule> {
    let (first_record_id, name_value) = record_at(block, 0)?;
    if first_record_id != MODULE_NAME {
        return None;
    }
    let mut module = DirModule {
        name: non_empty(decode_vba_text(name_value, codepage)),
        ..DirModule::default()
    };

    // [MS-OVBA] dir records are length-prefixed. Walk the module block record by
    // record so a record id byte pattern inside a payload is not mistaken for
    // another module field such as MODULEOFFSET.
    let mut pos = record_total_size(name_value.len());
    while pos + 6 <= block.len() {
        let Some((record_id, value)) = record_at(block, pos) else {
            break;
        };
        match record_id {
            MODULE_NAME_UNICODE => module.name = non_empty(decode_utf16le(value)),
            MODULE_STREAM_NAME => module.stream_name = non_empty(decode_vba_text(value, codepage)),
            MODULE_STREAM_NAME_UNICODE => module.stream_name = non_empty(decode_utf16le(value)),
            MODULE_DOC_STRING => module.doc_string = non_empty(decode_vba_text(value, codepage)),
            MODULE_DOC_STRING_UNICODE => module.doc_string = non_empty(decode_utf16le(value)),
            MODULE_OFFSET if value.len() == 4 => {
                module.offset =
                    Some(u32::from_le_bytes([value[0], value[1], value[2], value[3]]) as usize);
            }
            MODULE_TYPE_PROCEDURAL => module.kind = VbaModuleKind::Procedural,
            MODULE_TYPE_DOCUMENT => module.kind = VbaModuleKind::DocumentOrClass,
            MODULE_TERMINATOR => break,
            _ => {}
        }
        pos += record_total_size(value.len());
    }

    module.stream_name.as_ref()?;
    Some(module)
}

fn record_at(data: &[u8], offset: usize) -> Option<(u16, &[u8])> {
    // [MS-OVBA] `dir` records use 2-byte id, 4-byte byte length, then payload.
    if offset + 6 > data.len() {
        return None;
    }
    let record_id = u16::from_le_bytes([data[offset], data[offset + 1]]);
    let size = u32::from_le_bytes([
        data[offset + 2],
        data[offset + 3],
        data[offset + 4],
        data[offset + 5],
    ]) as usize;
    if size > 8192 || offset + 6 + size > data.len() {
        return None;
    }
    Some((record_id, &data[offset + 6..offset + 6 + size]))
}

fn record_total_size(value_size: usize) -> usize {
    6 + value_size
}

fn is_plausible_vba_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    // [MS-OVBA] module names are stored as project-codepage or UTF-16 text.
    // VBA identifiers are not limited to ASCII in localized Office projects,
    // and real document modules may use names such as Cyrillic sheet objects.
    (first.is_alphabetic() || first == '_') && chars.all(|ch| ch.is_alphanumeric() || ch == '_')
}

const NO_PROJECT_STREAM: &str = "_VBA_PROJECT stream is missing or unreadable";
type ModulePcode = std::result::Result<Option<VbaPcodeInspection>, &'static str>;

fn report_module_pcode(
    inspection: ModulePcode,
    warnings: &mut Vec<String>,
) -> Option<VbaPcodeInspection> {
    inspection.unwrap_or_else(|reason| {
        warnings.push(format!("P-code inspection skipped: {reason}"));
        None
    })
}

fn inspect_pcode_module(
    stream: &[u8],
    source_offset: usize,
    vba_project: std::result::Result<&[u8], &'static str>,
    is_64bit: bool,
    codepage: Option<u16>,
) -> ModulePcode {
    if source_offset == 0 {
        return Ok(None);
    }
    let compiled = stream
        .get(..source_offset)
        .ok_or("source offset exceeds module size")?;
    let project = vba_project?;
    if read_u16_le(project, 0) != Some(0x61cc) {
        return Err("invalid _VBA_PROJECT header");
    }
    let big_endian = *project.get(5).ok_or("truncated _VBA_PROJECT header")? == 0x0e;
    let endian = if big_endian {
        Endian::Big
    } else {
        Endian::Little
    };
    let version = read_u16(project, 2, endian).ok_or("truncated _VBA_PROJECT header")?;
    // [MS-OVBA] 1.6: 0xffff is the interoperable version, not a VBA7 version.
    let vba_version = match version {
        0xffff => None,
        0x97.. => Some(7),
        0x6b.. => Some(6),
        _ => Some(5),
    };
    if compiled.len() < 8 {
        return Err("compiled prefix is too short for a P-code layout");
    }
    let table_offset = if vba_version == Some(5) {
        if version != 0x5e || big_endian || !compiled.starts_with(&[1, 0x16, 1, 0]) {
            return Err("unrecognized VBA5 cache layout");
        }
        excel97_line_table(compiled)
    } else {
        compiled_line_table(compiled, endian, is_64bit)
    }
    .ok_or("no recognized P-code line table")?;
    let mut warnings = Vec::new();
    let (line_count, pcode_start, lines) =
        inspect_pcode_lines(compiled, table_offset, endian, &mut warnings)
            .ok_or("truncated P-code line table")?;
    let table = parse_pcode_project_identifiers(project, codepage, big_endian, version);
    let identifier_table_readable = table.is_some();
    if !identifier_table_readable
        && version != u16::MAX
        && lines.iter().any(|line| line.length != 0)
    {
        warnings.push(
            "_VBA_PROJECT identifier table could not be read; project identifiers remain numeric"
                .into(),
        );
    }
    let (identifier_base, identifiers) = table.unwrap_or_default();

    Ok(Some(VbaPcodeInspection {
        stream_size: stream.len(),
        stream_sha256: sha256_hex(stream),
        source_offset,
        compiled_size: compiled.len(),
        compiled_sha256: sha256_hex(compiled),
        compiled_bytes: compiled.to_vec(),
        version: Some(version),
        vba_version,
        big_endian,
        is_64bit,
        line_count: Some(line_count),
        line_table_offset: Some(table_offset),
        pcode_start,
        lines,
        identifier_table_readable,
        identifier_base,
        identifiers,
        warnings,
    }))
}

fn compiled_line_table(compiled: &[u8], endian: Endian, is_64bit: bool) -> Option<usize> {
    let indirect_length =
        (read_u32(compiled, 0x11, endian)? as usize).checked_add(if is_64bit { 12 } else { 10 })?;
    read_u32(compiled, indirect_length, endian)?;
    let offset = (read_u32(compiled, 0x19, endian)? as usize).checked_add(0x3c)?;
    (read_u16(compiled, offset, endian)? == 0xcafe).then_some(offset)
}

fn inspect_pcode_lines(
    module: &[u8],
    offset: usize,
    endian: Endian,
    warnings: &mut Vec<String>,
) -> Option<(usize, Option<usize>, Vec<VbaPcodeLine>)> {
    let line_count = usize::from(read_u16(module, offset.checked_add(4)?, endian)?);
    let line_entries_offset = offset.checked_add(6)?;
    let pcode_start = line_entries_offset.checked_add(line_count * 12 + 10)?;
    if pcode_start > module.len() {
        warnings.push("p-code body offset is past module stream length".to_string());
        return Some((line_count, None, Vec::new()));
    }
    let mut lines = Vec::with_capacity(line_count);
    for index in 0..line_count {
        let entry_offset = line_entries_offset + index * 12;
        let Some(flags) = read_u32(module, entry_offset, endian) else {
            warnings.push("p-code line table entry is truncated".to_string());
            break;
        };
        let Some(length) = read_u16(module, entry_offset + 4, endian) else {
            warnings.push("p-code line table entry length is truncated".to_string());
            break;
        };
        let Some(extra) = read_u16(module, entry_offset + 6, endian) else {
            warnings.push("p-code line table entry extra field is truncated".to_string());
            break;
        };
        let Some(relative_offset) = read_u32(module, entry_offset + 8, endian) else {
            warnings.push("p-code line table entry offset is truncated".to_string());
            break;
        };
        let relative_offset = (relative_offset != u32::MAX).then_some(relative_offset as usize);
        let offset = relative_offset.map(|relative| pcode_start.saturating_add(relative));
        if let Some(offset) = offset {
            let end = offset.saturating_add(length as usize);
            if end > module.len() {
                warnings.push(format!(
                    "p-code line {index} extends past module stream length"
                ));
            }
        }
        lines.push(VbaPcodeLine {
            index,
            flags,
            length: length as usize,
            extra,
            relative_offset,
            offset,
        });
    }
    Some((line_count, Some(pcode_start), lines))
}

fn excel97_line_table(compiled: &[u8]) -> Option<usize> {
    let mut found = None;
    // Limit total descriptor checks, including overlapping candidates.
    let mut budget = compiled.len() / 12;
    for (at, _) in compiled
        .windows(4)
        .enumerate()
        .filter(|(_, w)| *w == [0xfe, 0xca, 1, 0])
    {
        let Some(count) = read_u16_le(compiled, at + 4).map(usize::from) else {
            continue;
        };
        let start = at + 6;
        let end = start.checked_add(count * 12)?;
        let Some(body_len) = compiled.len().checked_sub(end.checked_add(10)?) else {
            continue;
        };
        budget = budget.checked_sub(count)?;
        let mut remaining = body_len;
        let (rows, _) = compiled[start..end].as_chunks::<12>();
        let valid = rows.iter().all(|row| {
            let len = usize::from(u16::from_le_bytes([row[4], row[5]]));
            let offset = u32::from_le_bytes([row[8], row[9], row[10], row[11]]);
            let Some(left) = remaining.checked_sub(len) else {
                return false;
            };
            remaining = left;
            if offset == u32::MAX {
                len == 0
            } else {
                (offset as usize)
                    .checked_add(len)
                    .is_some_and(|end| end <= body_len)
            }
        });
        if valid && remaining < body_len && found.replace(at).is_some() {
            return None;
        }
    }
    found
}

fn parse_pcode_project_identifiers(
    project: &[u8],
    codepage: Option<u16>,
    big_endian: bool,
    version: u16,
) -> Option<(Option<u16>, Vec<String>)> {
    // The `_VBA_PROJECT` identifier table used by compiled p-code is not
    // documented by [MS-OVBA]. This is a deliberately narrow, data-only parser
    // for the community reverse-engineered table layout. If any cursor step
    // fails, callers keep raw p-code ids.
    if read_u16_le(project, 0) != Some(0x61cc) {
        return None;
    }
    let endian = if big_endian {
        Endian::Big
    } else {
        Endian::Little
    };
    let unicode_ref =
        ((version >= 0x005b) && !matches!(version, 0x0060 | 0x0062 | 0x0063)) || version == 0x004e;
    let unicode_name =
        ((version >= 0x0059) && !matches!(version, 0x0060 | 0x0062 | 0x0063)) || version == 0x004e;
    // [MS-OVBA] 2.3.4.1 leaves PerformanceCache implementation-dependent.
    // Do not infer additional ANSI-name layouts from an unverified version range.
    let non_unicode_name = version <= 0x0059 && version != 0x004e;

    parse_pcode_project_identifiers_inner(
        project,
        codepage,
        endian,
        version,
        unicode_ref,
        unicode_name,
        non_unicode_name,
    )
}

fn parse_pcode_project_identifiers_inner(
    project: &[u8],
    codepage: Option<u16>,
    endian: Endian,
    version: u16,
    unicode_ref: bool,
    unicode_name: bool,
    non_unicode_name: bool,
) -> Option<(Option<u16>, Vec<String>)> {
    let mut offset = 0x1eusize;
    let num_refs = read_var_u16(project, &mut offset, endian)? as usize;
    offset = offset.checked_add(2)?;
    for _ in 0..num_refs {
        let ref_length = read_var_u16(project, &mut offset, endian)? as usize;
        if ref_length == 0 {
            offset = offset.checked_add(6)?;
        } else {
            let inspect_index = if unicode_ref { 4 } else { 2 };
            if (unicode_ref && ref_length >= 5) || (!unicode_ref && ref_length >= 3) {
                let marker = *project.get(offset + inspect_index)?;
                offset = offset.checked_add(ref_length)?;
                if matches!(marker, b'C' | b'D') {
                    offset =
                        skip_pcode_project_structure(project, offset, endian, false, 1, false)?;
                }
            } else {
                offset = offset.checked_add(ref_length)?;
            }
        }
        offset = offset.checked_add(10)?;
        if read_var_u16(project, &mut offset, endian)? != 0 {
            offset = skip_pcode_project_structure(project, offset, endian, false, 1, false)?;
            let w_length = read_var_u16(project, &mut offset, endian)? as usize;
            if w_length != 0 {
                offset = offset.checked_add(2)?;
            }
            offset = offset.checked_add(w_length)?.checked_add(30)?;
        }
    }

    offset = skip_pcode_project_structure(project, offset, endian, false, 2, false)?;
    offset = skip_pcode_project_structure(project, offset, endian, false, 4, false)?;
    offset = offset.checked_add(2)?;
    offset = skip_pcode_project_structure(project, offset, endian, false, 1, true)?;
    offset = skip_pcode_project_structure(project, offset, endian, false, 1, true)?;
    offset = skip_pcode_project_structure(project, offset, endian, false, 1, true)?;
    offset = offset.checked_add(0x64)?;

    let num_projects = read_var_u16(project, &mut offset, endian)? as usize;
    for _ in 0..num_projects {
        let mut w_length = read_var_u16(project, &mut offset, endian)? as usize;
        if unicode_name {
            offset = offset.checked_add(w_length)?;
        }
        if non_unicode_name {
            if w_length != 0 {
                w_length = read_var_u16(project, &mut offset, endian)? as usize;
            }
            offset = offset.checked_add(w_length)?;
        }
        offset = skip_pcode_project_structure(project, offset, endian, false, 1, false)?;
        offset = skip_pcode_project_structure(project, offset, endian, false, 1, true)?;
        let _ = read_var_u16(project, &mut offset, endian)?;
        if version >= 0x006b {
            offset = skip_pcode_project_structure(project, offset, endian, false, 1, true)?;
        }
        offset = skip_pcode_project_structure(project, offset, endian, false, 1, true)?;
        offset = offset.checked_add(2)?;
        if version != 0x0051 {
            offset = offset.checked_add(4)?;
        }
        offset = skip_pcode_project_structure(project, offset, endian, false, 8, false)?;
        offset = offset.checked_add(11)?;
    }

    offset = offset.checked_add(6)?;
    offset = skip_pcode_project_structure(project, offset, endian, true, 1, false)?;
    offset = offset.checked_add(6)?;
    let w0 = read_var_u16(project, &mut offset, endian)? as usize;
    let num_ids_raw = read_var_u16(project, &mut offset, endian)? as usize;
    let w1 = read_var_u16(project, &mut offset, endian)? as usize;
    offset = offset.checked_add(4)?;
    let num_junk_ids = num_ids_raw.checked_add(w1)?.checked_sub(w0)?;
    let num_ids = w0.checked_sub(w1)?;

    for _ in 0..num_junk_ids {
        offset = offset.checked_add(4)?;
        let (id_type, id_length) = read_pcode_type_and_length(project, offset, endian)?;
        offset = offset.checked_add(2)?;
        if id_type > 0x7f {
            offset = offset.checked_add(6)?;
        }
        offset = offset.checked_add(id_length as usize)?;
    }

    if num_ids > project.len().checked_sub(offset)? / 6 {
        return None;
    }
    let mut identifiers = Vec::with_capacity(num_ids);
    for _ in 0..num_ids {
        let mut is_keyword = false;
        let (mut id_type, mut id_length) = read_pcode_type_and_length(project, offset, endian)?;
        offset = offset.checked_add(2)?;
        if id_type == 0 && id_length == 0 {
            offset = offset.checked_add(2)?;
            (id_type, id_length) = read_pcode_type_and_length(project, offset, endian)?;
            offset = offset.checked_add(2)?;
            is_keyword = true;
        }
        if id_type & 0x80 != 0 {
            offset = offset.checked_add(6)?;
        }
        let length = id_length as usize;
        if length != 0 {
            let bytes = project.get(offset..offset + length)?;
            identifiers.push(decode_vba_text(bytes, codepage));
            offset = offset.checked_add(length)?;
        } else {
            identifiers.push(String::new());
        }
        if !is_keyword {
            offset = offset.checked_add(4)?;
        }
    }
    project.get(..offset)?;
    // The first project identifier follows the last reserved slot in the cache header.
    // Caches with the same version can have different bases.
    let base = match w1 + 1 {
        base @ (0x100 | 0x104 | 0x107) if num_ids != 0 => Some(base as u16),
        _ => None,
    };
    Some((base, identifiers))
}

fn skip_pcode_project_structure(
    data: &[u8],
    mut offset: usize,
    endian: Endian,
    length_is_dword: bool,
    element_size: usize,
    allow_minus_one: bool,
) -> Option<usize> {
    let length = if length_is_dword {
        let value = read_u32(data, offset, endian)?;
        offset = offset.checked_add(4)?;
        if allow_minus_one && value == u32::MAX {
            return Some(offset);
        }
        value as usize
    } else {
        let value = read_u16(data, offset, endian)?;
        offset = offset.checked_add(2)?;
        if allow_minus_one && value == u16::MAX {
            return Some(offset);
        }
        value as usize
    };
    offset.checked_add(length.checked_mul(element_size)?)
}

fn read_var_u16(data: &[u8], offset: &mut usize, endian: Endian) -> Option<u16> {
    let value = read_u16(data, *offset, endian)?;
    *offset = (*offset).checked_add(2)?;
    Some(value)
}

fn read_pcode_type_and_length(data: &[u8], offset: usize, endian: Endian) -> Option<(u8, u8)> {
    let first = *data.get(offset)?;
    let second = *data.get(offset + 1)?;
    Some(match endian {
        Endian::Little => (second, first),
        Endian::Big => (first, second),
    })
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Endian {
    Little,
    Big,
}

fn read_u16_le(data: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        data.get(offset..offset + 2)?.try_into().ok()?,
    ))
}

fn read_u32_le(data: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        data.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

fn read_u16(data: &[u8], offset: usize, endian: Endian) -> Option<u16> {
    let bytes = *data.get(offset..)?.first_chunk()?;
    Some(match endian {
        Endian::Little => u16::from_le_bytes(bytes),
        Endian::Big => u16::from_be_bytes(bytes),
    })
}

fn read_u32(data: &[u8], offset: usize, endian: Endian) -> Option<u32> {
    let bytes = *data.get(offset..)?.first_chunk()?;
    Some(match endian {
        Endian::Little => u32::from_le_bytes(bytes),
        Endian::Big => u32::from_be_bytes(bytes),
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn decompress_vba_stream(data: &[u8]) -> Result<Vec<u8>> {
    // [MS-OVBA] compressed container starts with signature byte 0x01.
    if data.first().copied() != Some(VBA_COMPRESSION_SIGNATURE) {
        return Err(DocuCoreError::InvalidInput(
            "VBA compressed stream is missing signature byte".to_string(),
        ));
    }
    let mut cursor = 1usize;
    let mut output = Vec::new();
    while cursor < data.len() {
        if cursor + 2 > data.len() {
            return Err(DocuCoreError::InvalidInput(
                "truncated VBA compression chunk header".to_string(),
            ));
        }
        let header = u16::from_le_bytes([data[cursor], data[cursor + 1]]);
        cursor += 2;
        // [MS-OVBA] CompressedChunkHeader: low 12 bits encode size minus 3.
        let chunk_size = ((header & 0x0FFF) as usize) + 3;
        let compressed = (header & 0x8000) != 0;
        // [MS-OVBA] CompressedChunkSignature must be binary `011`.
        if (header & 0x7000) != 0x3000 {
            return Err(DocuCoreError::InvalidInput(format!(
                "invalid VBA compression chunk signature in header 0x{header:04X}"
            )));
        }
        let body_size = chunk_size.saturating_sub(2);
        if cursor + body_size > data.len() {
            return Err(DocuCoreError::InvalidInput(
                "VBA compression chunk extends past stream".to_string(),
            ));
        }
        let chunk = &data[cursor..cursor + body_size];
        cursor += body_size;
        if compressed {
            decompress_compressed_chunk(chunk, &mut output)?;
        } else {
            output.extend_from_slice(chunk);
        }
    }
    Ok(output)
}

fn decompress_compressed_chunk(chunk: &[u8], output: &mut Vec<u8>) -> Result<()> {
    let chunk_start = output.len();
    let mut cursor = 0usize;
    while cursor < chunk.len() {
        // [MS-OVBA] FlagByte bits select literal tokens or copy tokens.
        let flags = chunk[cursor];
        cursor += 1;
        for bit in 0..8 {
            if cursor >= chunk.len() {
                break;
            }
            if (flags & (1 << bit)) == 0 {
                output.push(chunk[cursor]);
                cursor += 1;
            } else {
                if cursor + 2 > chunk.len() {
                    return Err(DocuCoreError::InvalidInput(
                        "truncated VBA copy token".to_string(),
                    ));
                }
                let token = u16::from_le_bytes([chunk[cursor], chunk[cursor + 1]]);
                cursor += 2;
                copy_from_token(token, chunk_start, output)?;
            }
        }
    }
    Ok(())
}

fn copy_from_token(token: u16, chunk_start: usize, output: &mut Vec<u8>) -> Result<()> {
    // [MS-OVBA] CopyToken splits into offset and length using current chunk size.
    let decompressed_in_chunk = output.len().saturating_sub(chunk_start);
    let bit_count = copy_token_bit_count(decompressed_in_chunk);
    let length_mask = 0xFFFFu16 >> bit_count;
    let offset = ((token >> (16 - bit_count)) as usize) + 1;
    let length = ((token & length_mask) as usize) + 3;
    if offset > output.len().saturating_sub(chunk_start) {
        return Err(DocuCoreError::InvalidInput(
            "VBA copy token points before current chunk".to_string(),
        ));
    }
    for _ in 0..length {
        let source = output.len() - offset;
        let byte = output[source];
        output.push(byte);
    }
    Ok(())
}

fn copy_token_bit_count(decompressed_in_chunk: usize) -> u16 {
    let mut bit_count = 4u16;
    let mut limit = 16usize;
    while decompressed_in_chunk > limit && bit_count < 12 {
        bit_count += 1;
        limit <<= 1;
    }
    bit_count
}

fn decode_vba_text(data: &[u8], codepage: Option<u16>) -> String {
    if codepage == Some(1200) {
        return decode_utf16le(data);
    }
    if codepage == Some(65001) {
        return String::from_utf8_lossy(data)
            .trim_matches(char::from(0))
            .to_string();
    }
    let label = codepage.and_then(codepage_label).unwrap_or("windows-1252");
    let Some(encoding) = Encoding::for_label(label.as_bytes()) else {
        return String::from_utf8_lossy(data)
            .trim_matches(char::from(0))
            .to_string();
    };
    let (text, _, _) = encoding.decode(data);
    text.trim_matches(char::from(0)).to_string()
}

fn decode_utf16le(data: &[u8]) -> String {
    let mut words = Vec::new();
    for chunk in data.chunks_exact(2) {
        let value = u16::from_le_bytes([chunk[0], chunk[1]]);
        if value == 0 {
            break;
        }
        words.push(value);
    }
    String::from_utf16_lossy(&words)
}

fn codepage_label(codepage: u16) -> Option<&'static str> {
    match codepage {
        874 => Some("windows-874"),
        932 => Some("shift_jis"),
        936 => Some("gbk"),
        949 => Some("euc-kr"),
        950 => Some("big5"),
        1250 => Some("windows-1250"),
        1251 => Some("windows-1251"),
        1252 => Some("windows-1252"),
        1253 => Some("windows-1253"),
        1254 => Some("windows-1254"),
        1255 => Some("windows-1255"),
        1256 => Some("windows-1256"),
        1257 => Some("windows-1257"),
        1258 => Some("windows-1258"),
        _ => None,
    }
}

fn non_empty(value: String) -> Option<String> {
    let value = value.trim().to_string();
    (!value.is_empty()).then_some(value)
}

pub fn safe_module_file_name(index: usize, module: &VbaModule) -> PathBuf {
    let mut name = module
        .name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.') {
                ch
            } else {
                '_'
            }
        })
        .collect::<String>();
    if name.is_empty() || name == "." || name == ".." {
        name = format!("module_{index}");
    }
    PathBuf::from(format!("{name}.{}", module.kind.extension()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    mod orphan_cache;

    #[test]
    fn decompresses_raw_vba_chunk() {
        let compressed = [VBA_COMPRESSION_SIGNATURE, 0x02, 0x30, b'a', b'b', b'c'];
        assert_eq!(decompress_vba_stream(&compressed).unwrap(), b"abc");
    }

    #[test]
    fn decompresses_compressed_vba_chunk_with_copy_token() {
        let compressed = [
            VBA_COMPRESSION_SIGNATURE,
            0x05,
            0xB0,
            0x08,
            b'a',
            b'b',
            b'c',
            0x03,
            0x20,
        ];
        assert_eq!(decompress_vba_stream(&compressed).unwrap(), b"abcabcabc");
    }

    #[test]
    fn recovers_orphaned_vba_source_from_attribute_literal() {
        let source = b"Attribute VB_Name = \"ThisDocument\"\r\nSub Document_Open()\r\nEnd Sub\r\n";
        let mut stream = b"prefix".to_vec();
        let offset = stream.len();
        stream.extend(literal_compressed_vba_container(source));
        let recovered = recover_orphaned_vba_source(&stream).expect("orphan source");

        assert_eq!(recovered.0, offset);
        assert_eq!(recovered.1, source);
    }

    #[test]
    fn recovers_project_listed_compiled_only_pcode_module() {
        let dir = minimal_vba_dir_stream();
        let project = b"Document=ThisWorkbook/&H00000000\r\nDocument=Sheet1/&H00000000\r\n";
        let mut vba_project = vec![0; 8];
        vba_project[0..2].copy_from_slice(&0x61ccu16.to_le_bytes());
        vba_project[2..4].copy_from_slice(&0x00b5u16.to_le_bytes());
        let pcode_stream = minimal_pcode_stream();

        let mut compound = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
        compound.create_storage("/VBA").unwrap();
        compound
            .create_stream("/VBA/dir")
            .unwrap()
            .write_all(&literal_compressed_vba_container(&dir))
            .unwrap();
        compound
            .create_stream("/VBA/Sheet1")
            .unwrap()
            .write_all(&[])
            .unwrap();
        compound
            .create_stream("/VBA/ThisWorkbook")
            .unwrap()
            .write_all(&pcode_stream)
            .unwrap();
        compound
            .create_stream("/VBA/_VBA_PROJECT")
            .unwrap()
            .write_all(&vba_project)
            .unwrap();
        compound
            .create_stream("/PROJECT")
            .unwrap()
            .write_all(project)
            .unwrap();
        let raw = compound.into_inner().into_inner();

        let projects = extract_vba_projects_bytes("vbaProject.bin", &raw).unwrap();
        let project = projects.first().expect("project");
        let recovered = project
            .modules
            .iter()
            .find(|module| module.name == "ThisWorkbook")
            .expect("recovered ThisWorkbook module");
        let pcode = recovered.pcode.as_ref().expect("recovered p-code");

        assert_eq!(recovered.source, "");
        assert_eq!(recovered.source_offset, pcode_stream.len());
        assert_eq!(pcode.line_count, Some(1));
        assert!(project.warnings.iter().any(|warning| {
            warning.contains("ThisWorkbook")
                && warning.contains("recovered from PROJECT entry without dir MODULEOFFSET")
        }));
    }

    #[test]
    fn recovers_project_listed_pcode_module_with_orphan_source() {
        let dir = minimal_vba_dir_stream();
        let project = b"Document=ThisWorkbook/&H00000000\r\nDocument=Sheet1/&H00000000\r\n";
        let mut vba_project = vec![0; 8];
        vba_project[0..2].copy_from_slice(&0x61ccu16.to_le_bytes());
        vba_project[2..4].copy_from_slice(&0x00b5u16.to_le_bytes());
        let source = b"Attribute VB_Name = \"ThisWorkbook\"\r\nSub Workbook_Open()\r\nEnd Sub\r\n";
        let mut pcode_stream = minimal_pcode_stream();
        let source_offset = pcode_stream.len();
        pcode_stream.extend(literal_compressed_vba_container(source));

        let mut compound = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
        compound.create_storage("/VBA").unwrap();
        compound
            .create_stream("/VBA/dir")
            .unwrap()
            .write_all(&literal_compressed_vba_container(&dir))
            .unwrap();
        compound
            .create_stream("/VBA/Sheet1")
            .unwrap()
            .write_all(&[])
            .unwrap();
        compound
            .create_stream("/VBA/ThisWorkbook")
            .unwrap()
            .write_all(&pcode_stream)
            .unwrap();
        compound
            .create_stream("/VBA/_VBA_PROJECT")
            .unwrap()
            .write_all(&vba_project)
            .unwrap();
        compound
            .create_stream("/PROJECT")
            .unwrap()
            .write_all(project)
            .unwrap();
        let raw = compound.into_inner().into_inner();

        let projects = extract_vba_projects_bytes("vbaProject.bin", &raw).unwrap();
        let project = projects.first().expect("project");
        let recovered = project
            .modules
            .iter()
            .find(|module| module.name == "ThisWorkbook")
            .expect("recovered ThisWorkbook module");
        let pcode = recovered.pcode.as_ref().expect("recovered p-code");

        assert_eq!(recovered.source_bytes, source);
        assert!(recovered.source.contains("Sub Workbook_Open()"));
        assert_eq!(recovered.source_offset, source_offset);
        assert_eq!(pcode.compiled_size, source_offset);
        assert!(project.warnings.iter().any(|warning| {
            warning.contains("ThisWorkbook") && warning.contains("using orphan compressed source")
        }));
    }

    #[test]
    fn rejects_invalid_vba_compression_chunks() {
        let invalid_signature = [VBA_COMPRESSION_SIGNATURE, 0x02, 0x10, b'a', b'b', b'c'];
        assert!(decompress_vba_stream(&invalid_signature).is_err());

        let truncated_header = [VBA_COMPRESSION_SIGNATURE, 0x02];
        assert!(decompress_vba_stream(&truncated_header).is_err());

        let copy_before_chunk = [VBA_COMPRESSION_SIGNATURE, 0x02, 0xB0, 0x01, 0x00, 0x00];
        assert!(decompress_vba_stream(&copy_before_chunk).is_err());
    }

    fn literal_compressed_vba_container(source: &[u8]) -> Vec<u8> {
        assert!(source.len() <= 4095);
        let mut container = Vec::new();
        container.push(VBA_COMPRESSION_SIGNATURE);
        let chunk_size = 2 + source.len().div_ceil(8) + source.len();
        let header = 0xB000u16 | ((chunk_size - 3) as u16);
        container.extend_from_slice(&header.to_le_bytes());
        for chunk in source.chunks(8) {
            container.push(0);
            container.extend_from_slice(chunk);
        }
        container
    }

    fn minimal_vba_dir_stream() -> Vec<u8> {
        minimal_vba_dir_at(0)
    }

    fn minimal_vba_dir_at(offset: u32) -> Vec<u8> {
        let mut dir = Vec::new();
        push_record(&mut dir, PROJECT_SYSKIND, &3u32.to_le_bytes());
        push_record(&mut dir, PROJECT_CODEPAGE, &1252u16.to_le_bytes());
        push_record(&mut dir, MODULE_NAME, b"Sheet1");
        push_record(&mut dir, MODULE_STREAM_NAME, b"Sheet1");
        push_record(&mut dir, MODULE_OFFSET, &offset.to_le_bytes());
        push_record(&mut dir, MODULE_TYPE_DOCUMENT, &[]);
        push_record(&mut dir, MODULE_TERMINATOR, &[]);
        dir
    }

    #[test]
    fn excel97_requires_a_unique_nonempty_line_table_inside_the_compiled_prefix() {
        let mut stream = minimal_pcode_stream();
        stream[..4].copy_from_slice(&[1, 0x16, 1, 0]);
        stream[0x19..0x1d].fill(0xff);
        let at = 0x6c;
        stream[at + 2] = 1;
        let header = [0xcc, 0x61, 0x5e, 0, 0, 0, 0];
        let inspect = |b: &[u8], boundary| {
            inspect_pcode_module(b, boundary, Ok(&header), false, Some(1252))
                .ok()
                .flatten()
        };
        let result = inspect(&stream, stream.len()).unwrap();
        assert_eq!(result.vba_version, Some(5));
        assert_eq!(result.line_table_offset, Some(at));
        assert_eq!(result.lines[0].offset, Some(stream.len() - 2));
        assert!(inspect(&stream, at - 1).is_none());
        assert!(inspect(&stream, stream.len() - 1).is_none());
        let mut ambiguous = stream.clone();
        ambiguous.extend_from_slice(&stream[at..]);
        assert!(inspect(&ambiguous, ambiguous.len()).is_none());
        let mut repeated = stream.clone();
        let row = &stream[at + 6..at + 18];
        repeated.splice(at + 18..at + 18, row.iter().copied());
        repeated[at + 4..at + 6].copy_from_slice(&2u16.to_le_bytes());
        assert!(inspect(&repeated, repeated.len()).is_none());
        stream[at + 6 + 4..at + 6 + 6].fill(0);
        assert!(inspect(&stream, stream.len()).is_none());
    }

    #[test]
    fn project_identifier_header_requires_complete_records() {
        let mut header = vec![0; 0xa4];
        header[..4].copy_from_slice(&[0xcc, 0x61, 0x97, 0]);
        let read = |p: &[u8]| parse_pcode_project_identifiers(p, Some(1252), false, 0x97);
        assert_eq!(read(&header[..7]), None);
        for (base, expected) in [
            (0x100u16, Some(0x100)),
            (0x104, Some(0x104)),
            (0x107, Some(0x107)),
            (0x109, None),
        ] {
            let mut project = header.clone();
            for word in [base, 1, base - 1] {
                project.extend(word.to_le_bytes());
            }
            project.extend([0; 4]);
            project.extend([4, 0, b'N', b'a', b'm', b'e', 0, 0, 0, 0]);
            assert_eq!(read(&project), Some((expected, vec!["Name".to_string()])));
            assert_eq!(read(&project[..project.len() - 1]), None);
        }
    }

    #[test]
    fn corroborated_spaced_name_does_not_replace_the_previous_module() {
        let mut dir = minimal_vba_dir_stream();
        let spaced = "Second Sheet";
        push_record(&mut dir, MODULE_NAME, spaced.as_bytes());
        let wide: Vec<_> = spaced.encode_utf16().flat_map(u16::to_le_bytes).collect();
        push_record(&mut dir, MODULE_NAME_UNICODE, &wide);
        push_record(&mut dir, MODULE_STREAM_NAME, spaced.as_bytes());
        push_record(&mut dir, MODULE_OFFSET, &2u32.to_le_bytes());
        push_record(&mut dir, MODULE_TERMINATOR, &[]);
        let (modules, _, _) = parse_dir_stream(&dir);
        assert_eq!(modules.len(), 2);
        assert_eq!(modules[0].stream_name.as_deref(), Some("Sheet1"));
        assert_eq!(modules[0].offset, Some(0));
        assert_eq!(modules[1].stream_name.as_deref(), Some(spaced));
        assert_eq!(modules[1].offset, Some(2));
        let pos = dir.windows(wide.len()).position(|w| w == wide).unwrap();
        dir[pos] = b'X';
        let (modules, _, _) = parse_dir_stream(&dir);
        assert_eq!(modules.len(), 1);
        assert_eq!(modules[0].stream_name.as_deref(), Some("Sheet1"));
    }

    #[test]
    fn excel97_stream_records_corroborate_a_spaced_module_name() {
        let name = "Example Module";
        for (stream, wide, expected) in [
            (name, Some(name), true),
            ("Another Module", Some(name), false),
            (name, Some("Another Module"), false),
            (name, None, false),
        ] {
            let mut dir = minimal_vba_dir_stream();
            push_record(&mut dir, MODULE_NAME, name.as_bytes());
            push_record(&mut dir, MODULE_STREAM_NAME, stream.as_bytes());
            if let Some(wide) = wide {
                let bytes: Vec<_> = wide.encode_utf16().flat_map(u16::to_le_bytes).collect();
                push_record(&mut dir, MODULE_STREAM_NAME_UNICODE, &bytes);
            }
            push_record(&mut dir, MODULE_OFFSET, &24u32.to_le_bytes());
            push_record(&mut dir, MODULE_TYPE_PROCEDURAL, &[]);
            push_record(&mut dir, MODULE_TERMINATOR, &[]);
            let (modules, _, _) = parse_dir_stream(&dir);
            assert_eq!(modules.len(), if expected { 2 } else { 1 });
            assert_eq!(modules[0].offset, Some(0));
            if expected {
                assert_eq!(modules[1].stream_name.as_deref(), Some(name));
                assert_eq!(modules[1].offset, Some(24));
            }
        }
    }

    #[test]
    fn lossy_ansi_module_name_requires_matching_unicode_stream_name() {
        let mut dir = minimal_vba_dir_stream();
        let wide: Vec<_> = "\u{0648}\u{0631}\u{0642}\u{0629}1"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        push_record(&mut dir, MODULE_NAME, b"????1");
        push_record(&mut dir, MODULE_NAME_UNICODE, &wide);
        push_record(&mut dir, MODULE_STREAM_NAME, b"????1");
        let wide_stream = dir.len() + 6;
        push_record(&mut dir, MODULE_STREAM_NAME_UNICODE, &wide);
        push_record(&mut dir, MODULE_OFFSET, &16u32.to_le_bytes());
        push_record(&mut dir, MODULE_TERMINATOR, &[]);
        let (modules, _, _) = parse_dir_stream(&dir);
        assert_eq!(modules.len(), 2);
        assert_eq!(modules[0].offset, Some(0));
        assert_eq!(modules[1].stream_name, Some(decode_utf16le(&wide)));
        assert_eq!(modules[1].offset, Some(16));
        dir[wide_stream] ^= 1;
        assert_eq!(parse_dir_stream(&dir).0.len(), 1);
    }

    fn minimal_pcode_stream() -> Vec<u8> {
        let line_table_base = 0x30usize;
        let line_table_offset = line_table_base + 0x3c;
        let line_entries_offset = line_table_offset + 6;
        let pcode_start = line_entries_offset + 12 + 10;
        let mut stream = vec![0; pcode_start + 2];
        stream[0x0011..0x0015].copy_from_slice(&0u32.to_le_bytes());
        stream[0x0019..0x001d].copy_from_slice(&(line_table_base as u32).to_le_bytes());
        stream[line_table_offset..line_table_offset + 2].copy_from_slice(&0xcafeu16.to_le_bytes());
        stream[line_table_offset + 4..line_table_offset + 6].copy_from_slice(&1u16.to_le_bytes());
        stream[line_entries_offset..line_entries_offset + 4].copy_from_slice(&0u32.to_le_bytes());
        stream[line_entries_offset + 4..line_entries_offset + 6]
            .copy_from_slice(&2u16.to_le_bytes());
        stream[line_entries_offset + 8..line_entries_offset + 12]
            .copy_from_slice(&0u32.to_le_bytes());
        stream[pcode_start..pcode_start + 2].copy_from_slice(&0xffffu16.to_le_bytes());
        stream
    }

    #[test]
    fn a_source_only_module_and_an_unversioned_cache_remain_distinct() {
        let header = [0xcc, 0x61, 0xff, 0xff, 0, 1, 0];
        let stream = minimal_pcode_stream();
        assert!(
            inspect_pcode_module(b"source", 0, Err(NO_PROJECT_STREAM), false, None)
                .unwrap()
                .is_none()
        );
        let cache = inspect_pcode_module(&stream, stream.len(), Ok(&header), false, None)
            .unwrap()
            .unwrap();
        assert_eq!(cache.vba_version, None);
        assert_eq!(cache.version, Some(0xffff));
        assert_eq!(cache.line_count, Some(1));
        assert!(cache.identifiers.is_empty());
        assert_eq!(cache.compiled_bytes, stream);
        assert!(
            inspect_pcode_module(&stream, stream.len(), Ok(&[0, 0, 0x97, 0]), false, None).is_err()
        );
        assert!(read_u32(&stream, usize::MAX, Endian::Little).is_none());
    }

    #[test]
    fn orphaned_vba_source_is_evidence_even_without_a_reachable_storage() {
        let mut compound = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
        compound.create_storage("/VBA").unwrap();
        let text = b"Attribute VB_Name = \"Sheet1\"\r\nSub Example()\r\nEnd Sub\r\n";
        compound
            .create_stream("/VBA/dir")
            .unwrap()
            .write_all(&literal_compressed_vba_container(&minimal_vba_dir_stream()))
            .unwrap();
        compound
            .create_stream("/VBA/Sheet1")
            .unwrap()
            .write_all(&literal_compressed_vba_container(text))
            .unwrap();
        let mut raw = compound.into_inner().into_inner();
        let dir = (read_u32_le(&raw, 48).unwrap() as usize + 1) << read_u16_le(&raw, 30).unwrap();
        // [MS-CFB] 2.6.1: NOSTREAM removes the root directory's child link.
        raw[dir + 76..dir + 80].copy_from_slice(&u32::MAX.to_le_bytes());
        let projects = extract_vba_projects_bytes("example.doc", &raw).unwrap();
        let project = &projects[0];
        assert_eq!(project.modules[0].source_bytes, text);
        assert!(
            project
                .warnings
                .iter()
                .any(|w| w.contains("did not establish a reachable VBA project"))
        );
    }

    #[test]
    fn module_file_names_are_sanitized() {
        let module = VbaModule {
            name: "This:Document".to_string(),
            stream_name: "ThisDocument".to_string(),
            doc_string: None,
            kind: VbaModuleKind::DocumentOrClass,
            stream_size: 0,
            stream_sha256: sha256_hex(&[]),
            source_offset: 0,
            source: String::new(),
            source_bytes: Vec::new(),
            pcode: None,
            warnings: Vec::new(),
        };
        assert_eq!(
            safe_module_file_name(1, &module),
            PathBuf::from("This_Document.cls")
        );
    }

    #[test]
    fn parses_module_doc_string_records() {
        let mut block = Vec::new();
        push_record(&mut block, MODULE_NAME, b"Module1");
        push_record(&mut block, MODULE_STREAM_NAME, b"Module1");
        push_record(&mut block, MODULE_DOC_STRING, b"plain doc");
        push_record(
            &mut block,
            MODULE_DOC_STRING_UNICODE,
            &utf16le("unicode doc"),
        );
        push_record(&mut block, MODULE_OFFSET, &0u32.to_le_bytes());
        push_record(&mut block, MODULE_TYPE_PROCEDURAL, &[]);

        let module = parse_module_block(&block, Some(1252)).expect("module should parse");
        assert_eq!(module.name.as_deref(), Some("Module1"));
        assert_eq!(module.stream_name.as_deref(), Some("Module1"));
        assert_eq!(module.doc_string.as_deref(), Some("unicode doc"));
        assert_eq!(module.offset, Some(0));
        assert_eq!(module.kind, VbaModuleKind::Procedural);
    }

    #[test]
    fn derives_project_stream_path_from_dir_stream_path() {
        assert_eq!(project_stream_path("/VBA/dir").as_deref(), Some("/PROJECT"));
        assert_eq!(
            project_stream_path("/_VBA_PROJECT_CUR/VBA/dir").as_deref(),
            Some("/_VBA_PROJECT_CUR/PROJECT")
        );
    }

    #[test]
    fn parses_project_reference_lines() {
        let references = parse_project_references(
            "ID=\"{00000000-0000-0000-0000-000000000000}\"\r\n\
             Reference=*\\G{00020430-0000-0000-C000-000000000046}#2.0#0#stdole2.tlb#OLE Automation\r\n\
             Object={00020813-0000-0000-C000-000000000046}#1.9#0; EXCEL.EXE\r\n\
             Module=Module1\r\n",
        );
        assert_eq!(references.len(), 2);
        assert!(references[0].starts_with("Reference="));
        assert!(references[1].starts_with("Object="));
    }

    #[test]
    fn parses_project_reference_details() {
        let references = parse_project_reference_details(
            "Reference=*\\G{00020430-0000-0000-C000-000000000046}#2.0#0#stdole2.tlb#OLE Automation\r\n\
             Object={00020813-0000-0000-C000-000000000046}#1.9#0; EXCEL.EXE\r\n",
        );
        assert_eq!(references.len(), 2);
        assert_eq!(references[0].kind, VbaProjectReferenceKind::Reference);
        assert_eq!(
            references[0].guid.as_deref(),
            Some("00020430-0000-0000-C000-000000000046")
        );
        assert_eq!(references[0].version.as_deref(), Some("2.0"));
        assert_eq!(references[0].lcid.as_deref(), Some("0"));
        assert_eq!(references[0].cookie, None);
        assert_eq!(references[0].path.as_deref(), Some("stdole2.tlb"));
        assert_eq!(references[0].description.as_deref(), Some("OLE Automation"));
        assert_eq!(references[1].kind, VbaProjectReferenceKind::Object);
        assert_eq!(references[1].version.as_deref(), Some("1.9"));
        assert_eq!(references[1].cookie.as_deref(), Some("0"));
        assert_eq!(references[1].description.as_deref(), Some("EXCEL.EXE"));
    }

    #[test]
    fn preserves_unknown_top_level_project_records() {
        let records = parse_project_unknown_records(
            "Name=\"VBAProject\"\r\n\
             CustomThing=abc\r\n\
             Document=Sheet1/&H00000000\r\n\
             FutureRecord=\"quoted\"\r\n\
             [Workspace]\r\n\
             Sheet1=0, 0, 0, 0, C\r\n\
             AfterSection=ignored\r\n",
        );
        assert_eq!(
            records,
            vec![
                VbaProjectUnknownRecord {
                    key: "CustomThing".to_string(),
                    value: "abc".to_string(),
                },
                VbaProjectUnknownRecord {
                    key: "FutureRecord".to_string(),
                    value: "\"quoted\"".to_string(),
                },
            ]
        );
    }

    #[test]
    fn parses_project_component_entries() {
        let entries = parse_project_entries(
            "Document=ThisWorkbook/&H00000000\r\n\
             Module=Module1\r\n\
             Class=Class1\r\n\
             BaseClass=UserForm1\r\n\
             Package=DesignerPackage\r\n",
        );
        assert_eq!(entries.len(), 5);
        assert_eq!(entries[0].kind, VbaProjectEntryKind::Document);
        assert_eq!(entries[0].name, "ThisWorkbook");
        assert_eq!(entries[0].raw_value, "ThisWorkbook/&H00000000");
        assert_eq!(entries[1].kind, VbaProjectEntryKind::Module);
        assert_eq!(entries[1].name, "Module1");
        assert_eq!(entries[4].kind, VbaProjectEntryKind::Package);
    }

    #[test]
    fn extracts_conservative_form_control_names_and_text_values() {
        let names =
            extract_form_control_record_names(b"\0\0Frame1\0\0payload\0\0Label3\0\0Tahoma\0");
        assert_eq!(names, ["Frame1", "Label3"]);

        let form_text = [
            "Tahoma\0heyhey\0",
            "power",
            "shell -enc SQBFAFgA\0new:72C24DD5-D70A-438B-8A42-98424B88AFB8\0",
        ]
        .concat();
        let values = extract_form_text_strings(form_text.as_bytes());
        let ps_command = ["power", "shell -enc SQBFAFgA"].concat();
        assert_eq!(
            values,
            [
                "heyhey",
                ps_command.as_str(),
                "new:72C24DD5-D70A-438B-8A42-98424B88AFB8"
            ]
        );
    }

    #[test]
    fn recognizes_nested_form_storage_paths() {
        assert!(is_form_storage_under_project_parent("", "/UserFormTEST1"));
        assert!(is_form_storage_under_project_parent(
            "",
            "/UserFormTEST1/i12/i14"
        ));
        assert!(!is_form_storage_under_project_parent("", "/VBA/NewMacros"));
        assert!(is_form_storage_under_project_parent(
            "/Macros",
            "/Macros/UserForm1/i08"
        ));
        assert!(!is_form_storage_under_project_parent(
            "/Macros",
            "/Macros/VBA/Module1"
        ));
    }

    #[test]
    fn parses_project_properties() {
        let properties = parse_project_properties(
            "ID=\"{00000000-0000-0000-0000-000000000000}\"\r\n\
             Name=\"VBAProject\"\r\n\
             Description=\"On\"\r\n\
             HelpFile=\"\"\r\n\
             HelpContextID=\"0\"\r\n\
             VersionCompatible32=\"393222000\"\r\n",
        );
        assert_eq!(
            properties.id.as_deref(),
            Some("{00000000-0000-0000-0000-000000000000}")
        );
        assert_eq!(properties.name.as_deref(), Some("VBAProject"));
        assert_eq!(properties.description.as_deref(), Some("On"));
        assert_eq!(properties.help_file.as_deref(), Some(""));
        assert_eq!(properties.help_context_id.as_deref(), Some("0"));
        assert_eq!(
            properties.version_compatible32.as_deref(),
            Some("393222000")
        );
    }

    #[test]
    fn parses_project_workspace_section() {
        let workspace = parse_project_workspace(
            "[Host Extender Info]\r\n\
             &H00000001={3832D640-CF90-11CF-8E43-00A0C911005A};VBE;&H00000000\r\n\
             [Workspace]\r\n\
             ThisWorkbook=0, 0, 0, 0, C\r\n\
             Sheet1=26, 26, 806, 453, Z\r\n\
             [Other]\r\n\
             Ignored=1\r\n",
        );
        assert_eq!(workspace.len(), 2);
        assert_eq!(workspace[0].name, "ThisWorkbook");
        assert_eq!(workspace[0].raw_value, "0, 0, 0, 0, C");
        assert_eq!(workspace[1].name, "Sheet1");
    }

    #[test]
    fn parses_project_host_extender_section() {
        let extenders = parse_project_host_extenders(
            "[Host Extender Info]\r\n\
             &H00000001={3832D640-CF90-11CF-8E43-00A0C911005A};VBE;&H00000000\r\n\
             [Workspace]\r\n\
             ThisWorkbook=0, 0, 0, 0, C\r\n",
        );
        assert_eq!(extenders.len(), 1);
        assert_eq!(extenders[0].id, "&H00000001");
        assert_eq!(
            extenders[0].guid.as_deref(),
            Some("3832D640-CF90-11CF-8E43-00A0C911005A")
        );
        assert_eq!(extenders[0].name.as_deref(), Some("VBE"));
        assert_eq!(
            extenders[0].raw_value,
            "{3832D640-CF90-11CF-8E43-00A0C911005A};VBE;&H00000000"
        );
    }

    #[test]
    fn parses_project_protection_record_lengths() {
        let protection = parse_project_protection(
            "CMG=\"BAB81685F389\"\r\n\
             DPB=\"9B9937A405C105C1\"\r\n\
             GC=\"7C7ED0CB\"\r\n",
        )
        .expect("protection should be detected");
        assert_eq!(
            protection,
            VbaProjectProtection {
                cmg_len: 12,
                dpb_len: 16,
                gc_len: 8,
            }
        );
    }

    #[test]
    fn project_metadata_combines_references_and_protection() {
        let metadata = parse_project_metadata(
            "Name=\"VBAProject\"\r\n\
             Document=Sheet1/&H00000000\r\n\
             CustomThing=abc\r\n\
             Reference=*\\G{00020430-0000-0000-C000-000000000046}#2.0#0#stdole2.tlb#OLE Automation\r\n\
             CMG=\"ABCD\"\r\n\
             DPB=\"012345\"\r\n\
             [Host Extender Info]\r\n\
             &H00000001={3832D640-CF90-11CF-8E43-00A0C911005A};VBE;&H00000000\r\n\
             [Workspace]\r\n\
             Sheet1=0, 0, 0, 0, C\r\n",
        );
        assert_eq!(metadata.properties.name.as_deref(), Some("VBAProject"));
        assert_eq!(metadata.entries.len(), 1);
        assert_eq!(metadata.host_extenders.len(), 1);
        assert_eq!(metadata.workspace.len(), 1);
        assert_eq!(metadata.references.len(), 1);
        assert_eq!(metadata.reference_details.len(), 1);
        assert_eq!(metadata.unknown_records.len(), 1);
        assert_eq!(
            metadata.protection,
            Some(VbaProjectProtection {
                cmg_len: 4,
                dpb_len: 6,
                gc_len: 0,
            })
        );
    }

    fn push_record(buffer: &mut Vec<u8>, record_id: u16, value: &[u8]) {
        buffer.extend_from_slice(&record_id.to_le_bytes());
        buffer.extend_from_slice(&(value.len() as u32).to_le_bytes());
        buffer.extend_from_slice(value);
    }

    fn utf16le(text: &str) -> Vec<u8> {
        text.encode_utf16()
            .flat_map(|unit| unit.to_le_bytes())
            .collect()
    }
}
