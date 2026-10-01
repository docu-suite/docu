use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use docu_core::excel::{CellRef, FormulaSourcePart, Value};

use crate::model::MacroSheetSnapshot;
use crate::parser::Expr;

use super::binder;
use super::formula_source::compact_formula_source_parts;
use super::native_signature::NativePrototype;
use super::unwrap_str_literal;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum EvalStatus {
    FullEvaluation,
    PartialEvaluation,
    Error,
    NotImplemented,
    End,
    Branching,
    FullBranching,
    HostAction,
    EnvEmulation,
    ExternalFunction,
    UnresolvedValue,
    SemanticViolation,
    Ignored,
}

impl EvalStatus {
    pub fn name(&self) -> &'static str {
        match self {
            Self::FullEvaluation => "FullEvaluation",
            Self::PartialEvaluation => "PartialEvaluation",
            Self::Error => "Error",
            Self::NotImplemented => "NotImplemented",
            Self::End => "End",
            Self::Branching => "Branching",
            Self::FullBranching => "FullBranching",
            Self::HostAction => "HostAction",
            Self::EnvEmulation => "EnvEmulation",
            Self::ExternalFunction => "ExternalFunction",
            Self::UnresolvedValue => "UnresolvedValue",
            Self::SemanticViolation => "SemanticViolation",
            Self::Ignored => "IGNORED",
        }
    }
}

#[derive(Clone, Debug)]
pub struct EvalResult {
    next_cell: Option<CellRef>,
    pub(crate) status: EvalStatus,
    pub(crate) value: Value,
    pub(crate) text: String,
    /// Expression text that should be staged by FORMULA/FORMULA.FILL when the
    /// analyst-facing text has been collapsed for readability.
    formula_source: Option<String>,
    /// Structured representation of `formula_source` used for analyst-facing
    /// display. Literal pieces came from evaluated strings; expression pieces
    /// are still formula syntax and must not be folded into quoted text.
    pub(super) formula_source_parts: Option<Vec<FormulaSourcePart>>,
    output_level: u8,
    pub(super) suppress_fallthrough: bool,
}

impl EvalResult {
    pub(crate) fn new(status: EvalStatus, value: Value, text: impl Into<String>) -> Self {
        Self {
            next_cell: None,
            status,
            value,
            text: text.into(),
            formula_source: None,
            formula_source_parts: None,
            output_level: 0,
            suppress_fallthrough: false,
        }
    }

    pub fn status(&self) -> EvalStatus {
        self.status
    }

    pub fn value(&self) -> &Value {
        &self.value
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn with_next(mut self, next_cell: Option<CellRef>) -> Self {
        self.next_cell = next_cell;
        self
    }

    pub(super) fn next_cell(&self) -> Option<&CellRef> {
        self.next_cell.as_ref()
    }

    pub(super) fn has_next_cell(&self) -> bool {
        self.next_cell.is_some()
    }

    pub(super) fn set_next_cell(&mut self, next_cell: Option<CellRef>) {
        self.next_cell = next_cell;
    }

    pub(super) fn clear_next_cell(&mut self) {
        self.next_cell = None;
    }

    pub(super) fn without_fallthrough(mut self) -> Self {
        self.suppress_fallthrough = true;
        self
    }

    pub(super) fn set_output_level(&mut self, output_level: u8) {
        self.output_level = output_level;
    }

    pub(super) fn output_level(&self) -> u8 {
        self.output_level
    }

    pub fn formula_source(&self) -> Option<&str> {
        self.formula_source.as_deref()
    }

    #[cfg(test)]
    pub(super) fn with_formula_source(mut self, source: impl Into<String>) -> Self {
        self.formula_source = Some(source.into());
        self
    }

    pub(super) fn with_formula_source_parts(
        mut self,
        source: impl Into<String>,
        parts: Vec<FormulaSourcePart>,
    ) -> Self {
        self.formula_source = Some(source.into());
        self.formula_source_parts = Some(compact_formula_source_parts(parts));
        self
    }

    pub(crate) fn text_unwrapped(&self) -> String {
        unwrap_str_literal(&self.text)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InterpretationRecord {
    pub(crate) cell: CellRef,
    pub(crate) status: EvalStatus,
    pub(crate) formula: String,
    pub(crate) indent: usize,
    pub(crate) output_level: u8,
}

impl InterpretationRecord {
    pub fn cell(&self) -> &CellRef {
        &self.cell
    }

    pub fn status(&self) -> EvalStatus {
        self.status
    }

    pub fn formula(&self) -> &str {
        &self.formula
    }

    pub fn indent(&self) -> usize {
        self.indent
    }

    pub fn output_level(&self) -> u8 {
        self.output_level
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileRecord {
    file_access: String,
    file_content: String,
    file_position: usize,
    content_known: bool,
}

impl FileRecord {
    pub(crate) fn new(file_access: String, content_known: bool) -> Self {
        Self {
            file_access,
            file_content: String::new(),
            file_position: 0,
            content_known,
        }
    }

    pub fn access(&self) -> &str {
        &self.file_access
    }

    pub fn content(&self) -> &str {
        &self.file_content
    }

    pub fn content_len(&self) -> usize {
        self.file_content.len()
    }

    pub fn position(&self) -> usize {
        self.file_position
    }

    pub fn content_known(&self) -> bool {
        self.content_known
    }

    pub(crate) fn set_position_from_excel_index(&mut self, position: f64) {
        self.file_position = position.max(1.0) as usize - 1;
    }

    pub(crate) fn append(&mut self, content: &str, ending: &str) {
        self.file_content.push_str(content);
        self.file_content.push_str(ending);
        self.file_position = self.file_content.chars().count();
    }

    pub(crate) fn read_chars(&mut self, count: usize) -> Option<String> {
        if !self.content_known {
            return None;
        }
        let start = self.file_position;
        let result = self
            .file_content
            .chars()
            .skip(start)
            .take(count)
            .collect::<String>();
        self.file_position = start.saturating_add(result.chars().count());
        Some(result)
    }

    pub(crate) fn read_line(&mut self) -> Option<String> {
        if !self.content_known {
            return None;
        }
        let chars = self.file_content.chars().collect::<Vec<_>>();
        let start = self.file_position.min(chars.len());
        let mut end = start;
        while end < chars.len() && chars[end] != '\r' && chars[end] != '\n' {
            end += 1;
        }
        let result = chars[start..end].iter().collect::<String>();
        let mut next_position = end;
        if next_position < chars.len() {
            if chars[next_position] == '\r'
                && next_position + 1 < chars.len()
                && chars[next_position + 1] == '\n'
            {
                next_position += 2;
            } else {
                next_position += 1;
            }
        }
        self.file_position = next_position;
        Some(result)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum DiagnosticFlag {
    Anomaly,
    Timeout,
    EventLimit,
    LoopBreak,
    EvalDepthLimit,
    EvalNodeLimit,
    MemoryCaptureLimit,
    SemanticViolation,
}

impl DiagnosticFlag {
    pub fn name(self) -> &'static str {
        match self {
            Self::Anomaly => "anomaly",
            Self::Timeout => "timeout",
            Self::EventLimit => "event-limit",
            Self::LoopBreak => "loop-break",
            Self::EvalDepthLimit => "eval-depth-limit",
            Self::EvalNodeLimit => "eval-node-limit",
            Self::MemoryCaptureLimit => "memory-capture-limit",
            Self::SemanticViolation => "semantic-violation",
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AnalysisDiagnostics {
    flags: BTreeSet<DiagnosticFlag>,
    warnings: Vec<String>,
}

impl AnalysisDiagnostics {
    pub fn flags(&self) -> &BTreeSet<DiagnosticFlag> {
        &self.flags
    }

    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    pub fn has_flag(&self, flag: DiagnosticFlag) -> bool {
        self.flags.contains(&flag)
    }

    pub fn is_empty(&self) -> bool {
        self.flags.is_empty() && self.warnings.is_empty()
    }

    pub(crate) fn record(&mut self, flags: &[DiagnosticFlag], warning: String) {
        for flag in flags {
            self.flags.insert(*flag);
        }
        if !self.warnings.contains(&warning) {
            self.warnings.push(warning);
        }
    }
}

#[derive(Clone)]
pub(super) struct BranchFrame {
    pub(super) current: CellRef,
    pub(super) formula: Option<Expr>,
    pub(super) macrosheets: MacroSheetSnapshot,
    pub(super) evaluated_values: HashMap<CellRef, Value>,
    pub(super) function_call_stack: Vec<FunctionCallFrame>,
    pub(super) indent: usize,
    pub(super) desc: String,
}

#[derive(Clone)]
pub(super) struct LoopFrame {
    pub(super) start_point: CellRef,
    pub(super) active: bool,
    pub(super) iterator_cells: Option<Vec<CellRef>>,
    pub(super) iterator_index: usize,
    pub(super) variable_name: Option<String>,
    pub(super) numeric_loop: Option<ForLoopState>,
    pub(super) condition_expr: Option<Expr>,
    pub(super) progress_signature: Option<String>,
}

#[derive(Clone)]
pub(super) struct ForLoopState {
    pub(super) end: f64,
    pub(super) step: f64,
}

#[derive(Clone)]
pub(super) struct PendingSideEffect {
    pub(super) cell: CellRef,
    pub(super) result: EvalResult,
    pub(super) function_call_stack: Vec<FunctionCallFrame>,
}

#[derive(Clone)]
pub(super) struct MacroCallArgument {
    pub(super) caller: CellRef,
    pub(super) expr: Expr,
    pub(super) reference: Option<CellRef>,
    pub(super) mode: binder::ArgumentMode,
}

#[derive(Clone)]
pub(super) struct FunctionCallFrame {
    pub(super) return_cell: CellRef,
    pub(super) args: Vec<MacroCallArgument>,
    pub(super) next_arg_index: usize,
    pub(super) return_defined_name: Option<String>,
    pub(super) allow_implicit_return: bool,
}

#[derive(Clone, Debug)]
pub(super) struct RegisteredFunction {
    pub(super) name: String,
    pub(super) prototype: Option<NativePrototype>,
}
