use std::io;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum XlmError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("XML parse error: {0}")]
    Xml(String),

    #[error("formula parse error: {0}")]
    Parse(String),

    #[error("unsupported feature: {0}")]
    Unsupported(String),

    #[error("invalid input: {0}")]
    InvalidInput(String),
}

impl From<roxmltree::Error> for XlmError {
    fn from(value: roxmltree::Error) -> Self {
        Self::Xml(value.to_string())
    }
}

impl From<docu_core::DocuCoreError> for XlmError {
    fn from(value: docu_core::DocuCoreError) -> Self {
        match value {
            docu_core::DocuCoreError::Io(error) => Self::Io(error),
            docu_core::DocuCoreError::Zip(error) => Self::Zip(error),
            docu_core::DocuCoreError::Xml(error) => Self::Xml(error.to_string()),
            docu_core::DocuCoreError::InvalidInput(message) => Self::InvalidInput(message),
            docu_core::DocuCoreError::Unsupported(message) => Self::Unsupported(message),
        }
    }
}

pub type Result<T> = std::result::Result<T, XlmError>;
