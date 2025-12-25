use async_trait::async_trait;
use std::path::PathBuf;
use crate::api::{
    analyzer::{AnalysisResult, AnalyzerConfig, AnalyzerType, QualityAnalyzer},
    violation::{Category, Severity, Violation, ViolationLocation},
};
use crate::languages::Language;
use crate::SwqError;
use super::parser::RustParser;

pub struct RustAnalyzer {
    name: String,
}

impl RustAnalyzer {
    pub fn new() -> Self {
        Self {
            name: "rust-analyzer-swq".to_string(),
        }
    }
}

#[async_trait]
impl QualityAnalyzer for RustAnalyzer {
    fn name(&self) -> &str {
        &self.name
    }

    fn analyzer_type(&self) -> AnalyzerType {
        AnalyzerType::Linter
    }

    fn supported_languages(&self) -> &[Language] {
        &[Language::Rust]
    }

    async fn analyze(&self, files: &[PathBuf], _config: &AnalyzerConfig) -> Result<AnalysisResult, SwqError> {
        let start = std::time::Instant::now();
        let mut violations = Vec::new();
        let mut files_analyzed = 0;

        for file in files {
            if let Some(lang) = Language::detect(file) {
                if lang != Language::Rust {
                    continue;
                }
            } else {
                continue;
            }

            let content = std::fs::read_to_string(file).map_err(SwqError::Io)?;
            let mut parser = RustParser::new()?;

            if let Ok(tree) = parser.parse(&content) {
                // Check for unwrap() calls
                let call_nodes = parser.find_nodes(&tree, &content, "call_expression");
                for node_info in call_nodes {
                    if node_info.text.ends_with(".unwrap()") {
                        let start_pos = node_info.node.start_position();
                        let end_pos = node_info.node.end_position();

                        let violation = Violation::new(
                            "RS-001",
                            "Rust: No unwrap()",
                            file.to_string_lossy(),
                            "Avoid using .unwrap() - prefer proper error handling",
                            Severity::Warning,
                            Category::Quality,
                        )
                        .with_location(ViolationLocation {
                            file_path: file.clone(),
                            line: Some(start_pos.row + 1),
                            column: Some(start_pos.column + 1),
                            end_line: Some(end_pos.row + 1),
                            end_column: Some(end_pos.column + 1),
                        })
                        .with_fix("Use ? operator or match/if let");

                        violations.push(violation);
                    }

                    // Check for expect() without meaningful message
                    if node_info.text.contains(".expect(\"\")") {
                        let start_pos = node_info.node.start_position();
                        let end_pos = node_info.node.end_position();

                        let violation = Violation::new(
                            "RS-002",
                            "Rust: Empty expect message",
                            file.to_string_lossy(),
                            "Empty expect() message - provide meaningful error context",
                            Severity::Warning,
                            Category::Quality,
                        )
                        .with_location(ViolationLocation {
                            file_path: file.clone(),
                            line: Some(start_pos.row + 1),
                            column: Some(start_pos.column + 1),
                            end_line: Some(end_pos.row + 1),
                            end_column: Some(end_pos.column + 1),
                        })
                        .with_fix("Add descriptive error message to expect()");

                        violations.push(violation);
                    }
                }

                // Check for println! in library code (not main.rs)
                let macro_nodes = parser.find_nodes(&tree, &content, "macro_invocation");
                for node_info in macro_nodes {
                    if node_info.text.starts_with("println!") && !file.ends_with("main.rs") {
                        let start_pos = node_info.node.start_position();
                        let end_pos = node_info.node.end_position();

                        let violation = Violation::new(
                            "RS-003",
                            "Rust: No println in library",
                            file.to_string_lossy(),
                            "Avoid println! in library code",
                            Severity::Info,
                            Category::Quality,
                        )
                        .with_location(ViolationLocation {
                            file_path: file.clone(),
                            line: Some(start_pos.row + 1),
                            column: Some(start_pos.column + 1),
                            end_line: Some(end_pos.row + 1),
                            end_column: Some(end_pos.column + 1),
                        })
                        .with_fix("Use tracing or log crate instead");

                        violations.push(violation);
                    }
                }

                // Check for TODO comments
                for (line_num, line) in content.lines().enumerate() {
                    if line.contains("TODO") || line.contains("FIXME") {
                        let col = line.find("TODO").or(line.find("FIXME")).unwrap_or(0);

                        let violation = Violation::new(
                            "RS-004",
                            "Rust: TODO/FIXME comment",
                            file.to_string_lossy(),
                            "Found TODO/FIXME comment",
                            Severity::Info,
                            Category::Quality,
                        )
                        .with_location(ViolationLocation {
                            file_path: file.clone(),
                            line: Some(line_num + 1),
                            column: Some(col + 1),
                            end_line: None,
                            end_column: None,
                        });

                        violations.push(violation);
                    }
                }
            }

            files_analyzed += 1;
        }

        Ok(AnalysisResult {
            violations,
            files_analyzed,
            duration_ms: start.elapsed().as_millis() as u64,
        })
    }
}

impl Default for RustAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}
