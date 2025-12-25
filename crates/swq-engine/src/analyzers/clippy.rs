//! Clippy Analyzer - Wraps `cargo clippy`
//!
//! Equivalent to Java's CheckstyleAnalyzer wrapping Checkstyle.
//! Runs `cargo clippy --message-format=json` and parses output.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;
use async_trait::async_trait;
use serde::Deserialize;
use crate::api::analyzer::{AnalyzerConfig, AnalyzerType, AnalysisResult, QualityAnalyzer};
use crate::api::violation::{Category, Severity, Violation, ViolationLocation};
use crate::languages::Language;
use crate::SwqError;

/// Analyzer that wraps Clippy for Rust linting
pub struct ClippyAnalyzer {
    name: String,
    version: String,
}

impl ClippyAnalyzer {
    pub fn new() -> Self {
        Self {
            name: "Clippy".to_string(),
            version: Self::detect_version(),
        }
    }

    fn detect_version() -> String {
        Command::new("cargo")
            .args(["clippy", "--version"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "unknown".to_string())
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    /// Run Clippy on a project directory
    pub async fn analyze_project(&self, project_path: &Path) -> Result<Vec<Violation>, SwqError> {
        let output = Command::new("cargo")
            .current_dir(project_path)
            .args([
                "clippy",
                "--message-format=json",
                "--all-targets",
                "--all-features",
                "--",
                "-W", "clippy::all",
            ])
            .output()
            .map_err(|e| SwqError::Analysis(format!("Failed to run clippy: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        self.parse_clippy_output(&stdout)
    }

    /// Run Clippy on specific files
    pub async fn analyze_files(&self, files: &[&Path]) -> Result<Vec<Violation>, SwqError> {
        if files.is_empty() {
            return Ok(Vec::new());
        }

        // Get project root from first file
        let project_root = files[0]
            .ancestors()
            .find(|p| p.join("Cargo.toml").exists())
            .ok_or_else(|| SwqError::Analysis("No Cargo.toml found".to_string()))?;

        self.analyze_project(project_root).await
    }

    fn parse_clippy_output(&self, output: &str) -> Result<Vec<Violation>, SwqError> {
        let mut violations = Vec::new();

        for line in output.lines() {
            if line.trim().is_empty() {
                continue;
            }

            // Parse JSON message from cargo
            if let Ok(msg) = serde_json::from_str::<CargoMessage>(line) {
                if let Some(message) = msg.message {
                    if let Some(violation) = self.convert_message(&message) {
                        violations.push(violation);
                    }
                }
            }
        }

        Ok(violations)
    }

    fn convert_message(&self, msg: &DiagnosticMessage) -> Option<Violation> {
        // Skip non-clippy messages
        let code = msg.code.as_ref()?;
        if !code.code.starts_with("clippy::") {
            return None;
        }

        let span = msg.spans.first()?;
        let file_path = std::path::PathBuf::from(&span.file_name);

        let severity = match msg.level.as_str() {
            "error" => Severity::Error,
            "warning" => Severity::Warning,
            "note" | "help" => Severity::Info,
            _ => Severity::Warning,
        };

        let category = self.categorize_lint(&code.code);

        let mut violation = Violation::new(
            &code.code,
            format!("Clippy: {}", code.code),
            &span.file_name,
            &msg.message,
            severity,
            category,
        );

        violation = violation.with_location(ViolationLocation {
            file_path,
            line: Some(span.line_start),
            column: Some(span.column_start),
            end_line: Some(span.line_end),
            end_column: Some(span.column_end),
        });

        // Add fix suggestion if available
        if let Some(help) = msg.children.iter().find(|c| c.level == "help") {
            violation = violation.with_fix(&help.message);
        }

        Some(violation)
    }

    fn categorize_lint(&self, lint_name: &str) -> Category {
        // Categorize based on Clippy lint groups
        if lint_name.contains("security") || lint_name.contains("unsafe") {
            Category::Security
        } else if lint_name.contains("perf") || lint_name.contains("performance") {
            Category::Performance
        } else if lint_name.contains("style") || lint_name.contains("naming") {
            Category::Style
        } else if lint_name.contains("complexity") {
            Category::Quality
        } else if lint_name.contains("correctness") {
            Category::Quality
        } else {
            Category::Quality
        }
    }
}

impl Default for ClippyAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QualityAnalyzer for ClippyAnalyzer {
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
        let start = Instant::now();

        // Find project root from first Rust file
        let project_root = files.iter()
            .filter(|f| f.extension().map_or(false, |e| e == "rs"))
            .find_map(|f| f.ancestors().find(|p| p.join("Cargo.toml").exists()))
            .ok_or_else(|| SwqError::Analysis("No Cargo.toml found".to_string()))?;

        let violations = self.analyze_project(project_root).await?;

        Ok(AnalysisResult {
            violations,
            files_analyzed: files.len(),
            duration_ms: start.elapsed().as_millis() as u64,
        })
    }
}

// Cargo JSON message format
#[derive(Debug, Deserialize)]
struct CargoMessage {
    reason: Option<String>,
    message: Option<DiagnosticMessage>,
}

#[derive(Debug, Deserialize)]
struct DiagnosticMessage {
    message: String,
    level: String,
    #[serde(default)]
    code: Option<DiagnosticCode>,
    #[serde(default)]
    spans: Vec<DiagnosticSpan>,
    #[serde(default)]
    children: Vec<DiagnosticMessage>,
}

#[derive(Debug, Deserialize)]
struct DiagnosticCode {
    code: String,
    explanation: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiagnosticSpan {
    file_name: String,
    line_start: usize,
    line_end: usize,
    column_start: usize,
    column_end: usize,
    is_primary: bool,
    label: Option<String>,
    suggested_replacement: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_clippy_output() {
        let analyzer = ClippyAnalyzer::new();

        let sample_output = r#"{"reason":"compiler-message","message":{"message":"unneeded `return` statement","code":{"code":"clippy::needless_return","explanation":null},"level":"warning","spans":[{"file_name":"src/lib.rs","line_start":10,"line_end":10,"column_start":5,"column_end":15,"is_primary":true,"label":null}],"children":[{"message":"remove `return`","level":"help"}]}}"#;

        let violations = analyzer.parse_clippy_output(sample_output).unwrap();
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule_id, "clippy::needless_return");
    }
}
