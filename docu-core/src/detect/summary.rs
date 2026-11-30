use serde::Serialize;

use super::{ContainerKind, DocumentFormat, OfficeFamily};
use crate::{DdeIndicator, ExploitIndicator, UnsupportedFeature};

#[derive(Clone, Debug, Serialize)]
pub struct DocumentSummary {
    pub file_name: String,
    pub size: u64,
    pub metadata: DocumentMetadata,
    pub container: ContainerKind,
    pub format: DocumentFormat,
    pub office_family: OfficeFamily,
    pub encrypted: bool,
    pub vba_project: bool,
    pub xlm_macros: Option<bool>,
    pub dde_indicators: bool,
    pub dde: Vec<DdeIndicator>,
    pub exploits: Vec<ExploitIndicator>,
    pub embedded_objects: usize,
    pub external_relationships: usize,
    pub recursive_signals: DocumentSignals,
    pub part_count: Option<usize>,
    pub stream_count: Option<usize>,
    pub storage_count: Option<usize>,
    pub warnings: Vec<String>,
    pub unsupported_features: Vec<UnsupportedFeature>,
    pub hints: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DocumentSignals {
    pub vba_project: bool,
    pub xlm_macros: Option<bool>,
    pub dde_indicators: bool,
    pub exploit_indicators: bool,
    pub embedded_objects: usize,
    pub external_relationships: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AnalysisOptions {
    pub strict: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DocumentMetadata {
    pub codepage: Option<u16>,
    pub title: Option<String>,
    pub subject: Option<String>,
    pub author: Option<String>,
    pub last_saved_by: Option<String>,
    pub company: Option<String>,
    pub manager: Option<String>,
    pub application: Option<String>,
    pub created: Option<String>,
    pub modified: Option<String>,
}

impl DocumentMetadata {
    pub fn is_empty(&self) -> bool {
        self.codepage.is_none()
            && self.title.is_none()
            && self.subject.is_none()
            && self.author.is_none()
            && self.last_saved_by.is_none()
            && self.company.is_none()
            && self.manager.is_none()
            && self.application.is_none()
            && self.created.is_none()
            && self.modified.is_none()
    }
}

impl DocumentSummary {
    pub(super) fn new(file_name: &str, raw: &[u8]) -> Self {
        Self {
            file_name: file_name.to_string(),
            size: raw.len() as u64,
            metadata: DocumentMetadata::default(),
            container: ContainerKind::Unknown,
            format: DocumentFormat::Unknown,
            office_family: OfficeFamily::Unknown,
            encrypted: false,
            vba_project: false,
            xlm_macros: None,
            dde_indicators: false,
            dde: Vec::new(),
            exploits: Vec::new(),
            embedded_objects: 0,
            external_relationships: 0,
            recursive_signals: DocumentSignals::default(),
            part_count: None,
            stream_count: None,
            storage_count: None,
            warnings: Vec::new(),
            unsupported_features: Vec::new(),
            hints: Vec::new(),
        }
    }

    pub(super) fn set_format(&mut self, format: DocumentFormat) {
        self.format = format;
        self.office_family = format.family();
    }
}

fn merge_xlm_signal(target: &mut Option<bool>, source: Option<bool>) {
    if source == Some(true) {
        *target = Some(true);
    } else if target.is_none() {
        *target = source;
    }
}

fn merge_recursive_signals(target: &mut DocumentSignals, source: &DocumentSignals) {
    target.vba_project |= source.vba_project;
    merge_xlm_signal(&mut target.xlm_macros, source.xlm_macros);
    target.dde_indicators |= source.dde_indicators;
    target.exploit_indicators |= source.exploit_indicators;
    target.embedded_objects += source.embedded_objects;
    target.external_relationships += source.external_relationships;
}

pub(super) fn merge_child_recursive_signals(parent: &mut DocumentSummary, child: &DocumentSummary) {
    merge_recursive_signals(&mut parent.recursive_signals, &child.recursive_signals);
}

pub(super) fn seed_recursive_signals_from_current(summary: &mut DocumentSummary) {
    summary.recursive_signals.vba_project |= summary.vba_project;
    merge_xlm_signal(
        &mut summary.recursive_signals.xlm_macros,
        summary.xlm_macros,
    );
    summary.recursive_signals.dde_indicators |= summary.dde_indicators;
    summary.recursive_signals.exploit_indicators |= !summary.exploits.is_empty();
    summary.recursive_signals.embedded_objects += summary.embedded_objects;
    summary.recursive_signals.external_relationships += summary.external_relationships;
}
