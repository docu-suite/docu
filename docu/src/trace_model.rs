//! In-memory model for `docu.trace.Trace`.
//!
//! This module mirrors `docu/proto/docu/trace.proto` closely enough for
//! renderers to stop formatting trace rows ad hoc. The public text output is
//! still `trace.txt`, but rows are now built as typed context/status records
//! first and rendered from that model.

use docu_win_rt::WindowsCall;

use crate::trace_windows::WindowsRuntimeCall;

pub use crate::trace_context::{
    DocumentContext, TraceContext, VbaContext, VbaPcodeContext, WindowsRuntimeContext, XlmContext,
};
pub use crate::trace_detail::{
    BranchDecision, DocumentLoad, EnvironmentValue, HostAction, HostActionKind, InlineXlmBridge,
    RuntimeWarning, TraceDetail, UnresolvedValue,
};
pub use crate::trace_status::TraceStatus;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Trace {
    kind: TraceKind,
    source_sha256: Option<String>,
    source_name: Option<String>,
    records: Vec<TraceRecord>,
}

impl Trace {
    pub fn kind(&self) -> TraceKind {
        self.kind
    }

    pub fn source_sha256(&self) -> Option<&str> {
        self.source_sha256.as_deref()
    }

    pub fn source_name(&self) -> Option<&str> {
        self.source_name.as_deref()
    }

    pub fn records(&self) -> &[TraceRecord] {
        &self.records
    }

    pub(crate) fn document() -> Self {
        Self {
            kind: TraceKind::Document,
            source_sha256: None,
            source_name: None,
            records: Vec::new(),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub(crate) fn append(&mut self, other: Trace) {
        self.records.extend(other.records);
    }

    pub(crate) fn push(&mut self, record: TraceRecord) {
        self.records.push(record);
    }

    pub(crate) fn push_windows_calls(&mut self, calls: Vec<WindowsCall>) {
        for call in calls {
            let detail = WindowsRuntimeCall::from(call);
            self.push(
                TraceRecord::new(
                    TraceContext::windows_runtime(),
                    TraceStatus::CallDll,
                    detail.render_text(),
                )
                .with_detail(TraceDetail::WindowsRuntimeCall(detail)),
            );
        }
    }

    pub(crate) fn push_document_event(&mut self, status: TraceStatus, text: impl Into<String>) {
        self.push_document_event_at("DOC:document", status, text);
    }

    pub(crate) fn push_document_event_at(
        &mut self,
        label: &str,
        status: TraceStatus,
        text: impl Into<String>,
    ) {
        let text = text.into();
        let detail = (status == TraceStatus::RuntimeWarning)
            .then(|| TraceDetail::RuntimeWarning(RuntimeWarning::new(text.clone(), None)));
        let mut record = TraceRecord::new(document_context_from_label(label), status, text);
        if let Some(detail) = detail {
            record = record.with_detail(detail);
        }
        self.push(record);
    }

    pub(crate) fn push_document_load_event(
        &mut self,
        text: impl Into<String>,
        format: docu_core::DocumentFormat,
        container: docu_core::ContainerKind,
        entry_point: Option<String>,
    ) {
        self.push_document_load_event_at("DOC:document", text, format, container, entry_point);
    }

    pub(crate) fn push_document_load_event_at(
        &mut self,
        label: &str,
        text: impl Into<String>,
        format: docu_core::DocumentFormat,
        container: docu_core::ContainerKind,
        entry_point: Option<String>,
    ) {
        self.push(
            TraceRecord::new(document_context_from_label(label), TraceStatus::Load, text)
                .with_detail(TraceDetail::DocumentLoad(DocumentLoad::new(
                    format,
                    container,
                    entry_point,
                ))),
        );
    }

    pub(crate) fn render_text(&self) -> String {
        if self.records.is_empty() {
            return String::new();
        }
        let mut rendered = self
            .records
            .iter()
            .map(TraceRecord::render_text)
            .collect::<Vec<_>>()
            .join("\n");
        rendered.push('\n');
        rendered
    }
}

fn document_context_from_label(label: &str) -> TraceContext {
    let name = label.strip_prefix("DOC:").unwrap_or(label);
    TraceContext::document(name)
}

impl Default for Trace {
    fn default() -> Self {
        Self::document()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceKind {
    Document,
    Xlm,
    Vba,
    VbaPcode,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraceRecord {
    context: TraceContext,
    status: TraceStatus,
    text: String,
    indent: u32,
    raw_status: Option<String>,
    detail: Option<TraceDetail>,
}

impl TraceRecord {
    pub(crate) fn new(context: TraceContext, status: TraceStatus, text: impl Into<String>) -> Self {
        Self {
            context,
            status,
            text: text.into(),
            indent: 0,
            raw_status: None,
            detail: None,
        }
    }

    pub fn context(&self) -> &TraceContext {
        &self.context
    }

    pub fn status(&self) -> TraceStatus {
        self.status
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn indent(&self) -> u32 {
        self.indent
    }

    pub fn raw_status(&self) -> Option<&str> {
        self.raw_status.as_deref()
    }

    pub fn detail(&self) -> Option<&TraceDetail> {
        self.detail.as_ref()
    }

    pub(crate) fn with_indent(mut self, indent: usize) -> Self {
        self.indent = indent.try_into().unwrap_or(u32::MAX);
        self
    }

    pub(crate) fn with_detail(mut self, detail: TraceDetail) -> Self {
        self.detail = Some(detail);
        self
    }

    pub(crate) fn render_text(&self) -> String {
        let mut text = String::new();
        for _ in 0..self.indent {
            text.push('\t');
        }
        text.push_str(&self.text);
        format!(
            "{:<48} , {:<17} , {}",
            self.context.render_label(),
            self.status.label(),
            text
        )
    }
}

#[cfg(test)]
mod tests;
