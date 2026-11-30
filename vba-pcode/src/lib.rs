//! Decoding, lifting and emulation of compiled VBA P-code.

pub(crate) use object_model::*;
pub(crate) use preview::*;
pub(crate) use preview_host::*;
pub(crate) use preview_native::*;
pub(crate) use replay_state::*;
pub(crate) use string_functions::*;
pub(crate) use value_array::*;
pub(crate) use value_coercion::*;
pub(crate) use value_eval::*;
pub(crate) use value_scalar::*;

mod array_state;
mod control_flow;
mod control_loop;
mod control_record;
mod control_render;
mod control_schedule;
mod control_structured;
mod declaration;
mod decode;
mod decoder;
mod decoder_tables;
mod environment;
mod error;
mod host;
mod host_api;
mod host_eval;
mod id_roles;
mod input;
mod lifter;
mod lifter_stack;
mod loop_base64;
mod loop_replay;
mod model;
mod name_map;
mod native_return;
mod object_model;
mod preview;
mod preview_host;
mod preview_native;
mod preview_values;
mod project_identifiers;
mod rendering;
mod rendering_control;
mod rendering_expr;
mod rendering_file;
mod rendering_instruction;
mod rendering_marker;
mod rendering_trace;
mod replay_state;
mod runtime;
mod runtime_assignment;
mod runtime_branches;
mod runtime_declarations;
mod runtime_engine;
mod runtime_host_call;
mod runtime_indexed_object;
mod runtime_model;
mod runtime_redim;
mod runtime_scope;
mod runtime_selection;
pub use runtime_scope::{PcodeProjectScope, PcodeScopeParameter, PcodeScopeProcedure};

mod runtime_state;
mod string_base64;
mod string_functions;
mod string_model;
mod summaries;
mod value_array;
mod value_coercion;
mod value_eval;
mod value_scalar;
mod value_state;
mod views;
mod wmi;

pub use error::{PcodeError, Result};
pub use host::PcodeHostData;
pub use input::{
    PcodeLineInput, PcodeModuleInput, PcodeOwnedProcedureContext, PcodeOwnedProcedureParameter,
    PcodeProcedureContext, PcodeProcedureName, PcodeProcedureParameter,
};
pub use model::{
    PcodeAssignmentKind, PcodeBasicBlock, PcodeBinaryOp, PcodeBlockEdge, PcodeBlockEdgeKind,
    PcodeControlFlowSummary, PcodeControlKind, PcodeControlLine, PcodeControlRecord,
    PcodeDiagnostic, PcodeExecutionPlan, PcodeIdReferenceItem, PcodeIdReferenceSummary,
    PcodeIdRole, PcodeInstruction, PcodeInstructionKind, PcodeLiftedExpr, PcodeLiftedLine,
    PcodeLiftedStatement, PcodeLine, PcodeModule, PcodeNumericLiteral, PcodeProcedureExecutionPlan,
    PcodeProcedureRange, PcodeScheduleDiagnostic, PcodeScheduleDiagnosticKind,
    PcodeScheduledBlockDecision, PcodeScheduledBlockEdge, PcodeScheduledBlockStep,
    PcodeScheduledBlockStepKind, PcodeScheduledProcedureMetrics, PcodeScheduledProcedureShape,
    PcodeScheduledSuccessor, PcodeScheduledTransition, PcodeScheduledTransitionRole,
    PcodeSpecialLiteral, PcodeStringStateSummary, PcodeStringVariable, PcodeUnaryOp,
    PcodeUnresolvedBlockEdge,
};
pub use name_map::PcodeNameMap;
pub use runtime_model::{
    PcodeEmulationFlow, PcodeEmulationFlowKind, PcodeExecutionTraceRecord,
    PcodeExecutionTraceStatus, PcodeReplayPlan, PcodeReplayStep, PcodeRuntimeOperation,
    PcodeRuntimeOperationKind, PcodeRuntimeScalar, PcodeRuntimeSelection,
};
pub use runtime_selection::{
    bind_pcode_project_calls, plan_pcode_runtime_for_flow, plan_pcode_runtime_in_scope,
    select_pcode_runtime_operations_for_entrypoints, select_pcode_runtime_operations_for_flow,
};

const PCODE_SIMPLE_FOR_REPLAY_MAX_ITERATIONS: usize = 4096;
const PCODE_SIMPLE_FUNCTION_EVAL_MAX_DEPTH: usize = 8;
const BYTE_LITERAL_PREVIEW_LIMIT: usize = 4096;

#[cfg(test)]
mod tests;
