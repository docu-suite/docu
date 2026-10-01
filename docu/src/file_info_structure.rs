use docu_core::{
    ContainerKind, DdeIndicator, DocumentFormat, ExploitIndicator, OfficeFamily, UnsupportedFeature,
};
use serde::Serialize;

use crate::file_info_cfb::{CfbStructure, OleObjectStructure};
use crate::file_info_crypto::DecryptedPackageStructure;
use crate::file_info_mime::InternetMessageStructure;
use crate::file_info_model::{
    DocumentMetadataStructure, EncryptionStructure, PowerPointDecryptionStructure,
    StructureFeatures, SylkStructure,
};
use crate::file_info_onenote::OneNoteStructure;
use crate::file_info_ooxml::{StructEntry, StructureRelationship};
use crate::file_info_rtf::RtfStructure;
use crate::vba_file_info::VbaProjectStructure;

// Public file-info output model: docu/proto/docu/file_info.proto.
// The protobuf schema is a non-recursive FileInfo record model. These serde
// structs are the manual recursive YAML projection used for analyst snapshots;
// add, remove, or rename file-info fields in the proto first.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct FileInfoSnapshot {
    pub(crate) file: FileStructure,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct FileStructure {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) name: Option<String>,
    pub(crate) sha256: String,
    pub(crate) size: u64,
    pub(crate) container: ContainerKind,
    pub(crate) format: DocumentFormat,
    pub(crate) office_family: OfficeFamily,
    pub(crate) encryption: EncryptionStructure,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) metadata: Option<DocumentMetadataStructure>,
    pub(crate) features: StructureFeatures,
    pub(crate) inherited_features: StructureFeatures,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) dde: Vec<DdeIndicator>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) exploits: Vec<ExploitIndicator>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) warnings: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) unsupported_features: Vec<UnsupportedFeature>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) decrypted_package: Option<DecryptedPackageStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) powerpoint_decryption: Option<PowerPointDecryptionStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) relationships: Vec<StructureRelationship>,
    #[serde(rename = "struct", skip_serializing_if = "Vec::is_empty")]
    pub(crate) entries: Vec<StructEntry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rtf: Option<RtfStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) cfb: Option<CfbStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) ole: Option<OleObjectStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) internet_message: Option<InternetMessageStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) sylk: Option<SylkStructure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) onenote: Option<OneNoteStructure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) vba_projects: Vec<VbaProjectStructure>,
}
