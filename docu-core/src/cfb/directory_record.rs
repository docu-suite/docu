//! Physical fields of a fixed-size [MS-CFB] 2.6.1 directory entry.

use std::array::from_fn;

use super::{parse_directory_clsid, read_cfb_directory_name};

const ENTRY_BYTES: usize = 128;

pub(super) struct DirectoryRecord<'a>(&'a [u8; ENTRY_BYTES]);

impl<'a> DirectoryRecord<'a> {
    pub(super) fn iter(stream: &'a [u8]) -> impl Iterator<Item = Self> {
        stream.as_chunks::<ENTRY_BYTES>().0.iter().map(Self)
    }

    fn field<const START: usize, const N: usize>(&self) -> [u8; N] {
        const { assert!(START + N <= ENTRY_BYTES) };
        from_fn(|index| self.0[START + index])
    }

    pub(super) fn name(&self) -> Option<String> {
        read_cfb_directory_name(self.0)
    }

    pub(super) fn object_type(&self) -> u8 {
        self.0[66]
    }
    pub(super) fn left(&self) -> u32 {
        u32::from_le_bytes(self.field::<68, 4>())
    }
    pub(super) fn right(&self) -> u32 {
        u32::from_le_bytes(self.field::<72, 4>())
    }
    pub(super) fn child(&self) -> u32 {
        u32::from_le_bytes(self.field::<76, 4>())
    }
    pub(super) fn clsid(&self) -> Option<String> {
        parse_directory_clsid(&self.0[80..96])
    }
    pub(super) fn created_filetime(&self) -> u64 {
        u64::from_le_bytes(self.field::<100, 8>())
    }
    pub(super) fn modified_filetime(&self) -> u64 {
        u64::from_le_bytes(self.field::<108, 8>())
    }
    pub(super) fn start_sector(&self) -> u32 {
        u32::from_le_bytes(self.field::<116, 4>())
    }

    pub(super) fn stream_size(&self, major_version: u16) -> u64 {
        // Version 3 readers must ignore the high word, even if a writer set it.
        if major_version == 3 {
            u32::from_le_bytes(self.field::<120, 4>()) as u64
        } else {
            u64::from_le_bytes(self.field::<120, 8>())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_controls_the_width_of_stream_size() {
        let mut bytes = [0; ENTRY_BYTES];
        bytes[120..128].copy_from_slice(&0x1_0000_0007u64.to_le_bytes());
        let record = DirectoryRecord(&bytes);
        assert_eq!(record.stream_size(3), 7);
        assert_eq!(record.stream_size(4), 0x1_0000_0007);
        assert_eq!(DirectoryRecord::iter(&bytes[..ENTRY_BYTES - 1]).count(), 0);
    }
}
