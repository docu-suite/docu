use crate::environment::expand_pcode_percent_environment_vars;
use crate::rendering::{escape_text, pcode_trace_context_name, push_rendered_trace_record};
use crate::value_state::render_pcode_bytes;
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PcodeExecutionTraceRecord {
    pub module: String,
    pub line: usize,
    pub procedure: Option<String>,
    pub status: PcodeExecutionTraceStatus,
    pub text: String,
}

impl PcodeExecutionTraceRecord {
    pub fn render(&self) -> String {
        push_rendered_trace_record(
            &pcode_trace_context_name(&self.module, self.line, self.procedure.as_deref()),
            self.status.label(),
            &self.text,
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PcodeRuntimeOperation {
    pub module: String,
    pub line: usize,
    pub procedure: Option<String>,
    pub kind: PcodeRuntimeOperationKind,
}

impl PcodeRuntimeOperation {
    pub(crate) fn trace_record(&self) -> PcodeExecutionTraceRecord {
        let (status, text) = match &self.kind {
            PcodeRuntimeOperationKind::SetString { name, value } => (
                PcodeExecutionTraceStatus::StringValue,
                format!("{name} -> \"{}\"", escape_text(value)),
            ),
            PcodeRuntimeOperationKind::SetStringExpression { name, expression } => (
                PcodeExecutionTraceStatus::UnresolvedValue,
                format!("{name} <- {expression}; using symbolic expression"),
            ),
            PcodeRuntimeOperationKind::SetBytes { name, bytes } => (
                PcodeExecutionTraceStatus::Value,
                format!("{name} -> {}", render_pcode_bytes(bytes)),
            ),
            PcodeRuntimeOperationKind::SetScalar { name, value } => (
                PcodeExecutionTraceStatus::Value,
                format!("{name} -> {}", value.render()),
            ),
            PcodeRuntimeOperationKind::SetObject { name, prog_id } => (
                PcodeExecutionTraceStatus::Value,
                format!("{name} -> CreateObject(\"{}\")", escape_text(prog_id)),
            ),
            PcodeRuntimeOperationKind::SetObjectFromCall {
                name,
                object_type,
                source,
            } => (
                PcodeExecutionTraceStatus::Value,
                format!("{name}[{}] -> {source}", escape_text(object_type)),
            ),
            PcodeRuntimeOperationKind::UnresolvedValue { name, expression } => (
                PcodeExecutionTraceStatus::UnresolvedValue,
                format!("{name} <- {expression}; using symbolic name"),
            ),
            PcodeRuntimeOperationKind::CallEvaluation { text } => {
                (PcodeExecutionTraceStatus::PartialEvaluation, text.clone())
            }
            PcodeRuntimeOperationKind::LocalProcedureCall {
                text,
                target_module: _,
                target_procedure: _,
                arguments: _,
                target_parameters: _,
            } => (PcodeExecutionTraceStatus::CallEvaluation, text.clone()),
            PcodeRuntimeOperationKind::HostAction { text } => (
                PcodeExecutionTraceStatus::HostAction,
                expand_pcode_percent_environment_vars(text),
            ),
            PcodeRuntimeOperationKind::EnvEmulation { expression, value } => (
                PcodeExecutionTraceStatus::EnvEmulation,
                format!("{expression} -> \"{}\"", escape_text(value)),
            ),
        };
        PcodeExecutionTraceRecord {
            module: self.module.clone(),
            line: self.line,
            procedure: self.procedure.clone(),
            status,
            text,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PcodeRuntimeOperationKind {
    SetString {
        name: String,
        value: String,
    },
    SetStringExpression {
        name: String,
        expression: String,
    },
    SetBytes {
        name: String,
        bytes: Vec<u8>,
    },
    SetScalar {
        name: String,
        value: PcodeRuntimeScalar,
    },
    SetObject {
        name: String,
        prog_id: String,
    },
    SetObjectFromCall {
        name: String,
        object_type: String,
        source: String,
    },
    UnresolvedValue {
        name: String,
        expression: String,
    },
    CallEvaluation {
        text: String,
    },
    LocalProcedureCall {
        text: String,
        target_module: String,
        target_procedure: String,
        arguments: Vec<String>,
        target_parameters: Vec<String>,
    },
    HostAction {
        text: String,
    },
    EnvEmulation {
        expression: String,
        value: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum PcodeRuntimeScalar {
    Boolean(bool),
    Empty,
    Null,
    Number(f64),
    String(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PcodeExecutionTraceStatus {
    Value,
    StringValue,
    UnresolvedValue,
    PartialEvaluation,
    CallEvaluation,
    HostAction,
    EnvEmulation,
}

impl PcodeExecutionTraceStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Value => "Value",
            Self::StringValue => "StringValue",
            Self::UnresolvedValue => "UnresolvedValue",
            Self::PartialEvaluation => "PartialEvaluation",
            Self::CallEvaluation => "CallEvaluation",
            Self::HostAction => "HostAction",
            Self::EnvEmulation => "EnvEmulation",
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum PcodeEmulationFlowKind {
    #[default]
    NoEntryPoint,
    Exact,
    CallGraph,
    Preview,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PcodeEmulationFlow {
    pub kind: PcodeEmulationFlowKind,
    pub entrypoints: Vec<String>,
}

impl PcodeEmulationFlow {
    pub(crate) fn exact(entrypoints: Vec<String>) -> Self {
        Self {
            kind: PcodeEmulationFlowKind::Exact,
            entrypoints,
        }
    }

    pub(crate) fn call_graph(entrypoints: Vec<String>) -> Self {
        Self {
            kind: PcodeEmulationFlowKind::CallGraph,
            entrypoints,
        }
    }

    pub(crate) fn preview(entrypoints: Vec<String>) -> Self {
        Self {
            kind: PcodeEmulationFlowKind::Preview,
            entrypoints,
        }
    }

    pub(crate) fn no_entrypoint() -> Self {
        Self {
            kind: PcodeEmulationFlowKind::NoEntryPoint,
            entrypoints: Vec::new(),
        }
    }

    pub fn label(&self) -> &'static str {
        match self.kind {
            PcodeEmulationFlowKind::Exact => "exact",
            PcodeEmulationFlowKind::CallGraph => "callgraph",
            PcodeEmulationFlowKind::Preview => "preview",
            PcodeEmulationFlowKind::NoEntryPoint => "no-entrypoint",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PcodeRuntimeSelection {
    pub operations: Vec<PcodeRuntimeOperation>,
    pub flow: PcodeEmulationFlow,
}
