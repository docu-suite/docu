//! Compound File Binary (CFB/OLE2) structural helpers.
//!
//! CFB directory entries contain stream/storage metadata and a storage CLSID;
//! Equation Editor objects commonly expose their class through the root storage
//! CLSID, which is why this module reports `root_clsid` even when a tolerant
//! directory walk is needed.
//!
//! References:
//! - [MS-CFB]: Compound File Binary File Format
//!   <https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-cfb/>
//! - [MS-CFB] Compound File Directory Entry
//!   <https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-cfb/>

use crate::oxmsg::{analyze_outlook_file_attachment, analyze_outlook_message};

mod directory_record;
mod layout;

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};

use directory_record::DirectoryRecord;
pub use layout::{CfbDirectorySlot, CfbLayout, inspect_layout, read_named_stream};
use serde::Serialize;
use sha2::{Digest, Sha256};
use zip::ZipArchive;

use crate::clsid::lookup_clsid;
use crate::ole::{OleNativePackage, parse_ole_native_package, parse_ole_native_package_tolerant};
use crate::ooxml::{
    ZIP_END_OF_CENTRAL_DIRECTORY_BYTES, ZIP_END_OF_CENTRAL_DIRECTORY_SIGNATURE,
    ZIP_LOCAL_FILE_HEADER_SIGNATURE, ZIP_RECORD_PREFIX,
};
use crate::oxmsg::{OutlookAttachmentObject, OutlookMessageObject};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CfbAnalysis {
    pub minor_version: Option<u16>,
    pub major_version: Option<u16>,
    pub byte_order: Option<u16>,
    pub sector_shift: Option<u16>,
    pub sector_size: Option<usize>,
    pub mini_sector_shift: Option<u16>,
    pub mini_sector_size: Option<usize>,
    pub fat_sector_count: Option<usize>,
    pub first_directory_sector: Option<u32>,
    pub root_clsid: Option<String>,
    pub stream_count: usize,
    pub storage_count: usize,
    pub warnings: Vec<String>,
    pub entries: Vec<CfbEntry>,
    pub package: Option<OleNativePackage>,
    pub embedded_package: Option<CfbEmbeddedPackage>,
    pub ole_objects: Vec<CfbOleObject>,
    pub outlook_attachment: Option<OutlookAttachmentObject>,
    pub outlook_message: Option<OutlookMessageObject>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CfbEntry {
    pub path: String,
    pub kind: CfbEntryKind,
    pub size: Option<u64>,
    pub sha256: Option<String>,
    pub embedded_documents: Vec<CfbEmbeddedDocument>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CfbEntryKind {
    Storage,
    Stream,
    RootStorage,
    Entry,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CfbEmbeddedPackage {
    pub stream: String,
    pub data: Vec<u8>,
    pub sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CfbEmbeddedDocument {
    pub offset: usize,
    pub data: Vec<u8>,
    pub sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CfbOleObject {
    pub storage: String,
    pub clsid: Option<String>,
    pub native_streams: Vec<CfbOleNativeStream>,
    pub presentation_streams: Vec<CfbOlePresentationStream>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CfbOleNativeStream {
    pub stream: String,
    pub size: usize,
    pub sha256: String,
    pub package: Option<OleNativePackage>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CfbOlePresentationStream {
    pub stream: String,
    pub size: usize,
    pub sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CfbRecoveredStream {
    pub path: String,
    pub data: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CfbHeader {
    pub minor_version: u16,
    pub major_version: u16,
    pub byte_order: u16,
    pub sector_shift: u16,
    pub sector_size: usize,
    pub mini_sector_shift: u16,
    pub mini_sector_size: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CfbAnalysisOptions {
    pub strict: bool,
}

const MAX_CFB_STORED_STREAM_BYTES: usize = 64 * 1024 * 1024;

pub fn analyze_cfb(raw: &[u8]) -> Option<CfbAnalysis> {
    analyze_cfb_with_options(raw, CfbAnalysisOptions::default())
        .ok()
        .flatten()
}

pub fn analyze_cfb_with_options(
    raw: &[u8],
    _options: CfbAnalysisOptions,
) -> Result<Option<CfbAnalysis>, String> {
    if !looks_like_cfb(raw) {
        return Ok(None);
    }
    if let Some(error) = strict_cfb_preflight_error(raw) {
        return Ok(analyze_cfb_tolerant(raw, error, false));
    }
    match analyze_cfb_strict(raw) {
        Ok(structure) => Ok(Some(structure)),
        Err(error) => Ok(analyze_cfb_tolerant(raw, error.to_string(), true)),
    }
}

/// [MS-CFB] 2.2: signature at the start of a Compound File Header.
pub(crate) const CFB_SIGNATURE: &[u8; 8] = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

pub fn looks_like_cfb(raw: &[u8]) -> bool {
    raw.starts_with(CFB_SIGNATURE)
}

/// Return the offset and remaining bytes at the first CFB signature, without validating the file.
pub fn embedded_cfb_payload(bytes: &[u8]) -> Option<(usize, &[u8])> {
    let offset = find_subslice(bytes, CFB_SIGNATURE)?;
    Some((offset, &bytes[offset..]))
}

pub fn recover_cfb_streams(raw: &[u8]) -> Vec<CfbRecoveredStream> {
    if strict_cfb_preflight_error(raw).is_some() {
        return Vec::new();
    }
    CfbDirectory::parse(raw)
        .map(|directory| directory.recover_streams(raw))
        .unwrap_or_default()
}

// Directory-sector recovery has names, not storage paths. Only attribute a stream
// when its name occurs once, counting empty and unreadable entries as well.
pub(crate) struct FlatCfbStreams<'a> {
    raw: &'a [u8],
    directory: CfbDirectory,
    names: BTreeMap<String, Option<usize>>,
}

impl<'a> FlatCfbStreams<'a> {
    pub(crate) fn open(raw: &'a [u8]) -> Option<Self> {
        if strict_cfb_preflight_error(raw).is_some() {
            return None;
        }
        let directory = CfbDirectory::parse(raw)?;
        let mut names = BTreeMap::new();
        for (index, entry) in directory.entries.iter().enumerate() {
            if entry.plausible && entry.object_type == 2 {
                names
                    .entry(entry.name.to_ascii_lowercase())
                    .and_modify(|slot| *slot = None)
                    .or_insert(Some(index));
            }
        }
        Some(Self {
            raw,
            directory,
            names,
        })
    }

    pub(crate) fn read(&self, name: &str) -> Result<Option<Vec<u8>>, &'static str> {
        match self.names.get(&name.to_ascii_lowercase()) {
            None => Ok(None),
            Some(None) => Err("multiple directory entries have this name"),
            Some(Some(i)) => self
                .directory
                .read_stream(self.raw, &self.directory.entries[*i])
                .map(Some)
                .ok_or("stream data could not be read"),
        }
    }
}

fn analyze_cfb_strict(raw: &[u8]) -> std::io::Result<CfbAnalysis> {
    let header = cfb_header(raw);
    let mut compound = cfb::CompoundFile::open(Cursor::new(raw))?;
    let mut entries = Vec::new();
    let mut stream_count = 0usize;
    let mut storage_count = 0usize;
    let mut package_streams = Vec::new();
    let mut embedded_packages = Vec::new();
    let mut stream_data = Vec::new();
    let mut storage_clsids = Vec::new();
    let mut warnings = Vec::new();
    let stream_read_limit = cfb_stream_read_limit(raw.len());
    let paths: Vec<_> = compound
        .walk()
        .map(|entry| {
            (
                entry.path().to_string_lossy().replace('\\', "/"),
                entry.len(),
                entry.is_storage(),
                entry.is_stream(),
            )
        })
        .collect();
    for (path, size, is_storage, is_stream) in paths {
        let kind = if is_storage {
            storage_count += 1;
            if let Ok(entry) = compound.entry(&path) {
                let clsid = entry.clsid().hyphenated().to_string().to_ascii_uppercase();
                if clsid != "00000000-0000-0000-0000-000000000000" {
                    storage_clsids.push((path.clone(), clsid));
                }
            }
            CfbEntryKind::Storage
        } else if is_stream {
            stream_count += 1;
            CfbEntryKind::Stream
        } else {
            CfbEntryKind::Entry
        };
        let stream_bytes = if is_stream {
            let mut stream = compound.open_stream(&path)?;
            let mut bytes = Vec::new();
            if read_to_end_with_limit(&mut stream, stream_read_limit, &mut bytes)? {
                warnings.push(format!(
                    "skipped CFB stream {path}: stream data exceeds bounded read limit of {stream_read_limit} bytes"
                ));
                None
            } else {
                Some(bytes)
            }
        } else {
            None
        };
        if is_ole10_native_stream(&path) {
            if let Some(bytes) = &stream_bytes {
                package_streams.push((path.clone(), bytes.clone()));
            }
        }
        if let Some(bytes) = &stream_bytes {
            stream_data.push((path.clone(), bytes.clone()));
        }
        if is_embedded_package_stream(&path) {
            if let Some(bytes) = &stream_bytes
                && looks_like_embedded_document(bytes)
            {
                embedded_packages.push(CfbEmbeddedPackage {
                    stream: path.clone(),
                    data: bytes.clone(),
                    sha256: sha256_hex(bytes),
                });
            }
        }
        let embedded_documents = if is_stream && !is_embedded_package_stream(&path) {
            stream_bytes
                .as_deref()
                .map(embedded_opc_packages)
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        entries.push(CfbEntry {
            path,
            kind,
            size: is_stream.then_some(size),
            sha256: stream_bytes.as_ref().map(|bytes| sha256_hex(bytes)),
            embedded_documents,
        });
    }

    let package = package_streams
        .into_iter()
        .find_map(|(stream, bytes)| parse_ole_native_package(&bytes, Some(stream), false));
    let root_clsid = root_storage_clsid(raw);
    let ole_objects = collect_ole_objects(
        &stream_data
            .iter()
            .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
            .collect::<Vec<_>>(),
        &storage_clsids
            .iter()
            .map(|(path, clsid)| (path.as_str(), clsid.as_str()))
            .collect::<Vec<_>>(),
    );
    let outlook_attachment = analyze_outlook_file_attachment(
        root_clsid.as_deref(),
        stream_data
            .iter()
            .map(|(path, bytes)| (path.as_str(), bytes.as_slice())),
    );
    let outlook_message = analyze_outlook_message(
        root_clsid.as_deref(),
        stream_data
            .iter()
            .map(|(path, bytes)| (path.as_str(), bytes.as_slice())),
    );

    Ok(CfbAnalysis {
        minor_version: header.map(|header| header.minor_version),
        major_version: header.map(|header| header.major_version),
        byte_order: header.map(|header| header.byte_order),
        sector_shift: header.map(|header| header.sector_shift),
        sector_size: header.map(|header| header.sector_size),
        mini_sector_shift: header.map(|header| header.mini_sector_shift),
        mini_sector_size: header.map(|header| header.mini_sector_size),
        fat_sector_count: read_u32_le(raw, 44).map(|value| value as usize),
        first_directory_sector: read_u32_le(raw, 48),
        root_clsid,
        stream_count,
        storage_count,
        warnings,
        entries,
        package,
        embedded_package: embedded_packages.into_iter().next(),
        ole_objects,
        outlook_attachment,
        outlook_message,
    })
}

fn analyze_cfb_tolerant(raw: &[u8], error: String, recover_directory: bool) -> Option<CfbAnalysis> {
    let header = cfb_header(raw);
    let parsed = recover_directory
        .then(|| TolerantCfb::parse(raw))
        .flatten()
        .unwrap_or_else(|| TolerantCfb {
            entries: Vec::new(),
            skipped_entries: 0,
            stream_data: Vec::new(),
            package_streams: Vec::new(),
            embedded_packages: Vec::new(),
            storage_clsids: Vec::new(),
        });
    let mut root_clsid = root_storage_clsid(raw);
    if parsed.entries.is_empty()
        && root_clsid
            .as_deref()
            .is_some_and(|value| lookup_clsid(value).is_none())
    {
        // special case: malformed RTF OLE exploit objects may have enough CFB
        // header bytes to locate a nominal directory sector, but the directory
        // entries are junk. Do not promote an unknown root CLSID from that
        // unrecovered directory as a real COM identity.
        // sha256: fd1fe4df7fc421e6d87ac648632aa1169e966b651faf434016d4de2698c869a1
        // sha256: e5a44febaf818f5acde033abdc531596cd57a536db492cea0d595ff7f43f0199
        // sha256: d43d8846a64ab7a0e7f7c6f81487a3d55c233fadc31f2e43cd9d2cd69d660b8a
        root_clsid = None;
    }
    if parsed.entries.is_empty()
        && parsed.skipped_entries == 0
        && root_clsid.is_none()
        && header.is_none()
    {
        return None;
    }
    let mut stream_count = 0usize;
    let mut storage_count = 0usize;
    for entry in &parsed.entries {
        match entry.kind {
            CfbEntryKind::Stream => stream_count += 1,
            CfbEntryKind::Storage | CfbEntryKind::RootStorage => storage_count += 1,
            _ => {}
        }
    }
    let mut warnings = vec![format!(
        "CFB strict reader rejected input; using tolerant directory recovery: {error}"
    )];
    if parsed.skipped_entries > 0 {
        warnings.push(format!(
            "skipped {} malformed CFB directory {}",
            parsed.skipped_entries,
            if parsed.skipped_entries == 1 {
                "entry"
            } else {
                "entries"
            }
        ));
    }
    let stream_data_refs = parsed
        .stream_data
        .iter()
        .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
        .collect::<Vec<_>>();
    let storage_clsid_refs = parsed
        .storage_clsids
        .iter()
        .map(|(path, clsid)| (path.as_str(), clsid.as_str()))
        .collect::<Vec<_>>();
    let package = parsed.package_streams.iter().find_map(|(stream, bytes)| {
        parse_ole_native_package_tolerant(bytes, Some(stream.clone()), false)
    });
    let ole_objects = collect_ole_objects_tolerant(&stream_data_refs, &storage_clsid_refs);
    let outlook_attachment =
        analyze_outlook_file_attachment(root_clsid.as_deref(), stream_data_refs.iter().copied());
    let outlook_message =
        analyze_outlook_message(root_clsid.as_deref(), stream_data_refs.iter().copied());
    Some(CfbAnalysis {
        minor_version: header.map(|header| header.minor_version),
        major_version: header.map(|header| header.major_version),
        byte_order: header.map(|header| header.byte_order),
        sector_shift: header.map(|header| header.sector_shift),
        sector_size: header.map(|header| header.sector_size),
        mini_sector_shift: header.map(|header| header.mini_sector_shift),
        mini_sector_size: header.map(|header| header.mini_sector_size),
        fat_sector_count: read_u32_le(raw, 44).map(|value| value as usize),
        first_directory_sector: read_u32_le(raw, 48),
        root_clsid,
        stream_count,
        storage_count,
        warnings,
        entries: parsed.entries,
        package,
        embedded_package: parsed.embedded_packages.into_iter().next(),
        ole_objects,
        outlook_attachment,
        outlook_message,
    })
}

#[derive(Clone, Debug)]
struct TolerantCfb {
    entries: Vec<CfbEntry>,
    skipped_entries: usize,
    stream_data: Vec<(String, Vec<u8>)>,
    package_streams: Vec<(String, Vec<u8>)>,
    embedded_packages: Vec<CfbEmbeddedPackage>,
    storage_clsids: Vec<(String, String)>,
}

impl TolerantCfb {
    fn parse(raw: &[u8]) -> Option<Self> {
        let directory = CfbDirectory::parse(raw)?;
        let mut entries = Vec::new();
        let mut skipped_entries = 0usize;
        let mut stream_data = Vec::new();
        let mut package_streams = Vec::new();
        let mut embedded_packages = Vec::new();
        let mut storage_clsids = Vec::new();
        let mut seen_entries = BTreeSet::new();
        for entry in &directory.entries {
            if !entry.plausible {
                skipped_entries += 1;
                continue;
            }
            let kind = match entry.object_type {
                1 => CfbEntryKind::Storage,
                2 => CfbEntryKind::Stream,
                5 => CfbEntryKind::RootStorage,
                _ => CfbEntryKind::Entry,
            };
            let size = if entry.object_type == 2 {
                Some(entry.size)
            } else {
                None
            };
            let path = format!("/{}", entry.name);
            if !seen_entries.insert(TolerantEntryKey::from_entry(&path, entry)) {
                continue;
            }
            let stream_bytes = if entry.object_type == 2 {
                directory
                    .read_stream(raw, entry)
                    .filter(|bytes| !bytes.is_empty())
            } else {
                None
            };
            if matches!(entry.object_type, 1 | 5)
                && let Some(clsid) = entry.clsid.as_deref()
            {
                storage_clsids.push((path.clone(), clsid.to_string()));
            }
            if let Some(bytes) = &stream_bytes {
                if is_ole10_native_stream(&path) {
                    package_streams.push((path.clone(), bytes.clone()));
                }
                if is_embedded_package_stream(&path) && looks_like_embedded_document(bytes) {
                    embedded_packages.push(CfbEmbeddedPackage {
                        stream: path.clone(),
                        data: bytes.clone(),
                        sha256: sha256_hex(bytes),
                    });
                }
                stream_data.push((path.clone(), bytes.clone()));
            }
            let embedded_documents = if entry.object_type == 2 && !is_embedded_package_stream(&path)
            {
                stream_bytes
                    .as_deref()
                    .map(embedded_opc_packages)
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            entries.push(CfbEntry {
                path,
                kind,
                size,
                sha256: stream_bytes.as_ref().map(|bytes| sha256_hex(bytes)),
                embedded_documents,
            });
        }
        (!entries.is_empty() || skipped_entries > 0).then_some(Self {
            entries,
            skipped_entries,
            stream_data,
            package_streams,
            embedded_packages,
            storage_clsids,
        })
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct TolerantEntryKey {
    path: String,
    object_type: u8,
    start_sector: u32,
    size: u64,
}

impl TolerantEntryKey {
    fn from_entry(path: &str, entry: &CfbDirectoryEntry) -> Self {
        Self {
            path: path.to_string(),
            object_type: entry.object_type,
            start_sector: entry.start_sector,
            size: entry.size,
        }
    }
}

#[derive(Clone, Debug)]
struct CfbDirectory {
    sector_size: usize,
    mini_stream_cutoff: u64,
    fat: Vec<u32>,
    mini_fat: Vec<u32>,
    mini_stream: Vec<u8>,
    entries: Vec<CfbDirectoryEntry>,
}

#[derive(Clone, Debug)]
struct CfbDirectoryEntry {
    name: String,
    object_type: u8,
    start_sector: u32,
    size: u64,
    clsid: Option<String>,
    plausible: bool,
}

impl CfbDirectory {
    fn parse(raw: &[u8]) -> Option<Self> {
        // [MS-CFB] 2.2 header byte offset 0x1E stores Sector Shift.
        let sector_shift = read_u16_le(raw, 30)?;
        let major_version = read_u16_le(raw, 26)?;
        let sector_size = 1usize.checked_shl(sector_shift as u32)?;
        if sector_size < 512 || raw.len() < sector_size.checked_add(512)? {
            return None;
        }
        // [MS-CFB] 2.2 header offset 0x30: First Directory Sector Location.
        let first_directory_sector = read_u32_le(raw, 48)?;
        // [MS-CFB] 2.2 header offset 0x38: Mini Stream Cutoff Size.
        let mini_stream_cutoff = read_u32_le(raw, 56).unwrap_or(4096) as u64;
        let fat = read_cfb_fat(raw, sector_size)?;
        let directory_bytes = read_cfb_chain(raw, sector_size, &fat, first_directory_sector, None);
        if directory_bytes.is_empty() {
            return None;
        }

        let mut entries = Vec::new();
        for record in DirectoryRecord::iter(&directory_bytes) {
            let object_type = record.object_type();
            if object_type == 0 {
                continue;
            }
            let Some(name) = record.name() else {
                entries.push(CfbDirectoryEntry {
                    name: String::new(),
                    object_type,
                    start_sector: CFB_END_OF_CHAIN,
                    size: 0,
                    clsid: None,
                    plausible: false,
                });
                continue;
            };
            let clsid = record.clsid();
            let start_sector = record.start_sector();
            let size = record.stream_size(major_version);
            let plausible = is_plausible_cfb_name(&name);
            entries.push(CfbDirectoryEntry {
                name,
                object_type,
                start_sector,
                size,
                clsid,
                plausible,
            });
        }

        let mini_fat = read_cfb_minifat(raw, sector_size, &fat).unwrap_or_default();
        let mini_stream = entries
            .iter()
            .find(|entry| entry.object_type == 5)
            .filter(|entry| entry.start_sector < CFB_MAX_REGULAR_SECTOR)
            .map(|entry| {
                read_cfb_chain(
                    raw,
                    sector_size,
                    &fat,
                    entry.start_sector,
                    Some(entry.size as usize),
                )
            })
            .unwrap_or_default();

        Some(Self {
            sector_size,
            mini_stream_cutoff,
            fat,
            mini_fat,
            mini_stream,
            entries,
        })
    }

    fn recover_streams(&self, raw: &[u8]) -> Vec<CfbRecoveredStream> {
        self.entries
            .iter()
            .filter(|entry| entry.plausible && entry.object_type == 2)
            .filter_map(|entry| {
                self.read_stream(raw, entry)
                    .filter(|data| !data.is_empty())
                    .map(|data| CfbRecoveredStream {
                        path: format!("/{}", entry.name),
                        data,
                    })
            })
            .collect()
    }

    fn read_stream(&self, raw: &[u8], entry: &CfbDirectoryEntry) -> Option<Vec<u8>> {
        if entry.start_sector >= CFB_MAX_REGULAR_SECTOR || entry.size == 0 {
            return Some(Vec::new());
        }
        if entry.size < self.mini_stream_cutoff && !self.mini_fat.is_empty() {
            return Some(read_cfb_mini_chain(
                &self.mini_stream,
                &self.mini_fat,
                entry.start_sector,
                entry.size as usize,
            ));
        }
        Some(read_cfb_chain(
            raw,
            self.sector_size,
            &self.fat,
            entry.start_sector,
            Some(entry.size as usize),
        ))
    }
}

const CFB_FREE_SECTOR: u32 = 0xFFFF_FFFF;
const CFB_END_OF_CHAIN: u32 = 0xFFFF_FFFE;
const CFB_MAX_REGULAR_SECTOR: u32 = 0xFFFF_FFF0;

fn strict_cfb_preflight_error(raw: &[u8]) -> Option<String> {
    let header = cfb_header(raw)?;
    if header.byte_order != 0xFFFE {
        return Some(format!(
            "CFB header has unsupported byte order 0x{:04X}",
            header.byte_order
        ));
    }
    if !matches!(
        (header.major_version, header.sector_shift),
        (3, 9) | (4, 12)
    ) {
        return Some(format!(
            "CFB header has unsupported major version/sector shift pair {}/{}",
            header.major_version, header.sector_shift
        ));
    }
    if header.mini_sector_shift != 6 {
        return Some(format!(
            "CFB header has unsupported mini sector shift {}",
            header.mini_sector_shift
        ));
    }
    if raw.len() < 512 + header.sector_size {
        return Some("CFB input is too small for one declared sector".to_string());
    }
    if header.major_version == 4
        && raw
            .get(512..header.sector_size)
            .is_some_and(|padding| padding.iter().any(|byte| *byte != 0))
    {
        return Some("CFB version 4 header padding contains non-zero bytes".to_string());
    }
    let sector_count = cfb_sector_count(raw, header.sector_size);
    let fat_sector_count = read_u32_le(raw, 44)? as usize;
    if fat_sector_count > sector_count {
        return Some(format!(
            "CFB header declares {fat_sector_count} FAT sectors but input contains {sector_count} sectors"
        ));
    }
    let first_directory_sector = read_u32_le(raw, 48)?;
    if first_directory_sector < CFB_MAX_REGULAR_SECTOR && fat_sector_count == 0 {
        return Some(
            "CFB header points to a regular directory sector but declares no FAT sectors"
                .to_string(),
        );
    }
    if first_directory_sector >= CFB_MAX_REGULAR_SECTOR
        || first_directory_sector as usize >= sector_count
    {
        return Some(format!(
            "CFB header declares invalid first directory sector 0x{first_directory_sector:08X}"
        ));
    }
    let first_difat_sector = read_u32_le(raw, 68).unwrap_or(CFB_END_OF_CHAIN);
    let difat_sector_count = read_u32_le(raw, 72).unwrap_or(0) as usize;
    if difat_sector_count > sector_count {
        return Some(format!(
            "CFB header declares {difat_sector_count} DIFAT sectors but input contains {sector_count} sectors"
        ));
    }
    if first_difat_sector < CFB_MAX_REGULAR_SECTOR && first_difat_sector as usize >= sector_count {
        return Some(format!(
            "CFB header declares invalid first DIFAT sector 0x{first_difat_sector:08X}"
        ));
    }
    if let Err(error) =
        read_cfb_fat_sector_ids(raw, header.sector_size, fat_sector_count, sector_count)
    {
        return Some(error);
    }
    None
}

fn cfb_stream_read_limit(raw_len: usize) -> usize {
    // CFB streams are sector chains inside the container. A well-formed stream
    // cannot materialize more bytes than the file can physically hold, and a
    // malformed directory size must not be allowed to amplify an 8 KB input
    // into a multi-GB allocation through `Read::read_to_end`.
    raw_len.min(MAX_CFB_STORED_STREAM_BYTES)
}

fn cfb_sector_count(raw: &[u8], sector_size: usize) -> usize {
    // [MS-CFB] 2.2 header is 512 bytes, but version 4 pads the rest of the
    // header sector with zeroes. Sector number 0 starts after the full header
    // sector, so the usable regular sector count must match `cfb_sector`.
    raw.len().saturating_sub(sector_size) / sector_size
}

pub(crate) fn read_to_end_with_limit<R: Read>(
    reader: &mut R,
    limit: usize,
    bytes: &mut Vec<u8>,
) -> std::io::Result<bool> {
    // Probe one byte past the limit to distinguish an exact fit from a truncated stream.
    let mut limited = reader.take(limit.saturating_add(1) as u64);
    limited.read_to_end(bytes)?;
    if bytes.len() > limit {
        bytes.truncate(limit);
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn root_storage_clsid(raw: &[u8]) -> Option<String> {
    let sector_size = cfb_sector_size(raw)?;
    let first_directory_sector = read_u32_le(raw, 48)?;
    let entry = cfb_sector(raw, sector_size, first_directory_sector)?.get(..128)?;
    // [MS-CFB] 2.6.1 root storage has Object Type 5 at offset 0x42 and CLSID
    // at offset 0x50. Some exploit samples corrupt nearby directory metadata
    // while leaving the root storage CLSID at its specified offset, so keep the
    // CLSID if present.
    format_clsid(entry.get(80..96)?)
}

fn format_clsid(bytes: &[u8]) -> Option<String> {
    if bytes.len() != 16 || bytes.iter().all(|byte| *byte == 0) {
        return None;
    }
    let data1 = u32::from_le_bytes(bytes[0..4].try_into().ok()?);
    let data2 = u16::from_le_bytes(bytes[4..6].try_into().ok()?);
    let data3 = u16::from_le_bytes(bytes[6..8].try_into().ok()?);
    Some(format!(
        "{data1:08X}-{data2:04X}-{data3:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
        bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15]
    ))
}

fn read_cfb_fat(raw: &[u8], sector_size: usize) -> Option<Vec<u32>> {
    // [MS-CFB] 2.2 header offset 0x2C: Number of FAT Sectors.
    let fat_sector_count = read_u32_le(raw, 44)? as usize;
    let sector_count = cfb_sector_count(raw, sector_size);
    let fat_sector_ids =
        read_cfb_fat_sector_ids(raw, sector_size, fat_sector_count, sector_count).ok()?;

    let mut fat = Vec::new();
    for sector_id in fat_sector_ids {
        let sector = cfb_sector(raw, sector_size, sector_id)?;
        for offset in (0..sector_size).step_by(4) {
            fat.push(read_u32_le(sector, offset)?);
        }
    }
    Some(fat)
}

fn read_cfb_fat_sector_ids(
    raw: &[u8],
    sector_size: usize,
    fat_sector_count: usize,
    sector_count: usize,
) -> Result<Vec<u32>, String> {
    if fat_sector_count > sector_count {
        return Err(format!(
            "CFB header declares {fat_sector_count} FAT sectors but input contains {sector_count} sectors"
        ));
    }
    let mut fat_sector_ids = Vec::new();
    let mut seen_fat_sector_ids = BTreeSet::new();
    // [MS-CFB] 2.2 header offset 0x4C contains the first 109 DIFAT entries.
    for offset in (76..512).step_by(4) {
        let sector_id = read_u32_le(raw, offset)
            .ok_or_else(|| "CFB header ended before the inline DIFAT sector table".to_string())?;
        if sector_id < CFB_MAX_REGULAR_SECTOR {
            if sector_id as usize >= sector_count {
                return Err(format!(
                    "CFB DIFAT lists invalid FAT sector 0x{sector_id:08X}"
                ));
            }
            if !seen_fat_sector_ids.insert(sector_id) {
                return Err(format!(
                    "CFB DIFAT lists duplicate FAT sector 0x{sector_id:08X}"
                ));
            }
            fat_sector_ids.push(sector_id);
        }
        if fat_sector_ids.len() >= fat_sector_count {
            break;
        }
    }
    // [MS-CFB] 2.2 header offsets 0x44/0x48 point to chained DIFAT sectors.
    let mut difat_sector = read_u32_le(raw, 68).unwrap_or(CFB_END_OF_CHAIN);
    let mut remaining_difat = read_u32_le(raw, 72).unwrap_or(0) as usize;
    if remaining_difat > sector_count {
        return Err(format!(
            "CFB header declares {remaining_difat} DIFAT sectors but input contains {sector_count} sectors"
        ));
    }
    while fat_sector_ids.len() < fat_sector_count
        && remaining_difat > 0
        && difat_sector < CFB_MAX_REGULAR_SECTOR
    {
        if difat_sector as usize >= sector_count {
            return Err(format!(
                "CFB DIFAT chain points outside input at sector 0x{difat_sector:08X}"
            ));
        }
        let sector = cfb_sector(raw, sector_size, difat_sector).ok_or_else(|| {
            format!("CFB DIFAT chain points to truncated sector 0x{difat_sector:08X}")
        })?;
        let entries_per_difat = sector_size / 4 - 1;
        for offset in (0..entries_per_difat * 4).step_by(4) {
            let sector_id = read_u32_le(sector, offset)
                .ok_or_else(|| "CFB DIFAT sector ended before a FAT sector entry".to_string())?;
            if sector_id < CFB_MAX_REGULAR_SECTOR {
                if sector_id as usize >= sector_count {
                    return Err(format!(
                        "CFB DIFAT lists invalid FAT sector 0x{sector_id:08X}"
                    ));
                }
                if !seen_fat_sector_ids.insert(sector_id) {
                    return Err(format!(
                        "CFB DIFAT lists duplicate FAT sector 0x{sector_id:08X}"
                    ));
                }
                fat_sector_ids.push(sector_id);
            }
            if fat_sector_ids.len() >= fat_sector_count {
                break;
            }
        }
        difat_sector = read_u32_le(sector, sector_size - 4).unwrap_or(CFB_END_OF_CHAIN);
        remaining_difat -= 1;
    }
    if fat_sector_ids.len() < fat_sector_count {
        return Err(format!(
            "CFB header declares {fat_sector_count} FAT sectors but DIFAT lists {} readable FAT sectors",
            fat_sector_ids.len()
        ));
    }
    Ok(fat_sector_ids)
}

fn read_cfb_chain(
    raw: &[u8],
    sector_size: usize,
    fat: &[u32],
    start_sector: u32,
    max_size: Option<usize>,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut sector_id = start_sector;
    let mut seen_sector_ids = BTreeSet::new();
    while sector_id < CFB_MAX_REGULAR_SECTOR && seen_sector_ids.len() < fat.len() {
        if !seen_sector_ids.insert(sector_id) {
            break;
        }
        let Some(sector) = cfb_chain_sector(raw, sector_size, sector_id) else {
            break;
        };
        bytes.extend_from_slice(sector);
        if max_size.is_some_and(|max_size| bytes.len() >= max_size) {
            bytes.truncate(max_size.unwrap_or(bytes.len()));
            break;
        }
        let Some(next_sector) = fat.get(sector_id as usize).copied() else {
            break;
        };
        if next_sector == CFB_END_OF_CHAIN || next_sector == CFB_FREE_SECTOR {
            break;
        }
        sector_id = next_sector;
    }
    bytes
}

fn read_cfb_minifat(raw: &[u8], sector_size: usize, fat: &[u32]) -> Option<Vec<u32>> {
    // [MS-CFB] 2.2 header offset 0x3C/0x40: first Mini FAT sector and count.
    let first_mini_fat_sector = read_u32_le(raw, 60)?;
    let mini_fat_sector_count = read_u32_le(raw, 64).unwrap_or(0) as usize;
    if first_mini_fat_sector >= CFB_MAX_REGULAR_SECTOR || mini_fat_sector_count == 0 {
        return Some(Vec::new());
    }
    let bytes = read_cfb_chain(
        raw,
        sector_size,
        fat,
        first_mini_fat_sector,
        Some(mini_fat_sector_count.checked_mul(sector_size)?),
    );
    Some(
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_le_bytes)
            .collect(),
    )
}

fn read_cfb_mini_chain(
    mini_stream: &[u8],
    mini_fat: &[u32],
    start_sector: u32,
    max_size: usize,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut sector_id = start_sector;
    let mut seen_sector_ids = BTreeSet::new();
    while sector_id < CFB_MAX_REGULAR_SECTOR && seen_sector_ids.len() < mini_fat.len() {
        if !seen_sector_ids.insert(sector_id) {
            break;
        }
        let Some(sector) = mini_stream.as_chunks::<64>().0.get(sector_id as usize) else {
            break;
        };
        bytes.extend_from_slice(sector);
        if bytes.len() >= max_size {
            bytes.truncate(max_size);
            break;
        }
        let Some(next_sector) = mini_fat.get(sector_id as usize).copied() else {
            break;
        };
        if next_sector == CFB_END_OF_CHAIN || next_sector == CFB_FREE_SECTOR {
            break;
        }
        sector_id = next_sector;
    }
    bytes
}

fn cfb_sector(raw: &[u8], sector_size: usize, sector_id: u32) -> Option<&[u8]> {
    let offset = sector_size.checked_add((sector_id as usize).checked_mul(sector_size)?)?;
    raw.get(offset..)?.get(..sector_size)
}

fn cfb_chain_sector(raw: &[u8], sector_size: usize, sector_id: u32) -> Option<&[u8]> {
    let offset = sector_size.checked_add((sector_id as usize).checked_mul(sector_size)?)?;
    let tail = raw.get(offset..)?;
    (!tail.is_empty()).then(|| &tail[..tail.len().min(sector_size)])
}

pub fn cfb_header(raw: &[u8]) -> Option<CfbHeader> {
    if !looks_like_cfb(raw) || raw.len() < 34 {
        return None;
    }
    let minor_version = read_u16_le(raw, 24)?;
    let major_version = read_u16_le(raw, 26)?;
    let byte_order = read_u16_le(raw, 28)?;
    let sector_shift = read_u16_le(raw, 30)?;
    let mini_sector_shift = read_u16_le(raw, 32)?;
    let sector_size = 1usize.checked_shl(sector_shift as u32)?;
    let mini_sector_size = 1usize.checked_shl(mini_sector_shift as u32)?;
    Some(CfbHeader {
        minor_version,
        major_version,
        byte_order,
        sector_shift,
        sector_size,
        mini_sector_shift,
        mini_sector_size,
    })
}

fn cfb_sector_size(raw: &[u8]) -> Option<usize> {
    // [MS-CFB] 2.2 Sector Shift is the log2 sector size.
    cfb_header(raw).map(|header| header.sector_size)
}

fn parse_directory_clsid(bytes: &[u8]) -> Option<String> {
    // [MS-CFB] 2.6.1 Directory Entry offset 0x50 stores a CLSID as a COM GUID:
    // Data1/Data2/Data3 are little-endian and Data4 is byte ordered.
    if bytes.len() != 16 || bytes.iter().all(|byte| *byte == 0) {
        return None;
    }
    let data1 = u32::from_le_bytes(bytes.get(0..4)?.try_into().ok()?);
    let data2 = u16::from_le_bytes(bytes.get(4..6)?.try_into().ok()?);
    let data3 = u16::from_le_bytes(bytes.get(6..8)?.try_into().ok()?);
    let data4 = bytes.get(8..16)?;
    Some(format!(
        "{data1:08X}-{data2:04X}-{data3:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
        data4[0], data4[1], data4[2], data4[3], data4[4], data4[5], data4[6], data4[7]
    ))
}

fn read_cfb_directory_name(entry: &[u8]) -> Option<String> {
    // [MS-CFB] 2.6.1 Directory Entry offset 0x40: UTF-16 name byte length.
    let raw_len = read_u16_le(entry, 64)? as usize;
    if raw_len > 64 {
        return None;
    }
    let byte_len = raw_len.saturating_sub(2);
    if byte_len == 0 {
        return None;
    }
    let words = entry
        .get(..byte_len)?
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .take_while(|word| *word != 0)
        .collect::<Vec<_>>();
    let value = String::from_utf16_lossy(&words);
    let value = value.trim().to_string();
    (!value.is_empty()).then_some(value)
}

fn is_plausible_cfb_name(name: &str) -> bool {
    name == "Root Entry"
        || name
            .chars()
            .all(|ch| ch == '\u{1}' || ch == '\u{3}' || ch == '\u{5}' || !ch.is_control())
}

fn is_ole10_native_stream(path: &str) -> bool {
    path.to_ascii_lowercase().contains("ole10native")
}

fn collect_ole_objects(
    stream_data: &[(&str, &[u8])],
    storage_clsids: &[(&str, &str)],
) -> Vec<CfbOleObject> {
    collect_ole_objects_with_options(stream_data, storage_clsids, false)
}

fn collect_ole_objects_tolerant(
    stream_data: &[(&str, &[u8])],
    storage_clsids: &[(&str, &str)],
) -> Vec<CfbOleObject> {
    collect_ole_objects_with_options(stream_data, storage_clsids, true)
}

fn collect_ole_objects_with_options(
    stream_data: &[(&str, &[u8])],
    storage_clsids: &[(&str, &str)],
    tolerant_native_package: bool,
) -> Vec<CfbOleObject> {
    #[derive(Default)]
    struct Accumulator {
        clsid: Option<String>,
        native_streams: Vec<CfbOleNativeStream>,
        presentation_streams: Vec<CfbOlePresentationStream>,
        has_ole_marker: bool,
    }

    let mut objects = BTreeMap::<String, Accumulator>::new();
    for (storage, clsid) in storage_clsids {
        objects.entry((*storage).to_string()).or_default().clsid = Some((*clsid).to_string());
    }

    for (path, bytes) in stream_data {
        let Some((storage, name)) = path.rsplit_once('/') else {
            continue;
        };
        if storage.is_empty() {
            continue;
        }
        let lower_name = name.to_ascii_lowercase();
        let accumulator = objects.entry(storage.to_string()).or_default();
        // [MS-OLEDS] 2.3 OLE2 embedded/link objects use a `\x01Ole` stream
        // plus optional `\x01Ole10Native` native data and `\x02OlePres*`
        // presentation streams within the same CFB storage.
        if lower_name == "\u{0001}ole" {
            accumulator.has_ole_marker = true;
        } else if lower_name.contains("ole10native") {
            accumulator.has_ole_marker = true;
            accumulator.native_streams.push(CfbOleNativeStream {
                stream: (*path).to_string(),
                size: bytes.len(),
                sha256: sha256_hex(bytes),
                package: if tolerant_native_package {
                    parse_ole_native_package_tolerant(bytes, Some((*path).to_string()), false)
                } else {
                    parse_ole_native_package(bytes, Some((*path).to_string()), false)
                },
            });
        } else if lower_name.starts_with("\u{0002}olepres") {
            accumulator.has_ole_marker = true;
            accumulator
                .presentation_streams
                .push(CfbOlePresentationStream {
                    stream: (*path).to_string(),
                    size: bytes.len(),
                    sha256: sha256_hex(bytes),
                });
        }
    }

    objects
        .into_iter()
        .filter(|(_, object)| object.has_ole_marker)
        .map(|(storage, object)| CfbOleObject {
            storage,
            clsid: object.clsid,
            native_streams: object.native_streams,
            presentation_streams: object.presentation_streams,
        })
        .collect()
}

fn is_embedded_package_stream(path: &str) -> bool {
    path.eq_ignore_ascii_case("/Package")
}

fn looks_like_embedded_document(bytes: &[u8]) -> bool {
    // [ECMA-376] OPC packages use ZIP records; [MS-CFB] embedded Office
    // documents may also be nested compound files; RTF objects may carry either.
    bytes.starts_with(ZIP_RECORD_PREFIX)
        || looks_like_cfb(bytes)
        || bytes
            .get(..5)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(br"{\rtf"))
}

const MAX_EMBEDDED_OPC_PACKAGES_PER_STREAM: usize = 16;

fn embedded_opc_packages(bytes: &[u8]) -> Vec<CfbEmbeddedDocument> {
    // Fallback discovery only: prefer format-owned parsers when a containing
    // record names the payload, for example [MS-XLS] 2.4.326 `Theme`. Some
    // Older Office streams can embed a complete OPC ZIP as raw bytes, so require a
    // valid ZIP payload with `[Content_Types].xml` before reporting it.
    let mut packages = Vec::new();
    let mut offset = 0usize;
    while packages.len() < MAX_EMBEDDED_OPC_PACKAGES_PER_STREAM {
        let Some(relative) = find_subslice(&bytes[offset..], ZIP_LOCAL_FILE_HEADER_SIGNATURE)
        else {
            break;
        };
        let start = offset + relative;
        let Some(end) = zip_payload_end(bytes, start) else {
            offset = start + ZIP_LOCAL_FILE_HEADER_SIGNATURE.len();
            continue;
        };
        let payload = &bytes[start..end];
        if payload_contains_opc_content_types(payload) && is_opc_zip(payload) {
            packages.push(CfbEmbeddedDocument {
                offset: start,
                data: payload.to_vec(),
                sha256: sha256_hex(payload),
            });
            offset = end;
        } else {
            offset = start + ZIP_LOCAL_FILE_HEADER_SIGNATURE.len();
        }
    }
    packages
}

fn payload_contains_opc_content_types(bytes: &[u8]) -> bool {
    find_subslice(bytes, b"[Content_Types].xml").is_some()
}

fn is_opc_zip(bytes: &[u8]) -> bool {
    let Ok(mut archive) = ZipArchive::new(Cursor::new(bytes)) else {
        return false;
    };
    (0..archive.len()).any(|index| {
        archive
            .by_index(index)
            .map(|file| file.name() == "[Content_Types].xml")
            .unwrap_or(false)
    })
}

fn zip_payload_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut offset = start;
    while bytes.len() - offset >= ZIP_END_OF_CENTRAL_DIRECTORY_BYTES {
        let Some(relative) =
            find_subslice(&bytes[offset..], ZIP_END_OF_CENTRAL_DIRECTORY_SIGNATURE)
        else {
            return None;
        };
        let eocd = offset + relative;
        let comment_len = read_u16_le(bytes, eocd + 20)? as usize;
        let end = eocd
            .checked_add(ZIP_END_OF_CENTRAL_DIRECTORY_BYTES)?
            .checked_add(comment_len)?;
        if end <= bytes.len() {
            return Some(end);
        }
        offset = eocd + ZIP_END_OF_CENTRAL_DIRECTORY_SIGNATURE.len();
    }
    None
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(*bytes.get(offset..)?.first_chunk()?))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(*bytes.get(offset..)?.first_chunk()?))
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    #[test]
    fn stream_limit_distinguishes_exact_fit_and_reads_only_one_extra_byte() {
        for (input, expected, exceeded, consumed) in [
            (&b"ab"[..], &b"ab"[..], false, 2),
            (&b"abc"[..], &b"abc"[..], false, 3),
            (&b"abcde"[..], &b"abc"[..], true, 4),
        ] {
            let mut stream = Cursor::new(input);
            let mut retained = Vec::new();
            assert_eq!(
                read_to_end_with_limit(&mut stream, 3, &mut retained).unwrap(),
                exceeded
            );
            assert_eq!(retained, expected);
            assert_eq!(stream.position(), consumed);
        }
    }

    #[test]
    fn cfb_header_reports_version_4_sector_geometry() {
        let raw = cfb_header_bytes(4, 12, 6);
        let header = cfb_header(&raw).unwrap();

        assert_eq!(header.major_version, 4);
        assert_eq!(header.sector_shift, 12);
        assert_eq!(header.sector_size, 4096);
        assert_eq!(header.mini_sector_shift, 6);
        assert_eq!(header.mini_sector_size, 64);
    }

    #[test]
    fn cfb_sector_uses_sector_size_as_header_sector_length() {
        let mut raw = cfb_header_bytes(4, 12, 6);
        raw.resize(8192, 0);
        raw[4096] = 0xA5;
        raw[512] = 0x5A;

        let sector = cfb_sector(&raw, 4096, 0).unwrap();

        assert_eq!(sector[0], 0xA5);
    }

    #[test]
    fn analyze_cfb_reports_version_4_compound_file() {
        let mut compound =
            ::cfb::CompoundFile::create_with_version(::cfb::Version::V4, Cursor::new(Vec::new()))
                .unwrap();
        compound
            .create_stream("payload")
            .unwrap()
            .write_all(b"v4")
            .unwrap();
        let raw = compound.into_inner().into_inner();

        let analysis = analyze_cfb(&raw).unwrap();

        assert_eq!(analysis.major_version, Some(4));
        assert_eq!(analysis.sector_shift, Some(12));
        assert_eq!(analysis.sector_size, Some(4096));
        assert!(
            analysis
                .entries
                .iter()
                .any(|entry| entry.path == "/payload" && entry.size == Some(2))
        );
    }

    #[test]
    fn rejects_impossible_fat_geometry_before_strict_reader() {
        let mut raw = cfb_header_bytes(3, 9, 6);
        raw.resize(1024, 0);
        raw[44..48].copy_from_slice(&u32::MAX.to_le_bytes());
        raw[48..52].copy_from_slice(&u32::MAX.to_le_bytes());

        let preflight = strict_cfb_preflight_error(&raw).unwrap();
        let analysis = analyze_cfb(&raw).unwrap();

        assert!(preflight.contains("FAT sectors"));
        assert!(analysis.warnings.iter().any(|warning| {
            warning.contains("CFB strict reader rejected input") && warning.contains("FAT sectors")
        }));
        assert!(recover_cfb_streams(&raw).is_empty());
    }

    #[test]
    fn rejects_directory_sector_without_fat_before_strict_reader() {
        let mut raw = cfb_header_bytes(4, 12, 6);
        raw.resize(4096 + 4 * 4096, 0);
        raw[44..48].copy_from_slice(&0u32.to_le_bytes());
        raw[48..52].copy_from_slice(&3u32.to_le_bytes());

        let preflight = strict_cfb_preflight_error(&raw).unwrap();
        let analysis = analyze_cfb(&raw).unwrap();

        assert!(preflight.contains("declares no FAT sectors"));
        assert!(analysis.warnings.iter().any(|warning| {
            warning.contains("CFB strict reader rejected input")
                && warning.contains("declares no FAT sectors")
        }));
        assert!(recover_cfb_streams(&raw).is_empty());
    }

    #[test]
    fn rejects_v4_nonzero_header_padding_before_strict_reader() {
        let mut raw = cfb_header_bytes(4, 12, 6);
        raw.resize(4096 + 2 * 4096, 0);
        raw[512] = 0xA5;

        let preflight = strict_cfb_preflight_error(&raw).unwrap();
        let analysis = analyze_cfb(&raw).unwrap();

        assert!(preflight.contains("header padding"));
        assert!(analysis.warnings.iter().any(|warning| {
            warning.contains("CFB strict reader rejected input")
                && warning.contains("header padding")
        }));
        assert!(recover_cfb_streams(&raw).is_empty());
    }

    #[test]
    fn rejects_declared_fat_count_without_difat_entries_before_strict_reader() {
        let mut raw = cfb_header_bytes(4, 12, 6);
        raw.resize(4096 + 4 * 4096, 0);
        raw[44..48].copy_from_slice(&1u32.to_le_bytes());
        raw[48..52].copy_from_slice(&3u32.to_le_bytes());
        for offset in (76..512).step_by(4) {
            raw[offset..offset + 4].copy_from_slice(&CFB_FREE_SECTOR.to_le_bytes());
        }

        let preflight = strict_cfb_preflight_error(&raw).unwrap();
        let analysis = analyze_cfb(&raw).unwrap();

        assert!(preflight.contains("DIFAT lists 0 readable FAT sectors"));
        assert!(analysis.warnings.iter().any(|warning| {
            warning.contains("CFB strict reader rejected input")
                && warning.contains("DIFAT lists 0 readable FAT sectors")
        }));
        assert!(recover_cfb_streams(&raw).is_empty());
    }

    #[test]
    fn rejects_v4_directory_sector_truncated_by_header_padding_before_strict_reader() {
        let mut raw = cfb_header_bytes(4, 12, 6);
        raw.resize(512 + 4 * 4096, 0);
        raw[44..48].copy_from_slice(&1u32.to_le_bytes());
        raw[48..52].copy_from_slice(&3u32.to_le_bytes());

        let preflight = strict_cfb_preflight_error(&raw).unwrap();
        let analysis = analyze_cfb(&raw).unwrap();

        assert!(preflight.contains("invalid first directory sector"));
        assert!(analysis.warnings.iter().any(|warning| {
            warning.contains("CFB strict reader rejected input")
                && warning.contains("invalid first directory sector")
        }));
        assert!(recover_cfb_streams(&raw).is_empty());
    }

    #[test]
    fn sector_readers_reject_out_of_range_offsets_and_distinguish_a_partial_sector() {
        let raw = [0; 7];
        assert!(cfb_sector(&raw, 4, 0).is_none());
        assert_eq!(cfb_chain_sector(&raw, 4, 0), Some(&raw[4..]));
        assert!(cfb_sector(&raw, usize::MAX, 1).is_none());
        assert!(cfb_chain_sector(&raw, usize::MAX, 1).is_none());
        assert!(read_u32_le(&raw, usize::MAX).is_none());
        assert!(read_u16_le(&raw, usize::MAX).is_none());
    }

    #[test]
    fn cfb_chain_reader_stops_on_repeated_sector() {
        let mut raw = cfb_header_bytes(4, 12, 6);
        raw.resize(4096 + 2 * 4096, 0);
        raw[4096..4096 + 4].copy_from_slice(b"loop");
        let mut fat = vec![CFB_END_OF_CHAIN; 1024];
        fat[0] = 0;

        let bytes = read_cfb_chain(&raw, 4096, &fat, 0, None);

        assert_eq!(bytes.len(), 4096);
        assert_eq!(&bytes[..4], b"loop");
    }

    #[test]
    fn embedded_opc_scan_skips_zip_payload_without_content_types_marker() {
        let mut raw = Vec::new();
        raw.extend_from_slice(b"noise");
        raw.extend_from_slice(b"PK\x03\x04");
        raw.extend_from_slice(&[0; 64]);
        raw.extend_from_slice(b"PK\x05\x06");
        raw.extend_from_slice(&[0; 18]);

        assert!(embedded_opc_packages(&raw).is_empty());
    }

    #[test]
    fn embedded_opc_scan_finds_valid_content_types_package() {
        let mut package = Vec::new();
        {
            let mut zip = zip::ZipWriter::new(Cursor::new(&mut package));
            zip.start_file(
                "[Content_Types].xml",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            zip.write_all(
                br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>"#,
            )
            .unwrap();
            zip.finish().unwrap();
        }
        let mut raw = b"prefix".to_vec();
        let offset = raw.len();
        raw.extend_from_slice(&package);

        let embedded = embedded_opc_packages(&raw);

        assert_eq!(embedded.len(), 1);
        assert_eq!(embedded[0].offset, offset);
        assert_eq!(embedded[0].data, package);
    }

    #[test]
    fn tolerant_entry_key_dedupes_identical_flat_recovered_entries() {
        let entry = CfbDirectoryEntry {
            name: "__properties_version1.0".to_string(),
            object_type: 2,
            start_sector: 7,
            size: 4096,
            clsid: None,
            plausible: true,
        };
        let same = entry.clone();
        let mut different_sector = entry.clone();
        different_sector.start_sector = 8;
        let mut seen = BTreeSet::new();

        assert!(seen.insert(TolerantEntryKey::from_entry(
            "/__properties_version1.0",
            &entry
        )));
        assert!(!seen.insert(TolerantEntryKey::from_entry(
            "/__properties_version1.0",
            &same
        )));
        assert!(seen.insert(TolerantEntryKey::from_entry(
            "/__properties_version1.0",
            &different_sector
        )));
    }

    fn cfb_header_bytes(major_version: u16, sector_shift: u16, mini_sector_shift: u16) -> Vec<u8> {
        let mut raw = vec![0; 512];
        raw[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
        raw[24..26].copy_from_slice(&0x003Eu16.to_le_bytes());
        raw[26..28].copy_from_slice(&major_version.to_le_bytes());
        raw[28..30].copy_from_slice(&0xFFFEu16.to_le_bytes());
        raw[30..32].copy_from_slice(&sector_shift.to_le_bytes());
        raw[32..34].copy_from_slice(&mini_sector_shift.to_le_bytes());
        raw
    }
}
