//! Error types for the repod component.

/// Errors that can occur parsing or writing repod files.
#[derive(Debug, thiserror::Error)]
pub enum RepodError {
    /// Config or db file failed to parse.
    #[error("parse error: {0}")]
    Parse(String),

    /// I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
