use super::{
    ProjectMetadata, VbaProjectReference, VbaProjectReferenceKind, decode_utf16le, decode_vba_text,
    non_empty, parse_project_reference_value,
};

const REFERENCE_NAME: u16 = 0x0016;
const REFERENCE_REGISTERED: u16 = 0x000d;
const REFERENCE_PROJECT: u16 = 0x000e;
const REFERENCE_CONTROL: u16 = 0x002f;
const REFERENCE_ORIGINAL: u16 = 0x0033;

pub(super) fn merge_dir_references(
    data: &[u8],
    codepage: Option<u16>,
    metadata: &mut ProjectMetadata,
    warnings: &mut Vec<String>,
) {
    let mut reader = DirReader {
        data,
        offset: 0,
        warnings: Vec::new(),
    };
    while reader.offset < data.len() {
        let offset = reader.offset;
        match next_reference(&mut reader, codepage) {
            Ok(Some(reference)) => {
                if let Some(existing) = metadata
                    .reference_details
                    .iter_mut()
                    .find(|existing| existing.raw_value == reference.raw_value)
                {
                    existing.name = reference.name.or(existing.name.take());
                } else {
                    metadata.references.push(reference.raw_value.clone());
                    metadata.reference_details.push(reference);
                }
            }
            Ok(None) => break,
            Err(error) => {
                warnings.push(format!(
                    "VBA dir reference parsing stopped at 0x{offset:x}: {error}"
                ));
                break;
            }
        }
    }
    warnings.extend(reader.warnings);
}

fn next_reference(
    reader: &mut DirReader<'_>,
    codepage: Option<u16>,
) -> Result<Option<VbaProjectReference>, &'static str> {
    // [MS-OVBA] 2.3.4.2: PROJECTINFORMATION precedes PROJECTREFERENCES.
    // Walk record boundaries, never scan payloads for apparent reference ids.
    // PROJECTVERSION's reserved value is 4, but its payload is SIX bytes.
    // https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-ovba/29fbfea3-498d-4dac-8db1-f765213aced3
    loop {
        match reader.peek_u16()? {
            0x000f | super::MODULE_NAME => return Ok(None),
            0x0009 => {
                reader.take(12)?;
            }
            0x0001..=0x0008 | 0x000c | 0x0014 | 0x003c | 0x003d | 0x0040 | 0x004a => {
                reader.u16()?;
                reader.blob()?;
            }
            _ => break,
        }
    }
    // [MS-OVBA] 2.3.4.2.2: an optional REFERENCENAME precedes each reference.
    // https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-ovba/2e06f06a-90ca-465f-b3fc-3e17c64dc491
    let name = if reader.peek_u16()? == REFERENCE_NAME {
        reader.name(codepage)?
    } else {
        None
    };
    let mut reference = match reader.u16()? {
        REFERENCE_REGISTERED => {
            // Size is ignored on read; SizeOfLibid is authoritative.
            // https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-ovba/6c39388e-96f5-4b93-b90a-ae625a063fcf
            reader.u32()?;
            let libid = decode_vba_text(reader.blob()?, codepage);
            reader.take(6)?;
            parse_project_reference_value(VbaProjectReferenceKind::Registered, &libid)
        }
        REFERENCE_PROJECT => {
            // https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-ovba/08280eb0-d628-495c-867f-5985ed020142
            reader.u32()?;
            let absolute = decode_vba_text(reader.blob()?, codepage);
            let relative = decode_vba_text(reader.blob()?, codepage);
            let major = reader.u32()?;
            let minor = reader.u16()?;
            let libid = if absolute.is_empty() {
                relative
            } else {
                absolute
            };
            let mut reference =
                parse_project_reference_value(VbaProjectReferenceKind::Project, &libid);
            reference.path = libid
                .strip_prefix(r"*\C")
                .and_then(|path| non_empty(path.into()));
            reference.version = Some(format!("{major}.{minor}"));
            reference
        }
        REFERENCE_CONTROL => control_reference(reader, codepage, None)?,
        REFERENCE_ORIGINAL => {
            // REFERENCEORIGINAL wraps a REFERENCECONTROL, not another reference.
            // https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-ovba/3ba66994-8c7a-4634-b2da-f9331ace6686
            let original = decode_vba_text(reader.blob()?, codepage);
            if reader.u16()? != REFERENCE_CONTROL {
                return Err("REFERENCEORIGINAL is missing its REFERENCECONTROL");
            }
            control_reference(reader, codepage, Some(original))?
        }
        _ => return Err("unrecognized reference or project-information record"),
    };
    reference.name = name.or(reference.name);
    Ok(Some(reference))
}

fn control_reference(
    reader: &mut DirReader<'_>,
    codepage: Option<u16>,
    original: Option<String>,
) -> Result<VbaProjectReference, &'static str> {
    // https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-ovba/d64485fa-8562-4726-9c5e-11e8f01a81c0
    reader.u32()?;
    reader.blob()?; // Twiddled library; original/extended identifies the dependency.
    reader.take(6)?;
    let name = if reader.peek_u16()? == REFERENCE_NAME {
        reader.name(codepage)?
    } else {
        None
    };
    reader.u16()?; // Reserved3.
    reader.u32()?; // SizeExtended is ignored on read.
    let extended = decode_vba_text(reader.blob()?, codepage);
    reader.take(22)?; // Reserved4/5 and OriginalTypeLib GUID.
    let cookie = reader.u32()?;
    let mut reference = parse_project_reference_value(
        VbaProjectReferenceKind::Control,
        original.as_deref().unwrap_or(&extended),
    );
    reference.name = name;
    reference.cookie = Some(cookie.to_string());
    Ok(reference)
}

struct DirReader<'a> {
    data: &'a [u8],
    offset: usize,
    warnings: Vec<String>,
}

impl<'a> DirReader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], &'static str> {
        let end = self.offset.checked_add(len).ok_or("record size overflow")?;
        let bytes = self.data.get(self.offset..end).ok_or("truncated record")?;
        self.offset = end;
        Ok(bytes)
    }

    fn peek_u16(&self) -> Result<u16, &'static str> {
        let bytes = self
            .data
            .get(self.offset..)
            .and_then(|rest| rest.get(..2))
            .ok_or("truncated record id")?;
        Ok(u16::from_le_bytes(bytes.try_into().unwrap()))
    }

    fn u16(&mut self) -> Result<u16, &'static str> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }

    fn u32(&mut self) -> Result<u32, &'static str> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn blob(&mut self) -> Result<&'a [u8], &'static str> {
        let len = self.u32()? as usize;
        self.take(len)
    }

    fn name(&mut self, codepage: Option<u16>) -> Result<Option<String>, &'static str> {
        // https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-ovba/135dd749-c217-4d73-8549-b54e52e89945
        self.u16()?;
        let ansi = decode_vba_text(self.blob()?, codepage);
        // special case: a Mac-codepage project with registered Mac library paths
        // has REFERENCENAME followed immediately by REFERENCEREGISTERED.
        // Preserve this bounded variant, with recovery evidence, rather than
        // consuming the next reference as a Unicode name.
        // sha256: 2d731e41f45a339c98ade66b22f3412ba5c02b52a190b71f3347bcd12ca1e4e2
        if codepage == Some(10000) && self.peek_u16()? == REFERENCE_REGISTERED {
            let warning =
                "VBA dir reference name has no Unicode companion; used codepage 10000 text"
                    .to_string();
            if !self.warnings.contains(&warning) {
                self.warnings.push(warning);
            }
            return Ok(non_empty(ansi));
        }
        self.u16()?; // Reserved.
        let unicode = self.blob()?;
        if unicode.len() % 2 != 0 {
            return Err("odd UTF-16 reference name length");
        }
        Ok(non_empty(decode_utf16le(unicode)).or_else(|| non_empty(ansi)))
    }
}

#[cfg(test)]
mod tests;
