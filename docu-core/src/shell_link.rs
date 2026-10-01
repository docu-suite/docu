#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShellLinkInfo {
    pub target_path: Option<String>,
    pub relative_path: Option<String>,
    pub arguments: Option<String>,
    pub icon_location: Option<String>,
}

pub fn looks_like_shell_link(bytes: &[u8]) -> bool {
    bytes.len() >= SHELL_LINK_HEADER_SIZE
        && read_u32_le(bytes, 0) == Some(SHELL_LINK_HEADER_SIZE as u32)
        && bytes.get(4..20) == Some(SHELL_LINK_CLSID_BYTES)
}

pub fn parse_shell_link(bytes: &[u8]) -> Option<ShellLinkInfo> {
    // [MS-SHLLINK] 2.1 ShellLinkHeader: HeaderSize is 0x4c, followed by the
    // little-endian Shell Link CLSID 00021401-0000-0000-C000-000000000046 and
    // LinkFlags at offset 0x14. Parse only the spec-defined structures needed
    // for structural reporting and exact CVE predicates.
    if !looks_like_shell_link(bytes) {
        return None;
    }
    let flags = read_u32_le(bytes, 0x14)?;
    let unicode = flags & SHELL_LINK_FLAG_IS_UNICODE != 0;
    let mut offset = SHELL_LINK_HEADER_SIZE;

    if flags & SHELL_LINK_FLAG_HAS_LINK_TARGET_ID_LIST != 0 {
        let id_list_size = read_u16_le(bytes, offset)? as usize;
        offset = offset.checked_add(2)?.checked_add(id_list_size)?;
        if offset > bytes.len() {
            return None;
        }
    }

    let mut target_path = None;
    if flags & SHELL_LINK_FLAG_HAS_LINK_INFO != 0 {
        let link_info_size = read_u32_le(bytes, offset)? as usize;
        let link_info = bytes.get(offset..offset.checked_add(link_info_size)?)?;
        target_path = parse_shell_link_info_target(link_info);
        offset = offset.checked_add(link_info_size)?;
    }

    let mut relative_path = None;
    let mut arguments = None;
    let mut icon_location = None;
    for (flag, capture_icon) in [
        (SHELL_LINK_FLAG_HAS_NAME, false),
        (SHELL_LINK_FLAG_HAS_RELATIVE_PATH, false),
        (SHELL_LINK_FLAG_HAS_WORKING_DIR, false),
        (SHELL_LINK_FLAG_HAS_ARGUMENTS, false),
        (SHELL_LINK_FLAG_HAS_ICON_LOCATION, true),
    ] {
        if flags & flag == 0 {
            continue;
        }
        let (value, next_offset) = parse_shell_link_string_data(bytes, offset, unicode)?;
        offset = next_offset;
        if flag == SHELL_LINK_FLAG_HAS_RELATIVE_PATH {
            relative_path = Some(value.clone());
        }
        if flag == SHELL_LINK_FLAG_HAS_ARGUMENTS {
            arguments = Some(value.clone());
        }
        if capture_icon {
            icon_location = Some(value);
        }
    }

    Some(ShellLinkInfo {
        target_path,
        relative_path,
        arguments,
        icon_location,
    })
}

pub fn shell_link_standard_end_offset(bytes: &[u8]) -> Option<usize> {
    // [MS-SHLLINK] 2.5 ExtraData ends with a 4-byte TerminalBlock whose value
    // is zero. Return the offset just after that terminal block so exploit
    // detectors can reason about appended non-LNK payloads without treating
    // arbitrary bytes as part of the Shell Link structure.
    if !looks_like_shell_link(bytes) {
        return None;
    }
    let flags = read_u32_le(bytes, 0x14)?;
    let unicode = flags & SHELL_LINK_FLAG_IS_UNICODE != 0;
    let mut offset = SHELL_LINK_HEADER_SIZE;

    if flags & SHELL_LINK_FLAG_HAS_LINK_TARGET_ID_LIST != 0 {
        let id_list_size = read_u16_le(bytes, offset)? as usize;
        offset = offset.checked_add(2)?.checked_add(id_list_size)?;
        if offset > bytes.len() {
            return None;
        }
    }

    if flags & SHELL_LINK_FLAG_HAS_LINK_INFO != 0 {
        let link_info_size = read_u32_le(bytes, offset)? as usize;
        offset = offset.checked_add(link_info_size)?;
        if offset > bytes.len() {
            return None;
        }
    }

    for flag in [
        SHELL_LINK_FLAG_HAS_NAME,
        SHELL_LINK_FLAG_HAS_RELATIVE_PATH,
        SHELL_LINK_FLAG_HAS_WORKING_DIR,
        SHELL_LINK_FLAG_HAS_ARGUMENTS,
        SHELL_LINK_FLAG_HAS_ICON_LOCATION,
    ] {
        if flags & flag == 0 {
            continue;
        }
        let (_value, next_offset) = parse_shell_link_string_data(bytes, offset, unicode)?;
        offset = next_offset;
    }

    loop {
        let block_size = read_u32_le(bytes, offset)? as usize;
        if block_size == 0 {
            return Some(offset.checked_add(4)?);
        }
        if block_size < 8 {
            return None;
        }
        offset = offset.checked_add(block_size)?;
        if offset > bytes.len() {
            return None;
        }
    }
}

const SHELL_LINK_HEADER_SIZE: usize = 0x4c;
const SHELL_LINK_CLSID_BYTES: &[u8] = &[
    0x01, 0x14, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];
const SHELL_LINK_FLAG_HAS_LINK_TARGET_ID_LIST: u32 = 0x0000_0001;
const SHELL_LINK_FLAG_HAS_LINK_INFO: u32 = 0x0000_0002;
const SHELL_LINK_FLAG_HAS_NAME: u32 = 0x0000_0004;
const SHELL_LINK_FLAG_HAS_RELATIVE_PATH: u32 = 0x0000_0008;
const SHELL_LINK_FLAG_HAS_WORKING_DIR: u32 = 0x0000_0010;
const SHELL_LINK_FLAG_HAS_ARGUMENTS: u32 = 0x0000_0020;
const SHELL_LINK_FLAG_HAS_ICON_LOCATION: u32 = 0x0000_0040;
const SHELL_LINK_FLAG_IS_UNICODE: u32 = 0x0000_0080;
const LINK_INFO_FLAG_VOLUME_ID_AND_LOCAL_BASE_PATH: u32 = 0x0000_0001;
const LINK_INFO_FLAG_COMMON_NETWORK_RELATIVE_LINK_AND_PATH_SUFFIX: u32 = 0x0000_0002;

fn parse_shell_link_info_target(link_info: &[u8]) -> Option<String> {
    if let Some(target) = parse_shell_link_info_local_target(link_info) {
        return Some(target);
    }
    // [MS-SHLLINK] 2.3 LinkInfo: when LinkInfoFlags has
    // CommonNetworkRelativeLinkAndPathSuffix, CommonNetworkRelativeLinkOffset
    // points at a CommonNetworkRelativeLink structure and CommonPathSuffix can
    // add the file name beneath the network share.
    if link_info.len() < 0x1c {
        return None;
    }
    let link_info_flags = read_u32_le(link_info, 0x08)?;
    if link_info_flags & LINK_INFO_FLAG_COMMON_NETWORK_RELATIVE_LINK_AND_PATH_SUFFIX == 0 {
        return None;
    }
    let network_offset = read_u32_le(link_info, 0x14)? as usize;
    let suffix_offset = read_u32_le(link_info, 0x18)? as usize;
    let network = parse_common_network_relative_link(link_info.get(network_offset..)?)?;
    let suffix = read_nul_terminated_ansi(link_info, suffix_offset).unwrap_or_default();
    Some(join_unc_target(&network, &suffix))
}

fn parse_shell_link_info_local_target(link_info: &[u8]) -> Option<String> {
    // [MS-SHLLINK] 2.3 LinkInfo: when VolumeIDAndLocalBasePath is set,
    // LocalBasePathOffset points to an ANSI path; LinkInfoHeaderSize >= 0x24
    // adds LocalBasePathOffsetUnicode and CommonPathSuffixOffsetUnicode.
    if link_info.len() < 0x1c {
        return None;
    }
    let link_info_flags = read_u32_le(link_info, 0x08)?;
    if link_info_flags & LINK_INFO_FLAG_VOLUME_ID_AND_LOCAL_BASE_PATH == 0 {
        return None;
    }
    let header_size = read_u32_le(link_info, 0x04)? as usize;
    let ansi_base_offset = read_u32_le(link_info, 0x10)? as usize;
    let ansi_suffix_offset = read_u32_le(link_info, 0x18)? as usize;
    let base = if header_size >= 0x24 && link_info.len() >= 0x24 {
        let unicode_base_offset = read_u32_le(link_info, 0x1c)? as usize;
        read_nul_terminated_utf16le(link_info, unicode_base_offset)
            .or_else(|| read_nul_terminated_ansi(link_info, ansi_base_offset))?
    } else {
        read_nul_terminated_ansi(link_info, ansi_base_offset)?
    };
    let suffix = if header_size >= 0x24 && link_info.len() >= 0x24 {
        let unicode_suffix_offset = read_u32_le(link_info, 0x20)? as usize;
        read_nul_terminated_utf16le(link_info, unicode_suffix_offset)
            .or_else(|| read_nul_terminated_ansi(link_info, ansi_suffix_offset))
            .unwrap_or_default()
    } else {
        read_nul_terminated_ansi(link_info, ansi_suffix_offset).unwrap_or_default()
    };
    Some(join_local_target(&base, &suffix))
}

fn parse_common_network_relative_link(bytes: &[u8]) -> Option<String> {
    // [MS-SHLLINK] 2.3.2 CommonNetworkRelativeLink: NetNameOffset points to
    // the network share name. If the offset is greater than 0x14, Unicode
    // offset fields are present and should be preferred.
    if bytes.len() < 0x14 {
        return None;
    }
    let size = read_u32_le(bytes, 0)? as usize;
    if size < 0x14 || size > bytes.len() {
        return None;
    }
    let net_name_offset = read_u32_le(bytes, 0x08)? as usize;
    if net_name_offset > 0x14 && bytes.len() >= 0x18 {
        let unicode_offset = read_u32_le(bytes, 0x14)? as usize;
        if unicode_offset > 0 && unicode_offset < size {
            if let Some(value) = read_nul_terminated_utf16le(bytes, unicode_offset) {
                return Some(value);
            }
        }
    }
    read_nul_terminated_ansi(bytes, net_name_offset)
}

fn parse_shell_link_string_data(
    bytes: &[u8],
    offset: usize,
    unicode: bool,
) -> Option<(String, usize)> {
    // [MS-SHLLINK] 2.4 StringData entries are length-prefixed strings. The
    // CountCharacters field is followed by UTF-16LE text when IsUnicode is set,
    // otherwise by single-byte text.
    let count = read_u16_le(bytes, offset)? as usize;
    let data_start = offset.checked_add(2)?;
    if unicode {
        let byte_len = count.checked_mul(2)?;
        let data = bytes.get(data_start..data_start.checked_add(byte_len)?)?;
        let units = data
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .collect::<Vec<_>>();
        let value = String::from_utf16_lossy(&units);
        Some((value, data_start + byte_len))
    } else {
        let data = bytes.get(data_start..data_start.checked_add(count)?)?;
        let value = data.iter().map(|byte| *byte as char).collect::<String>();
        Some((value, data_start + count))
    }
}

fn join_unc_target(network: &str, suffix: &str) -> String {
    let network = network.trim_end_matches(['\\', '/']);
    let suffix = suffix.trim_matches(['\\', '/']);
    if suffix.is_empty() {
        network.to_string()
    } else {
        format!("{network}\\{suffix}")
    }
}

fn join_local_target(base: &str, suffix: &str) -> String {
    let suffix = suffix.trim_matches(['\\', '/']);
    if suffix.is_empty() || base.ends_with(suffix) {
        base.to_string()
    } else {
        format!("{}\\{}", base.trim_end_matches(['\\', '/']), suffix)
    }
}

fn read_nul_terminated_ansi(bytes: &[u8], offset: usize) -> Option<String> {
    let data = bytes.get(offset..)?;
    let end = data
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(data.len());
    if end == 0 {
        return None;
    }
    Some(data[..end].iter().map(|byte| *byte as char).collect())
}

fn read_nul_terminated_utf16le(bytes: &[u8], offset: usize) -> Option<String> {
    let mut units = Vec::new();
    let mut chunks = bytes.get(offset..)?.chunks_exact(2);
    for chunk in &mut chunks {
        let unit = u16::from_le_bytes([chunk[0], chunk[1]]);
        if unit == 0 {
            break;
        }
        units.push(unit);
    }
    if units.is_empty() {
        return None;
    }
    Some(String::from_utf16_lossy(&units))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let chunk = bytes.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_le_bytes(chunk.try_into().ok()?))
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let chunk = bytes.get(offset..offset.checked_add(2)?)?;
    Some(u16::from_le_bytes(chunk.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_shell_link_header() {
        let mut bytes = vec![0; SHELL_LINK_HEADER_SIZE];
        bytes[0..4].copy_from_slice(&(SHELL_LINK_HEADER_SIZE as u32).to_le_bytes());
        bytes[4..20].copy_from_slice(SHELL_LINK_CLSID_BYTES);

        assert!(looks_like_shell_link(&bytes));
        assert!(parse_shell_link(&bytes).is_some());
    }
}
