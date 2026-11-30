//! Physical directory slots and allocation tables from [MS-CFB] sections 2.3 and 2.6.
use super::*;
use crate::{DocuCoreError, Result};

#[derive(Debug, Serialize)]
pub struct CfbLayout {
    pub major_version: u16,
    pub sector_size: usize,
    pub fat: Vec<u32>,
    pub mini_fat: Vec<u32>,
    pub directory: Vec<CfbDirectorySlot>,
}

#[derive(Debug, Serialize)]
pub struct CfbDirectorySlot {
    pub id: usize,
    pub name: Option<String>,
    pub object_type: u8,
    pub reachable: bool,
    pub left: u32,
    pub right: u32,
    pub child: u32,
    pub clsid: Option<String>,
    pub created_filetime: u64,
    pub modified_filetime: u64,
    pub start_sector: u32,
    pub stream_size: u64,
}

/// Inspect directory slots in physical directory-stream order, retaining reserved FAT values.
pub fn inspect_layout(raw: &[u8]) -> Result<CfbLayout> {
    let invalid = || DocuCoreError::InvalidInput("incomplete CFB allocation tables".into());
    let h = cfb_header(raw)
        .ok_or_else(|| DocuCoreError::Unsupported("expected a CFB container".into()))?;
    if let Some(reason) = strict_cfb_preflight_error(raw) {
        return Err(DocuCoreError::InvalidInput(reason));
    }
    let mut fat = read_cfb_fat(raw, h.sector_size).ok_or_else(invalid)?;
    fat.truncate(cfb_sector_count(raw, h.sector_size));
    let mini_fat = read_cfb_minifat(raw, h.sector_size, &fat).ok_or_else(invalid)?;
    let start = read_u32_le(raw, 48).ok_or_else(invalid)?;
    let stream = read_cfb_chain(raw, h.sector_size, &fat, start, None);
    if stream.is_empty() {
        return Err(invalid());
    }
    let mut directory: Vec<_> = stream
        .chunks_exact(128)
        .enumerate()
        .map(|(id, e)| CfbDirectorySlot {
            id,
            name: read_cfb_directory_name(e),
            object_type: e[66],
            reachable: false,
            left: read_u32_le(e, 68).unwrap(),
            right: read_u32_le(e, 72).unwrap(),
            child: read_u32_le(e, 76).unwrap(),
            clsid: parse_directory_clsid(&e[80..96]),
            created_filetime: read_u64_le(e, 100).unwrap(),
            modified_filetime: read_u64_le(e, 108).unwrap(),
            start_sector: read_u32_le(e, 116).unwrap(),
            stream_size: if h.major_version == 3 {
                u64::from(read_u32_le(e, 120).unwrap())
            } else {
                read_u64_le(e, 120).unwrap()
            },
        })
        .collect();
    if let Some(root) = directory.first_mut().filter(|r| r.object_type == 5) {
        root.reachable = true;
        let mut pending = vec![root.child];
        while let Some(id) = pending.pop() {
            let Some(e) = directory.get_mut(id as usize) else {
                continue;
            };
            if e.reachable || !matches!(e.object_type, 1 | 2) {
                continue;
            }
            e.reachable = true;
            pending.extend([e.left, e.right]);
            if e.object_type == 1 {
                pending.push(e.child);
            }
        }
    }
    Ok(CfbLayout {
        major_version: h.major_version,
        sector_size: h.sector_size,
        fat,
        mini_fat,
        directory,
    })
}

/// Read a reachable stream by path. Do not allocate the size claimed by an unchecked entry.
pub fn read_named_stream(raw: &[u8], path: &str) -> Result<Vec<u8>> {
    if !looks_like_cfb(raw) {
        return Err(DocuCoreError::Unsupported(
            "expected a CFB container".into(),
        ));
    }
    let mut c = cfb::CompoundFile::open(Cursor::new(raw))?;
    let mut s = c.open_stream(path)?;
    let limit = raw.len().min(MAX_CFB_STORED_STREAM_BYTES);
    if s.len() > limit as u64 {
        return Err(DocuCoreError::InvalidInput(
            "CFB stream exceeds extraction limit".into(),
        ));
    }
    let mut bytes = Vec::new();
    if read_to_end_with_limit(&mut s, limit, &mut bytes)? {
        return Err(DocuCoreError::InvalidInput(
            "CFB stream exceeds extraction limit".into(),
        ));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn layout_preserves_physical_slots_and_distinguishes_orphans() {
        let mut c = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
        c.create_stream("/Example")
            .unwrap()
            .write_all(b"data")
            .unwrap();
        let mut raw = c.into_inner().into_inner();
        let layout = inspect_layout(&raw).unwrap();
        let child = layout.directory[0].child as usize;
        assert_eq!(layout.directory[child].name.as_deref(), Some("Example"));
        assert!(layout.directory[child].reachable);
        assert!(
            layout
                .directory
                .iter()
                .any(|s| s.object_type == 0 && !s.reachable)
        );
        assert_eq!(layout.fat.len(), cfb_sector_count(&raw, layout.sector_size));
        assert_eq!(read_named_stream(&raw, "/Example").unwrap(), b"data");
        let dir = (read_u32_le(&raw, 48).unwrap() as usize + 1) * layout.sector_size;
        raw[dir + 76..dir + 80].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(!inspect_layout(&raw).unwrap().directory[child].reachable);
    }
}
