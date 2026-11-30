//! Recursive document inspection, macro emulation and structured analysis reports.

mod common_schema;
mod document_input;
mod embedded_runtime;
mod emul;
mod emul_model;
mod emulation_flow;
mod error;
mod file_info_cfb;
mod file_info_crypto;
mod file_info_embedded;
mod file_info_hash;
mod file_info_mime;
mod file_info_model;
mod file_info_onenote;
mod file_info_ooxml;
mod file_info_outlook;
#[cfg(test)]
mod file_info_projection_tests;
mod file_info_render;
mod file_info_rtf;
mod file_info_schema;
mod file_info_structure;
mod file_info_summary;
mod file_info_sylk;
mod file_info_tree;
mod inline_xlm;
mod macro_emulation;
mod macro_host_data;
mod passwords;
mod pcode_artifacts;
mod pcode_bridge;
mod pcode_code_model;
mod pcode_project;
mod pcode_runtime;
mod pcode_source;
mod pcode_stomping;
mod pcode_trace_adapter;
mod runtime;
mod runtime_content;
mod trace_context;
mod trace_detail;
mod trace_model;
mod trace_schema;
mod trace_status;
mod trace_windows;
mod vba_environment;
mod vba_file_info;
mod vba_output;
mod vba_project;
mod vba_runtime;
mod vba_trace_bridge;
mod xlm_bridge;
mod xlm_document_emulation;
mod xlm_runtime;

pub use common_schema::COMMON_PROTO;
pub use emul::{render_document_emulation, render_document_emulation_bytes_output};
pub use emul_model::{DocumentEmulationOptions, DocumentEmulationOutput, FileInfoOptions};
pub use error::{DocuError, DocuResult};
pub use file_info_render::{analyze_file_info_bytes, render_file_info, render_file_info_bytes};
pub use file_info_schema::FILE_INFO_PROTO;
pub use file_info_structure::FileInfoSnapshot;
pub use pcode_artifacts::{PreparedPcodeModule, prepare_module_pcode_artifacts};
pub use runtime::DocumentRuntime;
pub use trace_model::{
    BranchDecision, DocumentContext, DocumentLoad, EnvironmentValue, HostAction, HostActionKind,
    InlineXlmBridge, RuntimeWarning, Trace, TraceContext, TraceDetail, TraceKind, TraceRecord,
    TraceStatus, UnresolvedValue, VbaContext, VbaPcodeContext, WindowsRuntimeContext, XlmContext,
};
pub use trace_schema::TRACE_PROTO;
pub use trace_windows::{CallArgument, EvaluationCompleteness, WindowsRuntimeCall};
pub use vba_output::module_output_path;
pub use vba_project::runtime_modules_for_project;
pub use vba_runtime::VbaExecutionSource;
