//! Shared protobuf enums used by public docu schemas.
//!
//! `file_info.proto` and `trace.proto` both import
//! `docu/proto/docu/common.proto` for document/container classification. Keep
//! these enums stable because they are referenced by multiple output schemas.

/// Protobuf schema with shared document classification enums.
pub const COMMON_PROTO: &str = include_str!("../proto/docu/common.proto");

#[cfg(test)]
mod tests {
    use super::COMMON_PROTO;

    #[test]
    fn common_proto_documents_shared_document_classification_enums() {
        for needle in [
            "syntax = \"proto2\";",
            "package docu.common;",
            "enum ContainerKind",
            "enum DocumentFormat",
            "enum OfficeFamily",
            "CONTAINER_KIND_CFB = 1;",
            "CONTAINER_KIND_OLE_OBJECT = 2;",
            "CONTAINER_KIND_BIFF = 3;",
            "CONTAINER_KIND_OOXML_ZIP = 4;",
            "CONTAINER_KIND_ONENOTE = 6;",
            "CONTAINER_KIND_UNKNOWN = 12;",
            "DOCUMENT_FORMAT_XLS = 1;",
            "DOCUMENT_FORMAT_WORD_XML = 12;",
            "DOCUMENT_FORMAT_PPA = 16;",
            "DOCUMENT_FORMAT_ONENOTE_SECTION = 29;",
            "DOCUMENT_FORMAT_OLE_OBJECT = 36;",
            "DOCUMENT_FORMAT_VBA_SOURCE = 42;",
            "DOCUMENT_FORMAT_INTERNET_SHORTCUT = 44;",
            "DOCUMENT_FORMAT_SHELL_LINK = 45;",
            "DOCUMENT_FORMAT_UNKNOWN = 46;",
            "OFFICE_FAMILY_EXCEL = 1;",
            "OFFICE_FAMILY_ONENOTE = 6;",
            "OFFICE_FAMILY_UNKNOWN = 7;",
            "[ECMA-376]",
            "[MS-CFB]",
            "[MS-ONE]",
            "[MS-OFFCRYPTO]",
        ] {
            assert!(
                COMMON_PROTO.contains(needle),
                "common proto is missing {needle}"
            );
        }
    }

    #[test]
    fn common_proto_keeps_proto2_compatible_collection_shapes() {
        assert!(!COMMON_PROTO.contains("map<"));
    }
}
