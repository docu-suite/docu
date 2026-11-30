use std::collections::BTreeMap;

use docu_core::excel::CellRef;
use docu_win_rt::{MemoryRecord, WindowsCall};

use crate::env::EnvironmentConfig;
use crate::eval::{AnalysisDiagnostics, FileRecord, InterpretationRecord};
use crate::model::Workbook;

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AnalyzeOptions {
    pub start_point: String,
    pub environment: EnvironmentConfig,
    pub day: Option<u32>,
    pub output_level: u8,
    pub timeout: u64,
    pub rng_seed: Option<u64>,
    pub max_emulation_steps: Option<usize>,
    pub strict_semantics: bool,
}

impl Default for AnalyzeOptions {
    fn default() -> Self {
        Self {
            start_point: String::new(),
            environment: EnvironmentConfig::default(),
            day: None,
            output_level: 0,
            timeout: 0,
            rng_seed: None,
            max_emulation_steps: None,
            strict_semantics: false,
        }
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct AnalysisResult {
    workbook: Workbook,
    entry_point: Option<CellRef>,
    records: Vec<InterpretationRecord>,
    windows_calls: Vec<WindowsCall>,
    memory: Vec<MemoryRecord>,
    files: BTreeMap<String, FileRecord>,
    diagnostics: AnalysisDiagnostics,
}

impl AnalysisResult {
    pub(crate) fn new(
        workbook: Workbook,
        entry_point: Option<CellRef>,
        records: Vec<InterpretationRecord>,
        windows_calls: Vec<WindowsCall>,
        memory: Vec<MemoryRecord>,
        files: BTreeMap<String, FileRecord>,
        diagnostics: AnalysisDiagnostics,
    ) -> Self {
        Self {
            workbook,
            entry_point,
            records,
            windows_calls,
            memory,
            files,
            diagnostics,
        }
    }

    pub fn workbook(&self) -> &Workbook {
        &self.workbook
    }

    pub fn entry_point(&self) -> Option<&CellRef> {
        self.entry_point.as_ref()
    }

    pub fn records(&self) -> &[InterpretationRecord] {
        &self.records
    }

    pub fn has_records(&self) -> bool {
        !self.records.is_empty()
    }

    pub fn windows_calls(&self) -> &[WindowsCall] {
        &self.windows_calls
    }

    pub fn memory(&self) -> &[MemoryRecord] {
        &self.memory
    }

    pub fn files(&self) -> &BTreeMap<String, FileRecord> {
        &self.files
    }

    pub fn diagnostics(&self) -> &AnalysisDiagnostics {
        &self.diagnostics
    }
}
