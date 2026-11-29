use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use crate::control_flow::{
    assign_procedure_entry_blocks, build_execution_plan, collect_basic_blocks,
    collect_control_labels, collect_control_lines, collect_procedure_ranges, render_basic_blocks,
    render_control_lines, render_execution_plan, render_procedure_ranges,
};
use crate::id_roles::{PcodeIdRoleState, collect_pcode_statement_ids};
use crate::lifter::lift_line;
use crate::value_state::PcodeStringState;
use crate::{
    PcodeControlFlowSummary, PcodeIdReferenceItem, PcodeIdReferenceSummary, PcodeIdRole,
    PcodeInstructionKind, PcodeLiftedLine, PcodeLiftedStatement, PcodeModule, PcodeNameMap,
    PcodeStringStateSummary, PcodeStringVariable, evaluate_pcode_string_expr,
};

impl PcodeModule {
    pub fn lift_lines(&self) -> Vec<PcodeLiftedLine> {
        self.lines
            .iter()
            .map(|line| lift_line(line, self.vba_version))
            .collect()
    }

    pub(crate) fn with_module_constructor_types(&self, names: &PcodeNameMap) -> PcodeNameMap {
        let mut resolved = names.clone();
        for line in &self.lines {
            for instruction in &line.instructions {
                let PcodeInstructionKind::Named {
                    name: "New", id, ..
                } = instruction.kind
                else {
                    continue;
                };
                let Some(type_name) = self.declaration_context.object_ref_type_name(
                    id,
                    names,
                    self.big_endian,
                    self.is_64bit,
                ) else {
                    continue;
                };
                resolved = resolved.with_constructor_type(id, type_name);
            }
        }
        resolved
    }

    pub fn id_references(&self) -> Option<PcodeIdReferenceSummary> {
        let mut ids = BTreeMap::<u16, BTreeMap<String, PcodeIdRoleState>>::new();
        for line in self.lift_lines() {
            for statement in &line.statements {
                collect_pcode_statement_ids(statement, line.index, &mut ids);
            }
        }
        if ids.is_empty() {
            return None;
        }
        Some(PcodeIdReferenceSummary {
            module_name: self.module_name.clone(),
            module_kind: self.module_kind.clone(),
            stream_name: self.stream_name.clone(),
            ids: ids
                .into_iter()
                .map(|(id, roles)| PcodeIdReferenceItem {
                    id,
                    id_hex: format!("0x{id:04x}"),
                    roles: roles
                        .into_iter()
                        .map(|(role, state)| PcodeIdRole {
                            role,
                            count: state.count,
                            first_line: state.first_line,
                            last_line: state.last_line,
                        })
                        .collect(),
                })
                .collect(),
        })
    }

    pub fn string_state_summary(&self) -> Option<PcodeStringStateSummary> {
        let mut states = BTreeMap::<u16, PcodeStringState>::new();
        for line in self.lift_lines() {
            for statement in line.statements {
                if let PcodeLiftedStatement::Assign { target, value, .. } = statement {
                    match evaluate_pcode_string_expr(&value, &states) {
                        Some(value) => {
                            let state = states.entry(target).or_insert_with(|| PcodeStringState {
                                value: String::new(),
                                updates: 0,
                                first_line: line.index,
                                last_line: line.index,
                            });
                            if state.updates == 0 {
                                state.first_line = line.index;
                            }
                            state.value = value;
                            state.updates += 1;
                            state.last_line = line.index;
                        }
                        None => {
                            states.remove(&target);
                        }
                    }
                }
            }
        }

        let variables = states
            .into_iter()
            .filter_map(|(id, state)| {
                if state.value.len() < 16 && state.updates < 2 {
                    return None;
                }
                Some(PcodeStringVariable {
                    id,
                    id_hex: format!("0x{id:04x}"),
                    updates: state.updates,
                    first_line: state.first_line,
                    last_line: state.last_line,
                    byte_length: state.value.len(),
                    char_length: state.value.chars().count(),
                    sha256: sha256_hex(state.value.as_bytes()),
                })
            })
            .collect::<Vec<_>>();

        (!variables.is_empty()).then(|| PcodeStringStateSummary {
            module_name: self.module_name.clone(),
            module_kind: self.module_kind.clone(),
            stream_name: self.stream_name.clone(),
            variables,
        })
    }

    pub fn render_control_flow_summary(&self) -> String {
        let summary = self.control_flow_summary();
        let mut output = String::new();
        output.push_str(&format!("module: {}\n", summary.module_name));
        output.push_str(&format!("kind: {}\n", summary.module_kind));
        output.push_str(&format!("stream: {}\n\n", summary.stream_name));
        output.push_str("procedures:\n");
        render_procedure_ranges(&mut output, &summary.procedures);
        output.push_str("\ncontrols:\n");
        render_control_lines(&mut output, &summary.controls);
        output.push_str("\nblocks:\n");
        render_basic_blocks(&mut output, &summary.blocks);
        output.push_str("\nexecution_plan:\n");
        render_execution_plan(&mut output, &summary.execution_plan);
        output
    }

    pub fn control_flow_summary(&self) -> PcodeControlFlowSummary {
        let lifted = self.lift_lines();
        let mut procedures = collect_procedure_ranges(&lifted);
        let labels = collect_control_labels(&lifted, &procedures);
        let controls = collect_control_lines(&lifted, &labels, &procedures);
        let blocks = collect_basic_blocks(&lifted, &controls, &procedures);
        assign_procedure_entry_blocks(&mut procedures, &blocks);
        let execution_plan = build_execution_plan(&procedures, &blocks);
        PcodeControlFlowSummary {
            module_name: self.module_name.clone(),
            module_kind: self.module_kind.clone(),
            stream_name: self.stream_name.clone(),
            procedures,
            blocks,
            execution_plan,
            controls,
        }
    }
}
fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}
