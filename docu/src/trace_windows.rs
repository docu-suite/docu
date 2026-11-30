use docu_win_rt::{WindowsCall, WindowsStatus};

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct WindowsRuntimeCall {
    pub(crate) module: String,
    pub(crate) procedure: String,
    pub(crate) arguments: Vec<CallArgument>,
    pub(crate) rendered_return_value: String,
    pub(crate) completeness: EvaluationCompleteness,
}

impl WindowsRuntimeCall {
    pub fn module(&self) -> &str {
        &self.module
    }

    pub fn procedure(&self) -> &str {
        &self.procedure
    }

    pub fn arguments(&self) -> &[CallArgument] {
        &self.arguments
    }

    pub fn rendered_return_value(&self) -> &str {
        &self.rendered_return_value
    }

    pub fn completeness(&self) -> EvaluationCompleteness {
        self.completeness
    }

    pub(crate) fn render_text(&self) -> String {
        format!(
            "{}.{}({}) -> {} [{}]",
            self.module,
            self.procedure,
            self.arguments
                .iter()
                .map(|argument| argument.render_text())
                .collect::<Vec<_>>()
                .join(","),
            self.rendered_return_value,
            self.completeness.label()
        )
    }
}

impl From<WindowsCall> for WindowsRuntimeCall {
    fn from(call: WindowsCall) -> Self {
        Self {
            module: call.module,
            procedure: call.procedure,
            arguments: call
                .args
                .into_iter()
                .map(|rendered_value| CallArgument {
                    name: None,
                    rendered_value,
                })
                .collect(),
            rendered_return_value: call.rendered_return_value,
            completeness: call.status.into(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct CallArgument {
    pub(crate) name: Option<String>,
    pub(crate) rendered_value: String,
}

impl CallArgument {
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn rendered_value(&self) -> &str {
        &self.rendered_value
    }

    pub(crate) fn render_text(&self) -> String {
        match &self.name {
            Some(name) => format!("{name}={}", self.rendered_value),
            None => self.rendered_value.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum EvaluationCompleteness {
    Full,
    Partial,
    Error,
}

impl EvaluationCompleteness {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Full => "FullEvaluation",
            Self::Partial => "PartialEvaluation",
            Self::Error => "Error",
        }
    }
}

impl From<WindowsStatus> for EvaluationCompleteness {
    fn from(status: WindowsStatus) -> Self {
        match status {
            WindowsStatus::FullEvaluation => Self::Full,
            WindowsStatus::PartialEvaluation => Self::Partial,
            WindowsStatus::Error => Self::Error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CallArgument, EvaluationCompleteness, WindowsRuntimeCall};

    #[test]
    fn winrt_call_detail_renders_legacy_text() {
        let call = WindowsRuntimeCall {
            module: "kernel32".to_string(),
            procedure: "CreateFileA".to_string(),
            arguments: vec![CallArgument {
                name: Some("lpFileName".to_string()),
                rendered_value: "\"C:\\\\a\"".to_string(),
            }],
            rendered_return_value: "0x1".to_string(),
            completeness: EvaluationCompleteness::Full,
        };

        assert_eq!(
            call.render_text(),
            "kernel32.CreateFileA(lpFileName=\"C:\\\\a\") -> 0x1 [FullEvaluation]"
        );
    }
}
