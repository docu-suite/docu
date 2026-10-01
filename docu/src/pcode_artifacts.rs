use docu_core::vba::{VbaModule, VbaPcodeInspection, VbaProject};
use vba_pcode::{
    PcodeControlFlowSummary, PcodeIdReferenceSummary, PcodeLiftedStatement, PcodeModule,
    PcodeNameMap, PcodeOwnedProcedureContext, PcodeOwnedProcedureParameter, PcodeProcedureContext,
    PcodeProcedureName, PcodeProcedureParameter, PcodeRuntimeOperation, PcodeStringStateSummary,
};

use crate::pcode_bridge::{decode_module_pcode, name_map_for_pcode, pcode_decode_warnings};
use crate::pcode_code_model::inferred_code_model_call_target_names;
use crate::pcode_runtime::pcode_operations_to_standalone_trace_text;
use crate::pcode_source::{
    PcodeSourceProcedureName, compiled_procedure_context_names, matched_procedure_contexts,
    source_procedure_names,
};
use crate::pcode_stomping::compare_source_with_pcode;
use crate::runtime::DocumentRuntime;

pub struct PreparedPcodeModule {
    decoded: PcodeModule,
    name_map: PcodeNameMap,
    source_labels_trusted: bool,
    procedure_contexts: Vec<PcodeOwnedProcedureContext>,
    call_targets: Vec<PcodeOwnedProcedureContext>,
}

pub fn prepare_module_pcode_artifacts(
    project: &VbaProject,
    module: &VbaModule,
    pcode: &VbaPcodeInspection,
    runtime: Option<&DocumentRuntime>,
) -> Result<PreparedPcodeModule, Box<dyn std::error::Error>> {
    let source_procedures = source_procedure_names(&module.source);
    prepare_module_pcode_artifacts_with_source_scope(
        project,
        module,
        pcode,
        runtime,
        &module.source,
        source_procedures,
        None,
    )
}

pub(crate) fn prepare_module_pcode_artifacts_with_source_scope(
    project: &VbaProject,
    module: &VbaModule,
    pcode: &VbaPcodeInspection,
    runtime: Option<&DocumentRuntime>,
    source_for_stomping_check: &str,
    source_procedures: Vec<PcodeSourceProcedureName>,
    trusted_call_targets: Option<&[PcodeSourceProcedureName]>,
) -> Result<PreparedPcodeModule, Box<dyn std::error::Error>> {
    let decoded = decode_module_pcode(module, pcode, project.codepage)?;
    let name_map = match runtime {
        Some(runtime) => name_map_for_pcode(pcode)
            .with_host_data(runtime.pcode_host_data_for_vba_project(project)),
        None => name_map_for_pcode(pcode),
    };
    let source_labels_trusted =
        !compare_source_with_pcode(&decoded, source_for_stomping_check, &name_map)
            .possible_stomping;

    let matched_contexts =
        matched_procedure_contexts(&decoded, &source_procedures, source_labels_trusted);
    let (procedure_contexts, compiled_procedures) = if !matched_contexts.is_empty() {
        (
            matched_contexts
                .into_iter()
                .map(owned_procedure_context)
                .collect(),
            Vec::new(),
        )
    } else if !source_labels_trusted {
        let compiled = compiled_procedure_context_names(&decoded, &name_map);
        let contexts = compiled
            .iter()
            .cloned()
            .map(owned_source_procedure)
            .collect();
        (contexts, compiled)
    } else {
        (Vec::new(), Vec::new())
    };

    let mut call_targets = if source_labels_trusted {
        trusted_call_targets.unwrap_or(&source_procedures).to_vec()
    } else if !compiled_procedures.is_empty() {
        compiled_procedures
    } else {
        Vec::new()
    };
    if call_targets.is_empty() {
        call_targets.extend(inferred_code_model_call_target_names(&decoded, &name_map));
    }

    Ok(PreparedPcodeModule {
        decoded,
        name_map,
        source_labels_trusted,
        procedure_contexts,
        call_targets: call_targets
            .into_iter()
            .map(owned_source_procedure)
            .collect(),
    })
}

impl PreparedPcodeModule {
    pub fn validate_decoding(&self) -> vba_pcode::Result<()> {
        self.decoded.validate_decoding()
    }

    pub(crate) fn decode_warnings(&self) -> Vec<String> {
        pcode_decode_warnings(&self.decoded)
    }

    pub fn source_labels_trusted(&self) -> bool {
        self.source_labels_trusted
    }

    fn procedure_contexts(&self) -> Vec<PcodeProcedureContext<'_>> {
        self.procedure_contexts
            .iter()
            .map(borrowed_procedure_context)
            .collect()
    }

    fn procedure_names(&self) -> Vec<PcodeProcedureName<'_>> {
        self.procedure_contexts
            .iter()
            .map(borrowed_procedure_name)
            .collect()
    }

    fn call_target_names(&self) -> Vec<PcodeProcedureName<'_>> {
        self.call_targets
            .iter()
            .map(borrowed_procedure_name)
            .collect()
    }

    pub fn render_decompiled_trace(&self) -> String {
        self.decoded
            .render_decompiled_trace_with_context(&self.procedure_names(), &self.name_map)
    }

    pub fn render_disassembly(&self) -> String {
        self.decoded.render_disassembly()
    }

    pub fn render_lifted_ir(&self) -> String {
        self.decoded.render_lifted_ir_with_context(&self.name_map)
    }

    pub fn render_control_flow_summary(&self) -> String {
        self.decoded.render_control_flow_summary()
    }

    pub fn control_flow_summary(&self) -> PcodeControlFlowSummary {
        self.decoded.control_flow_summary()
    }

    pub fn id_references(&self) -> Option<PcodeIdReferenceSummary> {
        self.decoded.id_references()
    }

    pub fn string_state_summary(&self) -> Option<PcodeStringStateSummary> {
        self.decoded.string_state_summary()
    }

    pub fn procedure_start_operands(&self) -> Vec<(usize, u32)> {
        let mut procedures = Vec::new();
        for line in self.decoded.lift_lines() {
            for statement in line.statements {
                if let PcodeLiftedStatement::ProcedureStart { operand } = statement {
                    procedures.push((line.index, operand));
                }
            }
        }
        procedures
    }

    pub(crate) fn runtime_operations(&self) -> Vec<PcodeRuntimeOperation> {
        self.decoded
            .runtime_operations_with_procedure_contexts_and_call_targets(
                &self.procedure_contexts(),
                &self.call_target_names(),
                &self.name_map,
            )
    }

    pub fn standalone_runtime_trace_text(&self) -> String {
        pcode_operations_to_standalone_trace_text(&self.runtime_operations())
    }
}

fn owned_source_procedure(procedure: PcodeSourceProcedureName) -> PcodeOwnedProcedureContext {
    PcodeOwnedProcedureContext {
        name: procedure.name,
        kind: procedure.kind,
        parameters: procedure
            .parameters
            .into_iter()
            .map(|parameter| PcodeOwnedProcedureParameter {
                name: parameter.name,
                typ: parameter.typ,
            })
            .collect(),
    }
}

fn owned_procedure_context(procedure: PcodeProcedureContext<'_>) -> PcodeOwnedProcedureContext {
    PcodeOwnedProcedureContext {
        name: procedure.name.to_string(),
        kind: static_procedure_kind(procedure.kind),
        parameters: procedure
            .parameters
            .into_iter()
            .map(|parameter| PcodeOwnedProcedureParameter {
                name: parameter.name.to_string(),
                typ: parameter.typ.map(str::to_string),
            })
            .collect(),
    }
}

fn static_procedure_kind(kind: &str) -> &'static str {
    match kind {
        "function" => "function",
        "property_get" => "property_get",
        "property_let" => "property_let",
        "property_set" => "property_set",
        _ => "sub",
    }
}

fn borrowed_procedure_context(procedure: &PcodeOwnedProcedureContext) -> PcodeProcedureContext<'_> {
    PcodeProcedureContext {
        name: procedure.name.as_str(),
        kind: procedure.kind,
        parameters: procedure
            .parameters
            .iter()
            .map(|parameter| PcodeProcedureParameter {
                name: parameter.name.as_str(),
                typ: parameter.typ.as_deref(),
            })
            .collect(),
    }
}

fn borrowed_procedure_name(procedure: &PcodeOwnedProcedureContext) -> PcodeProcedureName<'_> {
    PcodeProcedureName {
        name: procedure.name.as_str(),
        kind: procedure.kind,
    }
}
