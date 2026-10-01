use std::collections::BTreeMap;
use std::sync::Arc;

use serde::Serialize;

#[derive(Clone, Debug, Default)]
pub(crate) struct FileInfoRenderOptions {
    pub(crate) offsets: bool,
    pub(crate) full: bool,
    pub(crate) passwords: Arc<BTreeMap<String, String>>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct EncryptionStructure {
    pub(crate) encrypted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) scheme: Option<String>,
    pub(crate) password_provided: bool,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct DocumentMetadataStructure {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) codepage: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) last_saved_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) company: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) manager: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) application: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) created: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) modified: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct StructureFeatures {
    pub(crate) vba_project: bool,
    pub(crate) xlm_macros: Option<bool>,
    pub(crate) dde_indicators: bool,
    pub(crate) exploit_indicators: bool,
    pub(crate) embedded_objects: bool,
    pub(crate) external_relationships: bool,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct PowerPointDecryptionStructure {
    pub(crate) password: String,
    pub(crate) decrypted_persist_objects: usize,
    pub(crate) current_user_stream_sha256: String,
    pub(crate) current_user_stream_size: usize,
    pub(crate) document_stream_sha256: String,
    pub(crate) document_stream_size: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) pictures_stream_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) pictures_stream_size: Option<usize>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct SylkStructure {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) creator: Option<String>,
    pub(crate) macro_sheet: bool,
    pub(crate) rows: u32,
    pub(crate) columns: u32,
    pub(crate) cells: usize,
    pub(crate) formulas: usize,
    pub(crate) names: usize,
    pub(crate) record_counts: BTreeMap<String, usize>,
}

pub(crate) fn is_false(value: &bool) -> bool {
    !*value
}
