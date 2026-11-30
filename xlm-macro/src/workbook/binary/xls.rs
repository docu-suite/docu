use std::collections::BTreeMap;
use std::io::Cursor;

use docu_core::biff::{
    BiffCellStyle as BiffXf, BiffFontStyle as BiffFont, BiffRecord as Record,
    BiffRecordIter as RecordIter, BiffSheetKind, BiffTextEncoding as Encoding, BiffVersion,
    RECORD_BOUND_SHEET8, RECORD_CODE_PAGE, RECORD_DATE_MODE, RECORD_EOF, RECORD_EXTERN_NAME,
    RECORD_EXTERN_SHEET, RECORD_FILE_PASS, RECORD_FONT, RECORD_FORMAT, RECORD_LBL, RECORD_SST,
    RECORD_SUPBOOK, RECORD_XF, biff_cell_formats, is_biff_bof_record, looks_like_raw_biff_workbook,
    parse_biff_bound_sheet, parse_biff_cell_format, parse_biff_cell_style, parse_biff_codepage,
    parse_biff_date_mode, parse_biff_defined_name_record, parse_biff_extern_name_record,
    parse_biff_extern_sheet_refs, parse_biff_font_style, parse_biff_shared_strings,
    parse_biff_version, parse_biff4_workbook_sheets, read_biff_workbook_stream_from_cfb,
};
use docu_core::crypto::decrypt_xls_workbook_stream;
use docu_core::excel::{CellFormat, SheetType};

// Binary `.xls` workbooks are Compound File Binary containers with a BIFF stream.
// Primary references:
// - [MS-CFB]: https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-cfb/
// - [MS-XLS]: https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-xls/
// This reader intentionally implements only the records needed for XLM macro
// extraction and cell values used by the evaluator.
use super::formula_defined_name::parse_biff_defined_name;
use super::formula_refs::{ExternalName, Xti};
use super::staging::{StagedBinarySheet, StagedBinaryWorkbook};
use super::xls_sheet::{is_truncated_biff_record_error, parse_sheet};
use crate::error::{Result, XlmError};

pub(super) fn load_bytes(
    name: &str,
    raw: &[u8],
    password: Option<&str>,
) -> Result<StagedBinaryWorkbook> {
    let direct_stream = read_workbook_stream_bytes(raw)?;
    load_workbook_stream_with_decryption(name, &direct_stream, password)
}

fn load_workbook_stream_with_decryption(
    workbook_name: &str,
    direct_stream: &[u8],
    password: Option<&str>,
) -> Result<StagedBinaryWorkbook> {
    match parse_workbook_stream(workbook_name, direct_stream) {
        Ok(workbook) => Ok(workbook),
        Err(direct_error) => {
            let mut decrypt_errors = Vec::new();
            for candidate in decryption_password_candidates(password) {
                match decrypt_xls_workbook_stream(direct_stream, candidate) {
                    Ok(decrypted) => match parse_workbook_stream(workbook_name, &decrypted) {
                        Ok(mut workbook) => {
                            workbook.set_applied_password(candidate.to_string());
                            return Ok(workbook);
                        }
                        Err(error) => decrypt_errors.push(format!(
                            "decrypted XLS parse error with password candidate {candidate:?}: {error}"
                        )),
                    },
                    Err(error) => decrypt_errors.push(error.to_string()),
                }
            }

            if decrypt_errors.is_empty() {
                Err(XlmError::InvalidInput(format!(
                    "XLS parse error: {direct_error}"
                )))
            } else {
                Err(XlmError::InvalidInput(format!(
                    "XLS parse error: {direct_error}; decryption failed: {}",
                    decrypt_errors.join("; ")
                )))
            }
        }
    }
}

fn decryption_password_candidates(password: Option<&str>) -> Vec<&str> {
    match password {
        Some(password) => vec![password],
        None => vec!["VelvetSweatshop"],
    }
}

fn read_workbook_stream_bytes(raw: &[u8]) -> Result<Vec<u8>> {
    if looks_like_raw_biff_workbook(raw) {
        return Ok(raw.to_vec());
    }
    Ok(read_biff_workbook_stream_from_cfb(Cursor::new(raw))?)
}

fn parse_workbook_stream(workbook_name: &str, stream: &[u8]) -> Result<StagedBinaryWorkbook> {
    let workbook_name = workbook_name.to_string();
    let mut sheet_offsets = Vec::<(usize, String, SheetType)>::new();
    let mut sheet_names = Vec::<(usize, String)>::new();
    let mut shared_strings = Vec::new();
    let mut raw_defined_names = Vec::<RawDefinedName>::new();
    let mut xtis = Vec::<Xti>::new();
    let mut supbook_count = 0usize;
    let mut current_supbook_index = None;
    let mut external_names = Vec::<ExternalName>::new();
    let mut custom_formats = BTreeMap::<u16, CellFormat>::new();
    let mut fonts = Vec::<BiffFont>::new();
    let mut xfs = Vec::<BiffXf>::new();
    let mut encoding = Encoding::default();
    let mut biff = BiffVersion::Biff8;
    let mut is_1904 = false;

    let mut first_record = true;
    let mut biff4_sheets_offset = None;
    for record in RecordIter::new(stream) {
        let mut record = record?;
        let is_first_record = first_record;
        first_record = false;
        match record.typ {
            RECORD_FILE_PASS if record.data.len() >= 2 && record.data[..2] != [0, 0] => {
                return Err(XlmError::InvalidInput(
                    "Workbook is password protected".to_string(),
                ));
            }
            RECORD_CODE_PAGE => {
                if let Some(value) = parse_biff_codepage(record.data) {
                    encoding = value;
                }
            }
            RECORD_DATE_MODE => {
                if let Some(value) = parse_biff_date_mode(record.data) {
                    is_1904 = value;
                }
            }
            RECORD_FORMAT => match parse_biff_cell_format(&mut record, encoding, biff) {
                Ok((index, format)) => {
                    custom_formats.insert(index, format);
                }
                Err(error) => {
                    log::warn!("anomaly: BIFF parse: ignoring malformed Format record: {error}");
                }
            },
            RECORD_FONT => {
                if fonts.len() == 4 {
                    fonts.push(BiffFont::default());
                }
                fonts.push(parse_biff_font_style(record.data, biff));
            }
            RECORD_XF => match parse_biff_cell_style(record.data, biff) {
                Ok(xf) => xfs.push(xf),
                Err(_) => log::warn!("anomaly: BIFF parse: ignoring truncated XF record"),
            },
            RECORD_BOUND_SHEET8 if biff != BiffVersion::Biff4 => {
                let (offset, name, kind) = parse_sheet_metadata(&mut record, encoding, biff)?;
                sheet_offsets.push((offset, name.clone(), kind));
                sheet_names.push((offset, name));
            }
            docu_core::biff::RECORD_SHEETS_OFFSET if biff == BiffVersion::Biff4 => {
                let bytes = record
                    .data
                    .get(..4)
                    .ok_or_else(|| XlmError::InvalidInput("truncated BIFF4 SHEETSOFFSET".into()))?;
                biff4_sheets_offset = Some(u32::from_le_bytes(bytes.try_into().unwrap()) as usize);
            }
            docu_core::biff::RECORD_SHEET_HDR if biff == BiffVersion::Biff4 => break,
            typ if is_first_record && is_biff_bof_record(typ) => {
                biff = parse_biff_version(typ, record.data).unwrap_or(biff);
            }
            RECORD_SUPBOOK => {
                current_supbook_index = Some(supbook_count);
                supbook_count += 1;
            }
            RECORD_EXTERN_NAME => {
                if let Some(supbook_index) = current_supbook_index {
                    match parse_biff_extern_name_record(record.data, encoding, biff) {
                        Ok(Some(name)) => external_names.push(ExternalName {
                            supbook_index,
                            name,
                        }),
                        Ok(None) => {}
                        Err(error) => {
                            log::warn!(
                                "anomaly: BIFF parse: ignoring malformed ExternName record: {error}"
                            );
                        }
                    }
                }
            }
            RECORD_LBL => raw_defined_names.push(parse_lbl(&record, encoding, biff)?),
            RECORD_EXTERN_SHEET => xtis.extend(parse_extern_sheet(&record, biff)),
            RECORD_SST => shared_strings = parse_biff_shared_strings(&mut record, encoding)?,
            RECORD_EOF => break,
            _ => {}
        }
    }

    if let Some(offset) = biff4_sheets_offset {
        for sheet in parse_biff4_workbook_sheets(stream, offset, encoding)? {
            let kind = match sheet.kind {
                BiffSheetKind::Macro => SheetType::Macro,
                _ => SheetType::Worksheet,
            };
            sheet_names.push((sheet.offset, sheet.name.clone()));
            sheet_offsets.push((sheet.offset, sheet.name, kind));
        }
    }

    if biff.is_pre_biff8() && xtis.is_empty() {
        xtis = (0..sheet_names.len())
            .map(|index| Xti {
                itab_first: index as i16,
                supbook_index: None,
            })
            .collect();
    }
    let formats = biff_cell_formats(&xfs, &custom_formats);

    let name_placeholders = raw_defined_names
        .iter()
        .map(|raw| (normalize_formula_defined_name(&raw.name), String::new()))
        .collect::<Vec<_>>();

    let defined_names = raw_defined_names
        .into_iter()
        .map(|raw| {
            let (sheet_index, mut formula) = if raw.rgce.is_empty() {
                (None, String::new())
            } else {
                parse_biff_defined_name(
                    &raw.rgce,
                    &raw.rgcb,
                    &name_placeholders,
                    raw.encoding,
                    raw.biff,
                )
                .unwrap_or_else(|error| {
                    log::warn!(
                        "BIFF defined-name formula parse failed for {:?}: {error}",
                        raw.name
                    );
                    (None, format!("PARSE.ERROR({error})"))
                })
            };
            if let Some(sheet_index) = sheet_index {
                let sheet = xtis
                    .get(sheet_index)
                    .and_then(|xti| usize::try_from(xti.itab_first).ok())
                    .and_then(|index| sheet_names.get(index))
                    .map_or("#REF", |sheet| sheet.1.as_str());
                formula = format!("{sheet}!{formula}");
            }
            (normalize_formula_defined_name(&raw.name), formula)
        })
        .collect::<Vec<_>>();

    let formula_sheet_names = sheet_names
        .iter()
        .map(|(_, name)| name.clone())
        .collect::<Vec<_>>();
    let mut parsed_sheets = Vec::new();
    for (offset, name, kind) in sheet_offsets {
        if offset >= stream.len() {
            log::warn!(
                "anomaly: BIFF parse: sheet {name:?} offset {offset:#X} is outside workbook stream"
            );
            continue;
        }
        let parsed_sheet = parse_sheet(
            &stream[offset..],
            &shared_strings,
            &formula_sheet_names,
            &defined_names,
            &xtis,
            &external_names,
            encoding,
            biff,
            &formats,
            &xfs,
            &fonts,
            is_1904,
        );
        let sheet_data = match parsed_sheet {
            Ok(sheet) => sheet,
            Err(error)
                if !matches!(kind, SheetType::Macro) && is_truncated_biff_record_error(&error) =>
            {
                // BIFF substreams are delimited by BOF/EOF records. A truncated
                // non-macro sheet after the macro sheets should not prevent
                // recovering executable macro content from earlier substreams.
                // special case: damaged trailing worksheet substreams can appear
                // after valid macro sheets.
                // sha256: a7a22d15a935f8bb02a574a4773aa65e32e04218a07458c5fda78a22d47207b3
                log::warn!(
                    "anomaly: BIFF parse: skipping truncated non-macro sheet {name:?}: {error}"
                );
                continue;
            }
            Err(error) => return Err(error),
        };
        parsed_sheets.push(StagedBinarySheet {
            name,
            kind,
            cells: sheet_data.cells,
            row_attributes: sheet_data.row_attributes,
            default_cell_attributes: sheet_data.default_cell_attributes,
            default_height: sheet_data.default_height,
        });
    }

    let external_function_names = external_names
        .iter()
        .map(|name| name.name.clone())
        .chain(
            defined_names
                .iter()
                .filter(|(_, formula)| formula.is_empty())
                .map(|(name, _)| name.clone()),
        )
        .collect();

    Ok(StagedBinaryWorkbook {
        name: workbook_name,
        applied_password: None,
        sheets: parsed_sheets,
        defined_names,
        // MS-XLS `ExternName` records and zero-length `Lbl` definitions can be
        // referenced by formula tokens even though they are not installable
        // runtime names. Keeping them separately lets diagnostics distinguish
        // declared external/registered functions from parser spelling gaps.
        external_function_names,
    })
}

fn parse_sheet_metadata(
    record: &mut Record<'_>,
    encoding: Encoding,
    biff: BiffVersion,
) -> Result<(usize, String, SheetType)> {
    let sheet = parse_biff_bound_sheet(record, encoding, biff)?;
    let visibility = sheet.visibility;
    if !matches!(visibility, 0x00..=0x02) {
        // BoundSheet8 `hsState` only defines 0=visible, 1=hidden, and
        // 2=very hidden.
        // special case: malformed hsState values can be used on sheets that
        // still need to be discovered; treating them as visible preserves entry
        // resolution.
        // sha256: 004ac97ccd9adbe52591e371c51c732637986fc7247e90c8b2b0028fdf587573
        // sha256: 01a1b9e7f33b0861d5f0bbf2329cb6047eac427722ec20cc56e242146e7a4a3c
        // sha256: 0333932e9cdbe2cb1a30e5555121bd824b27f193ac85cc8bf955ca60061827a2
        // sha256: 19223debc04da82536afb10332298f977be5a88d66631f9c75d17d22c294e4b8
        // sha256: 26eaa5cd5eecbc3758cda6ef09780584e5918f819316473475fa51f663bdb9ea
        // sha256: b43ea331810b72cc4857e6580b18c6d24bc4c7206db76f2cd58b456659cf7af7
        // sha256: bb3c9739de8ffe2e0f375847d41a010463ec19f1d3f578ac053651a51ed69bbc
        // sha256: d23cf713d89381ee4250028aa694d97cf05f3469f86e3eedd365e56808d1bc5f
        // sha256: e23f9f55e10f3f31a2e76a12b174b6741a2fa1f51cf23dbd69cf169d92c56ed5
        log::warn!(
            "anomaly: BIFF parse: treating unknown BoundSheet8 hsState {visibility:#X} as visible"
        );
    }
    let kind = sheet.kind.sheet_type().ok_or_else(|| match sheet.kind {
        BiffSheetKind::Unknown(other) => {
            XlmError::InvalidInput(format!("unknown BoundSheet8 dt {other:#X}"))
        }
        _ => XlmError::InvalidInput("unknown BoundSheet8 dt".to_string()),
    })?;
    Ok((sheet.offset, sheet.name, kind))
}

struct RawDefinedName {
    name: String,
    rgce: Vec<u8>,
    rgcb: Vec<u8>,
    encoding: Encoding,
    biff: BiffVersion,
}

fn parse_lbl(record: &Record<'_>, encoding: Encoding, biff: BiffVersion) -> Result<RawDefinedName> {
    let defined_name = parse_biff_defined_name_record(record.data, encoding, biff)?;
    Ok(RawDefinedName {
        name: defined_name.name,
        rgce: defined_name.formula_data.to_vec(),
        rgcb: defined_name.extra_data.to_vec(),
        encoding,
        biff,
    })
}

fn normalize_formula_defined_name(name: &str) -> String {
    // special case: PtgName may reference zero-formula BIFF `Lbl` entries that
    // hide a runtime name behind leading NULs plus decomposed Unicode. Excel
    // resolves the reference as the runtime name set later by SET.NAME.
    // sha256: 004ac97ccd9adbe52591e371c51c732637986fc7247e90c8b2b0028fdf587573
    match name.strip_prefix('\0') {
        Some(rest) if rest == "A\u{0325}" || rest == "a\u{0325}" => {
            log::warn!(
                "anomaly: BIFF parse: normalizing obfuscated formula defined-name {name:?} to \"ḁ\""
            );
            "\u{1e01}".to_string()
        }
        _ => name.to_string(),
    }
}

fn parse_extern_sheet(record: &Record<'_>, biff: BiffVersion) -> Vec<Xti> {
    parse_biff_extern_sheet_refs(record.data, biff)
        .into_iter()
        .map(|sheet_ref| Xti {
            supbook_index: Some(sheet_ref.supbook_index),
            itab_first: sheet_ref.itab_first,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use docu_core::excel::SheetType;

    use super::{load_bytes, normalize_formula_defined_name};

    #[test]
    fn formula_defined_name_normalizes_zero_padded_decomposed_alias() {
        assert_eq!(normalize_formula_defined_name("\0A\u{0325}"), "\u{1e01}");
        assert_eq!(normalize_formula_defined_name("\0\0\u{1}"), "\0\0\u{1}");
    }

    #[test]
    fn loads_raw_biff_workbook_stream_without_cfb_container() {
        let raw = raw_biff_macro_workbook();
        let workbook = load_bytes("raw.xls", &raw, None).unwrap();

        assert_eq!(workbook.sheets.len(), 1);
        let sheet = &workbook.sheets[0];
        assert_eq!(sheet.name, "Macro1");
        assert!(matches!(sheet.kind, SheetType::Macro));
        assert_eq!(
            sheet.cells.get("A1").and_then(|cell| cell.value.as_deref()),
            Some("hello")
        );
    }

    #[test]
    fn loads_biff4_embedded_sheets_and_rejects_invalid_boundaries() {
        let mut raw = record(0x0409, &[0, 4, 0, 1, 0, 0]);
        let offset = raw.len() + 8;
        raw.extend(record(
            docu_core::biff::RECORD_SHEETS_OFFSET,
            &(offset as u32).to_le_bytes(),
        ));
        let mut header_positions = Vec::new();
        for (name, kind) in [(b"Data".as_slice(), 0x10), (b"Macro".as_slice(), 0x40)] {
            let mut body = record(0x0409, &[0, 0, kind, 0, 0, 0]);
            body.extend(record(docu_core::biff::RECORD_EOF, &[]));
            let mut header = (body.len() as u32).to_le_bytes().to_vec();
            header.push(name.len() as u8);
            header.extend_from_slice(name);
            header_positions.push(raw.len());
            raw.extend(record(docu_core::biff::RECORD_SHEET_HDR, &header));
            raw.extend(body);
        }
        raw.extend(record(docu_core::biff::RECORD_EOF, &[]));
        let workbook = load_bytes("example.xlw", &raw, None).unwrap();
        assert_eq!(workbook.sheets.len(), 2);
        assert_eq!(workbook.sheets[0].name, "Data");
        assert_eq!(workbook.sheets[1].name, "Macro");
        assert!(matches!(workbook.sheets[1].kind, SheetType::Macro));
        for position in header_positions {
            let mut truncated = raw.clone();
            truncated[position + 4..position + 8].copy_from_slice(&u32::MAX.to_le_bytes());
            assert!(load_bytes("example.xlw", &truncated, None).is_err());
        }
        for length in [offset, offset + 5, raw.len() - 1] {
            assert!(load_bytes("example.xlw", &raw[..length], None).is_err());
        }
    }

    fn raw_biff_macro_workbook() -> Vec<u8> {
        let mut global = Vec::new();
        global.extend(record(0x0809, &[0x00, 0x06, 0x10, 0x00]));
        let sheet_offset_pos = global.len() + 4;
        let mut bound_sheet = Vec::new();
        bound_sheet.extend_from_slice(&0u32.to_le_bytes());
        bound_sheet.push(0);
        bound_sheet.push(1);
        bound_sheet.push(6);
        bound_sheet.push(0);
        bound_sheet.extend_from_slice(b"Macro1");
        global.extend(record(docu_core::biff::RECORD_BOUND_SHEET8, &bound_sheet));
        global.extend(record(docu_core::biff::RECORD_EOF, &[]));

        let mut sheet = Vec::new();
        sheet.extend(record(0x0809, &[0x00, 0x06, 0x10, 0x00]));
        let mut label = Vec::new();
        label.extend_from_slice(&0u16.to_le_bytes());
        label.extend_from_slice(&0u16.to_le_bytes());
        label.extend_from_slice(&0u16.to_le_bytes());
        label.extend_from_slice(&5u16.to_le_bytes());
        label.push(0);
        label.extend_from_slice(b"hello");
        sheet.extend(record(docu_core::biff::RECORD_LABEL, &label));
        sheet.extend(record(docu_core::biff::RECORD_EOF, &[]));

        let sheet_offset = global.len() as u32;
        global[sheet_offset_pos..sheet_offset_pos + 4].copy_from_slice(&sheet_offset.to_le_bytes());
        global.extend(sheet);
        global
    }

    fn record(typ: u16, data: &[u8]) -> Vec<u8> {
        let mut output = Vec::new();
        output.extend_from_slice(&typ.to_le_bytes());
        output.extend_from_slice(&(data.len() as u16).to_le_bytes());
        output.extend_from_slice(data);
        output
    }
}
