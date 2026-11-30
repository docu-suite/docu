use std::collections::BTreeMap;

use crate::trace_model::Trace;
use crate::vba_runtime::VbaExecutionSource;

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DocumentEmulationOptions {
    pub password: Option<String>,
    pub passwords: BTreeMap<String, String>,
    pub vba_entrypoints: Vec<String>,
    pub xlm_start_point: String,
    pub trace_environment: bool,
    pub environment: Vec<String>,
    pub timeout: u64,
    pub max_emulation_steps: Option<usize>,
    pub max_vba_steps: Option<usize>,
    pub max_vba_loop_iterations: Option<usize>,
    pub vba_execution_source: VbaExecutionSource,
    pub strict: bool,
    pub strict_semantics: bool,
    pub file_info_offsets: bool,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FileInfoOptions {
    pub password: Option<String>,
    pub passwords: BTreeMap<String, String>,
    pub strict: bool,
    pub offsets: bool,
    pub full: bool,
}

#[derive(Clone, Debug, Default)]
pub struct DocumentEmulationOutput {
    pub(crate) info: String,
    pub(crate) file_info: String,
    pub(crate) trace: String,
    pub(crate) trace_model: Trace,
}

impl DocumentEmulationOutput {
    pub fn info(&self) -> &str {
        &self.info
    }

    pub fn file_info(&self) -> &str {
        &self.file_info
    }

    pub fn trace(&self) -> &str {
        &self.trace
    }

    pub fn trace_model(&self) -> &Trace {
        &self.trace_model
    }

    pub fn render_with_sections(&self) -> String {
        let mut output = String::new();
        output.push_str("\n== Document ==\n");
        output.push_str(&self.info);
        output.push_str("\n== File Info ==\n");
        output.push_str(&self.file_info);
        output.push_str("\n== Unified Trace ==\n");
        output.push_str(&self.trace);
        output
    }

    pub fn render_trace_section(&self) -> String {
        let mut output = String::new();
        output.push_str("== Unified Trace ==\n");
        output.push_str(&self.trace);
        output
    }
}
