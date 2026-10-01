use crate::error::Result;
use crate::model::Workbook;

mod biff_metadata;
mod convert;
mod formula_biff;
mod formula_biff_recovery;
mod formula_defined_name;
mod formula_functions;
mod formula_refs;
mod formula_stack;
mod formula_support;
mod formula_xlsb;
mod staging;
mod xls;
mod xls_sheet;
mod xlsb;
mod xlsb_sheet;

pub(super) fn load_xls_bytes(name: &str, raw: &[u8], password: Option<&str>) -> Result<Workbook> {
    convert::staged_binary_to_workbook(xls::load_bytes(name, raw, password)?)
}

pub(super) fn load_xlsb_bytes(name: &str, raw: &[u8]) -> Result<Workbook> {
    convert::staged_binary_to_workbook(xlsb::load_bytes(name, raw)?)
}
