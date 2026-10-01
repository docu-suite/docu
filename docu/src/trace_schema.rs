//! Canonical schema for trace output.
//!
//! Current `trace.txt` snapshots are rendered from the typed trace model in
//! `trace_model`, which mirrors this protobuf schema. Keep this schema in sync
//! before changing trace fields, statuses, or context variants.

/// Protobuf schema for document/macro trace output.
pub const TRACE_PROTO: &str = include_str!("../proto/docu/trace.proto");

#[cfg(test)]
mod tests {
    use super::TRACE_PROTO;

    #[test]
    fn trace_proto_documents_public_trace_model() {
        for needle in [
            "syntax = \"proto2\";",
            "package docu.trace;",
            "import \"docu/common.proto\";",
            "message Trace",
            "message TraceRecord",
            "enum TraceKind",
            "enum TraceStatus",
            "message TraceContext",
            "oneof kind",
            "oneof detail",
            "DocumentContext document = 1;",
            "XlmContext xlm = 2;",
            "VbaContext vba = 3;",
            "VbaPcodeContext vba_pcode = 4;",
            "WindowsRuntimeContext windows_runtime = 5;",
            "TRACE_KIND_DOCUMENT = 1;",
            "TRACE_KIND_XLM = 2;",
            "TRACE_KIND_VBA = 3;",
            "TRACE_KIND_VBA_PCODE = 4;",
            "TRACE_STATUS_FULL_EVALUATION = 2;",
            "TRACE_STATUS_HOST_ACTION = 6;",
            "TRACE_STATUS_CALL_DLL = 14;",
            "TRACE_STATUS_DOCUMENT_DATA = 23;",
            "TRACE_STATUS_EMULATION_FLOW = 24;",
            "required docu.common.DocumentFormat format = 1;",
            "required docu.common.ContainerKind container = 2;",
            "message WindowsRuntimeCall",
            "message InlineXlmBridge",
            "message BytesValue",
            "[MS-OVBA]",
            "[MS-CFB]",
            "[ECMA-376]",
        ] {
            assert!(
                TRACE_PROTO.contains(needle),
                "trace proto is missing {needle}"
            );
        }
    }

    #[test]
    fn trace_proto_keeps_proto2_compatible_collection_shapes() {
        assert!(!TRACE_PROTO.contains("map<"));
    }
}
