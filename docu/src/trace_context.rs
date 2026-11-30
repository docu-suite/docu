#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub enum TraceContext {
    Document(DocumentContext),
    Xlm(XlmContext),
    Vba(VbaContext),
    VbaPcode(VbaPcodeContext),
    WindowsRuntime(WindowsRuntimeContext),
}

impl TraceContext {
    pub(crate) fn document(name: impl Into<String>) -> Self {
        Self::Document(DocumentContext { name: name.into() })
    }

    pub(crate) fn xlm_cell(cell: impl Into<String>) -> Self {
        Self::Xlm(XlmContext {
            sheet: None,
            cell: Some(cell.into()),
            inline_formula: false,
        })
    }

    pub(crate) fn xlm_inline() -> Self {
        Self::Xlm(XlmContext {
            sheet: None,
            cell: None,
            inline_formula: true,
        })
    }

    pub(crate) fn vba(module: impl Into<String>, line: usize, procedure: Option<String>) -> Self {
        Self::Vba(VbaContext {
            module: module.into(),
            line: Some(line),
            procedure,
        })
    }

    pub(crate) fn vba_pcode(
        module: impl Into<String>,
        line: usize,
        procedure: Option<String>,
    ) -> Self {
        Self::VbaPcode(VbaPcodeContext {
            module: module.into(),
            line: Some(line),
            procedure,
        })
    }

    pub(crate) fn windows_runtime() -> Self {
        Self::WindowsRuntime(WindowsRuntimeContext {
            runtime: "WINRT".to_string(),
        })
    }

    pub fn render_label(&self) -> String {
        match self {
            Self::Document(context) => format!("DOC:{}", context.name),
            Self::Xlm(context) => {
                if context.inline_formula {
                    return "XLM:inline".to_string();
                }
                match (&context.sheet, &context.cell) {
                    (Some(sheet), Some(cell)) => format!("XLM:{sheet}!{cell}"),
                    (None, Some(cell)) => format!("XLM:{cell}"),
                    (Some(sheet), None) => format!("XLM:{sheet}"),
                    (None, None) => "XLM".to_string(),
                }
            }
            Self::Vba(context) => {
                let line = context
                    .line
                    .map(|line| line.to_string())
                    .unwrap_or_else(|| "?".to_string());
                let mut label = format!("VBA:{}:{line}", context.module);
                if let Some(procedure) = &context.procedure {
                    label.push_str("::");
                    label.push_str(procedure);
                }
                label
            }
            Self::VbaPcode(context) => {
                let line = context
                    .line
                    .map(|line| line.to_string())
                    .unwrap_or_else(|| "?".to_string());
                let mut label = format!("VBA-PCode:{}:{line}", context.module);
                if let Some(procedure) = &context.procedure {
                    label.push_str("::");
                    label.push_str(procedure);
                }
                label
            }
            Self::WindowsRuntime(context) => context.runtime.clone(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct DocumentContext {
    name: String,
}

impl DocumentContext {
    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct XlmContext {
    sheet: Option<String>,
    cell: Option<String>,
    inline_formula: bool,
}

impl XlmContext {
    pub fn sheet(&self) -> Option<&str> {
        self.sheet.as_deref()
    }

    pub fn cell(&self) -> Option<&str> {
        self.cell.as_deref()
    }

    pub fn is_inline_formula(&self) -> bool {
        self.inline_formula
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct VbaContext {
    module: String,
    line: Option<usize>,
    procedure: Option<String>,
}

impl VbaContext {
    pub fn module(&self) -> &str {
        &self.module
    }

    pub fn line(&self) -> Option<usize> {
        self.line
    }

    pub fn procedure(&self) -> Option<&str> {
        self.procedure.as_deref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct VbaPcodeContext {
    module: String,
    line: Option<usize>,
    procedure: Option<String>,
}

impl VbaPcodeContext {
    pub fn module(&self) -> &str {
        &self.module
    }

    pub fn line(&self) -> Option<usize> {
        self.line
    }

    pub fn procedure(&self) -> Option<&str> {
        self.procedure.as_deref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct WindowsRuntimeContext {
    runtime: String,
}

impl WindowsRuntimeContext {
    pub fn runtime(&self) -> &str {
        &self.runtime
    }
}
