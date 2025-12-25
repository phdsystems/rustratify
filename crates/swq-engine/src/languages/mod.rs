pub mod detector;
pub mod typescript;
pub mod rust;
pub mod python;
pub mod java;
pub mod go;
pub mod cpp;

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Language {
    TypeScript,
    JavaScript,
    Rust,
    Python,
    Java,
    Go,
    Cpp,
    C,
}

impl Language {
    pub fn detect(path: &Path) -> Option<Self> {
        detector::detect_language(path)
    }

    pub fn extension(&self) -> &'static [&'static str] {
        match self {
            Language::TypeScript => &["ts", "tsx"],
            Language::JavaScript => &["js", "jsx", "mjs"],
            Language::Rust => &["rs"],
            Language::Python => &["py", "pyi"],
            Language::Java => &["java"],
            Language::Go => &["go"],
            Language::Cpp => &["cpp", "cc", "cxx", "hpp", "h"],
            Language::C => &["c", "h"],
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Language::TypeScript => "typescript",
            Language::JavaScript => "javascript",
            Language::Rust => "rust",
            Language::Python => "python",
            Language::Java => "java",
            Language::Go => "go",
            Language::Cpp => "cpp",
            Language::C => "c",
        }
    }
}
