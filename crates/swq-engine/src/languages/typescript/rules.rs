use async_trait::async_trait;
use std::path::PathBuf;
use crate::api::{
    analyzer::{AnalysisResult, AnalyzerConfig, AnalyzerType, QualityAnalyzer},
    violation::{Category, Severity, Violation, ViolationLocation},
};
use crate::SwqError;
use crate::languages::Language;
use super::parser::TypeScriptParser;

pub struct TypeScriptAnalyzer {
    name: String,
}

impl TypeScriptAnalyzer {
    pub fn new() -> Self {
        Self {
            name: "typescript-analyzer".to_string(),
        }
    }
}

#[async_trait]
impl QualityAnalyzer for TypeScriptAnalyzer {
    fn name(&self) -> &str {
        &self.name
    }

    fn analyzer_type(&self) -> AnalyzerType {
        AnalyzerType::Linter
    }

    fn supported_languages(&self) -> &[Language] {
        &[Language::TypeScript, Language::JavaScript]
    }

    async fn analyze(&self, files: &[PathBuf], _config: &AnalyzerConfig) -> Result<AnalysisResult, SwqError> {
        let start = std::time::Instant::now();
        let mut violations = Vec::new();
        let mut files_analyzed = 0;

        for file in files {
            if let Some(lang) = Language::detect(file) {
                if !self.supported_languages().contains(&lang) {
                    continue;
                }
            } else {
                continue;
            }

            let content = std::fs::read_to_string(file).map_err(SwqError::Io)?;
            let mut parser = TypeScriptParser::new()?;

            if let Ok(tree) = parser.parse(&content) {
                // Check for console.log
                let call_nodes = parser.find_nodes(&tree, &content, "call_expression");
                for node_info in call_nodes {
                    if node_info.text.starts_with("console.log") {
                        let start_pos = node_info.node.start_position();
                        let end_pos = node_info.node.end_position();

                        let violation = Violation::new(
                            "TS-001",
                            "TypeScript: No console.log",
                            file.to_string_lossy(),
                            "Avoid using console.log in production code",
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
                        .with_fix("Use a proper logging library");

                        violations.push(violation);
                    }
                }

                // Check for any type
                let type_nodes = parser.find_nodes(&tree, &content, "predefined_type");
                for node_info in type_nodes {
                    if node_info.text == "any" {
                        let start_pos = node_info.node.start_position();

                        let violation = Violation::new(
                            "TS-002",
                            "TypeScript: No any type",
                            file.to_string_lossy(),
                            "Avoid using 'any' type",
                            Severity::Warning,
                            Category::Quality,
                        )
                        .with_location(ViolationLocation {
                            file_path: file.clone(),
                            line: Some(start_pos.row + 1),
                            column: Some(start_pos.column + 1),
                            end_line: None,
                            end_column: None,
                        })
                        .with_fix("Use a more specific type");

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

impl Default for TypeScriptAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}
