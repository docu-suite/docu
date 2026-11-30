//! Transport Neutral Encapsulation Format (TNEF) helpers.
//!
//! TNEF streams start with a 32-bit signature, a 16-bit key, and a sequence of
//! attributes. Attribute headers are level, name, type, byte length, data, and
//! checksum.
//!
//! References:
//! - TNEF Stream Structure:
//!   <https://learn.microsoft.com/en-us/office/client-developer/outlook/mapi/tnef-stream-structure>
//! - [MS-OXTNEF] attAttachRendData:
//!   <https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxtnef/6290e0ad-9065-4cfa-aa90-c75d3849ac6b>
//! - [MS-OXTNEF] attAttachData and attAttachment:
//!   <https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxtnef/b6770954-1a7f-47dd-8574-29a14318ca9e>

use crate::ole::parse_ole_object;

pub const TNEF_SIGNATURE: &[u8; 4] = &[0x78, 0x9f, 0x3e, 0x22];
pub const LEVEL_ATTACHMENT: u8 = 0x02;
pub const ATT_ATTACH_REND_DATA: u16 = 0x9002;
pub const ATT_ATTACHMENT: u16 = 0x9005;
pub const ATTACH_TYPE_OLE: u16 = 0x0006;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TnefAttribute<'a> {
    pub offset: usize,
    pub level: u8,
    pub name: u16,
    pub attr_type: u16,
    pub data: &'a [u8],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TnefOleAttachment<'a> {
    pub render_data_offset: usize,
    pub attachment_offset: usize,
    pub payload: &'a [u8],
}

pub fn looks_like_tnef(bytes: &[u8]) -> bool {
    bytes.starts_with(TNEF_SIGNATURE)
}

pub fn parse_attributes(bytes: &[u8]) -> Option<Vec<TnefAttribute<'_>>> {
    if !looks_like_tnef(bytes) || bytes.len() < 6 {
        return None;
    }

    let mut attributes = Vec::new();
    let mut offset = 6usize;
    while offset < bytes.len() {
        let attr_offset = offset;
        let level = *bytes.get(offset)?;
        let name = read_u16_le(bytes, offset + 1)?;
        let attr_type = read_u16_le(bytes, offset + 3)?;
        let length = read_u32_le(bytes, offset + 5)? as usize;
        offset = offset.checked_add(9)?;
        let data_end = offset.checked_add(length)?;
        let checksum_end = data_end.checked_add(2)?;
        let data = bytes.get(offset..data_end)?;
        bytes.get(data_end..checksum_end)?;
        attributes.push(TnefAttribute {
            offset: attr_offset,
            level,
            name,
            attr_type,
            data,
        });
        offset = checksum_end;
    }

    Some(attributes)
}

pub fn first_ole_attachment(bytes: &[u8]) -> Option<TnefOleAttachment<'_>> {
    let attributes = parse_attributes(bytes)?;
    let mut ole_render_data_offset = None;
    for attribute in attributes {
        if attribute.level != LEVEL_ATTACHMENT {
            continue;
        }
        match attribute.name {
            ATT_ATTACH_REND_DATA => {
                ole_render_data_offset =
                    (attribute.attr_type == ATTACH_TYPE_OLE).then_some(attribute.offset);
            }
            ATT_ATTACHMENT => {
                let render_data_offset = ole_render_data_offset?;
                if looks_like_ole_payload(attribute.data) {
                    return Some(TnefOleAttachment {
                        render_data_offset,
                        attachment_offset: attribute.offset,
                        payload: attribute.data,
                    });
                }
            }
            _ => {}
        }
    }
    None
}

fn looks_like_ole_payload(bytes: &[u8]) -> bool {
    parse_ole_object(bytes).is_some() || crate::cfb::looks_like_cfb(bytes)
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        bytes.get(offset..offset + 2)?.try_into().ok()?,
    ))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tnef_attributes() {
        let raw = tnef_bytes(&cfb_payload());

        let attributes = parse_attributes(&raw).unwrap();

        assert_eq!(attributes.len(), 2);
        assert_eq!(attributes[0].level, LEVEL_ATTACHMENT);
        assert_eq!(attributes[0].name, ATT_ATTACH_REND_DATA);
        assert_eq!(attributes[0].attr_type, ATTACH_TYPE_OLE);
        assert_eq!(attributes[1].name, ATT_ATTACHMENT);
    }

    #[test]
    fn finds_ole_rendered_attachment_payload() {
        let raw = tnef_bytes(&cfb_payload());

        let attachment = first_ole_attachment(&raw).unwrap();

        assert_eq!(attachment.render_data_offset, 6);
        assert_eq!(attachment.attachment_offset, 31);
        assert!(crate::cfb::looks_like_cfb(attachment.payload));
    }

    #[test]
    fn ignores_attachment_without_ole_render_type() {
        let mut raw = Vec::from(&TNEF_SIGNATURE[..]);
        raw.extend_from_slice(&0u16.to_le_bytes());
        append_attribute(
            &mut raw,
            LEVEL_ATTACHMENT,
            ATT_ATTACH_REND_DATA,
            0x0001,
            &[0u8; 14],
        );
        append_attribute(
            &mut raw,
            LEVEL_ATTACHMENT,
            ATT_ATTACHMENT,
            0x0006,
            &cfb_payload(),
        );

        assert!(first_ole_attachment(&raw).is_none());
    }

    fn tnef_bytes(payload: &[u8]) -> Vec<u8> {
        let mut raw = Vec::from(&TNEF_SIGNATURE[..]);
        raw.extend_from_slice(&0u16.to_le_bytes());
        append_attribute(
            &mut raw,
            LEVEL_ATTACHMENT,
            ATT_ATTACH_REND_DATA,
            ATTACH_TYPE_OLE,
            &[
                0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
            ],
        );
        append_attribute(&mut raw, LEVEL_ATTACHMENT, ATT_ATTACHMENT, 0x0006, payload);
        raw
    }

    fn append_attribute(raw: &mut Vec<u8>, level: u8, name: u16, attr_type: u16, data: &[u8]) {
        raw.push(level);
        raw.extend_from_slice(&name.to_le_bytes());
        raw.extend_from_slice(&attr_type.to_le_bytes());
        raw.extend_from_slice(&(data.len() as u32).to_le_bytes());
        raw.extend_from_slice(data);
        raw.extend_from_slice(&0u16.to_le_bytes());
    }

    fn cfb_payload() -> Vec<u8> {
        let mut payload = Vec::from([0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1]);
        payload.resize(64, 0);
        payload
    }
}
