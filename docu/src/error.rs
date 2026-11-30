use std::error::Error as StdError;
use std::{fmt, io};

use docu_core::DocuCoreError;
use thiserror::Error;
use vba_pcode::PcodeError;
use xlm_macro::XlmError;

/// Failures exposed by whole-document analysis and emulation.
#[derive(Debug, Error)]
pub enum DocuError {
    #[error(transparent)]
    Document(#[from] DocuCoreError),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Pcode(#[from] PcodeError),
    #[error(transparent)]
    Xlm(#[from] XlmError),
    #[error(transparent)]
    Yaml(#[from] serde_yaml::Error),
    #[error(transparent)]
    Format(#[from] fmt::Error),
    #[error("{0}")]
    Environment(String),
    #[error("input file does not exist")]
    MissingInput,
    #[error("{0}")]
    Strict(String),
    #[error("{context}: {source}")]
    StrictFailure {
        context: String,
        #[source]
        source: Box<dyn StdError + Send + Sync>,
    },
}

impl DocuError {
    pub(crate) fn strict_failure(
        context: impl Into<String>,
        source: impl Into<Box<dyn StdError + Send + Sync>>,
    ) -> Self {
        Self::StrictFailure {
            context: context.into(),
            source: source.into(),
        }
    }
}

/// Result of a suite-level operation.
pub type DocuResult<T> = Result<T, DocuError>;
