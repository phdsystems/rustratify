//! ESLint Analyzer - Wraps `eslint`
//!
//! Equivalent to Java's PMD/Checkstyle for JavaScript/TypeScript.
//! Runs `eslint --format=json` and parses output.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;
use async_trait::async_trait;
use serde::Deserialize;
use crate::api::analyzer::{AnalyzerConfig, AnalyzerType, AnalysisResult, QualityAnalyzer};
use crate::api::violation::{Category, Severity, Violation, ViolationLocation};
use crate::languages::Language;
use crate::SwqError;

/// Analyzer that wraps ESLint for TypeScript/JavaScript linting
pub struct EslintAnalyzer {
    name: String,
    version: String,
}

impl EslintAnalyzer {
    pub fn new() -> Self {
        Self {
            name: "ESLint".to_string(),
            version: Self::detect_version(),
        }
    }

    fn detect_version() -> String {
        Command::new("npx")
            .args(["eslint", "--version"])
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

    /// Run ESLint on a project directory
    pub async fn analyze_project(&self, project_path: &Path) -> Result<Vec<Violation>, SwqError> {
        let output = Command::new("npx")
            .current_dir(project_path)
            .args([
                "eslint",
                ".",
                "--format=json",
                "--ext", ".ts,.tsx,.js,.jsx",
            ])
            .output()
            .map_err(|e| SwqError::Analysis(format!("Failed to run eslint: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        self.parse_eslint_output(&stdout)
    }

    /// Run ESLint on specific files
    pub async fn analyze_files(&self, files: &[&Path]) -> Result<Vec<Violation>, SwqError> {
        if files.is_empty() {
            return Ok(Vec::new());
        }

        let file_args: Vec<&str> = files.iter().map(|p| p.to_str().unwrap_or("")).collect();

        let output = Command::new("npx")
            .args(["eslint", "--format=json"])
            .args(&file_args)
            .output()
            .map_err(|e| SwqError::Analysis(format!("Failed to run eslint: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        self.parse_eslint_output(&stdout)
    }

    fn parse_eslint_output(&self, output: &str) -> Result<Vec<Violation>, SwqError> {
        let mut violations = Vec::new();

        // ESLint outputs a JSON array
        let results: Vec<EslintFileResult> = serde_json::from_str(output)
            .unwrap_or_else(|_| Vec::new());

        for file_result in results {
            for message in file_result.messages {
                if let Some(violation) = self.convert_message(&file_result.file_path, &message) {
                    violations.push(violation);
                }
            }
        }

        Ok(violations)
    }

    fn convert_message(&self, file_path: &str, msg: &EslintMessage) -> Option<Violation> {
        let rule_id = msg.rule_id.as_ref()?;

        let severity = match msg.severity {
            2 => Severity::Error,
            1 => Severity::Warning,
            _ => Severity::Info,
        };

        let category = self.categorize_rule(rule_id);

        let mut violation = Violation::new(
            rule_id,
            format!("ESLint: {}", rule_id),
            file_path,
            &msg.message,
            severity,
            category,
        );

        violation = violation.with_location(ViolationLocation {
            file_path: std::path::PathBuf::from(file_path),
            line: Some(msg.line),
            column: Some(msg.column),
            end_line: msg.end_line,
            end_column: msg.end_column,
        });

        // Add fix suggestion if available
        if let Some(ref fix) = msg.fix {
            violation = violation.with_fix(format!(
                "Replace with: {}",
                fix.text.chars().take(100).collect::<String>()
            ));
        }

        Some(violation)
    }

    fn categorize_rule(&self, rule_id: &str) -> Category {
        // Categorize based on ESLint rule naming conventions
        if rule_id.contains("security") || rule_id.contains("no-eval") || rule_id.contains("no-new-func") {
            Category::Security
        } else if rule_id.starts_with("@typescript-eslint/") {
            Category::Quality
        } else if rule_id.contains("style") || rule_id.contains("indent") || rule_id.contains("quotes") {
            Category::Style
        } else if rule_id.contains("no-unused") || rule_id.contains("no-undef") {
            Category::Quality
        } else if rule_id.contains("complexity") {
            Category::Quality
        } else {
            Category::Quality
        }
    }
}

impl Default for EslintAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QualityAnalyzer for EslintAnalyzer {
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
        let start = Instant::now();

        // Find project root (directory with package.json or tsconfig.json)
        let project_root = files.iter()
            .filter(|f| {
                f.extension()
                    .map_or(false, |e| e == "ts" || e == "tsx" || e == "js" || e == "jsx")
            })
            .find_map(|f| {
                f.ancestors()
                    .find(|p| p.join("package.json").exists() || p.join("tsconfig.json").exists())
            })
            .ok_or_else(|| SwqError::Analysis("No package.json or tsconfig.json found".to_string()))?;

        let violations = self.analyze_project(project_root).await?;

        Ok(AnalysisResult {
            violations,
            files_analyzed: files.len(),
            duration_ms: start.elapsed().as_millis() as u64,
        })
    }
}

// ESLint JSON output format
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EslintFileResult {
    file_path: String,
    messages: Vec<EslintMessage>,
    error_count: usize,
    warning_count: usize,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EslintMessage {
    rule_id: Option<String>,
    severity: u8,
    message: String,
    line: usize,
    column: usize,
    end_line: Option<usize>,
    end_column: Option<usize>,
    fix: Option<EslintFix>,
}

#[derive(Debug, Deserialize)]
struct EslintFix {
    range: Vec<usize>,
    text: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_eslint_output() {
        let analyzer = EslintAnalyzer::new();

        let sample_output = r#"[{"filePath":"/src/app.ts","messages":[{"ruleId":"no-console","severity":1,"message":"Unexpected console statement.","line":10,"column":5,"endLine":10,"endColumn":20}],"errorCount":0,"warningCount":1}]"#;

        let violations = analyzer.parse_eslint_output(sample_output).unwrap();
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule_id, "no-console");
    }
}
