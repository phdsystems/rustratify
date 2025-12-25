//! Coverage Analyzer - Wraps coverage tools
//!
//! Equivalent to Java's JaCoCo integration.
//! Supports cargo-tarpaulin and llvm-cov for Rust.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;
use async_trait::async_trait;
use serde::Deserialize;
use crate::api::analyzer::{AnalyzerConfig, AnalyzerType, AnalysisResult, QualityAnalyzer};
use crate::api::violation::{Category, Severity, Violation};
use crate::languages::Language;
use crate::SwqError;

/// Coverage thresholds
#[derive(Debug, Clone)]
pub struct CoverageThresholds {
    pub line_coverage: f64,
    pub branch_coverage: f64,
    pub function_coverage: f64,
}

impl Default for CoverageThresholds {
    fn default() -> Self {
        Self {
            line_coverage: 80.0,
            branch_coverage: 70.0,
            function_coverage: 80.0,
        }
    }
}

/// Coverage analysis result
#[derive(Debug, Clone)]
pub struct CoverageResult {
    pub line_coverage: f64,
    pub branch_coverage: Option<f64>,
    pub function_coverage: Option<f64>,
    pub lines_covered: usize,
    pub lines_total: usize,
    pub uncovered_files: Vec<UncoveredFile>,
}

#[derive(Debug, Clone)]
pub struct UncoveredFile {
    pub path: String,
    pub coverage: f64,
    pub uncovered_lines: Vec<usize>,
}

/// Analyzer that wraps coverage tools (tarpaulin, llvm-cov)
pub struct CoverageAnalyzer {
    name: String,
    tool: CoverageTool,
    thresholds: CoverageThresholds,
}

#[derive(Debug, Clone, Copy)]
pub enum CoverageTool {
    Tarpaulin,
    LlvmCov,
}

impl CoverageAnalyzer {
    pub fn new() -> Self {
        Self {
            name: "Coverage".to_string(),
            tool: Self::detect_tool(),
            thresholds: CoverageThresholds::default(),
        }
    }

    pub fn with_thresholds(mut self, thresholds: CoverageThresholds) -> Self {
        self.thresholds = thresholds;
        self
    }

    fn detect_tool() -> CoverageTool {
        // Check if tarpaulin is available
        if Command::new("cargo")
            .args(["tarpaulin", "--version"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            CoverageTool::Tarpaulin
        } else {
            CoverageTool::LlvmCov
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Run coverage analysis on a Rust project
    pub async fn analyze(&self, project_path: &Path) -> Result<CoverageResult, SwqError> {
        match self.tool {
            CoverageTool::Tarpaulin => self.run_tarpaulin(project_path).await,
            CoverageTool::LlvmCov => self.run_llvm_cov(project_path).await,
        }
    }

    /// Check coverage against thresholds and return violations
    pub async fn check_thresholds(&self, project_path: &Path) -> Result<Vec<Violation>, SwqError> {
        let result = self.analyze(project_path).await?;
        let mut violations = Vec::new();

        // Check line coverage
        if result.line_coverage < self.thresholds.line_coverage {
            violations.push(Violation::new(
                "COV-001",
                "Coverage: Line Coverage",
                project_path.to_string_lossy(),
                format!(
                    "Line coverage {:.1}% is below threshold {:.1}%",
                    result.line_coverage, self.thresholds.line_coverage
                ),
                Severity::Error,
                Category::Testing,
            ));
        }

        // Check branch coverage if available
        if let Some(branch_cov) = result.branch_coverage {
            if branch_cov < self.thresholds.branch_coverage {
                violations.push(Violation::new(
                    "COV-002",
                    "Coverage: Branch Coverage",
                    project_path.to_string_lossy(),
                    format!(
                        "Branch coverage {:.1}% is below threshold {:.1}%",
                        branch_cov, self.thresholds.branch_coverage
                    ),
                    Severity::Warning,
                    Category::Testing,
                ));
            }
        }

        // Report files with low coverage
        for file in &result.uncovered_files {
            if file.coverage < 50.0 {
                violations.push(Violation::new(
                    "COV-003",
                    "Coverage: Low File Coverage",
                    &file.path,
                    format!("File has only {:.1}% coverage", file.coverage),
                    Severity::Warning,
                    Category::Testing,
                ));
            }
        }

        Ok(violations)
    }

    async fn run_tarpaulin(&self, project_path: &Path) -> Result<CoverageResult, SwqError> {
        let output = Command::new("cargo")
            .current_dir(project_path)
            .args(["tarpaulin", "--out", "Json", "--output-dir", "target"])
            .output()
            .map_err(|e| SwqError::Analysis(format!("Failed to run tarpaulin: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(SwqError::Analysis(format!("Tarpaulin failed: {}", stderr)));
        }

        // Parse tarpaulin JSON output
        let json_path = project_path.join("target/tarpaulin-report.json");
        if json_path.exists() {
            let content = std::fs::read_to_string(&json_path)
                .map_err(|e| SwqError::Io(e))?;
            self.parse_tarpaulin_json(&content)
        } else {
            // Parse from stdout if file not found
            let stdout = String::from_utf8_lossy(&output.stdout);
            self.parse_tarpaulin_output(&stdout)
        }
    }

    async fn run_llvm_cov(&self, project_path: &Path) -> Result<CoverageResult, SwqError> {
        let output = Command::new("cargo")
            .current_dir(project_path)
            .args(["llvm-cov", "--json"])
            .output()
            .map_err(|e| SwqError::Analysis(format!("Failed to run llvm-cov: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        self.parse_llvm_cov_json(&stdout)
    }

    fn parse_tarpaulin_json(&self, content: &str) -> Result<CoverageResult, SwqError> {
        #[derive(Deserialize)]
        struct TarpaulinReport {
            files: Vec<TarpaulinFile>,
        }

        #[derive(Deserialize)]
        struct TarpaulinFile {
            path: String,
            covered: usize,
            coverable: usize,
        }

        let report: TarpaulinReport = serde_json::from_str(content)
            .map_err(|e| SwqError::Parse(format!("Failed to parse tarpaulin JSON: {}", e)))?;

        let mut total_covered = 0;
        let mut total_coverable = 0;
        let mut uncovered_files = Vec::new();

        for file in &report.files {
            total_covered += file.covered;
            total_coverable += file.coverable;

            let coverage = if file.coverable > 0 {
                (file.covered as f64 / file.coverable as f64) * 100.0
            } else {
                100.0
            };

            if coverage < self.thresholds.line_coverage {
                uncovered_files.push(UncoveredFile {
                    path: file.path.clone(),
                    coverage,
                    uncovered_lines: Vec::new(), // Would need more parsing for line details
                });
            }
        }

        let line_coverage = if total_coverable > 0 {
            (total_covered as f64 / total_coverable as f64) * 100.0
        } else {
            100.0
        };

        Ok(CoverageResult {
            line_coverage,
            branch_coverage: None,
            function_coverage: None,
            lines_covered: total_covered,
            lines_total: total_coverable,
            uncovered_files,
        })
    }

    fn parse_tarpaulin_output(&self, output: &str) -> Result<CoverageResult, SwqError> {
        // Parse coverage percentage from tarpaulin text output
        // Example: "Coverage: 85.50%"
        let coverage_regex = regex::Regex::new(r"(\d+\.?\d*)%")
            .map_err(|e| SwqError::Parse(e.to_string()))?;

        let line_coverage = output
            .lines()
            .find(|l| l.contains("Coverage") || l.contains("coverage"))
            .and_then(|l| coverage_regex.captures(l))
            .and_then(|c| c.get(1))
            .and_then(|m| m.as_str().parse::<f64>().ok())
            .unwrap_or(0.0);

        Ok(CoverageResult {
            line_coverage,
            branch_coverage: None,
            function_coverage: None,
            lines_covered: 0,
            lines_total: 0,
            uncovered_files: Vec::new(),
        })
    }

    fn parse_llvm_cov_json(&self, content: &str) -> Result<CoverageResult, SwqError> {
        #[derive(Deserialize)]
        struct LlvmCovReport {
            data: Vec<LlvmCovData>,
        }

        #[derive(Deserialize)]
        struct LlvmCovData {
            totals: LlvmCovTotals,
        }

        #[derive(Deserialize)]
        struct LlvmCovTotals {
            lines: LlvmCovMetric,
            branches: Option<LlvmCovMetric>,
            functions: Option<LlvmCovMetric>,
        }

        #[derive(Deserialize)]
        struct LlvmCovMetric {
            covered: usize,
            count: usize,
            percent: f64,
        }

        let report: LlvmCovReport = serde_json::from_str(content)
            .map_err(|e| SwqError::Parse(format!("Failed to parse llvm-cov JSON: {}", e)))?;

        let data = report.data.first()
            .ok_or_else(|| SwqError::Parse("No coverage data".to_string()))?;

        Ok(CoverageResult {
            line_coverage: data.totals.lines.percent,
            branch_coverage: data.totals.branches.as_ref().map(|b| b.percent),
            function_coverage: data.totals.functions.as_ref().map(|f| f.percent),
            lines_covered: data.totals.lines.covered,
            lines_total: data.totals.lines.count,
            uncovered_files: Vec::new(),
        })
    }
}

impl Default for CoverageAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QualityAnalyzer for CoverageAnalyzer {
    fn name(&self) -> &str {
        &self.name
    }

    fn analyzer_type(&self) -> AnalyzerType {
        AnalyzerType::Linter // Coverage checking
    }

    fn supported_languages(&self) -> &[Language] {
        &[Language::Rust]
    }

    async fn analyze(&self, files: &[PathBuf], _config: &AnalyzerConfig) -> Result<AnalysisResult, SwqError> {
        let start = Instant::now();

        // Find Rust project root
        let project_root = files.iter()
            .filter(|f| f.extension().map_or(false, |e| e == "rs"))
            .find_map(|f| f.ancestors().find(|p| p.join("Cargo.toml").exists()))
            .ok_or_else(|| SwqError::Analysis("No Cargo.toml found".to_string()))?;

        let violations = self.check_thresholds(project_root).await?;

        Ok(AnalysisResult {
            violations,
            files_analyzed: files.len(),
            duration_ms: start.elapsed().as_millis() as u64,
        })
    }
}
