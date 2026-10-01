use xlm_macro::EvalStatus;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceStatus {
    Load,
    FullEvaluation,
    PartialEvaluation,
    Branching,
    FullBranching,
    HostAction,
    CallEvaluation,
    StringValue,
    Value,
    DocumentData,
    EnvEmulation,
    UnresolvedValue,
    SemanticViolation,
    ExternalFunction,
    CallDll,
    RuntimeWarning,
    Error,
    NotImplemented,
    End,
    Ignored,
    Decompiled,
    Declaration,
    Decode,
    EmulationFlow,
}

impl TraceStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Load => "Load",
            Self::FullEvaluation => "FullEvaluation",
            Self::PartialEvaluation => "PartialEvaluation",
            Self::Branching => "Branching",
            Self::FullBranching => "FullBranching",
            Self::HostAction => "HostAction",
            Self::CallEvaluation => "CallEvaluation",
            Self::StringValue => "StringValue",
            Self::Value => "Value",
            Self::DocumentData => "DocumentData",
            Self::EnvEmulation => "EnvEmulation",
            Self::UnresolvedValue => "UnresolvedValue",
            Self::SemanticViolation => "SemanticViolation",
            Self::ExternalFunction => "ExternalFunction",
            Self::CallDll => "CallDLL",
            Self::RuntimeWarning => "RuntimeWarning",
            Self::Error => "Error",
            Self::NotImplemented => "NotImplemented",
            Self::End => "End",
            Self::Ignored => "IGNORED",
            Self::Decompiled => "Decompiled",
            Self::Declaration => "Declaration",
            Self::Decode => "Decode",
            Self::EmulationFlow => "EmulationFlow",
        }
    }
}

impl From<EvalStatus> for TraceStatus {
    fn from(status: EvalStatus) -> Self {
        match status {
            EvalStatus::FullEvaluation => Self::FullEvaluation,
            EvalStatus::PartialEvaluation => Self::PartialEvaluation,
            EvalStatus::Error => Self::Error,
            EvalStatus::NotImplemented => Self::NotImplemented,
            EvalStatus::End => Self::End,
            EvalStatus::Branching => Self::Branching,
            EvalStatus::FullBranching => Self::FullBranching,
            EvalStatus::HostAction => Self::HostAction,
            EvalStatus::EnvEmulation => Self::EnvEmulation,
            EvalStatus::ExternalFunction => Self::ExternalFunction,
            EvalStatus::UnresolvedValue => Self::UnresolvedValue,
            EvalStatus::SemanticViolation => Self::SemanticViolation,
            EvalStatus::Ignored => Self::Ignored,
        }
    }
}

impl From<vba_macro::TraceStatus> for TraceStatus {
    fn from(status: vba_macro::TraceStatus) -> Self {
        match status {
            vba_macro::TraceStatus::FullEvaluation => Self::FullEvaluation,
            vba_macro::TraceStatus::PartialEvaluation => Self::PartialEvaluation,
            vba_macro::TraceStatus::CallEvaluation => Self::CallEvaluation,
            vba_macro::TraceStatus::StringValue => Self::StringValue,
            vba_macro::TraceStatus::HostAction => Self::HostAction,
            vba_macro::TraceStatus::EnvEmulation => Self::EnvEmulation,
            vba_macro::TraceStatus::DocumentData => Self::DocumentData,
            vba_macro::TraceStatus::UnresolvedValue => Self::UnresolvedValue,
            vba_macro::TraceStatus::SemanticViolation => Self::SemanticViolation,
            vba_macro::TraceStatus::RuntimeWarning => Self::RuntimeWarning,
        }
    }
}
