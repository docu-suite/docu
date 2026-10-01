use thiserror::Error;

#[derive(Debug, Error)]
pub enum PcodeError {
    #[error("p-code start offset {start} is past compiled stream length {len}")]
    InvalidStart { start: usize, len: usize },
    #[error("p-code module {module} line {line} has an unsupported instruction at 0x{offset:08x}")]
    UnsupportedInstruction {
        module: String,
        line: usize,
        offset: usize,
    },
    #[error("p-code module {module} has incomplete decoding: {message}")]
    IncompleteDecoding { module: String, message: String },
}

pub type Result<T> = std::result::Result<T, PcodeError>;
