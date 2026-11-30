use docu_core::biff::{BiffTextEncoding as Encoding, BiffVersion};

use super::formula_support::{
    biff8_column_index, ensure, error_literal, parse_biff_array_constant_payload,
    parse_biff_ptg_str_payload, pre_biff8_row_index, push_formula_string_literal, read_f64,
    read_u16, read_u32, write_absolute_cell_ref,
};
use crate::error::{Result, XlmError};

pub(super) fn parse_biff_defined_name(
    rgce: &[u8],
    rgcb: &[u8],
    names: &[(String, String)],
    encoding: Encoding,
    biff: BiffVersion,
) -> Result<(Option<usize>, String)> {
    if rgce.is_empty() {
        return Err(XlmError::InvalidInput(
            "empty BIFF defined-name formula".to_string(),
        ));
    }

    let ptg = rgce[0];
    let value = match ptg {
        // MS-XLS 2.5.198.105 `PtgRef3d`.
        0x3a | 0x5a | 0x7a => {
            let (sheet_idx, row, col) = if biff.is_pre_biff8() {
                ensure(rgce, 18, "defined-name PtgRef3d")?;
                (
                    read_u16(&rgce[11..13]) as usize,
                    pre_biff8_row_index(read_u16(&rgce[15..17])) as u32,
                    rgce[17] as u32,
                )
            } else {
                ensure(rgce, 7, "defined-name PtgRef3d")?;
                (
                    read_u16(&rgce[1..3]) as usize,
                    read_u16(&rgce[3..5]) as u32,
                    biff8_column_index(read_u16(&rgce[5..7])) as u32,
                )
            };
            let mut text = String::new();
            write_absolute_cell_ref(&mut text, col, row);
            (Some(sheet_idx), text)
        }
        // MS-XLS 2.5.198.101 `PtgArea3d`.
        0x3b | 0x5b | 0x7b => {
            let (sheet_idx, row_first, row_last, col_first, col_last) = if biff.is_pre_biff8() {
                ensure(rgce, 21, "defined-name PtgArea3d")?;
                (
                    read_u16(&rgce[11..13]) as usize,
                    pre_biff8_row_index(read_u16(&rgce[15..17])) as u32,
                    pre_biff8_row_index(read_u16(&rgce[17..19])) as u32,
                    rgce[19] as u32,
                    rgce[20] as u32,
                )
            } else {
                ensure(rgce, 11, "defined-name PtgArea3d")?;
                (
                    read_u16(&rgce[1..3]) as usize,
                    read_u16(&rgce[3..5]) as u32,
                    read_u16(&rgce[5..7]) as u32,
                    biff8_column_index(read_u16(&rgce[7..9])) as u32,
                    biff8_column_index(read_u16(&rgce[9..11])) as u32,
                )
            };
            let mut text = String::new();
            write_absolute_cell_ref(&mut text, col_first, row_first);
            text.push(':');
            write_absolute_cell_ref(&mut text, col_last, row_last);
            (Some(sheet_idx), text)
        }
        0x3c | 0x5c | 0x7c | 0x3d | 0x5d | 0x7d => {
            let sheet_idx = if biff.is_pre_biff8() {
                ensure(rgce, 13, "defined-name 3D error reference")?;
                read_u16(&rgce[11..13]) as usize
            } else {
                ensure(rgce, 3, "defined-name 3D error reference")?;
                read_u16(&rgce[1..3]) as usize
            };
            (Some(sheet_idx), "#REF!".to_string())
        }
        // MS-XLS 2.5.198.107 `PtgStr`.
        0x17 => {
            let (value, _) = parse_biff_ptg_str_payload(&rgce[1..], encoding, biff)?;
            let mut formula = String::new();
            push_formula_string_literal(&mut formula, &value);
            (None, formula)
        }
        // MS-XLS 2.5.198.42 `PtgErr`.
        0x1c => {
            ensure(rgce, 2, "defined-name PtgErr")?;
            (None, error_literal(rgce[1])?.to_string())
        }
        // MS-XLS 2.5.198.32 `PtgBool`.
        0x1d => {
            ensure(rgce, 2, "defined-name PtgBool")?;
            (
                None,
                if rgce[1] == 0 { "FALSE" } else { "TRUE" }.to_string(),
            )
        }
        // MS-XLS 2.5.198.76 `PtgInt`.
        0x1e => {
            ensure(rgce, 3, "defined-name PtgInt")?;
            (None, read_u16(&rgce[1..3]).to_string())
        }
        // MS-XLS 2.5.198.88 `PtgNum`.
        0x1f => {
            ensure(rgce, 9, "defined-name PtgNum")?;
            (None, read_f64(&rgce[1..9]).to_string())
        }
        // MS-XLS 2.5.198.10 `PtgArray`. The token payload is fixed-width; the
        // actual constant values live in the `rgcb` bytes that follow `rgce` in
        // `Lbl`. Malware issue #73 uses one-dimensional array constants as
        // lookup tables for `ROWS()` and `INDEX()`.
        0x20 | 0x40 | 0x60 => {
            ensure(rgce, 8, "defined-name PtgArray")?;
            (None, parse_biff_array_constant(rgcb, encoding)?)
        }
        // MS-XLS 2.5.198 `PtgName`. Defined-name formulas can point at
        // another defined name, including names declared later in the workbook
        // stream. Resolve after collecting the full Lbl table.
        0x23 | 0x43 | 0x63 => {
            let iname = if biff.is_pre_biff8() {
                ensure(rgce, 14, "defined-name PtgName")?;
                read_u16(&rgce[1..3]) as usize
            } else {
                ensure(rgce, 5, "defined-name PtgName")?;
                read_u32(&rgce[1..5]) as usize
            };
            (
                None,
                iname
                    .checked_sub(1)
                    .and_then(|index| names.get(index))
                    .map_or("#REF!".to_string(), |name| name.0.clone()),
            )
        }
        other => {
            return Err(XlmError::InvalidInput(format!(
                "unsupported BIFF defined-name token 0x{other:02X}"
            )));
        }
    };
    Ok(value)
}

fn parse_biff_array_constant(mut rgcb: &[u8], encoding: Encoding) -> Result<String> {
    parse_biff_array_constant_payload(&mut rgcb, encoding, "defined-name PtgArray")
}

#[cfg(test)]
mod tests {
    use super::{BiffVersion, Encoding, parse_biff_defined_name};

    #[test]
    fn biff_defined_name_error_token_renders_error_literal() {
        let (_, value) = parse_biff_defined_name(
            &[0x1c, 0x1d],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();
        assert_eq!(value, "#NAME?");
    }

    #[test]
    fn biff_defined_name_scalar_tokens_render_literals() {
        let (_, value) = parse_biff_defined_name(
            &[0x1d, 1],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();
        assert_eq!(value, "TRUE");

        let (_, value) = parse_biff_defined_name(
            &[0x1e, 123, 0],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();
        assert_eq!(value, "123");

        let (_, value) = parse_biff_defined_name(
            &[0x1f, 0, 0, 0, 0, 0, 0, 0x24, 0x40],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();
        assert_eq!(value, "10");
    }

    #[test]
    fn biff_defined_name_string_token_renders_literal() {
        let (_, value) = parse_biff_defined_name(
            &[0x17, 6, 0, b'M', b'a', b's', b't', b'e', b'r'],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();
        assert_eq!(value, "\"Master\"");
    }

    #[test]
    fn biff_defined_name_array_constant_renders_array_literal() {
        let (_, value) = parse_biff_defined_name(
            &[0x60, 0, 1, 0, 0, 0, 0, 0],
            &[
                0, 1, 0, 0x02, 3, 0, 0, b'a', b'b', b'c', 0x01, 0, 0, 0, 0, 0, 0, 0x24, 0x40,
            ],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();
        assert_eq!(value, r#"{"abc",10}"#);
    }

    #[test]
    fn biff_defined_name_ptgname_resolves_collected_name_table() {
        let names = vec![
            ("auto_open".to_string(), String::new()),
            ("Subroutine".to_string(), String::new()),
        ];
        let (_, value) = parse_biff_defined_name(
            &[0x23, 0x02, 0x00, 0x00, 0x00],
            &[],
            &names,
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap();
        assert_eq!(value, "Subroutine");
    }

    #[test]
    fn biff_defined_name_unsupported_token_is_error() {
        let error = parse_biff_defined_name(
            &[0x39, 0, 0, 0, 0, 0, 0],
            &[],
            &[],
            Encoding::default(),
            BiffVersion::Biff8,
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("unsupported BIFF defined-name token 0x39"));
    }
}
