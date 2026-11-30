//! Document formats, container inspection and Office encryption primitives.

pub mod biff;
pub mod cfb;
pub mod clsid;
pub mod crypto;
pub mod dde;
pub mod detect;
pub mod embedded;
mod error;
pub mod excel;
pub mod exploit;
pub mod internet_shortcut;
pub mod mime;
pub mod ole;
pub mod onenote;
pub mod ooxml;
pub mod oxmsg;
pub mod powerpoint;
pub mod report;
pub mod rtf;
pub mod shell_link;
pub mod spreadsheet;
pub mod sylk;
pub mod tnef;
pub mod unsupported;
pub mod vba;
pub mod word;
pub mod xlsb;

pub use dde::{DdeFormat, DdeIndicator, DdeKind};
pub use detect::{
    AnalysisOptions, ContainerKind, DocuCoreError, DocumentFormat, DocumentMetadata,
    DocumentSignals, DocumentSummary, OfficeFamily, Result, analyze_document,
    analyze_document_bytes, analyze_document_bytes_with_options, analyze_document_with_options,
};
pub use exploit::{ExploitCve, ExploitIndicator};
pub use unsupported::UnsupportedFeature;
