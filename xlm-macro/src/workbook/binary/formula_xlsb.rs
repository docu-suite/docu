use std::fmt::Write;

use docu_core::biff::decode_biff_utf16_units as decode_utf16_units;

use super::formula_functions::parse_function_call;
use super::formula_refs::sheet_by_index;
use super::formula_stack::{insert_at_stack_head, parse_xlsb_attr, push_binary_operator};
use super::formula_support::{
    ensure, error_literal, push_column, push_formula_string_literal, read_f64, read_u16, read_u32,
    stack_error, unsupported_etpg, xlsb_column_index,
};
use crate::error::{Result, XlmError};

pub(super) fn parse_xlsb_formula(
    rgce: &[u8],
    sheets: &[String],
    names: &[(String, String)],
) -> Result<String> {
    if rgce.is_empty() {
        return Ok(String::new());
    }
    parse_xlsb_tokens(rgce, sheets, names)
}

// [MS-XLSB] 2.5.98.16 (Ptg) defines the token opcodes and their operand layouts.
fn parse_xlsb_tokens(
    mut rgce: &[u8],
    sheets: &[String],
    names: &[(String, String)],
) -> Result<String> {
    let mut stack = Vec::new();
    let mut formula = String::with_capacity(rgce.len());
    while !rgce.is_empty() {
        let ptg = rgce[0];
        rgce = &rgce[1..];
        match ptg {
            0x3a | 0x5a | 0x7a => {
                ensure(rgce, 8, "XLSB PtgRef3d")?;
                let ixti = read_u16(&rgce[0..2]) as usize;
                stack.push(formula.len());
                formula.push_str(sheet_by_index(sheets, ixti));
                formula.push_str("!$");
                // MS-XLSB stores row/column relative flags in the high bits of
                // the column field for reference tokens. Keep only the column
                // index bits before formatting A1 text.
                push_column(
                    xlsb_column_index(read_u16(&rgce[6..8])) as u32,
                    &mut formula,
                );
                write!(&mut formula, "${}", read_u32(&rgce[2..6]) + 1).expect("write to String");
                rgce = &rgce[8..];
            }
            0x3b | 0x5b | 0x7b => {
                ensure(rgce, 14, "XLSB PtgArea3d")?;
                let ixti = read_u16(&rgce[0..2]) as usize;
                stack.push(formula.len());
                formula.push_str(sheet_by_index(sheets, ixti));
                formula.push_str("!$");
                push_column(
                    xlsb_column_index(read_u16(&rgce[10..12])) as u32,
                    &mut formula,
                );
                write!(&mut formula, "${}:$", read_u32(&rgce[2..6]) + 1).expect("write to String");
                push_column(
                    xlsb_column_index(read_u16(&rgce[12..14])) as u32,
                    &mut formula,
                );
                write!(&mut formula, "${}", read_u32(&rgce[6..10]) + 1).expect("write to String");
                rgce = &rgce[14..];
            }
            0x3c | 0x5c | 0x7c => {
                ensure(rgce, 8, "XLSB PtgRefErr3d")?;
                let ixti = read_u16(&rgce[0..2]) as usize;
                stack.push(formula.len());
                formula.push_str(sheet_by_index(sheets, ixti));
                formula.push_str("!#REF!");
                rgce = &rgce[8..];
            }
            0x3d | 0x5d | 0x7d => {
                ensure(rgce, 14, "XLSB PtgAreaErr3d")?;
                let ixti = read_u16(&rgce[0..2]) as usize;
                stack.push(formula.len());
                formula.push_str(sheet_by_index(sheets, ixti));
                formula.push_str("!#REF!");
                rgce = &rgce[14..];
            }
            0x01 => {
                ensure(rgce, 4, "XLSB PtgExp")?;
                log::warn!("anomaly: XLSB formula parse: ignoring PtgExp shared/array anchor");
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
                ensure(rgce, 2, "XLSB PtgStr.cch")?;
                let cch = read_u16(rgce) as usize;
                let (value, used) = decode_utf16_units(&rgce[2..], cch)?;
                stack.push(formula.len());
                push_formula_string_literal(&mut formula, &value);
                rgce = &rgce[2 + used..];
            }
            0x18 => {
                ensure(rgce, 1, "XLSB PtgExtra")?;
                let eptg = rgce[0];
                rgce = &rgce[1..];
                match eptg {
                    0x19 => {
                        ensure(rgce, 12, "XLSB PtgExtraMem")?;
                        rgce = &rgce[12..];
                    }
                    0x1D => {
                        ensure(rgce, 4, "XLSB PtgExtraList")?;
                        rgce = &rgce[4..];
                    }
                    other => return unsupported_etpg(other),
                }
            }
            0x19 => parse_xlsb_attr(&mut rgce, &mut formula, &mut stack)?,
            0x1C => {
                ensure(rgce, 1, "XLSB PtgErr")?;
                stack.push(formula.len());
                formula.push_str(error_literal(rgce[0])?);
                rgce = &rgce[1..];
            }
            0x1D => {
                ensure(rgce, 1, "XLSB PtgBool")?;
                stack.push(formula.len());
                formula.push_str(if rgce[0] == 0 { "FALSE" } else { "TRUE" });
                rgce = &rgce[1..];
            }
            0x1E => {
                ensure(rgce, 2, "XLSB PtgInt")?;
                stack.push(formula.len());
                write!(&mut formula, "{}", read_u16(rgce)).expect("write to String");
                rgce = &rgce[2..];
            }
            0x1F => {
                ensure(rgce, 8, "XLSB PtgNum")?;
                stack.push(formula.len());
                write!(&mut formula, "{}", read_f64(rgce)).expect("write to String");
                rgce = &rgce[8..];
            }
            0x20 | 0x40 | 0x60 => {
                ensure(rgce, 14, "XLSB PtgArray")?;
                stack.push(formula.len());
                rgce = &rgce[14..];
            }
            0x21 | 0x22 | 0x41 | 0x42 | 0x61 | 0x62 => {
                parse_function_call(ptg, &mut rgce, &mut formula, &mut stack)?
            }
            0x23 | 0x43 | 0x63 => {
                ensure(rgce, 4, "XLSB PtgName")?;
                let iname = read_u32(rgce) as usize;
                stack.push(formula.len());
                if let Some(name) = iname.checked_sub(1).and_then(|i| names.get(i)) {
                    formula.push_str(&name.0);
                }
                rgce = &rgce[4..];
            }
            0x24 | 0x44 | 0x64 => {
                ensure(rgce, 6, "XLSB PtgRef")?;
                stack.push(formula.len());
                let row = read_u32(rgce) + 1;
                let col = read_u16(&[rgce[4], rgce[5] & 0x3F]);
                if rgce[5] & 0x80 != 0x80 {
                    formula.push('$');
                }
                push_column(col as u32, &mut formula);
                if rgce[5] & 0x40 != 0x40 {
                    formula.push('$');
                }
                write!(&mut formula, "{row}").expect("write to String");
                rgce = &rgce[6..];
            }
            0x25 | 0x45 | 0x65 => {
                ensure(rgce, 12, "XLSB PtgArea")?;
                stack.push(formula.len());
                formula.push('$');
                push_column(read_u16(&rgce[8..10]) as u32, &mut formula);
                write!(&mut formula, "${}:$", read_u32(&rgce[0..4]) + 1).expect("write to String");
                push_column(read_u16(&rgce[10..12]) as u32, &mut formula);
                write!(&mut formula, "${}", read_u32(&rgce[4..8]) + 1).expect("write to String");
                rgce = &rgce[12..];
            }
            0x29 | 0x49 | 0x69 => {
                ensure(rgce, 2, "XLSB PtgMemFunc.cce")?;
                let cce = read_u16(rgce) as usize;
                ensure(&rgce[2..], cce, "XLSB PtgMemFunc.rgce")?;
                let nested = parse_xlsb_tokens(&rgce[2..2 + cce], sheets, names)?;
                stack.push(formula.len());
                formula.push_str(&nested);
                rgce = &rgce[2 + cce..];
            }
            0x2A | 0x4A | 0x6A => {
                ensure(rgce, 6, "XLSB PtgRefErr")?;
                stack.push(formula.len());
                formula.push_str("#REF!");
                rgce = &rgce[6..];
            }
            0x2B | 0x4B | 0x6B => {
                ensure(rgce, 12, "XLSB PtgAreaErr")?;
                stack.push(formula.len());
                formula.push_str("#REF!");
                rgce = &rgce[12..];
            }
            0x39 | 0x59 | 0x79 => {
                ensure(rgce, 6, "XLSB PtgNameX")?;
                stack.push(formula.len());
                formula.push_str("EXTERNAL_WB_NAME");
                rgce = &rgce[6..];
            }
            other => {
                return Err(XlmError::InvalidInput(format!(
                    "unsupported XLSB formula token 0x{other:02X}"
                )));
            }
        }
    }

    if stack.len() == 1 {
        Ok(formula)
    } else {
        Err(XlmError::InvalidInput(format!(
            "invalid XLSB formula stack size {}",
            stack.len()
        )))
    }
}
