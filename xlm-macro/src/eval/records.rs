use docu_core::excel::{CellRef, Value, format_cell_ref};

use crate::env_value::EnvValue;

use super::display_utils::extract_strings;
use super::types::{
    BranchFrame, DiagnosticFlag, EvalResult, EvalStatus, FunctionCallFrame, InterpretationRecord,
};
use super::{Interpreter, binder};

impl Interpreter {
    pub(super) fn handle_record(
        &mut self,
        records: &mut Vec<InterpretationRecord>,
        current: &CellRef,
        mut result: EvalResult,
        desc: &str,
        stack_record: bool,
    ) {
        if stack_record && !desc.is_empty() {
            result.text = format!("{desc} {}", result.text).trim().to_string();
        }
        self.push_filtered_record(records, current, result, self.indent_level);
    }

    pub(super) fn drain_side_effect_records(
        &mut self,
        records: &mut Vec<InterpretationRecord>,
        parent_cell: &CellRef,
        parent_result: &EvalResult,
        indent: usize,
    ) -> bool {
        let pending = std::mem::take(&mut self.pending_side_effects);
        let mut emitted_for_parent_cell = false;
        for effect in pending {
            let same_cell = effect.cell == *parent_cell;
            let next_cell = effect.result.next_cell().cloned();
            if same_cell
                && effect.result.status == parent_result.status
                && effect.result.text == parent_result.text
            {
                if parent_result.next_cell() != next_cell.as_ref() {
                    self.enqueue_side_effect_branch(next_cell, effect.function_call_stack, indent);
                }
                continue;
            }
            if self.push_filtered_record(records, &effect.cell, effect.result, indent) && same_cell
            {
                emitted_for_parent_cell = true;
            }
            self.enqueue_side_effect_branch(next_cell, effect.function_call_stack, indent);
        }
        emitted_for_parent_cell
    }

    pub(super) fn drain_environment_records(
        &mut self,
        records: &mut Vec<InterpretationRecord>,
        current: &CellRef,
        indent: usize,
    ) {
        let pending = std::mem::take(&mut self.pending_environment_records);
        for text in pending {
            self.push_filtered_record(
                records,
                current,
                EvalResult::new(EvalStatus::EnvEmulation, Value::Text(text.clone()), text),
                indent,
            );
        }
    }

    pub(super) fn drain_external_function_records(
        &mut self,
        records: &mut Vec<InterpretationRecord>,
        current: &CellRef,
        indent: usize,
    ) {
        let pending = std::mem::take(&mut self.pending_external_function_records);
        for text in pending {
            self.push_filtered_record(
                records,
                current,
                EvalResult::new(
                    EvalStatus::ExternalFunction,
                    Value::Text(text.clone()),
                    text,
                ),
                indent,
            );
        }
    }

    pub(super) fn drain_unresolved_value_records(
        &mut self,
        records: &mut Vec<InterpretationRecord>,
        current: &CellRef,
        indent: usize,
    ) {
        let pending = std::mem::take(&mut self.pending_unresolved_value_records);
        for text in pending {
            let emit_key = format!("emit:{}:{}", current, unresolved_value_category(&text));
            if !self.unresolved_value_seen.insert(emit_key) {
                continue;
            }
            self.push_filtered_record(
                records,
                current,
                EvalResult::new(EvalStatus::UnresolvedValue, Value::Text(text.clone()), text),
                indent,
            );
        }
    }

    pub(super) fn drain_semantic_records(
        &mut self,
        records: &mut Vec<InterpretationRecord>,
        current: &CellRef,
        indent: usize,
    ) {
        let pending = std::mem::take(&mut self.pending_semantic_records);
        for text in pending {
            self.push_filtered_record(
                records,
                current,
                EvalResult::new(
                    EvalStatus::SemanticViolation,
                    Value::Text(text.clone()),
                    text,
                ),
                indent,
            );
        }
    }

    pub(super) fn env_result(&mut self, original_text: &str, value: EnvValue) -> EvalResult {
        if self.environment.trace_enabled() {
            self.pending_environment_records
                .push(format!("{original_text} -> {}", value.text));
        }
        EvalResult::new(EvalStatus::FullEvaluation, value.value, value.text)
    }

    pub(super) fn execution_path_entry(&self, current: &CellRef, result: &EvalResult) -> String {
        let call_context = self
            .function_call_stack
            .iter()
            .map(|frame| {
                format!(
                    "{}:{}",
                    format_cell_ref(&frame.return_cell),
                    frame.next_arg_index
                )
            })
            .collect::<Vec<_>>()
            .join(">");
        format!(
            "{}|{}|{}|{}",
            call_context,
            current.local_addr(),
            result.text,
            result.value.display_text()
        )
    }

    pub(super) fn enqueue_side_effect_branch(
        &mut self,
        next_cell: Option<CellRef>,
        function_call_stack: Vec<FunctionCallFrame>,
        indent: usize,
    ) {
        if let Some(next_cell) = next_cell {
            self.branch_stack.push(BranchFrame {
                current: next_cell,
                formula: None,
                macrosheets: self.workbook.macro_sheet_snapshot(),
                evaluated_values: self.evaluated_values.clone(),
                function_call_stack,
                indent,
                desc: String::new(),
            });
        }
    }

    pub(super) fn push_filtered_record(
        &self,
        records: &mut Vec<InterpretationRecord>,
        current: &CellRef,
        result: EvalResult,
        indent: usize,
    ) -> bool {
        let status = trace_status(result.status, &result.text);
        let result_output_level = result.output_level();
        if self.output_level >= 3 && result_output_level == 2 {
            let mut pushed = false;
            for string in extract_strings(&result.text) {
                records.push(InterpretationRecord {
                    cell: current.clone(),
                    status,
                    formula: string,
                    indent,
                    output_level: result_output_level,
                });
                pushed = true;
            }
            pushed
        } else if result_output_level >= self.output_level {
            records.push(InterpretationRecord {
                cell: current.clone(),
                status,
                formula: result.text,
                indent,
                output_level: result_output_level,
            });
            true
        } else {
            false
        }
    }

    pub(super) fn anomaly(&mut self, flags: &[DiagnosticFlag], message: impl Into<String>) {
        let mut all_flags = Vec::with_capacity(flags.len() + 1);
        all_flags.push(DiagnosticFlag::Anomaly);
        all_flags.extend_from_slice(flags);
        self.record_diagnostic(&all_flags, format!("anomaly: {}", message.into()));
    }

    pub(super) fn limit(&mut self, flags: &[DiagnosticFlag], message: impl Into<String>) {
        self.record_diagnostic(flags, format!("limit: {}", message.into()));
    }

    pub(super) fn record_diagnostic(&mut self, flags: &[DiagnosticFlag], warning: String) {
        if !self.diagnostics.warnings().contains(&warning) {
            log::warn!("{warning}");
        }
        self.diagnostics.record(flags, warning);
    }

    pub(super) fn record_binding_diagnostics(&mut self, binding: &binder::FunctionBinding) {
        let _localized_alias_languages = binding.alias_languages();
        for diagnostic in binding.semantic_diagnostics() {
            self.record_semantic_violation(diagnostic);
        }
    }

    pub(super) fn record_semantic_violation(&mut self, text: String) {
        if self.semantic_violation_seen.insert(text.clone()) {
            self.pending_semantic_records.push(text);
            if self.strict_semantics {
                self.semantic_strict_failed = true;
                self.record_diagnostic(
                    &[DiagnosticFlag::SemanticViolation],
                    "strict-semantics: semantic violation stopped emulation".to_string(),
                );
            }
        }
    }

    pub(super) fn record_external_function(&mut self, text: String) {
        if self.external_function_seen.insert(text.clone()) {
            self.pending_external_function_records.push(text);
        }
    }

    pub(super) fn record_unresolved_value(
        &mut self,
        key: impl Into<String>,
        text: impl Into<String>,
    ) {
        let key = key.into();
        if self.unresolved_value_seen.insert(key) {
            self.pending_unresolved_value_records.push(text.into());
        }
    }
}

fn trace_status(status: EvalStatus, text: &str) -> EvalStatus {
    if matches!(
        status,
        EvalStatus::FullEvaluation | EvalStatus::PartialEvaluation
    ) && is_host_action_formula(text)
    {
        EvalStatus::HostAction
    } else {
        status
    }
}

fn unresolved_value_category(text: &str) -> &str {
    text.split_once(':').map_or(text, |(category, _)| category)
}

fn is_host_action_formula(text: &str) -> bool {
    let text = text.trim_start_matches(|ch: char| ch.is_ascii_whitespace());
    let Some(name_end) = text.find('(') else {
        return false;
    };
    let name = text[..name_end].trim().to_ascii_uppercase();
    matches!(
        name.as_str(),
        "ADDIN.MANAGER"
            | "ALERT"
            | "APP.ACTIVATE"
            | "CALL"
            | "CLOSE"
            | "DIALOG.BOX"
            | "EXEC"
            | "EXECUTE"
            | "FCLOSE"
            | "FILE.DELETE"
            | "FOPEN"
            | "FWRITE"
            | "FWRITELN"
            | "MESSAGE"
            | "OPEN"
            | "OPTIONS.GENERAL"
            | "REGISTER"
            | "REGISTER.ID"
            | "SAVE.AS"
            | "SEND.KEYS"
            | "UNREGISTER"
            | "WINDOW.TITLE"
    )
}
