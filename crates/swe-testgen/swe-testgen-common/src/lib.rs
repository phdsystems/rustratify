//! Common types for SWE TestGen.
//!
//! This crate contains shared data structures used across all layers.

pub mod model {
    use serde::{Deserialize, Serialize};

    /// Configuration for test generation
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct GenerateTestsRequest {
        pub path: String,
        pub test_type: TestType,
        pub coverage_target: Option<u8>,
        pub functions: Option<Vec<String>>,
        pub include_edge_cases: bool,
    }

    /// Generated test result
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct GeneratedTest {
        pub name: String,
        pub test_type: TestType,
        pub target: String,
        pub code: String,
        pub is_edge_case: bool,
    }

    #[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
    pub enum TestType {
        Unit,
        Integration,
        E2E,
        Performance,
    }
}

pub mod error {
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
}
