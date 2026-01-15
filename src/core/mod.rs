// Core table operations module

pub mod entry;
pub mod table;
pub mod merge;

pub use entry::Entry;
pub use table::{Table, serialize_table};

/// Domain-specific error types
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid entry: {0}")]
    InvalidEntry(String),

    #[error("Encoding error: {0}")]
    EncodingError(String),

    #[error("Format error: {0}")]
    FormatError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Result type with error context chain
pub type Result<T> = anyhow::Result<T, Error>;
