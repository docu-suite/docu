use std::fmt::Write;

use docu_core::biff::{BiffTextEncoding as Encoding, BiffVersion};
use docu_core::excel::{excel_error_text, index_to_column};

use crate::error::{Result, XlmError};

pub(super) fn error_literal(code: u8) -> Result<&'static str> {
    excel_error_text(code).ok_or_else(|| {
        XlmError::InvalidInput(format!("unsupported formula error literal 0x{code:02X}"))
    })
}

// [MS-XLS] cell references store relative flags in the packed coordinate word.
const COLUMN_RELATIVE: u16 = 1 << 14;
const ROW_RELATIVE: u16 = 1 << 15;
const BIFF8_COLUMN_INDEX_MASK: u16 = 0x00FF;
const BIFF8_RESERVED_COLUMN_BITS: u16 = 0x3F00;

pub(super) fn pre_biff8_row_index(packed_row: u16) -> u16 {
    packed_row & !(COLUMN_RELATIVE | ROW_RELATIVE)
}

pub(super) fn xlsb_column_index(raw: u16) -> u16 {
    // [MS-XLSB] ColRelShort stores a 14-bit column followed by the relative flags.
    raw & !(COLUMN_RELATIVE | ROW_RELATIVE)
}

pub(super) fn push_pre_biff8_ref(packed_row: u16, col: u16, target: &mut String) {
    let row = pre_biff8_row_index(packed_row) + 1;
    if packed_row & COLUMN_RELATIVE == 0 {
        target.push('$');
    }
    push_column(col as u32, target);
    if packed_row & ROW_RELATIVE == 0 {
        target.push('$');
    }
    write!(target, "{row}").expect("write to String");
}

pub(super) fn biff8_column_index(raw: u16) -> u16 {
    // MS-XLS BIFF8 `ColRelU`/`ColRelNegU` uses the low byte for the XLS
    // column index; bits 8-13 are reserved.
    // special case: reserved column bits may contain junk; ignoring them keeps
    // generated-formula destinations inside the intended worksheet columns.
    // sha256: 004ac97ccd9adbe52591e371c51c732637986fc7247e90c8b2b0028fdf587573
    // sha256: 0333932e9cdbe2cb1a30e5555121bd824b27f193ac85cc8bf955ca60061827a2
    // sha256: 19223debc04da82536afb10332298f977be5a88d66631f9c75d17d22c294e4b8
    // sha256: 26eaa5cd5eecbc3758cda6ef09780584e5918f819316473475fa51f663bdb9ea
    // sha256: b43ea331810b72cc4857e6580b18c6d24bc4c7206db76f2cd58b456659cf7af7
    // sha256: d23cf713d89381ee4250028aa694d97cf05f3469f86e3eedd365e56808d1bc5f
    // sha256: e23f9f55e10f3f31a2e76a12b174b6741a2fa1f51cf23dbd69cf169d92c56ed5
    if raw & BIFF8_RESERVED_COLUMN_BITS != 0 {
        log::warn!(
            "anomaly: BIFF parse: ignoring reserved bits in BIFF8 column reference {raw:#06X}"
        );
    }
    raw & BIFF8_COLUMN_INDEX_MASK
}

pub(super) fn push_biff8_ref(row_zero: u32, raw_col: u16, target: &mut String) {
    // MS-XLS `ColRelU`: bit 14 marks column-relative display, bit 15 marks
    // row-relative display; the coordinates themselves are still absolute for
    // PtgRef/PtgArea. PtgRefN is the offset-encoded token family.
    if raw_col & COLUMN_RELATIVE == 0 {
        target.push('$');
    }
    push_column(biff8_column_index(raw_col) as u32, target);
    if raw_col & ROW_RELATIVE == 0 {
        target.push('$');
    }
    write!(target, "{}", row_zero + 1).expect("write to String");
}

pub(super) fn write_absolute_cell_ref(target: &mut String, col: u32, row: u32) {
    target.push('$');
    push_column(col, target);
    write!(target, "${}", row + 1).expect("write to String");
}

#[inline]
pub(super) fn read_u32(s: &[u8]) -> u32 {
    u32::from_le_bytes(s[..4].try_into().unwrap())
}

#[inline]
pub(super) fn read_u16(s: &[u8]) -> u16 {
    u16::from_le_bytes(s[..2].try_into().unwrap())
}

#[inline]
pub(super) fn read_f64(s: &[u8]) -> f64 {
    f64::from_le_bytes(s[..8].try_into().unwrap())
}

pub(super) fn push_column(col_zero: u32, target: &mut String) {
    let col_one = col_zero
        .checked_add(1)
        .expect("formula column index fits A1 notation");
    let column = index_to_column(col_one).expect("formula column index is one-based");
    target.push_str(&column);
}

pub(super) fn push_formula_string_literal(target: &mut String, value: &str) {
    target.push('"');
    for ch in value.chars() {
        if ch == '"' {
            target.push('"');
            target.push('"');
        } else {
            target.push(ch);
        }
    }
    target.push('"');
}

pub(super) fn parse_biff_ptg_str_payload(
    rgce: &[u8],
    encoding: Encoding,
    biff: BiffVersion,
) -> Result<(String, usize)> {
    ensure(rgce, 1, "PtgStr.cch")?;
    let cch = rgce[0] as usize;
    let (value, used_after_cch) = if biff.is_pre_biff8() {
        encoding.decode_excel_string(&rgce[1..], cch, None)?
    } else {
        ensure(&rgce[1..], 1, "PtgStr.flags")?;
        let high_byte = rgce[1] & 0x01 != 0;
        let (value, bytes) = encoding.decode_excel_string(&rgce[2..], cch, Some(high_byte))?;
        (value, 1 + bytes)
    };
    let consumed = 1 + used_after_cch;
    ensure(rgce, consumed, "PtgStr")?;
    Ok((value, consumed))
}

pub(super) fn parse_biff_array_constant_payload(
    rgcb: &mut &[u8],
    encoding: Encoding,
    context: &str,
) -> Result<String> {
    ensure(rgcb, 3, "defined-name PtgArray.rgcb dimensions")?;
    let columns = rgcb[0] as usize + 1;
    let rows = read_u16(&rgcb[1..3]) as usize + 1;
    let element_count = columns
        .checked_mul(rows)
        .ok_or_else(|| XlmError::InvalidInput("defined-name PtgArray is too large".to_string()))?;
    *rgcb = &rgcb[3..];

    let mut formula = String::from("{");
    for index in 0..element_count {
        if index > 0 {
            formula.push(',');
        }
        ensure(rgcb, 1, context)?;
        let item_type = rgcb[0];
        *rgcb = &rgcb[1..];
        match item_type {
            0x00 => formula.push_str("\"\""),
            0x01 => {
                ensure(rgcb, 8, context)?;
                write!(&mut formula, "{}", read_f64(rgcb)).expect("write to String");
                *rgcb = &rgcb[8..];
            }
            0x02 => {
                ensure(rgcb, 3, context)?;
                let cch = read_u16(rgcb) as usize;
                let high_byte = rgcb[2] & 0x01 != 0;
                let (value, used) =
                    encoding.decode_excel_string(&rgcb[3..], cch, Some(high_byte))?;
                push_formula_string_literal(&mut formula, &value);
                *rgcb = &rgcb[3 + used..];
            }
            0x04 => {
                ensure(rgcb, 1, context)?;
                formula.push_str(if rgcb[0] == 0 { "FALSE" } else { "TRUE" });
                *rgcb = &rgcb[1..];
            }
            0x10 => {
                ensure(rgcb, 1, context)?;
                formula.push_str(error_literal(rgcb[0])?);
                *rgcb = &rgcb[1..];
            }
            other => {
                return Err(XlmError::InvalidInput(format!(
                    "unsupported BIFF defined-name array item type 0x{other:02X}"
                )));
            }
        }
    }
    formula.push('}');
    Ok(formula)
}

pub(super) fn ensure(bytes: &[u8], needed: usize, context: &str) -> Result<()> {
    if bytes.len() < needed {
        return Err(XlmError::InvalidInput(format!(
            "truncated {context}: need {needed} bytes, have {}",
            bytes.len()
        )));
    }
    Ok(())
}

pub(super) fn stack_error() -> XlmError {
    XlmError::InvalidInput("invalid formula stack length".to_string())
}

pub(super) fn unsupported_etpg<T>(etpg: u8) -> Result<T> {
    Err(XlmError::InvalidInput(format!(
        "unsupported formula attribute token 0x{etpg:02X}"
    )))
}

#[cfg(test)]
mod tests {
    use super::{biff8_column_index, xlsb_column_index};

    #[test]
    fn biff8_reference_columns_ignore_reserved_bits() {
        assert_eq!(biff8_column_index(0x0000), 0);
        assert_eq!(biff8_column_index(0x000B), 11);
        assert_eq!(biff8_column_index(0x0A01), 1);
        assert_eq!(biff8_column_index(0xC001), 1);
    }

    #[test]
    fn xlsb_reference_columns_ignore_relative_flags() {
        assert_eq!(xlsb_column_index(0x0000), 0);
        assert_eq!(xlsb_column_index(0x000B), 11);
        assert_eq!(xlsb_column_index(0xC00B), 11);
    }
}
