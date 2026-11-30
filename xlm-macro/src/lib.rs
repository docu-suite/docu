//! Workbook loading, formula evaluation and emulation of Excel 4.0 macros.

mod analysis;
mod analysis_model;
mod config;
mod env;
mod env_config;
mod env_defaults;
mod env_value;
mod error;
mod eval;
mod extract;
mod function_aliases;
pub mod function_inventory;
mod model;
pub mod parser;
pub mod semantics;
mod semantics_lightweight;
mod semantics_model;
mod semantics_specs;
#[cfg(test)]
mod semantics_tests;
mod workbook;

pub use analysis::{analyze_bytes, analyze_file, analyze_workbook, registered_alias_names};
pub use analysis_model::{AnalysisResult, AnalyzeOptions};
pub use env::EnvironmentConfig;
pub use error::{Result, XlmError};
pub use eval::{
    AnalysisDiagnostics, DiagnosticFlag, EvalResult, EvalStatus, FileRecord, InterpretationRecord,
    Interpreter, has_explicit_evaluator_handler,
};
pub use extract::{ExtractRecord, collect_extract_records};
pub use model::Workbook;
pub use parser::parse_formula;
pub use workbook::{LoadOptions, load_workbook, load_workbook_bytes, supports_document_format};
