//! BIFF and XLSB store operands before their operators. To reconstruct formula text,
//! the stack tracks each operand's start in the output string.
//! See the formula descriptions in [MS-XLS] and [MS-XLSB], section 2.2.2.
//!
//! [MS-XLS]: https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-xls/e7625cc8-3da9-4154-b449-49cf1bbd9703
//! [MS-XLSB]: https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-xlsb/220abf5e-f561-4333-9fe0-7ac590ed4ad5

use std::fmt::Write;

use super::formula_support::{ensure, read_u16, stack_error, unsupported_etpg};
use crate::error::{Result, XlmError};

pub(super) fn parse_biff_attr(
    rgce: &mut &[u8],
    formula: &mut String,
    stack: &mut Vec<usize>,
) -> Result<()> {
    ensure(rgce, 1, "PtgAttr.etpg")?;
    let etpg = rgce[0];
    *rgce = &rgce[1..];
    match etpg {
        0x00 => {
            // special case: some BIFF formulas contain a PtgAttr record with no
            // flag bits set between IF/GOTO control-flow operands.
            // sha256: f22e8f9cad603420decc3f43084b455ea4c2e111f21b59b46a5169ba53d7f9e5
            ensure(rgce, 2, "PtgAttr")?;
            *rgce = &rgce[2..];
        }
        0x01 | 0x02 | 0x08 | 0x20 | 0x21 => {
            ensure(rgce, 2, "PtgAttr")?;
            *rgce = &rgce[2..];
        }
        0x04 => {
            ensure(rgce, 2, "PtgAttrChoose.count")?;
            let n = read_u16(&rgce[..2]) as usize + 1;
            ensure(&rgce[2..], 2 * n, "PtgAttrChoose.offsets")?;
            *rgce = &rgce[2 + 2 * n..];
        }
        0x10 => {
            ensure(rgce, 2, "PtgAttrSum")?;
            *rgce = &rgce[2..];
            wrap_stack_tail_in_sum(formula, stack)?;
        }
        0x40 | 0x41 => {
            ensure(rgce, 2, "PtgAttrSpace")?;
            let space = match rgce[0] {
                0x00 | 0x02 | 0x04 | 0x06 => ' ',
                0x01 | 0x03 | 0x05 => '\r',
                // special case: accept display-space type 0x10 as a space; unknown types
                // still fail parsing.
                // sha256: 01761b06c24baa818b0a75059e745871246a5e9c6ce0243ad96e8632342cbb59
                0x10 => ' ',
                other => {
                    return Err(XlmError::InvalidInput(format!(
                        "unsupported PtgAttrSpace type 0x{other:02X}"
                    )));
                }
            };
            insert_space_at_stack_head(formula, stack, space, rgce[1]);
            *rgce = &rgce[2..];
        }
        other => return unsupported_etpg(other),
    }
    Ok(())
}

pub(super) fn parse_xlsb_attr(
    rgce: &mut &[u8],
    formula: &mut String,
    stack: &mut Vec<usize>,
) -> Result<()> {
    ensure(rgce, 1, "XLSB PtgAttr.etpg")?;
    let etpg = rgce[0];
    *rgce = &rgce[1..];
    match etpg {
        0x01 | 0x02 | 0x08 | 0x20 | 0x21 | 0x40 | 0x41 | 0x80 => {
            ensure(rgce, 2, "XLSB PtgAttr")?;
            *rgce = &rgce[2..];
        }
        0x04 => {
            ensure(rgce, 10, "XLSB PtgAttrChoose")?;
            *rgce = &rgce[10..];
        }
        0x10 => {
            ensure(rgce, 2, "XLSB PtgAttrSum")?;
            *rgce = &rgce[2..];
            wrap_stack_tail_in_sum(formula, stack)?;
        }
        other => return unsupported_etpg(other),
    }
    Ok(())
}

pub(super) fn push_binary_operator(
    formula: &mut String,
    stack: &mut Vec<usize>,
    ptg: u8,
) -> Result<()> {
    let rhs_start = stack.pop().ok_or_else(stack_error)?;
    let rhs = formula.split_off(rhs_start);
    formula.push_str(binary_operator_text(ptg));
    formula.push_str(&rhs);
    Ok(())
}

pub(super) fn insert_at_stack_head(formula: &mut String, stack: &[usize], ch: char) -> Result<()> {
    let start = *stack.last().ok_or_else(stack_error)?;
    formula.insert(start, ch);
    Ok(())
}

fn wrap_stack_tail_in_sum(formula: &mut String, stack: &[usize]) -> Result<()> {
    let start = *stack.last().ok_or_else(stack_error)?;
    let arg = formula.split_off(start);
    write!(formula, "SUM({arg})").expect("write to String");
    Ok(())
}

fn insert_space_at_stack_head(formula: &mut String, stack: &[usize], space: char, count: u8) {
    if let Some(start) = stack.last().copied() {
        for _ in 0..count {
            formula.insert(start, space);
        }
    } else {
        log::warn!("anomaly: formula parse: ignoring leading PtgAttrSpace without stack operand");
    }
}

fn binary_operator_text(ptg: u8) -> &'static str {
    match ptg {
        0x03 => "+",
        0x04 => "-",
        0x05 => "*",
        0x06 => "/",
        0x07 => "^",
        0x08 => "&",
        0x09 => "<",
        0x0A => "<=",
        0x0B => "=",
        0x0C => ">=",
        0x0D => ">",
        0x0E => "<>",
        0x0F => " ",
        0x10 => ",",
        0x11 => ":",
        _ => unreachable!("caller only passes binary operator ptg tokens"),
    }
}
