use std::collections::{HashMap, HashSet};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::ooxml::ZIP_LOCAL_FILE_HEADER_SIGNATURE;

// [MS-ONESTORE] 2.3.1 Header.guidFileType for OneNote revision store files.
pub const ONENOTE_FILE_MAGIC: &[u8; 16] = &[
    0xE4, 0x52, 0x5C, 0x7B, 0x8C, 0xD8, 0xA7, 0x4D, 0xAE, 0xB1, 0x53, 0x78, 0xD0, 0x29, 0x96, 0xD3,
];

// [MS-ONESTORE] 2.6.13 FileDataStoreObject.guidHeader.
const FILE_DATA_STORE_GUID: &[u8; 16] = &[
    0xE7, 0x16, 0xE3, 0xBD, 0x65, 0x26, 0x11, 0x45, 0xA4, 0xC4, 0x8D, 0x4D, 0x0B, 0x7A, 0x9E, 0xAC,
];

// [MS-ONESTORE] 2.6.13 FileDataStoreObject.guidFooter.
const FILE_DATA_STORE_FOOTER_GUID: &[u8; 16] = &[
    0x22, 0xA7, 0xFB, 0x71, 0x79, 0x0F, 0x0B, 0x4A, 0xBB, 0x13, 0x89, 0x92, 0x56, 0x42, 0x6B, 0x24,
];

const FILE_DATA_STORE_HEADER_LEN: usize = 36;

#[derive(Clone, Debug, Serialize)]
pub struct OneNoteAnalysis {
    pub file_data_store_objects: Vec<FileDataStoreObject>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FileDataStoreObject {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guid: Option<String>,
    pub offset: usize,
    pub data_offset: usize,
    pub size: usize,
    pub sha256: String,
    pub payload_kind: OneNotePayloadKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedded_file_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binding: Option<OneNoteFileBinding>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct OneNoteFileBinding {
    pub embedded_file_node_offset: usize,
    pub file_data_declaration_offset: usize,
    pub file_data_object_reference_offset: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OneNotePayloadKind {
    Png,
    Gif,
    Rtf,
    Hta,
    Powershell,
    Batch,
    Vbscript,
    Javascript,
    Pe,
    Zip,
    Pdf,
    Text,
    Unknown,
}

impl OneNotePayloadKind {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Gif => "gif",
            Self::Rtf => "rtf",
            Self::Hta => "hta",
            Self::Powershell => "ps1",
            Self::Batch => "bat",
            Self::Vbscript => "vbs",
            Self::Javascript => "js",
            Self::Pe => "exe",
            Self::Zip => "zip",
            Self::Pdf => "pdf",
            Self::Text => "txt",
            Self::Unknown => "bin",
        }
    }
}

pub fn looks_like_onenote(raw: &[u8]) -> bool {
    raw.starts_with(ONENOTE_FILE_MAGIC)
}

pub fn analyze_onenote_bytes(raw: &[u8], strict: bool) -> Result<OneNoteAnalysis, String> {
    if !looks_like_onenote(raw) {
        return Err("missing OneNote revision store file magic".to_string());
    }

    let mut objects = Vec::new();
    let mut warnings = Vec::new();
    let mut search_offset = 0usize;
    while let Some(relative) = find_subslice(&raw[search_offset..], FILE_DATA_STORE_GUID) {
        let offset = search_offset + relative;
        match parse_file_data_store_object(raw, offset) {
            Ok(object) => {
                let next = object
                    .data_offset
                    .saturating_add(object.size)
                    .max(offset + FILE_DATA_STORE_GUID.len());
                objects.push(object);
                search_offset = next;
            }
            Err(error) => {
                let message = format!("FileDataStoreObject at 0x{offset:x} parse failed: {error}");
                if strict {
                    return Err(message);
                }
                warnings.push(message);
                search_offset = offset + FILE_DATA_STORE_GUID.len();
            }
        }
    }

    match parse_strict_onenote_bindings(raw) {
        Ok(bindings) => apply_strict_bindings(&mut objects, bindings, &mut warnings),
        Err(error) if strict => return Err(error),
        Err(error) => warnings.push(error),
    }

    Ok(OneNoteAnalysis {
        file_data_store_objects: objects,
        warnings,
    })
}

fn parse_file_data_store_object(raw: &[u8], offset: usize) -> Result<FileDataStoreObject, String> {
    let Some(header_end) = offset.checked_add(FILE_DATA_STORE_HEADER_LEN) else {
        return Err("header offset overflow".to_string());
    };
    if header_end > raw.len() {
        return Err("truncated FileDataStoreObject header".to_string());
    }
    // [MS-ONESTORE] 2.6.13: cbLength is an 8-byte unsigned integer,
    // followed by a 4-byte unused field and an 8-byte reserved field that
    // MUST be zero and ignored.
    let size = read_u64_le(raw, offset + 16)
        .ok_or_else(|| "missing cbLength".to_string())?
        .try_into()
        .map_err(|_| "cbLength does not fit platform usize".to_string())?;
    let unused = read_u32_le(raw, offset + 24).ok_or_else(|| "missing unused field".to_string())?;
    let reserved =
        read_u64_le(raw, offset + 28).ok_or_else(|| "missing reserved field".to_string())?;
    let Some(data_end) = header_end.checked_add(size) else {
        return Err("FileData end offset overflow".to_string());
    };
    if data_end > raw.len() {
        return Err(format!(
            "FileData exceeds input: data end 0x{data_end:x}, file size 0x{:x}",
            raw.len()
        ));
    }
    let data = &raw[header_end..data_end];
    let mut warnings = Vec::new();
    if unused != 0 {
        warnings.push(format!("unused field is 0x{unused:08x}, expected zero"));
    }
    if reserved != 0 {
        warnings.push(format!(
            "reserved field is 0x{reserved:016x}, expected zero"
        ));
    }
    let padded_end = align_to_8(data_end);
    if let Some(footer) = raw.get(padded_end..padded_end + FILE_DATA_STORE_FOOTER_GUID.len())
        && footer != FILE_DATA_STORE_FOOTER_GUID
    {
        warnings.push("guidFooter does not match FileDataStoreObject footer GUID".to_string());
    }
    Ok(FileDataStoreObject {
        guid: None,
        offset,
        data_offset: header_end,
        size,
        sha256: sha256_hex(data),
        payload_kind: classify_payload(data),
        embedded_file_name: None,
        source_path: None,
        extension: None,
        binding: None,
        warnings,
    })
}

#[derive(Clone, Debug)]
struct StrictBindings {
    data_objects: Vec<StrictDataObject>,
    file_declarations: HashMap<u32, StrictFileDeclaration>,
    embedded_nodes: Vec<StrictEmbeddedNode>,
    warnings: Vec<String>,
}

#[derive(Clone, Debug)]
struct StrictDataObject {
    guid: String,
    reference_offset: usize,
    object: FileDataStoreObject,
}

#[derive(Clone, Debug)]
struct StrictFileDeclaration {
    offset: usize,
    data_guid: String,
    extension: Option<String>,
}

#[derive(Clone, Debug)]
struct StrictEmbeddedNode {
    offset: usize,
    embedded_file_name: Option<String>,
    source_path: Option<String>,
    container_compact_id: Option<u32>,
}

#[derive(Clone, Copy, Debug)]
struct FileChunkReference {
    offset: usize,
    size: usize,
}

#[derive(Clone, Debug)]
struct FileNodeInfo {
    node_id: u32,
    size: usize,
    data_ref: Option<FileChunkReference>,
}

#[derive(Clone, Debug)]
struct ObjectPropSet {
    object_ids: Vec<u32>,
    properties: Vec<(u32, PropertyValue)>,
}

#[derive(Clone, Debug)]
enum PropertyValue {
    Empty,
    Bool,
    Scalar,
    Vec(Vec<u8>),
    ObjectId,
    ObjectIds(u32),
    ObjectSpaceId,
    ObjectSpaceIds,
    ContextId,
    ContextIds,
    PropertyValues(Vec<Vec<PropertyValue>>),
    PropertySet(Vec<PropertyValue>),
}

fn parse_strict_onenote_bindings(raw: &[u8]) -> Result<StrictBindings, String> {
    // [MS-ONESTORE] 2.3.1 `Header`: `fcrFileNodeListRoot` at offset 0xAC
    // points to the root FileNodeList. The structures below intentionally
    // implement only the subset needed to bind [MS-ONE] 2.2.32
    // `EmbeddedFileNode` metadata to [MS-ONESTORE] 2.6.13 file data objects.
    let root = read_file_chunk_reference64x32(raw, 0xAC)
        .ok_or_else(|| "missing OneNote root file-node-list reference".to_string())?;
    if root.offset == usize::MAX || root.size == 0 {
        return Err("OneNote root file-node-list reference is nil".to_string());
    }

    let mut bindings = StrictBindings {
        data_objects: Vec::new(),
        file_declarations: HashMap::new(),
        embedded_nodes: Vec::new(),
        warnings: Vec::new(),
    };
    let mut visited = HashSet::new();
    parse_file_node_list(raw, root, &mut visited, &mut bindings)?;
    Ok(bindings)
}

fn parse_file_node_list(
    raw: &[u8],
    mut list_ref: FileChunkReference,
    visited: &mut HashSet<usize>,
    bindings: &mut StrictBindings,
) -> Result<(), String> {
    while list_ref.size > 0 && list_ref.offset != usize::MAX {
        if !visited.insert(list_ref.offset) {
            return Err(format!(
                "OneNote file-node-list loop at 0x{:x}",
                list_ref.offset
            ));
        }
        let end = checked_end(raw, list_ref.offset, list_ref.size, "file-node-list")?;
        let magic = read_u64_le(raw, list_ref.offset)
            .ok_or_else(|| "truncated FileNodeListHeader.magic".to_string())?;
        if magic != 0xA4567AB1F5F7F4C4 {
            return Err(format!(
                "invalid FileNodeListHeader magic 0x{magic:016x} at 0x{:x}",
                list_ref.offset
            ));
        }
        let mut offset = list_ref.offset + 16;
        let payload_end = end
            .checked_sub(20)
            .ok_or_else(|| "FileNodeListFragment shorter than footer".to_string())?;
        while offset + 4 <= payload_end {
            let node_start = offset;
            let Some(node) = parse_file_node_info(raw, &mut offset) else {
                break;
            };
            if node.node_id == 0 || node.node_id == 0x0FF {
                break;
            }
            if offset > end {
                return Err(format!(
                    "FileNode 0x{:x} at 0x{node_start:x} exceeds fragment",
                    node.node_id
                ));
            }
            parse_file_node_payload(raw, node_start, offset, &node, visited, bindings)?;

            let declared_end = node_start.saturating_add(node.size);
            if declared_end <= node_start || declared_end > payload_end {
                break;
            }
            offset = declared_end;
        }

        let footer = read_u64_le(raw, end - 8)
            .ok_or_else(|| "truncated FileNodeListFragment.footer".to_string())?;
        if footer != 0x8BC215C38233BA4B {
            return Err(format!(
                "invalid FileNodeListFragment footer 0x{footer:016x} at 0x{:x}",
                end - 8
            ));
        }
        list_ref = read_file_chunk_reference64x32(raw, end - 20)
            .ok_or_else(|| "missing FileNodeListFragment.nextFragment".to_string())?;
    }
    Ok(())
}

fn parse_file_node_info(raw: &[u8], offset: &mut usize) -> Option<FileNodeInfo> {
    let start = *offset;
    let first = read_u32_le(raw, start)?;
    *offset += 4;
    let node_id = first & 0x3ff;
    let size = ((first >> 10) & 0x1fff) as usize;
    let stp_format = (first >> 23) & 0x3;
    let cb_format = (first >> 25) & 0x3;
    let base_type = (first >> 27) & 0xf;
    let data_ref = match base_type {
        0 => None,
        1 | 2 => Some(read_file_node_chunk_reference(
            raw, offset, stp_format, cb_format,
        )?),
        _ => None,
    };
    Some(FileNodeInfo {
        node_id,
        size,
        data_ref,
    })
}

fn parse_file_node_payload(
    raw: &[u8],
    node_start: usize,
    payload_offset: usize,
    node: &FileNodeInfo,
    visited: &mut HashSet<usize>,
    bindings: &mut StrictBindings,
) -> Result<(), String> {
    if node.node_id != 0x094
        && let Some(child_list) = node.data_ref
        && matches!(node.node_id, 0x008 | 0x010 | 0x090 | 0x0B0)
    {
        parse_file_node_list(raw, child_list, visited, bindings)?;
    }

    let mut cursor = payload_offset;
    match node.node_id {
        // [MS-ONESTORE] 2.5.22 `FileDataStoreObjectReferenceFND`.
        0x094 => {
            let guid = read_guid_le(raw, cursor).ok_or_else(|| {
                "truncated FileDataStoreObjectReferenceFND.guidReference".to_string()
            })?;
            let Some(data_ref) = node.data_ref else {
                return Err("FileDataStoreObjectReferenceFND missing data reference".to_string());
            };
            let mut object = parse_file_data_store_object(raw, data_ref.offset)?;
            object.guid = Some(guid.clone());
            bindings.data_objects.push(StrictDataObject {
                guid,
                reference_offset: node_start,
                object,
            });
        }
        // [MS-ONESTORE] 2.5.27 `ObjectDeclarationFileData3RefCountFND`.
        0x072 | 0x073 => {
            let compact_id = read_u32_le(raw, cursor)
                .ok_or_else(|| "truncated ObjectDeclarationFileData compact id".to_string())?;
            cursor += 4;
            cursor += 4; // JCID.
            cursor += if node.node_id == 0x072 { 1 } else { 4 };
            let file_data_ref = read_storage_string(raw, &mut cursor)
                .ok_or_else(|| "truncated ObjectDeclarationFileData reference".to_string())?;
            let extension = read_storage_string(raw, &mut cursor);
            if let Some(data_guid) = parse_ifndf_guid(&file_data_ref) {
                bindings.file_declarations.insert(
                    compact_id,
                    StrictFileDeclaration {
                        offset: node_start,
                        data_guid,
                        extension,
                    },
                );
            }
        }
        // [MS-ONESTORE] 2.5.29 `ObjectDeclaration2RefCountFND`.
        0x0A4 | 0x0A5 => {
            let Some(data_ref) = node.data_ref else {
                return Ok(());
            };
            let object_offset = cursor;
            let _compact_id = read_u32_le(raw, cursor)
                .ok_or_else(|| "truncated ObjectDeclaration2 compact id".to_string())?;
            cursor += 4;
            let jcid = read_u32_le(raw, cursor)
                .ok_or_else(|| "truncated ObjectDeclaration2 JCID".to_string())?;
            // [MS-ONE] 2.1.13: jcidEmbeddedFileNode is 0x00060035.
            if jcid != 0x00060035 {
                return Ok(());
            }
            let prop_set = parse_object_prop_set(raw, data_ref.offset, data_ref.size)?;
            let embedded_file_name = prop_set
                .string_property(0x1C001D9C)
                .map(clean_onenote_string);
            let source_path = prop_set
                .string_property(0x1C001D9D)
                .map(clean_onenote_string);
            let container_compact_id = prop_set.object_reference_property(0x20001D9B);
            bindings.embedded_nodes.push(StrictEmbeddedNode {
                offset: object_offset.saturating_sub(4),
                embedded_file_name,
                source_path,
                container_compact_id,
            });
        }
        _ => {}
    }
    Ok(())
}

fn apply_strict_bindings(
    objects: &mut Vec<FileDataStoreObject>,
    bindings: StrictBindings,
    warnings: &mut Vec<String>,
) {
    warnings.extend(bindings.warnings);
    let mut reference_by_guid = HashMap::new();
    for data_object in bindings.data_objects {
        reference_by_guid.insert(data_object.guid.clone(), data_object);
    }

    for embedded in bindings.embedded_nodes {
        let Some(container_compact_id) = embedded.container_compact_id else {
            warnings.push(format!(
                "EmbeddedFileNode at 0x{:x} has no EmbeddedFileContainer reference",
                embedded.offset
            ));
            continue;
        };
        let Some(declaration) = bindings.file_declarations.get(&container_compact_id) else {
            warnings.push(format!(
                "EmbeddedFileNode at 0x{:x} references unknown file-data declaration 0x{container_compact_id:08x}",
                embedded.offset
            ));
            continue;
        };
        let Some(data_object) = reference_by_guid.get(&declaration.data_guid) else {
            warnings.push(format!(
                "file-data declaration at 0x{:x} references unknown FileDataStoreObject {}",
                declaration.offset, declaration.data_guid
            ));
            continue;
        };
        if let Some(object) = objects
            .iter_mut()
            .find(|object| object.offset == data_object.object.offset)
        {
            object.guid = Some(data_object.guid.clone());
            object.embedded_file_name = embedded.embedded_file_name.clone();
            object.source_path = embedded.source_path.clone();
            object.extension = declaration.extension.clone();
            object.binding = Some(OneNoteFileBinding {
                embedded_file_node_offset: embedded.offset,
                file_data_declaration_offset: declaration.offset,
                file_data_object_reference_offset: data_object.reference_offset,
            });
        }
    }

    for data_object in reference_by_guid.into_values() {
        if objects
            .iter()
            .any(|object| object.offset == data_object.object.offset)
        {
            continue;
        }
        objects.push(data_object.object);
    }
    objects.sort_by_key(|object| object.offset);
}

impl ObjectPropSet {
    fn string_property(&self, property_id: u32) -> Option<String> {
        self.properties
            .iter()
            .find(|(id, _)| *id == (property_id & 0x03ff_ffff))
            .and_then(|(_, value)| match value {
                PropertyValue::Vec(bytes) => decode_utf16le(bytes),
                _ => None,
            })
    }

    fn object_reference_property(&self, property_id: u32) -> Option<u32> {
        let target_index = self
            .properties
            .iter()
            .position(|(id, _)| *id == (property_id & 0x03ff_ffff))?;
        let value = &self.properties[target_index].1;
        if !matches!(value, PropertyValue::ObjectId) {
            return None;
        }
        let offset = count_object_references(
            self.properties
                .iter()
                .take(target_index)
                .map(|(_, value)| value),
        );
        self.object_ids.get(offset).copied()
    }
}

fn parse_object_prop_set(raw: &[u8], offset: usize, size: usize) -> Result<ObjectPropSet, String> {
    let end = checked_end(raw, offset, size, "ObjectPropSet")?;
    let mut cursor = offset;
    let header = read_object_stream_header(raw, &mut cursor)
        .ok_or_else(|| "truncated ObjectPropSet object id stream header".to_string())?;
    let object_ids = read_compact_ids(raw, &mut cursor, header.count)?;
    if !header.osid_stream_not_present {
        let osid_header = read_object_stream_header(raw, &mut cursor)
            .ok_or_else(|| "truncated ObjectPropSet object-space id stream header".to_string())?;
        let _object_space_ids = read_compact_ids(raw, &mut cursor, osid_header.count)?;
        if osid_header.extended_streams_present {
            let context_header = read_object_stream_header(raw, &mut cursor)
                .ok_or_else(|| "truncated ObjectPropSet context id stream header".to_string())?;
            let _context_ids = read_compact_ids(raw, &mut cursor, context_header.count)?;
        }
    }
    let properties = parse_property_set_values(raw, &mut cursor, end)?;
    Ok(ObjectPropSet {
        object_ids,
        properties,
    })
}

#[derive(Clone, Copy, Debug)]
struct ObjectStreamHeader {
    count: usize,
    extended_streams_present: bool,
    osid_stream_not_present: bool,
}

fn read_object_stream_header(raw: &[u8], cursor: &mut usize) -> Option<ObjectStreamHeader> {
    let value = read_u32_le(raw, *cursor)?;
    *cursor += 4;
    Some(ObjectStreamHeader {
        count: (value & 0x00ff_ffff) as usize,
        extended_streams_present: (value >> 30) & 1 != 0,
        osid_stream_not_present: (value >> 31) != 0,
    })
}

fn read_compact_ids(raw: &[u8], cursor: &mut usize, count: usize) -> Result<Vec<u32>, String> {
    let mut ids = Vec::with_capacity(count);
    for _ in 0..count {
        ids.push(read_u32_le(raw, *cursor).ok_or_else(|| "truncated CompactID".to_string())?);
        *cursor += 4;
    }
    Ok(ids)
}

fn parse_property_set_values(
    raw: &[u8],
    cursor: &mut usize,
    limit: usize,
) -> Result<Vec<(u32, PropertyValue)>, String> {
    let count = read_u16_le(raw, *cursor)
        .ok_or_else(|| "truncated PropertySet.cProperties".to_string())? as usize;
    *cursor += 2;
    let mut property_ids = Vec::with_capacity(count);
    for _ in 0..count {
        property_ids
            .push(read_u32_le(raw, *cursor).ok_or_else(|| "truncated PropertyID".to_string())?);
        *cursor += 4;
    }
    let mut values = Vec::with_capacity(count);
    for property_id in property_ids {
        let value = parse_property_value(raw, cursor, limit, property_id)?;
        values.push((property_id & 0x03ff_ffff, value));
    }
    Ok(values)
}

fn parse_property_value(
    raw: &[u8],
    cursor: &mut usize,
    limit: usize,
    property_id: u32,
) -> Result<PropertyValue, String> {
    let property_type = (property_id >> 26) & 0x1f;
    let value = match property_type {
        0x1 => PropertyValue::Empty,
        0x2 => PropertyValue::Bool,
        0x3 => {
            require_available(*cursor, 1, limit, "PropertyValue.u8")?;
            *cursor += 1;
            PropertyValue::Scalar
        }
        0x4 => {
            require_available(*cursor, 2, limit, "PropertyValue.u16")?;
            *cursor += 2;
            PropertyValue::Scalar
        }
        0x5 => {
            require_available(*cursor, 4, limit, "PropertyValue.u32")?;
            *cursor += 4;
            PropertyValue::Scalar
        }
        0x6 => {
            require_available(*cursor, 8, limit, "PropertyValue.u64")?;
            *cursor += 8;
            PropertyValue::Scalar
        }
        0x7 => {
            let size = read_u32_le(raw, *cursor).ok_or_else(|| {
                "truncated PropertyValue.PrtFourBytesOfLengthFollowedByData".to_string()
            })? as usize;
            *cursor += 4;
            let end = checked_end(raw, *cursor, size, "PropertyValue vector")?;
            if end > limit {
                return Err("PropertyValue vector exceeds ObjectPropSet".to_string());
            }
            let bytes = raw[*cursor..end].to_vec();
            *cursor = end;
            PropertyValue::Vec(bytes)
        }
        0x8 => PropertyValue::ObjectId,
        0x9 => {
            let count = read_u32_le(raw, *cursor)
                .ok_or_else(|| "truncated PropertyValue.ObjectIds".to_string())?;
            *cursor += 4;
            PropertyValue::ObjectIds(count)
        }
        0xA => PropertyValue::ObjectSpaceId,
        0xB => {
            let _count = read_u32_le(raw, *cursor)
                .ok_or_else(|| "truncated PropertyValue.ObjectSpaceIds".to_string())?;
            *cursor += 4;
            PropertyValue::ObjectSpaceIds
        }
        0xC => PropertyValue::ContextId,
        0xD => {
            let _count = read_u32_le(raw, *cursor)
                .ok_or_else(|| "truncated PropertyValue.ContextIds".to_string())?;
            *cursor += 4;
            PropertyValue::ContextIds
        }
        0x10 => {
            let count = read_u32_le(raw, *cursor)
                .ok_or_else(|| "truncated PropertyValue.ArrayOfPropertyValues".to_string())?
                as usize;
            *cursor += 4;
            let _nested_id = read_u32_le(raw, *cursor).ok_or_else(|| {
                "truncated PropertyValue.ArrayOfPropertyValues.PropertyID".to_string()
            })?;
            *cursor += 4;
            let mut sets = Vec::with_capacity(count);
            for _ in 0..count {
                sets.push(
                    parse_property_set_values(raw, cursor, limit)?
                        .into_iter()
                        .map(|(_, value)| value)
                        .collect(),
                );
            }
            PropertyValue::PropertyValues(sets)
        }
        0x11 => PropertyValue::PropertySet(
            parse_property_set_values(raw, cursor, limit)?
                .into_iter()
                .map(|(_, value)| value)
                .collect(),
        ),
        other => return Err(format!("unsupported OneNote property type 0x{other:x}")),
    };
    Ok(value)
}

fn count_object_references<'a>(values: impl Iterator<Item = &'a PropertyValue>) -> usize {
    values.map(count_object_references_in_value).sum()
}

fn count_object_references_in_value(value: &PropertyValue) -> usize {
    match value {
        PropertyValue::ObjectId => 1,
        PropertyValue::ObjectIds(count) => *count as usize,
        PropertyValue::PropertyValues(sets) => sets
            .iter()
            .map(|values| count_object_references(values.iter()))
            .sum(),
        PropertyValue::PropertySet(values) => count_object_references(values.iter()),
        _ => 0,
    }
}

fn parse_ifndf_guid(value: &str) -> Option<String> {
    value
        .strip_prefix("<ifndf>{")
        .and_then(|rest| rest.strip_suffix('}'))
        .map(|guid| guid.to_ascii_lowercase())
}

fn clean_onenote_string(value: String) -> String {
    value.trim_end_matches('\0').to_string()
}

fn decode_utf16le(bytes: &[u8]) -> Option<String> {
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let units = bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect::<Vec<_>>();
    String::from_utf16(&units).ok()
}

fn classify_payload(data: &[u8]) -> OneNotePayloadKind {
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        return OneNotePayloadKind::Png;
    }
    if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        return OneNotePayloadKind::Gif;
    }
    if data.starts_with(b"MZ") {
        return OneNotePayloadKind::Pe;
    }
    if data.starts_with(ZIP_LOCAL_FILE_HEADER_SIGNATURE) {
        return OneNotePayloadKind::Zip;
    }
    if data.starts_with(b"%PDF-") {
        return OneNotePayloadKind::Pdf;
    }
    if data.starts_with(b"{\\rtf") {
        return OneNotePayloadKind::Rtf;
    }
    let text = String::from_utf8_lossy(data).to_ascii_lowercase();
    if text.contains("<hta:application") || text.contains("text/vbscript") {
        return OneNotePayloadKind::Hta;
    }
    if text.contains("powershell") {
        return OneNotePayloadKind::Powershell;
    }
    if text.contains("@echo") || text.contains("cmd.exe") {
        return OneNotePayloadKind::Batch;
    }
    if text.contains("wscript.shell") || text.contains("vbscript") {
        return OneNotePayloadKind::Vbscript;
    }
    if text.contains("function ") || text.contains("var ") || text.contains("eval(") {
        return OneNotePayloadKind::Javascript;
    }
    if data
        .iter()
        .all(|byte| matches!(byte, b'\t' | b'\r' | b'\n' | 0x20..=0x7e))
    {
        return OneNotePayloadKind::Text;
    }
    OneNotePayloadKind::Unknown
}

fn align_to_8(value: usize) -> usize {
    (value + 7) & !7
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn checked_end(raw: &[u8], offset: usize, size: usize, label: &str) -> Result<usize, String> {
    let end = offset
        .checked_add(size)
        .ok_or_else(|| format!("{label} end offset overflow"))?;
    if end > raw.len() {
        return Err(format!(
            "{label} exceeds input: end 0x{end:x}, file size 0x{:x}",
            raw.len()
        ));
    }
    Ok(end)
}

fn require_available(offset: usize, size: usize, limit: usize, label: &str) -> Result<(), String> {
    let end = offset
        .checked_add(size)
        .ok_or_else(|| format!("{label} end offset overflow"))?;
    if end > limit {
        return Err(format!("{label} exceeds structure boundary"));
    }
    Ok(())
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes(slice.try_into().ok()?))
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(u16::from_le_bytes(slice.try_into().ok()?))
}

fn read_u64_le(bytes: &[u8], offset: usize) -> Option<u64> {
    let slice = bytes.get(offset..offset + 8)?;
    Some(u64::from_le_bytes(slice.try_into().ok()?))
}

fn read_guid_le(bytes: &[u8], offset: usize) -> Option<String> {
    let raw = bytes.get(offset..offset + 16)?;
    let d1 = u32::from_le_bytes(raw[0..4].try_into().ok()?);
    let d2 = u16::from_le_bytes(raw[4..6].try_into().ok()?);
    let d3 = u16::from_le_bytes(raw[6..8].try_into().ok()?);
    Some(format!(
        "{d1:08x}-{d2:04x}-{d3:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        raw[8], raw[9], raw[10], raw[11], raw[12], raw[13], raw[14], raw[15]
    ))
}

fn read_file_chunk_reference64x32(bytes: &[u8], offset: usize) -> Option<FileChunkReference> {
    let raw_offset = read_u64_le(bytes, offset)?;
    let raw_size = read_u32_le(bytes, offset + 8)?;
    Some(FileChunkReference {
        offset: if raw_offset == u64::MAX {
            usize::MAX
        } else {
            raw_offset.try_into().ok()?
        },
        size: raw_size.try_into().ok()?,
    })
}

fn read_file_node_chunk_reference(
    raw: &[u8],
    cursor: &mut usize,
    stp_format: u32,
    cb_format: u32,
) -> Option<FileChunkReference> {
    let (offset, offset_nil) = match stp_format {
        0 => {
            let value = read_u64_le(raw, *cursor)?;
            *cursor += 8;
            (value, value == u64::MAX)
        }
        1 => {
            let value = read_u32_le(raw, *cursor)?;
            *cursor += 4;
            (value as u64, value == u32::MAX)
        }
        2 => {
            let value = read_u16_le(raw, *cursor)?;
            *cursor += 2;
            (value as u64 * 8, value == u16::MAX)
        }
        3 => {
            let value = read_u32_le(raw, *cursor)?;
            *cursor += 4;
            (value as u64 * 8, value == u32::MAX)
        }
        _ => return None,
    };
    let (size, size_nil) = match cb_format {
        0 => {
            let value = read_u32_le(raw, *cursor)?;
            *cursor += 4;
            (value as u64, false)
        }
        1 => {
            let value = read_u64_le(raw, *cursor)?;
            *cursor += 8;
            (value, false)
        }
        2 => {
            let value = *raw.get(*cursor)?;
            *cursor += 1;
            (value as u64 * 8, value == 0)
        }
        3 => {
            let value = read_u16_le(raw, *cursor)?;
            *cursor += 2;
            (value as u64 * 8, value == 0)
        }
        _ => return None,
    };
    Some(FileChunkReference {
        offset: if offset_nil && size_nil {
            usize::MAX
        } else {
            offset.try_into().ok()?
        },
        size: size.try_into().ok()?,
    })
}

fn read_storage_string(raw: &[u8], cursor: &mut usize) -> Option<String> {
    // [MS-ONESTORE] 2.2.3 `StringInStorageBuffer`.
    let chars = read_u32_le(raw, *cursor)? as usize;
    *cursor += 4;
    let byte_len = chars.checked_mul(2)?;
    let end = cursor.checked_add(byte_len)?;
    let bytes = raw.get(*cursor..end)?;
    *cursor = end;
    decode_utf16le(bytes)
}

fn sha256_hex(raw: &[u8]) -> String {
    format!("{:x}", Sha256::digest(raw))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_file_data_store_object_header_and_payload() {
        let payload = ["power", "shell test"].concat();
        let mut raw = Vec::from(*ONENOTE_FILE_MAGIC);
        raw.extend_from_slice(FILE_DATA_STORE_GUID);
        raw.extend_from_slice(&(payload.len() as u64).to_le_bytes());
        raw.extend_from_slice(&0u32.to_le_bytes());
        raw.extend_from_slice(&0u64.to_le_bytes());
        raw.extend_from_slice(payload.as_bytes());
        while raw.len() % 8 != 0 {
            raw.push(0);
        }
        raw.extend_from_slice(FILE_DATA_STORE_FOOTER_GUID);

        let analysis = analyze_onenote_bytes(&raw, false).expect("OneNote analysis");
        assert_eq!(analysis.file_data_store_objects.len(), 1);
        let object = &analysis.file_data_store_objects[0];
        assert_eq!(object.size, payload.len());
        assert_eq!(object.payload_kind, OneNotePayloadKind::Powershell);
        assert!(object.warnings.is_empty());
    }

    #[test]
    fn payload_kinds_expose_artifact_extensions() {
        assert_eq!(OneNotePayloadKind::Png.extension(), "png");
        assert_eq!(OneNotePayloadKind::Powershell.extension(), "ps1");
        assert_eq!(OneNotePayloadKind::Pe.extension(), "exe");
        assert_eq!(OneNotePayloadKind::Unknown.extension(), "bin");
    }
}
