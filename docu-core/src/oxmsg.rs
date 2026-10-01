//! Outlook MSG/OLE attachment helpers.
//!
//! [MS-OXMSG] stores `.msg` objects as CFB files with property streams and
//! attachment/recipient substorages. Office documents can also embed Outlook
//! file attachment OLE objects (`Outlook.FileAttach`) whose root storage CLSID
//! is `0006F031-0000-0000-C000-000000000046`; these use legacy stream names
//! such as `AttachDesc`, `AttachContents`, `AttachPres`, and
//! `\x03MailAttachment`.
//!
//! References:
//! - [MS-OXMSG]: Outlook Item (.msg) File Format
//!   <https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxmsg/>
//! - [MS-OXMSG] 3.1 Message object storage layout
//!   <https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxmsg/621801cb-b617-474c-bce6-69037d73461a>
//! - [MS-OXMSG] 3.3 Custom Attachment Storage
//!   <https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxmsg/6761d755-f71b-400b-b529-9581d7bc57b0>

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

pub const OUTLOOK_FILE_ATTACHMENT_CLSID: &str = "0006F031-0000-0000-C000-000000000046";
pub const OUTLOOK_MSG_CLSID: &str = "00020D0B-0000-0000-C000-000000000046";
pub const OUTLOOK_TEMPLATE_CLSID: &str = "0006F046-0000-0000-C000-000000000046";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutlookAttachmentObject {
    pub filename: Option<String>,
    pub extension: Option<String>,
    pub description_strings: Vec<String>,
    pub contents: Option<OutlookAttachmentContents>,
    pub presentation_streams: Vec<OutlookAttachmentStream>,
    pub marker_stream: Option<OutlookAttachmentStream>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutlookAttachmentContents {
    pub stream: String,
    pub data: Vec<u8>,
    pub sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutlookAttachmentStream {
    pub stream: String,
    pub size: usize,
    pub sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutlookMessageObject {
    pub properties: Vec<OutlookProperty>,
    pub recipients: Vec<OutlookPropertyGroup>,
    pub attachments: Vec<OutlookAttachmentStorage>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutlookPropertyGroup {
    pub storage: String,
    pub properties: Vec<OutlookProperty>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutlookAttachmentStorage {
    pub storage: String,
    pub filename: Option<String>,
    pub long_filename: Option<String>,
    pub mime_tag: Option<String>,
    pub extension: Option<String>,
    pub properties: Vec<OutlookProperty>,
    pub data: Option<OutlookAttachmentContents>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutlookProperty {
    pub stream: String,
    pub property_id: u16,
    pub property_type: u16,
    pub name: Option<&'static str>,
    pub value: OutlookPropertyValue,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OutlookPropertyValue {
    String(String),
    Boolean(bool),
    Integer32(i32),
    Integer64(i64),
    Binary {
        data: Vec<u8>,
        size: usize,
        sha256: String,
    },
}

pub fn analyze_outlook_file_attachment<'a>(
    root_clsid: Option<&str>,
    streams: impl IntoIterator<Item = (&'a str, &'a [u8])>,
) -> Option<OutlookAttachmentObject> {
    if root_clsid != Some(OUTLOOK_FILE_ATTACHMENT_CLSID) {
        return None;
    }

    let mut description_strings = Vec::new();
    let mut contents = None;
    let mut presentation_streams = Vec::new();
    let mut marker_stream = None;

    for (path, data) in streams {
        let name = stream_leaf(path);
        match name.as_str() {
            "attachdesc" => {
                description_strings = extract_attachment_description_strings(data);
            }
            "attachcontents" => {
                contents = Some(OutlookAttachmentContents {
                    stream: path.to_string(),
                    data: data.to_vec(),
                    sha256: sha256_hex(data),
                });
            }
            "attachpres" | "olepres000" => presentation_streams.push(OutlookAttachmentStream {
                stream: path.to_string(),
                size: data.len(),
                sha256: sha256_hex(data),
            }),
            "mailattachment" => {
                marker_stream = Some(OutlookAttachmentStream {
                    stream: path.to_string(),
                    size: data.len(),
                    sha256: sha256_hex(data),
                });
            }
            _ => {}
        }
    }

    let filename = description_strings
        .iter()
        .find(|value| looks_like_filename(value))
        .or_else(|| description_strings.first())
        .cloned();
    let extension = filename.as_deref().and_then(file_extension).or_else(|| {
        description_strings
            .iter()
            .filter(|value| value.starts_with('.') && value.len() > 1)
            .min_by_key(|value| value.len())
            .cloned()
    });

    if filename.is_none()
        && description_strings.is_empty()
        && contents.is_none()
        && presentation_streams.is_empty()
        && marker_stream.is_none()
    {
        return None;
    }

    Some(OutlookAttachmentObject {
        filename,
        extension,
        description_strings,
        contents,
        presentation_streams,
        marker_stream,
    })
}

pub fn analyze_outlook_message<'a>(
    root_clsid: Option<&str>,
    streams: impl IntoIterator<Item = (&'a str, &'a [u8])>,
) -> Option<OutlookMessageObject> {
    if !matches!(
        root_clsid,
        Some(OUTLOOK_MSG_CLSID) | Some(OUTLOOK_TEMPLATE_CLSID)
    ) {
        return None;
    }

    let mut root_properties = Vec::new();
    let mut recipients: BTreeMap<String, Vec<OutlookProperty>> = BTreeMap::new();
    let mut attachments: BTreeMap<String, Vec<OutlookProperty>> = BTreeMap::new();

    for (path, data) in streams {
        let Some(property) = parse_substg_property_stream(path, data) else {
            continue;
        };
        if let Some(storage) = top_storage(path, "__recip_version1.0_#") {
            recipients.entry(storage).or_default().push(property);
        } else if let Some(storage) = top_storage(path, "__attach_version1.0_#") {
            attachments.entry(storage).or_default().push(property);
        } else if is_root_property_stream(path) {
            root_properties.push(property);
        }
    }

    let recipients = recipients
        .into_iter()
        .map(|(storage, properties)| OutlookPropertyGroup {
            storage,
            properties,
        })
        .collect::<Vec<_>>();
    let attachments = attachments
        .into_iter()
        .map(|(storage, properties)| attachment_storage_from_properties(storage, properties))
        .collect::<Vec<_>>();

    if root_properties.is_empty() && recipients.is_empty() && attachments.is_empty() {
        return None;
    }

    Some(OutlookMessageObject {
        properties: root_properties,
        recipients,
        attachments,
    })
}

fn attachment_storage_from_properties(
    storage: String,
    properties: Vec<OutlookProperty>,
) -> OutlookAttachmentStorage {
    let filename = property_string(&properties, 0x3704);
    let long_filename = property_string(&properties, 0x3707);
    let mime_tag = property_string(&properties, 0x370e);
    let extension = property_string(&properties, 0x3703);
    let data = properties.iter().find_map(|property| {
        (property.property_id == 0x3701).then(|| match &property.value {
            OutlookPropertyValue::Binary {
                data,
                size: _,
                sha256,
            } => OutlookAttachmentContents {
                stream: property.stream.clone(),
                data: data.clone(),
                sha256: sha256.clone(),
            },
            _ => OutlookAttachmentContents {
                stream: property.stream.clone(),
                data: Vec::new(),
                sha256: String::new(),
            },
        })
    });
    OutlookAttachmentStorage {
        storage,
        filename,
        long_filename,
        mime_tag,
        extension,
        properties,
        data,
    }
}

fn property_string(properties: &[OutlookProperty], property_id: u16) -> Option<String> {
    properties.iter().find_map(|property| {
        (property.property_id == property_id).then(|| match &property.value {
            OutlookPropertyValue::String(value) => Some(value.clone()),
            _ => None,
        })?
    })
}

fn parse_substg_property_stream(path: &str, data: &[u8]) -> Option<OutlookProperty> {
    let leaf = path.rsplit('/').next()?;
    let suffix = leaf.strip_prefix("__substg1.0_")?;
    if suffix.len() != 8 || !suffix.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    // [MS-OXMSG] variable-length properties are stored in streams named
    // `__substg1.0_<property-id><property-type>`.
    let property_id = u16::from_str_radix(&suffix[0..4], 16).ok()?;
    let property_type = u16::from_str_radix(&suffix[4..8], 16).ok()?;
    Some(OutlookProperty {
        stream: path.to_string(),
        property_id,
        property_type,
        name: property_name(property_id),
        value: decode_property_value(property_type, data),
    })
}

fn decode_property_value(property_type: u16, data: &[u8]) -> OutlookPropertyValue {
    match property_type {
        // [MS-OXCDATA] 2.11.1 property types: 0x001F is PtypString
        // (UTF-16LE), 0x001E is PtypString8, and 0x0102 is PtypBinary.
        0x001f => OutlookPropertyValue::String(decode_utf16le_string(data)),
        0x001e => OutlookPropertyValue::String(decode_ascii_string(data)),
        0x000b => OutlookPropertyValue::Boolean(data.first().copied().unwrap_or(0) != 0),
        0x0003 => OutlookPropertyValue::Integer32(read_i32_le(data).unwrap_or_default()),
        0x0014 => OutlookPropertyValue::Integer64(read_i64_le(data).unwrap_or_default()),
        _ => OutlookPropertyValue::Binary {
            data: data.to_vec(),
            size: data.len(),
            sha256: sha256_hex(data),
        },
    }
}

fn decode_utf16le_string(data: &[u8]) -> String {
    let mut units = Vec::new();
    for chunk in data.chunks_exact(2) {
        let unit = u16::from_le_bytes([chunk[0], chunk[1]]);
        if unit == 0 {
            break;
        }
        units.push(unit);
    }
    String::from_utf16_lossy(&units)
}

fn decode_ascii_string(data: &[u8]) -> String {
    let end = data
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(data.len());
    String::from_utf8_lossy(&data[..end]).to_string()
}

fn is_root_property_stream(path: &str) -> bool {
    path.matches('/').count() == 1
        && path.rsplit('/').next().is_some_and(|leaf| {
            leaf.starts_with("__substg1.0_") || leaf == "__properties_version1.0"
        })
}

fn top_storage(path: &str, prefix: &str) -> Option<String> {
    let mut parts = path.split('/').filter(|part| !part.is_empty());
    let first = parts.next()?;
    first.starts_with(prefix).then(|| format!("/{first}"))
}

fn property_name(property_id: u16) -> Option<&'static str> {
    // [MS-OXPROPS] maps these property IDs to canonical MAPI property names.
    match property_id {
        0x001a => Some("PidTagMessageClass"),
        0x0037 => Some("PidTagSubject"),
        0x0040 => Some("PidTagReceivedByName"),
        0x0042 => Some("PidTagSentRepresentingName"),
        0x0050 => Some("PidTagReplyRecipientNames"),
        0x0064 => Some("PidTagSentRepresentingAddressType"),
        0x0065 => Some("PidTagSentRepresentingEmailAddress"),
        0x0070 => Some("PidTagConversationTopic"),
        0x0075 => Some("PidTagReceivedByAddressType"),
        0x0076 => Some("PidTagReceivedByEmailAddress"),
        0x007d => Some("PidTagTransportMessageHeaders"),
        0x0c1a => Some("PidTagSenderName"),
        0x0c1e => Some("PidTagSenderAddressType"),
        0x0c1f => Some("PidTagSenderEmailAddress"),
        0x0e04 => Some("PidTagDisplayTo"),
        0x0e1d => Some("PidTagNormalizedSubject"),
        0x1000 => Some("PidTagBody"),
        0x1009 => Some("PidTagRtfCompressed"),
        0x1013 => Some("PidTagBodyHtml"),
        0x3001 => Some("PidTagDisplayName"),
        0x3701 => Some("PidTagAttachDataBinary"),
        0x3703 => Some("PidTagAttachExtension"),
        0x3704 => Some("PidTagAttachFilename"),
        0x3707 => Some("PidTagAttachLongFilename"),
        0x370e => Some("PidTagAttachMimeTag"),
        0x3712 => Some("PidTagAttachContentId"),
        0x3713 => Some("PidTagAttachContentLocation"),
        0x371b => Some("PidTagTextAttachmentCharset"),
        _ => None,
    }
}

fn stream_leaf(path: &str) -> String {
    path.rsplit('/')
        .next()
        .unwrap_or(path)
        .trim_start_matches(['\u{0001}', '\u{0002}', '\u{0003}', '\u{0005}'])
        .to_ascii_lowercase()
}

fn extract_attachment_description_strings(data: &[u8]) -> Vec<String> {
    let mut strings = counted_ascii_description_strings(data);
    if !strings.is_empty() {
        dedup_preserving_order(strings)
    } else {
        strings = printable_ascii_strings(data);
        strings.extend(printable_utf16le_strings(data));
        dedup_preserving_order(strings)
    }
}

fn counted_ascii_description_strings(data: &[u8]) -> Vec<String> {
    // special case: Outlook.FileAttach `AttachDesc` stores repeated counted
    // display-name fields before timestamp and UTF-16 copies. [MS-OXMSG]
    // documents custom attachment storages as application-controlled, so keep
    // this parser scoped to the Outlook.FileAttach CLSID and sampled streams.
    // sha256: 8ec04d2ff3ae20dda650d951f517c194791d98f1403adc83e7b2f39ac86bb794
    let mut strings = Vec::new();
    let mut offset = 4usize;
    while let Some(&length) = data.get(offset) {
        let length = length as usize;
        if length == 0 {
            break;
        }
        let start = offset + 1;
        let end = start + length;
        let Some(slice) = data.get(start..end) else {
            break;
        };
        if !slice
            .iter()
            .all(|byte| byte.is_ascii_graphic() || *byte == b' ')
        {
            break;
        }
        if let Ok(value) = std::str::from_utf8(slice) {
            strings.push(value.to_string());
        }
        offset = end;
    }
    strings
}

fn read_i32_le(data: &[u8]) -> Option<i32> {
    Some(i32::from_le_bytes(data.get(..4)?.try_into().ok()?))
}

fn read_i64_le(data: &[u8]) -> Option<i64> {
    Some(i64::from_le_bytes(data.get(..8)?.try_into().ok()?))
}

fn dedup_preserving_order(strings: Vec<String>) -> Vec<String> {
    let mut unique = Vec::new();
    for string in strings {
        if !unique.contains(&string) {
            unique.push(string);
        }
    }
    unique
}

fn printable_ascii_strings(data: &[u8]) -> Vec<String> {
    let mut strings = Vec::new();
    let mut current = Vec::new();
    for &byte in data {
        if byte.is_ascii_graphic() || byte == b' ' {
            current.push(byte);
        } else {
            push_ascii_run(&mut strings, &mut current);
        }
    }
    push_ascii_run(&mut strings, &mut current);
    strings
}

fn push_ascii_run(strings: &mut Vec<String>, current: &mut Vec<u8>) {
    if current.len() >= 3
        && let Ok(value) = String::from_utf8(std::mem::take(current))
    {
        strings.push(value);
    }
    current.clear();
}

fn printable_utf16le_strings(data: &[u8]) -> Vec<String> {
    let mut strings = Vec::new();
    let mut current = Vec::new();
    for chunk in data.chunks_exact(2) {
        let value = u16::from_le_bytes([chunk[0], chunk[1]]);
        if (0x20..=0x7e).contains(&value) {
            current.push(value);
        } else {
            push_utf16_run(&mut strings, &mut current);
        }
    }
    push_utf16_run(&mut strings, &mut current);
    strings
}

fn push_utf16_run(strings: &mut Vec<String>, current: &mut Vec<u16>) {
    if current.len() >= 3
        && let Ok(value) = String::from_utf16(current)
    {
        strings.push(value);
    }
    current.clear();
}

fn looks_like_filename(value: &str) -> bool {
    value.contains('.') && !value.starts_with('.') && !value.contains(['/', '\\'])
}

fn file_extension(value: &str) -> Option<String> {
    let (_, extension) = value.rsplit_once('.')?;
    (!extension.is_empty()).then(|| format!(".{extension}"))
}

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_outlook_file_attachment_streams() {
        let desc =
            b"\x03\x02\x00\x00\x09mysql.xml\x09mysql.xml\x04.xml\0m\0y\0s\0q\0l\0.\0x\0m\0l\0";
        let contents = b"<?xml version='1.0'?><root/>";
        let streams = vec![
            ("/AttachDesc", desc.as_slice()),
            ("/AttachContents", contents.as_slice()),
            ("/\u{0002}OlePres000", b"pres".as_slice()),
            ("/\u{0003}MailAttachment", b"marker".as_slice()),
        ];

        let attachment = analyze_outlook_file_attachment(
            Some(OUTLOOK_FILE_ATTACHMENT_CLSID),
            streams.iter().map(|(path, data)| (*path, *data)),
        )
        .expect("attachment object");

        assert_eq!(attachment.filename.as_deref(), Some("mysql.xml"));
        assert_eq!(attachment.extension.as_deref(), Some(".xml"));
        assert!(
            attachment
                .description_strings
                .contains(&"mysql.xml".to_string())
        );
        assert_eq!(
            attachment
                .contents
                .as_ref()
                .map(|item| item.data.as_slice()),
            Some(contents.as_slice())
        );
        assert_eq!(attachment.presentation_streams.len(), 1);
        assert!(attachment.marker_stream.is_some());
    }

    #[test]
    fn recognizes_msg_property_streams() {
        let subject = b"H\0e\0l\0l\0o\0\0\0";
        let body = b"B\0o\0d\0y\0\0\0";
        let filename = b"payload.zip\0";
        let content = b"PK\x03\x04payload";
        let streams = vec![
            ("/__substg1.0_0037001F", subject.as_slice()),
            ("/__substg1.0_1000001F", body.as_slice()),
            (
                "/__attach_version1.0_#00000000/__substg1.0_3704001E",
                filename.as_slice(),
            ),
            (
                "/__attach_version1.0_#00000000/__substg1.0_37010102",
                content.as_slice(),
            ),
        ];

        let message = analyze_outlook_message(
            Some(OUTLOOK_MSG_CLSID),
            streams.iter().map(|(path, data)| (*path, *data)),
        )
        .expect("message object");

        assert_eq!(message.properties.len(), 2);
        assert_eq!(message.attachments.len(), 1);
        assert_eq!(
            message.attachments[0].filename.as_deref(),
            Some("payload.zip")
        );
        assert_eq!(
            message.attachments[0]
                .data
                .as_ref()
                .map(|data| data.sha256.as_str()),
            Some(sha256_hex(content).as_str())
        );
    }
}
