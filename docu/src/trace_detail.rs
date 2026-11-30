use crate::trace_windows::WindowsRuntimeCall;

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub enum TraceDetail {
    DocumentLoad(DocumentLoad),
    BranchDecision(BranchDecision),
    UnresolvedValue(UnresolvedValue),
    EnvironmentValue(EnvironmentValue),
    HostAction(HostAction),
    WindowsRuntimeCall(WindowsRuntimeCall),
    InlineXlmBridge(InlineXlmBridge),
    RuntimeWarning(RuntimeWarning),
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct DocumentLoad {
    pub(crate) format: docu_core::DocumentFormat,
    pub(crate) container: docu_core::ContainerKind,
    pub(crate) entry_point: Option<String>,
}

impl DocumentLoad {
    pub(crate) fn new(
        format: docu_core::DocumentFormat,
        container: docu_core::ContainerKind,
        entry_point: Option<String>,
    ) -> Self {
        Self {
            format,
            container,
            entry_point,
        }
    }

    pub fn format(&self) -> docu_core::DocumentFormat {
        self.format
    }

    pub fn container(&self) -> docu_core::ContainerKind {
        self.container
    }

    pub fn entry_point(&self) -> Option<&str> {
        self.entry_point.as_deref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct BranchDecision {
    pub(crate) expression: String,
    pub(crate) rendered_value: Option<String>,
    pub(crate) boolean_value: Option<bool>,
}

impl BranchDecision {
    pub fn expression(&self) -> &str {
        &self.expression
    }

    pub fn rendered_value(&self) -> Option<&str> {
        self.rendered_value.as_deref()
    }

    pub fn boolean_value(&self) -> Option<bool> {
        self.boolean_value
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct UnresolvedValue {
    pub(crate) name: String,
    pub(crate) expression: Option<String>,
    pub(crate) reason: Option<String>,
}

impl UnresolvedValue {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn expression(&self) -> Option<&str> {
        self.expression.as_deref()
    }

    pub fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct EnvironmentValue {
    pub(crate) expression: String,
    pub(crate) rendered_value: String,
}

impl EnvironmentValue {
    pub fn expression(&self) -> &str {
        &self.expression
    }

    pub fn rendered_value(&self) -> &str {
        &self.rendered_value
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct HostAction {
    pub(crate) rendered: String,
    pub(crate) kind: Option<HostActionKind>,
}

impl HostAction {
    pub fn rendered(&self) -> &str {
        &self.rendered
    }

    pub fn kind(&self) -> Option<HostActionKind> {
        self.kind
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum HostActionKind {
    ShellExecute,
    FileIo,
    DllCall,
    ExecuteExcel4Macro,
    Dialog,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct InlineXlmBridge {
    pub(crate) formula: String,
    pub(crate) fallback_rendering: bool,
}

impl InlineXlmBridge {
    pub(crate) fn new(formula: String, fallback_rendering: bool) -> Self {
        Self {
            formula,
            fallback_rendering,
        }
    }

    pub fn formula(&self) -> &str {
        &self.formula
    }

    pub fn fallback_rendering(&self) -> bool {
        self.fallback_rendering
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct RuntimeWarning {
    pub(crate) message: String,
    pub(crate) code: Option<String>,
}

impl RuntimeWarning {
    pub(crate) fn new(message: String, code: Option<String>) -> Self {
        Self { message, code }
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }
}
