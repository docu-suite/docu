//! Extract immediate child objects without treating their stored names as filesystem paths.
use std::collections::BTreeSet;

use crate::tnef::{first_ole_attachment, looks_like_tnef};
use crate::{DocuCoreError, Result, cfb, mime, ole, onenote, ooxml, rtf};

#[derive(Debug)]
pub struct EmbeddedObject {
    pub location: String,
    pub filename: Option<String>,
    pub data: Vec<u8>,
}

/// Return bytes at this container level. Recurse explicitly to retain parent provenance.
pub fn embedded_objects(name: &str, raw: &[u8]) -> Result<Vec<EmbeddedObject>> {
    let mut out = Vec::new();
    let mut add = |location, filename, data| {
        out.push(EmbeddedObject {
            location,
            filename,
            data,
        })
    };
    if rtf::looks_like_rtf(raw) {
        for obj in rtf::extract_objdata(raw) {
            add(
                format!("rtf/objdata[{}]@{}", obj.index, obj.source_offset),
                None,
                obj.bytes,
            );
        }
    } else if raw.starts_with(ooxml::ZIP_RECORD_PREFIX) {
        for entry in ooxml::embedded_package_parts(raw)? {
            let filename = entry.name.rsplit('/').next().map(str::to_owned);
            add(entry.name, filename, entry.bytes);
        }
    } else if cfb::looks_like_cfb(raw) {
        let c = cfb::analyze_cfb(raw)
            .ok_or_else(|| DocuCoreError::InvalidInput("unreadable CFB directory".into()))?;
        if let Some(p) = c.embedded_package {
            add(p.stream, None, p.data);
        }
        let mut packages = BTreeSet::new();
        for p in c.package.into_iter().chain(
            c.ole_objects
                .into_iter()
                .flat_map(|o| o.native_streams)
                .filter_map(|s| s.package),
        ) {
            let path = p.stream.unwrap_or_else(|| "Ole10Native".into());
            if packages.insert((path.clone(), p.sha256)) {
                add(path, p.filename, p.data);
            }
        }
        for entry in c.entries {
            for child in entry.embedded_documents {
                add(format!("{}@{}", entry.path, child.offset), None, child.data);
            }
        }
        if let Some(a) = c.outlook_attachment
            && let Some(d) = a.contents
        {
            add(d.stream, a.filename, d.data);
        }
        if let Some(msg) = c.outlook_message {
            for a in msg.attachments {
                if let Some(d) = a.data {
                    add(d.stream, a.long_filename.or(a.filename), d.data);
                }
            }
        }
    } else if raw.starts_with(onenote::ONENOTE_FILE_MAGIC) {
        let note =
            onenote::analyze_onenote_bytes(raw, false).map_err(DocuCoreError::InvalidInput)?;
        for o in note.file_data_store_objects {
            if let Some(bytes) = o
                .data_offset
                .checked_add(o.size)
                .and_then(|end| raw.get(o.data_offset..end))
            {
                add(
                    format!("onenote@{}", o.data_offset),
                    o.embedded_file_name,
                    bytes.to_vec(),
                );
            }
        }
    } else if mime::looks_like_internet_message(name, raw) {
        if let Some(msg) = mime::analyze_internet_message(raw) {
            let mut parts = vec![("mime".to_string(), msg.root)];
            while let Some((path, part)) = parts.pop() {
                if part.parts.is_empty()
                    && let Some(bytes) = part.decoded_data
                {
                    add(path.clone(), part.filename, bytes);
                }
                parts.extend(
                    part.parts
                        .into_iter()
                        .enumerate()
                        .rev()
                        .map(|(i, p)| (format!("{path}/{i}"), p)),
                );
            }
        }
    } else if looks_like_tnef(raw) {
        if let Some(a) = first_ole_attachment(raw) {
            add(
                format!("tnef@{}", a.attachment_offset),
                None,
                a.payload.to_vec(),
            );
        }
    } else if let Some(obj) = ole::parse_ole_object(raw)
        && !obj.data.is_empty()
    {
        add("ole/native".into(), None, obj.data);
    }
    Ok(out)
}
