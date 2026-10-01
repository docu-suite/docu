use std::fmt::Write;

// BIFF and XLSB formulas are Reverse Polish Notation token streams. Token
// opcodes and operand payloads are described in:
// - [MS-XLS] 2.5.198, Ptg token records
// - [MS-XLSB] 2.5.97, binary formula tokens
// Specification landing pages:
// - https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-xls/
// - https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-xlsb/

use crate::error::{Result, XlmError};
use docu_core::biff::{BiffTextEncoding as Encoding, BiffVersion, parse_biff_cell_parsed_formula};

use super::formula_biff_recovery::{is_biff_ref_token, pre_biff8_namex_padding_recovery};
use super::formula_functions::parse_function_call;
use super::formula_refs::{ExternalName, Xti, external_name_by_xti, sheet_by_index, sheet_by_xti};
use super::formula_stack::{insert_at_stack_head, parse_biff_attr, push_binary_operator};
use super::formula_support::{
    biff8_column_index, ensure, error_literal, parse_biff_array_constant_payload,
    parse_biff_ptg_str_payload, push_biff8_ref, push_column, push_formula_string_literal,
    push_pre_biff8_3d_ref, read_f64, read_u16, read_u32, stack_error,
};

pub(super) fn parse_biff_cell_formula(
    rgce_with_len: &[u8],
    sheets: &[String],
    names: &[(String, String)],
    xtis: &[Xti],
    external_names: &[ExternalName],
    encoding: Encoding,
    biff: BiffVersion,
) -> Result<String> {
    let parsed = parse_biff_cell_parsed_formula(rgce_with_len)?;
    let mut rgcb = parsed.extra_data;
    parse_biff_tokens(
        parsed.token_data,
        &mut rgcb,
        sheets,
        names,
        xtis,
        external_names,
        encoding,
        biff,
    )
}

// MS-XLS 2.5.198.3 `CellParsedFormula` token stream.
fn parse_biff_tokens(
    mut rgce: &[u8],
    rgcb: &mut &[u8],
    sheets: &[String],
    names: &[(String, String)],
    xtis: &[Xti],
    external_names: &[ExternalName],
    encoding: Encoding,
    biff: BiffVersion,
) -> Result<String> {
    let mut stack = Vec::new();
    let mut formula = String::with_capacity(rgce.len());
    while !rgce.is_empty() {
        let ptg = rgce[0];
        rgce = &rgce[1..];
        match ptg {
            0x3a | 0x5a | 0x7a => {
                let (sheet, row, col) = if biff.is_pre_biff8() {
                    ensure(rgce, 17, "PtgRef3d")?;
                    let sheet_idx = read_u16(&rgce[10..12]) as usize;
                    let row = read_u16(&rgce[14..16]);
                    let col = rgce[16] as u16;
                    rgce = &rgce[17..];
                    (sheet_by_index(sheets, sheet_idx), row, col)
                } else {
                    ensure(rgce, 6, "PtgRef3d")?;
                    let ixti = read_u16(&rgce[0..2]) as usize;
                    let row = read_u16(&rgce[2..]);
                    let col = read_u16(&rgce[4..]);
                    rgce = &rgce[6..];
                    (sheet_by_xti(sheets, xtis, ixti), row, col)
                };
                stack.push(formula.len());
                formula.push_str(sheet);
                formula.push('!');
                if biff.is_pre_biff8() {
                    push_pre_biff8_3d_ref(row, col, &mut formula);
                } else {
                    push_biff8_ref(row as u32, col, &mut formula);
                }
            }
            0x3b | 0x5b | 0x7b => {
                let (sheet, row_first, row_last, col_first, col_last) = if biff.is_pre_biff8() {
                    ensure(rgce, 20, "PtgArea3d")?;
                    let sheet_idx = read_u16(&rgce[10..12]) as usize;
                    let row_first = read_u16(&rgce[14..16]) as u32 & 0x3FFF;
                    let row_last = read_u16(&rgce[16..18]) as u32 & 0x3FFF;
                    let col_first = rgce[18] as u32;
                    let col_last = rgce[19] as u32;
                    rgce = &rgce[20..];
                    (
                        sheet_by_index(sheets, sheet_idx),
                        row_first,
                        row_last,
                        biff8_column_index(col_first as u16) as u32,
                        biff8_column_index(col_last as u16) as u32,
                    )
                } else {
                    ensure(rgce, 10, "PtgArea3d")?;
                    let ixti = read_u16(&rgce[0..2]) as usize;
                    let row_first = read_u16(&rgce[2..4]) as u32;
                    let row_last = read_u16(&rgce[4..6]) as u32;
                    let col_first = read_u16(&rgce[6..8]) as u32;
                    let col_last = read_u16(&rgce[8..10]) as u32;
                    rgce = &rgce[10..];
                    (
                        sheet_by_xti(sheets, xtis, ixti),
                        row_first,
                        row_last,
                        col_first,
                        col_last,
                    )
                };
                stack.push(formula.len());
                formula.push_str(sheet);
                formula.push('!');
                push_biff8_ref(row_first, col_first as u16, &mut formula);
                formula.push(':');
                push_biff8_ref(row_last, col_last as u16, &mut formula);
            }
            0x3c | 0x5c | 0x7c => {
                ensure(rgce, 6, "PtgRefErr3d")?;
                let ixti = read_u16(&rgce[0..2]) as usize;
                stack.push(formula.len());
                formula.push_str(sheet_by_xti(sheets, xtis, ixti));
                formula.push_str("!#REF!");
                rgce = &rgce[6..];
            }
            0x3d | 0x5d | 0x7d => {
                ensure(rgce, 10, "PtgAreaErr3d")?;
                let ixti = read_u16(&rgce[0..2]) as usize;
                stack.push(formula.len());
                formula.push_str(sheet_by_xti(sheets, xtis, ixti));
                formula.push_str("!#REF!");
                rgce = &rgce[10..];
            }
            0x01 => {
                ensure(rgce, 4, "PtgExp")?;
                log::warn!("anomaly: formula parse: ignoring PtgExp shared/array anchor");
                stack.push(formula.len());
                rgce = &rgce[4..];
            }
            0x03..=0x11 => push_binary_operator(&mut formula, &mut stack, ptg)?,
            0x12 => insert_at_stack_head(&mut formula, &stack, '+')?,
            0x13 => insert_at_stack_head(&mut formula, &stack, '-')?,
            0x14 => formula.push('%'),
            0x15 => {
                let start = *stack.last().ok_or_else(stack_error)?;
                formula.insert(start, '(');
                formula.push(')');
            }
            0x16 => stack.push(formula.len()),
            0x17 => {
                stack.push(formula.len());
                let (value, consumed) = parse_biff_ptg_str_payload(rgce, encoding, biff)?;
                push_formula_string_literal(&mut formula, &value);
                rgce = &rgce[consumed..];
            }
            0x18 => {
                ensure(rgce, 5, "PtgExtend")?;
                rgce = &rgce[5..];
            }
            0x19 => parse_biff_attr(&mut rgce, &mut formula, &mut stack)?,
            0x1C => {
                ensure(rgce, 1, "PtgErr")?;
                stack.push(formula.len());
                formula.push_str(error_literal(rgce[0])?);
                rgce = &rgce[1..];
            }
            0x1D => {
                ensure(rgce, 1, "PtgBool")?;
                stack.push(formula.len());
                formula.push_str(if rgce[0] == 0 { "FALSE" } else { "TRUE" });
                rgce = &rgce[1..];
            }
            0x1E => {
                ensure(rgce, 2, "PtgInt")?;
                stack.push(formula.len());
                write!(&mut formula, "{}", read_u16(rgce)).expect("write to String");
                rgce = &rgce[2..];
            }
            0x1F => {
                ensure(rgce, 8, "PtgNum")?;
                stack.push(formula.len());
                write!(&mut formula, "{}", read_f64(rgce)).expect("write to String");
                rgce = &rgce[8..];
            }
            0x20 | 0x40 | 0x60 => {
                ensure(rgce, 7, "PtgArray")?;
                stack.push(formula.len());
                formula.push_str(&parse_biff_array_constant_payload(
                    rgcb,
                    encoding,
                    "PtgArray.rgcb",
                )?);
                rgce = &rgce[7..];
            }
            0x26 | 0x46 | 0x66 => {
                // MS-XLS 2.5.198.65 `PtgMemArea` is metadata; operand tokens
                // follow in normal RPN order.
                // special case: mass-selection formulas may include PtgMemArea
                // before the operands that build the callable expression.
                // sha256: e097ee9a962b465405282fd3b73a8fc3a7dc9a58e282e261b2147c41c1c31fc7
                ensure(rgce, 6, "PtgMemArea")?;
                rgce = &rgce[6..];
            }
            0x29 | 0x49 | 0x69 => {
                // MS-XLS 2.5.198.66 `PtgMemFunc` wraps a nested token stream
                // that acts as one operand for the following function token.
                ensure(rgce, 2, "PtgMemFunc.cce")?;
                let cce = read_u16(rgce) as usize;
                ensure(&rgce[2..], cce, "PtgMemFunc.rgce")?;
                let nested = parse_biff_tokens(
                    &rgce[2..2 + cce],
                    rgcb,
                    sheets,
                    names,
                    xtis,
                    external_names,
                    encoding,
                    biff,
                )?;
                stack.push(formula.len());
                formula.push_str(&nested);
                rgce = &rgce[2 + cce..];
            }
            0x21 if stack.len() == 1 && rgce.first().is_some_and(|ptg| is_biff_ref_token(*ptg)) => {
                // special case: some formulas place a stray PtgFunc marker between
                // a flag-bearing CALL token and the following operand group.
                // sha256: b2575ba3b300cd52dd323f3c66b8a39958d4d686abaa3997f9e80cead8e30af5
            }
            0x21 | 0x22 | 0x41 | 0x42 | 0x61 | 0x62 => {
                parse_function_call(ptg, &mut rgce, &mut formula, &mut stack)?
            }
            0x23 | 0x43 | 0x63 => {
                let iname = if biff.is_pre_biff8() {
                    // MS-XLS 2.5.198 `PtgName` stores a shorter defined-name
                    // index and legacy reserved bytes in BIFF2-BIFF5 streams.
                    // Treating it like the BIFF8 four-byte form desynchronizes
                    // the remaining RPN tokens.
                    ensure(rgce, 14, "PtgName")?;
                    let iname = read_u16(rgce) as usize;
                    rgce = &rgce[14..];
                    iname
                } else {
                    ensure(rgce, 4, "PtgName")?;
                    let iname = read_u32(rgce) as usize;
                    rgce = &rgce[4..];
                    iname
                };
                stack.push(formula.len());
                formula.push_str(
                    iname
                        .checked_sub(1)
                        .and_then(|i| names.get(i))
                        .map_or("#REF!", |name| name.0.as_str()),
                );
            }
            0x24 | 0x44 | 0x64 => {
                stack.push(formula.len());
                if biff.is_pre_biff8() {
                    ensure(rgce, 3, "PtgRef")?;
                    let rw_raw = read_u16(rgce);
                    let row = (rw_raw & 0x3FFF) + 1;
                    let col = rgce[2];
                    if rw_raw & 0x4000 == 0 {
                        formula.push('$');
                    }
                    push_column(col as u32, &mut formula);
                    if rw_raw & 0x8000 == 0 {
                        formula.push('$');
                    }
                    write!(&mut formula, "{row}").expect("write to String");
                    rgce = &rgce[3..];
                } else {
                    ensure(rgce, 4, "PtgRef")?;
                    let row = read_u16(rgce) + 1;
                    let col = read_u16(&rgce[2..4]);
                    push_biff8_ref(row as u32 - 1, col, &mut formula);
                    rgce = &rgce[4..];
                }
            }
            0x25 | 0x45 | 0x65 => {
                stack.push(formula.len());
                if biff.is_pre_biff8() {
                    ensure(rgce, 6, "PtgArea")?;
                    let row_first = (read_u16(&rgce[0..2]) & 0x3FFF) as u32 + 1;
                    let row_last = (read_u16(&rgce[2..4]) & 0x3FFF) as u32 + 1;
                    let col_first = rgce[4] as u32;
                    let col_last = rgce[5] as u32;
                    formula.push('$');
                    push_column(col_first, &mut formula);
                    write!(&mut formula, "${row_first}:$").expect("write to String");
                    push_column(col_last, &mut formula);
                    write!(&mut formula, "${row_last}").expect("write to String");
                    rgce = &rgce[6..];
                } else {
                    ensure(rgce, 8, "PtgArea")?;
                    push_biff8_ref(
                        read_u16(&rgce[0..2]) as u32,
                        read_u16(&rgce[4..6]),
                        &mut formula,
                    );
                    formula.push(':');
                    push_biff8_ref(
                        read_u16(&rgce[2..4]) as u32,
                        read_u16(&rgce[6..8]),
                        &mut formula,
                    );
                    rgce = &rgce[8..];
                }
            }
            0x2A | 0x4A | 0x6A => {
                let len = if biff.is_pre_biff8() { 3 } else { 4 };
                ensure(rgce, len, "PtgRefErr")?;
                stack.push(formula.len());
                formula.push_str("#REF!");
                rgce = &rgce[len..];
            }
            0x2B | 0x4B | 0x6B => {
                let len = if biff.is_pre_biff8() { 6 } else { 8 };
                ensure(rgce, len, "PtgAreaErr")?;
                stack.push(formula.len());
                formula.push_str("#REF!");
                rgce = &rgce[len..];
            }
            0x39 | 0x59 | 0x79 => {
                if biff.is_pre_biff8()
                    && let Some(recovery) = pre_biff8_namex_padding_recovery(rgce)
                {
                    // special case: legacy external-name formulas can carry a
                    // padding/cache PtgNameX-shaped blob before the real token
                    // stream or unresolved external-name operand.
                    // sha256: 4bc6a6f21faf6554f17584da1d52bb68152ca1333d92e752f3733b97d23bf617
                    // sha256: cc79704fe9b793ad9b09ab71faa5c2cc363d641b0928dadcf9673335eed1cbf9
                    rgce = &rgce[recovery.skip..];
                    if recovery.push_placeholder {
                        stack.push(formula.len());
                        formula.push_str("#NAME?");
                    }
                } else if biff.is_pre_biff8() {
                    // MS-XLS pre-BIFF8 `PtgNameX` uses the old two-byte
                    // external-name index form. The loader does not yet model
                    // the corresponding legacy ExternName table, so keep the
                    // reference explicit as an unresolved name.
                    ensure(rgce, 2, "PtgNameX")?;
                    stack.push(formula.len());
                    formula.push_str("#NAME?");
                    rgce = &rgce[2..];
                } else {
                    ensure(rgce, 6, "PtgNameX")?;
                    let ixti = read_u16(&rgce[0..2]) as usize;
                    let name_index = read_u32(&rgce[2..6]) as usize;
                    stack.push(formula.len());
                    formula.push_str(
                        external_name_by_xti(xtis, external_names, ixti, name_index)
                            .unwrap_or("[PtgNameX]"),
                    );
                    rgce = &rgce[6..];
                }
            }
            other => {
                return Err(XlmError::InvalidInput(format!(
                    "unsupported BIFF formula token 0x{other:02X}"
                )));
            }
        }
    }

    if stack.len() == 1 {
        Ok(formula)
    } else {
        Err(XlmError::InvalidInput(format!(
            "invalid formula stack size {}",
            stack.len()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::{BiffVersion, parse_biff_cell_formula};
    use docu_core::biff::BiffTextEncoding as Encoding;

    #[test]
    fn biff8_3d_area_uses_xti_sheet_mapping() {
        let sheets = vec!["Wrong".to_string(), "Right".to_string()];
        let xtis = vec![super::Xti {
            supbook_index: None,
            itab_first: 1,
        }];
        let formula = parse_biff_cell_formula(
            &[
                11, 0,    // cce
                0x3b, // PtgArea3d
                0, 0, // ixti
                0, 0, // first row
                1, 0, // last row
                0, 0, // first col
                1, 0, // last col
            ],
            &sheets,
            &[],
            &xtis,
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();

        assert_eq!(formula, "Right!$A$1:$B$2");
    }

    #[test]
    fn biff8_cell_formula_array_token_uses_trailing_payload() {
        let formula = parse_biff_cell_formula(
            &[
                8, 0, // cce
                0x20, 0, 0, 0, 0, 0, 0, 0, // PtgArray fixed token payload
                0, 1, 0, // one column, two rows
                0x02, 1, 0, 0, b'a', // "a"
                0x02, 1, 0, 0, b'b', // "b"
            ],
            &[],
            &[],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();

        assert_eq!(formula, r#"{"a","b"}"#);
    }

    #[test]
    fn biff_comparison_operator_tokens_match_ms_xls_order() {
        let parse = |operator| {
            parse_biff_cell_formula(
                &[
                    7, 0, // cce
                    0x1e, 1, 0, // PtgInt 1
                    0x1e, 2, 0, // PtgInt 2
                    operator,
                ],
                &[],
                &[],
                &[],
                &[],
                Encoding::default(),
                BiffVersion::Biff8,
            )
            .unwrap()
        };

        assert_eq!(parse(0x0C), "1>=2");
        assert_eq!(parse(0x0D), "1>2");
    }

    #[test]
    fn biff_user_defined_function_uses_first_operand_as_function_name() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&15u16.to_le_bytes());
        formula.extend_from_slice(&[0x23, 1, 0, 0, 0]);
        formula.extend_from_slice(&[0x1e, 1, 0]);
        formula.extend_from_slice(&[0x1e, 2, 0]);
        formula.extend_from_slice(&[0x22, 3, 0xff, 0x00]);
        let names = vec![("_xlfn.CEILING.PRECISE".to_string(), "#NAME?".to_string())];

        let parsed = parse_biff_cell_formula(
            &formula,
            &[],
            &names,
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();

        assert_eq!(parsed, "_xlfn.CEILING.PRECISE(1,2)");
    }

    #[test]
    fn pre_biff8_ptgname_consumes_legacy_payload_width() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&55u16.to_le_bytes());
        formula.extend_from_slice(&[
            0x23, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0xB0, 0x34,
            0x05,
        ]);
        formula.extend_from_slice(&[
            0x3A, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x04, 0x00, 0x04,
            0x00, 0x31, 0xC1, 0x1E,
        ]);
        formula.extend_from_slice(&[
            0x3A, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x22, 0x00, 0x04, 0x00, 0x04,
            0x00, 0x32, 0xC1, 0x1E,
        ]);
        formula.extend_from_slice(&[0x42, 0x03, 0xFF, 0x00]);
        let sheets = ["Doc", "Macro", "Other1", "Other2", "Sol"].map(String::from);
        let names = [
            ("n1".to_string(), String::new()),
            ("n2".to_string(), String::new()),
            ("n3".to_string(), String::new()),
            ("n4".to_string(), String::new()),
            ("n5".to_string(), String::new()),
            ("n6".to_string(), String::new()),
            ("Alias".to_string(), String::new()),
        ];

        let parsed = parse_biff_cell_formula(
            &formula,
            &sheets,
            &names,
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff5,
        )
        .unwrap();

        assert_eq!(parsed, "Alias(Sol!AE306,Sol!AE307)");
    }

    #[test]
    fn pre_biff8_namex_padding_keeps_external_user_formula_aligned() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&55u16.to_le_bytes());
        formula.extend_from_slice(&[
            0x19, 0x01, 0x00, 0x00, 0x39, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05,
            0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x13, 0x00, 0x00, 0x39, 0x1B,
            0x0A, 0x1F, 0x00, 0x00, 0x00, 0x00, 0x70, 0x20, 0xFB, 0x40, 0x1F, 0x00, 0x00, 0x00,
            0x00, 0x7E, 0x84, 0x2E, 0x41, 0x42, 0x03, 0xFF, 0x00, 0x17, 0x01, 0x2E, 0x08,
        ]);

        let parsed = parse_biff_cell_formula(
            &formula,
            &[],
            &[],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff5,
        )
        .unwrap();

        assert_eq!(parsed, "User(#NAME?,111111,999999)&\".\"");
    }

    #[test]
    fn pre_biff8_namex_padding_with_cached_operand_keeps_formula_aligned() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&55u16.to_le_bytes());
        formula.extend_from_slice(&[
            0x19, 0x01, 0x00, 0x00, 0x39, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05,
            0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x13, 0x00, 0x80, 0x58, 0x46,
            0x0A, 0x1F, 0x00, 0x00, 0x00, 0x00, 0x70, 0x20, 0xFB, 0x40, 0x1F, 0x00, 0x00, 0x00,
            0x00, 0x7E, 0x84, 0x2E, 0x41, 0x42, 0x03, 0xFF, 0x00, 0x17, 0x01, 0x2E, 0x08,
        ]);

        let parsed = parse_biff_cell_formula(
            &formula,
            &[],
            &[],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff5,
        )
        .unwrap();

        assert_eq!(parsed, "User(#NAME?,111111,999999)&\".\"");
    }

    #[test]
    fn pre_biff8_namex_padding_with_cached_scalar_keeps_formula_aligned() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&58u16.to_le_bytes());
        formula.extend_from_slice(&[
            0x19, 0x01, 0x00, 0x00, 0x39, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05,
            0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x13, 0x00, 0x00, 0xA3, 0xE9,
            0x0D, 0x1F, 0x00, 0x00, 0x00, 0x00, 0x84, 0x24, 0x33, 0x41, 0x1F, 0x00, 0x00, 0x00,
            0xA0, 0xBC, 0x54, 0x60, 0x41, 0x42, 0x03, 0xFF, 0x00, 0x17, 0x04, 0x2E, 0x6A, 0x70,
            0x67, 0x08,
        ]);

        let parsed = parse_biff_cell_formula(
            &formula,
            &[],
            &[],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff5,
        )
        .unwrap();

        assert_eq!(parsed, r#"User(#NAME?,1254532,8562149)&".jpg""#);
    }

    #[test]
    fn pre_biff8_namex_padding_with_nonzero_cached_scalar_keeps_formula_aligned() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&51u16.to_le_bytes());
        formula.extend_from_slice(&[
            0x19, 0x01, 0x00, 0x00, 0x39, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05,
            0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x13, 0x00, 0xB0, 0x98, 0x6D,
            0x17, 0x1F, 0x00, 0x00, 0x00, 0x00, 0x54, 0x58, 0x24, 0x41, 0x1F, 0x00, 0x00, 0x00,
            0x00, 0x7E, 0x84, 0x2E, 0x41, 0x42, 0x03, 0xFF, 0x00,
        ]);

        let parsed = parse_biff_cell_formula(
            &formula,
            &[],
            &[],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff5,
        )
        .unwrap();

        assert_eq!(parsed, "User(#NAME?,666666,999999)");
    }

    #[test]
    fn biff_attr_space_legacy_marker_does_not_break_formula() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&24u16.to_le_bytes());
        formula.extend_from_slice(&[
            0x24, 0x01, 0x00, 0x00, 0x00, 0x23, 0x07, 0x00, 0x00, 0x00, 0x1E, 0x01, 0x00, 0x19,
            0x40, 0x10, 0x01, 0x42, 0x02, 0x1D, 0x00, 0x41, 0x6C, 0x00,
        ]);

        let parsed = parse_biff_cell_formula(
            &formula,
            &[],
            &[("Document_array".to_string(), String::new())],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();

        assert_eq!(parsed, "SET.VALUE($A$2,INDEX(#REF!, 1))");
    }

    #[test]
    fn biff_zero_flag_attr_is_noop_padding() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&56u16.to_le_bytes());
        formula.extend_from_slice(&[
            0x44, 0x03, 0x00, 0x01, 0x00, 0x62, 0x01, 0xA6, 0x00, 0x17, 0x08, 0x00, 0x78, 0x6C,
            0x35, 0x67, 0x6C, 0x72, 0x79, 0x2E, 0x0B, 0x41, 0x02, 0x00, 0x19, 0x02, 0x0C, 0x00,
            0x24, 0x28, 0x00, 0x00, 0x00, 0x41, 0x35, 0x00, 0x19, 0x08, 0x0F, 0x00, 0x24, 0x36,
            0x00, 0x00, 0x00, 0x41, 0x35, 0x00, 0x19, 0x00, 0x03, 0x00, 0x42, 0x03, 0x01, 0x00,
        ]);

        let parsed = parse_biff_cell_formula(
            &formula,
            &[],
            &[],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();

        assert_eq!(
            parsed,
            "IF(ISNA(FILES($B$4)=\"xl5glry.\"),GOTO($A$41),GOTO($A$55))"
        );
    }

    #[test]
    fn biff_namex_resolves_external_user_function_name() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&17u16.to_le_bytes());
        formula.extend_from_slice(&[0x39, 0, 0, 1, 0, 0, 0]);
        formula.extend_from_slice(&[0x1e, 1, 0]);
        formula.extend_from_slice(&[0x1e, 10, 0]);
        formula.extend_from_slice(&[0x22, 3, 0xff, 0x00]);
        let xtis = vec![super::Xti {
            supbook_index: Some(2),
            itab_first: -2,
        }];
        let external_names = vec![super::ExternalName {
            supbook_index: 2,
            name: "RANDBETWEEN".to_string(),
        }];

        let parsed = parse_biff_cell_formula(
            &formula,
            &[],
            &[],
            &xtis,
            &external_names,
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();

        assert_eq!(parsed, "RANDBETWEEN(1,10)");
    }

    #[test]
    fn biff_funcvar_masks_command_flag_from_arg_count() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&8u16.to_le_bytes());
        formula.extend_from_slice(&[0x1e, 1, 0]);
        formula.push(0x16);
        formula.extend_from_slice(&[0x42, 0x82, 0x08, 0x00]);

        let parsed = parse_biff_cell_formula(
            &formula,
            &[],
            &[],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();

        assert_eq!(parsed, "PRINT(1,)");
    }

    #[test]
    fn biff_user_helper_keeps_non_future_function_operand_wrapped() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&12u16.to_le_bytes());
        formula.extend_from_slice(&[0x24, 15, 0, 58, 0]);
        formula.extend_from_slice(&[0x1e, 1, 0]);
        formula.extend_from_slice(&[0x22, 2, 0xff, 0x00]);

        let parsed = parse_biff_cell_formula(
            &formula,
            &[],
            &[],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();

        assert_eq!(parsed, "User($BG$16,1)");
    }

    #[test]
    fn pre_biff8_3d_reference_keeps_column_byte_unshifted() {
        let mut formula = Vec::new();
        formula.extend_from_slice(&22u16.to_le_bytes());
        formula.extend_from_slice(&[0x17, 0x01, b'=']);
        formula.extend_from_slice(&[
            0x5A, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x5D, 0x03, 0x01, 0x00, 0x01,
            0x00, 0x1C, 0xC0, 0x3A,
        ]);
        formula.push(0x08);

        let parsed = parse_biff_cell_formula(
            &formula,
            &["Doc1".to_string(), "Doc2".to_string()],
            &[],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff5,
        )
        .unwrap();

        assert_eq!(parsed, "\"=\"&Doc2!BG29");
    }
}
