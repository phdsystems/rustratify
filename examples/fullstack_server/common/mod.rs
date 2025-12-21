//! Common Layer (L1) - Foundation
//!
//! This layer provides the foundational data types and structures used across
//! all other layers. It has no dependencies on other layers.

use serde::{Deserialize, Serialize};

/// Result of processing a file
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProcessingResult {
    /// Name of the processor that handled the file
    pub processor: String,
    /// Type of file processed (JSON, YAML, CSV, etc.)
    pub file_type: String,
    /// Processing status ("success" or "error")
    pub status: String,
    /// Processed output/content
    pub output: String,
    /// Additional metadata about the processing
    pub metadata: String,
}

/// Information about a registered processor
#[derive(Debug, Serialize, Clone)]
pub struct ProcessorInfo {
    /// Processor name/identifier
    pub name: String,
    /// File extensions supported by this processor
    pub extensions: Vec<String>,
}

/// Generic API response wrapper
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    /// Whether the request was successful
    pub success: bool,
    /// Response data (if successful)
    pub data: Option<T>,
    /// Error message (if failed)
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    /// Create a successful response
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    /// Create an error response
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.into()),
        }
    }
}
