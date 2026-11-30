use std::fs::File;
use std::io::Read;
use std::path::Path;

use docu_core::DocumentFormat;
use docu_core::crypto::decrypt_ooxml_package;

use crate::error::{Result, XlmError};
use crate::model::Workbook;

mod assembly;
mod binary;
mod defined_names;
mod format;
mod ooxml_sheet;
mod sheet_refs;
mod sylk;
mod xlsm;

use format::{WorkbookFileKind, workbook_file_kind_bytes};

#[derive(Clone, Debug, Default)]
pub struct LoadOptions {
    pub password: Option<String>,
}

pub fn supports_document_format(format: DocumentFormat) -> bool {
    self::format::supports_document_format(format)
}

pub fn load_workbook(path: &Path, options: &LoadOptions) -> Result<Workbook> {
    let mut raw = Vec::new();
    File::open(path)?.read_to_end(&mut raw)?;
    let workbook_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("workbook")
        .to_string();
    load_workbook_bytes(&workbook_name, &raw, options)
}

pub fn load_workbook_bytes(name: &str, raw: &[u8], options: &LoadOptions) -> Result<Workbook> {
    if let Some(decrypted) = decrypt_ooxml_package(raw, options.password.as_deref())? {
        let mut workbook = load_workbook_bytes(name, &decrypted.package, &LoadOptions::default())?;
        workbook.set_applied_password_if_absent(decrypted.password);
        return Ok(workbook);
    }

    let file_type = workbook_file_kind_bytes(raw)?
        .ok_or_else(|| XlmError::Unsupported("input file type is not supported".to_string()))?;

    match file_type {
        WorkbookFileKind::Xlsm => xlsm::load_xlsm_bytes(name, raw),
        WorkbookFileKind::Xls => binary::load_xls_bytes(name, raw, options.password.as_deref()),
        WorkbookFileKind::Xlsb => binary::load_xlsb_bytes(name, raw),
        WorkbookFileKind::Sylk => sylk::load_sylk_bytes(name, raw),
    }
}
