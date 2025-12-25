//! Error types for SWE TestGen.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum TestGenError {
    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("Generation failed: {0}")]
    GenerationError(String),

    #[error("Unsupported language: {0}")]
    UnsupportedLanguage(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
