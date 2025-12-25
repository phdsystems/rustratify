//! Coverage analyzer for identifying uncovered code and prioritizing test generation.
//!
//! This module provides functionality to:
//! - Load coverage data from multiple formats (LCOV, c8/V8 JSON, Istanbul JSON)
//! - Identify uncovered code regions (gaps)
//! - Calculate priority scores for coverage gaps
//! - Estimate coverage improvements from new tests

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use swe_testgen_spi::TestCase;
use thiserror::Error;

/// Errors that can occur during coverage analysis
#[derive(Error, Debug)]
pub enum CoverageError {
    #[error("Failed to read coverage file: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Failed to parse coverage data: {0}")]
    ParseError(String),

    #[error("Unsupported coverage format: {0}")]
    UnsupportedFormat(String),

    #[error("Invalid coverage data: {0}")]
    InvalidData(String),
}

/// Coverage analyzer for identifying gaps and prioritizing test generation
pub struct CoverageAnalyzer;

impl CoverageAnalyzer {
    /// Create a new CoverageAnalyzer instance
    pub fn new() -> Self {
        Self
    }

    /// Load coverage data from a file, auto-detecting the format
    pub fn load_coverage(&self, path: &Path) -> Result<CoverageReport, CoverageError> {
        let content = fs::read_to_string(path)?;

        // Auto-detect format based on file extension and content
        if path.extension().and_then(|s| s.to_str()) == Some("info") {
            self.parse_lcov(&content)
        } else if content.trim_start().starts_with('{') {
            // Try parsing as JSON - could be c8/v8 or istanbul
            if content.contains("\"v8\"") || content.contains("\"scriptCoverage\"") {
                self.parse_v8_json(&content)
            } else {
                self.parse_istanbul_json(&content)
            }
        } else if content.starts_with("TN:") || content.starts_with("SF:") {
            self.parse_lcov(&content)
        } else {
            Err(CoverageError::UnsupportedFormat(
                "Unable to detect coverage format".to_string(),
            ))
        }
    }

    /// Parse LCOV format coverage data
    fn parse_lcov(&self, content: &str) -> Result<CoverageReport, CoverageError> {
        let mut files = HashMap::new();
        let mut current_file: Option<String> = None;
        let mut current_lines = HashMap::new();
        let mut current_branches = HashMap::new();
        let mut current_functions = HashMap::new();

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            if let Some(path) = line.strip_prefix("SF:") {
                // Save previous file if exists
                if let Some(file_path) = current_file.take() {
                    files.insert(
                        file_path,
                        FileCoverage {
                            lines: current_lines.clone(),
                            branches: current_branches.clone(),
                            functions: current_functions.clone(),
                        },
                    );
                    current_lines.clear();
                    current_branches.clear();
                    current_functions.clear();
                }
                current_file = Some(path.to_string());
            } else if let Some(data) = line.strip_prefix("DA:") {
                // Line coverage: DA:line_number,hit_count
                let parts: Vec<&str> = data.split(',').collect();
                if parts.len() >= 2 {
                    if let (Ok(line_num), Ok(hit_count)) =
                        (parts[0].parse::<usize>(), parts[1].parse::<usize>())
                    {
                        current_lines.insert(line_num, hit_count);
                    }
                }
            } else if let Some(data) = line.strip_prefix("BRDA:") {
                // Branch coverage: BRDA:line_number,block_number,branch_number,hit_count
                let parts: Vec<&str> = data.split(',').collect();
                if parts.len() >= 4 {
                    if let (Ok(line_num), Ok(block), Ok(branch)) = (
                        parts[0].parse::<usize>(),
                        parts[1].parse::<usize>(),
                        parts[2].parse::<usize>(),
                    ) {
                        let hit_count = if parts[3] == "-" {
                            0
                        } else {
                            parts[3].parse::<usize>().unwrap_or(0)
                        };
                        let branch_id = format!("{}:{}:{}", line_num, block, branch);
                        current_branches.insert(branch_id, hit_count);
                    }
                }
            } else if let Some(data) = line.strip_prefix("FN:") {
                // Function declaration: FN:line_number,function_name
                let parts: Vec<&str> = data.splitn(2, ',').collect();
                if parts.len() >= 2 {
                    if let Ok(line_num) = parts[0].parse::<usize>() {
                        current_functions.insert(
                            parts[1].to_string(),
                            FunctionCoverage {
                                line: line_num,
                                hit_count: 0,
                            },
                        );
                    }
                }
            } else if let Some(data) = line.strip_prefix("FNDA:") {
                // Function hit count: FNDA:hit_count,function_name
                let parts: Vec<&str> = data.splitn(2, ',').collect();
                if parts.len() >= 2 {
                    if let Ok(hit_count) = parts[0].parse::<usize>() {
                        if let Some(func) = current_functions.get_mut(parts[1]) {
                            func.hit_count = hit_count;
                        }
                    }
                }
            } else if line == "end_of_record" {
                // End of file record
                if let Some(file_path) = current_file.take() {
                    files.insert(
                        file_path,
                        FileCoverage {
                            lines: current_lines.clone(),
                            branches: current_branches.clone(),
                            functions: current_functions.clone(),
                        },
                    );
                    current_lines.clear();
                    current_branches.clear();
                    current_functions.clear();
                }
            }
        }

        // Save last file if not already saved
        if let Some(file_path) = current_file {
            files.insert(
                file_path,
                FileCoverage {
                    lines: current_lines,
                    branches: current_branches,
                    functions: current_functions,
                },
            );
        }

        Ok(CoverageReport { files })
    }

    /// Parse c8/V8 JSON format coverage data
    fn parse_v8_json(&self, content: &str) -> Result<CoverageReport, CoverageError> {
        let v8_data: V8Coverage = serde_json::from_str(content)
            .map_err(|e| CoverageError::ParseError(format!("V8 JSON parse error: {}", e)))?;

        let mut files = HashMap::new();

        for result in v8_data.result {
            let file_path = result.url.replace("file://", "");
            let mut lines = HashMap::new();
            let mut branches = HashMap::new();

            // Process coverage ranges
            for func in &result.functions {
                for range in &func.ranges {
                    // Mark lines as covered
                    let start_line = range.start_offset;
                    let end_line = range.end_offset;
                    let count = range.count;

                    // Simplified: mark each line in range
                    for line in start_line..=end_line {
                        *lines.entry(line).or_insert(0) += count;
                    }
                }

                // Branches from isBlockCoverage
                if func.is_block_coverage {
                    for (idx, range) in func.ranges.iter().enumerate() {
                        if range.count == 0 {
                            let branch_id = format!("{}:block:{}", func.function_name, idx);
                            branches.insert(branch_id, 0);
                        }
                    }
                }
            }

            files.insert(
                file_path,
                FileCoverage {
                    lines,
                    branches,
                    functions: HashMap::new(), // V8 format doesn't separate function coverage
                },
            );
        }

        Ok(CoverageReport { files })
    }

    /// Parse Istanbul JSON format coverage data
    fn parse_istanbul_json(&self, content: &str) -> Result<CoverageReport, CoverageError> {
        let istanbul_data: HashMap<String, IstanbulFileCoverage> = serde_json::from_str(content)
            .map_err(|e| CoverageError::ParseError(format!("Istanbul JSON parse error: {}", e)))?;

        let mut files = HashMap::new();

        for (file_path, file_data) in istanbul_data {
            let mut lines = HashMap::new();
            let mut branches = HashMap::new();
            let mut functions = HashMap::new();

            // Line coverage
            for (line_str, count) in file_data.s {
                if let Ok(line) = line_str.parse::<usize>() {
                    lines.insert(line, count);
                }
            }

            // Branch coverage
            for (branch_id, count) in file_data.b {
                branches.insert(branch_id, count);
            }

            // Function coverage
            for (func_name, func_data) in file_data.f {
                functions.insert(
                    func_name,
                    FunctionCoverage {
                        line: func_data.line,
                        hit_count: func_data.hit_count,
                    },
                );
            }

            files.insert(
                file_path,
                FileCoverage {
                    lines,
                    branches,
                    functions,
                },
            );
        }

        Ok(CoverageReport { files })
    }

    /// Find uncovered code gaps in the coverage report
    pub fn find_gaps(&self, report: &CoverageReport) -> Vec<CoverageGap> {
        let mut gaps = Vec::new();

        for (file_path, file_coverage) in &report.files {
            // Find uncovered lines
            let uncovered_lines: Vec<usize> = file_coverage
                .lines
                .iter()
                .filter(|(_, &count)| count == 0)
                .map(|(&line, _)| line)
                .collect();

            // Group consecutive uncovered lines into ranges
            let line_ranges = self.group_consecutive_lines(&uncovered_lines);

            for (start, end) in line_ranges {
                gaps.push(CoverageGap {
                    file_path: file_path.clone(),
                    gap_type: GapType::Line,
                    start_line: start,
                    end_line: end,
                    context: format!("Lines {}-{} not covered", start, end),
                });
            }

            // Find uncovered branches
            for (branch_id, &count) in &file_coverage.branches {
                if count == 0 {
                    // Extract line number from branch ID if possible
                    let line = branch_id
                        .split(':')
                        .next()
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(0);

                    gaps.push(CoverageGap {
                        file_path: file_path.clone(),
                        gap_type: GapType::Branch,
                        start_line: line,
                        end_line: line,
                        context: format!("Branch {} not covered", branch_id),
                    });
                }
            }

            // Find uncovered functions
            for (func_name, func_coverage) in &file_coverage.functions {
                if func_coverage.hit_count == 0 {
                    gaps.push(CoverageGap {
                        file_path: file_path.clone(),
                        gap_type: GapType::Function,
                        start_line: func_coverage.line,
                        end_line: func_coverage.line,
                        context: format!("Function '{}' not covered", func_name),
                    });
                }
            }
        }

        gaps
    }

    /// Group consecutive line numbers into ranges
    fn group_consecutive_lines(&self, lines: &[usize]) -> Vec<(usize, usize)> {
        if lines.is_empty() {
            return vec![];
        }

        let mut sorted_lines = lines.to_vec();
        sorted_lines.sort_unstable();

        let mut ranges = Vec::new();
        let mut start = sorted_lines[0];
        let mut prev = sorted_lines[0];

        for &line in &sorted_lines[1..] {
            if line == prev + 1 {
                prev = line;
            } else {
                ranges.push((start, prev));
                start = line;
                prev = line;
            }
        }
        ranges.push((start, prev));

        ranges
    }

    /// Calculate priority scores for coverage gaps
    pub fn calculate_priority(&self, gaps: &[CoverageGap]) -> Vec<PrioritizedGap> {
        let mut prioritized = Vec::new();

        for gap in gaps {
            let priority_score = self.calculate_gap_priority(gap);

            prioritized.push(PrioritizedGap {
                gap: gap.clone(),
                priority_score,
                reason: self.explain_priority(gap, priority_score),
            });
        }

        // Sort by priority score (highest first)
        prioritized.sort_by(|a, b| {
            b.priority_score
                .partial_cmp(&a.priority_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        prioritized
    }

    /// Calculate priority score for a single gap
    fn calculate_gap_priority(&self, gap: &CoverageGap) -> f64 {
        let mut score = 0.0;

        // Base score by gap type
        match gap.gap_type {
            GapType::Function => score += 10.0, // Functions are highest priority
            GapType::Branch => score += 7.0,    // Branches are important for edge cases
            GapType::Line => score += 5.0,      // Lines are baseline
        }

        // Size of gap (more lines = higher priority)
        let size = (gap.end_line - gap.start_line + 1) as f64;
        score += size.min(10.0); // Cap at 10 points for size

        // Complexity indicators (heuristic based on context)
        if gap.context.to_lowercase().contains("error")
            || gap.context.to_lowercase().contains("exception")
        {
            score += 5.0; // Error handling is important
        }

        if gap.context.to_lowercase().contains("async")
            || gap.context.to_lowercase().contains("await")
        {
            score += 3.0; // Async code needs careful testing
        }

        score
    }

    /// Explain why a gap has its priority score
    fn explain_priority(&self, gap: &CoverageGap, score: f64) -> String {
        let mut reasons = Vec::new();

        match gap.gap_type {
            GapType::Function => reasons.push("uncovered function"),
            GapType::Branch => reasons.push("uncovered branch"),
            GapType::Line => reasons.push("uncovered lines"),
        }

        let size = gap.end_line - gap.start_line + 1;
        if size > 5 {
            reasons.push("large gap");
        }

        if gap.context.to_lowercase().contains("error")
            || gap.context.to_lowercase().contains("exception")
        {
            reasons.push("error handling");
        }

        if gap.context.to_lowercase().contains("async")
            || gap.context.to_lowercase().contains("await")
        {
            reasons.push("async code");
        }

        format!(
            "Priority {:.1}: {} ({})",
            score,
            reasons.join(", "),
            gap.context
        )
    }

    /// Estimate coverage percentage after adding new tests
    pub fn estimate_coverage(
        &self,
        existing: &CoverageReport,
        new_tests: &[TestCase],
    ) -> f64 {
        // Calculate current coverage
        let mut total_lines = 0;
        let mut covered_lines = 0;

        for file_coverage in existing.files.values() {
            total_lines += file_coverage.lines.len();
            covered_lines += file_coverage.lines.values().filter(|&&c| c > 0).count();
        }

        if total_lines == 0 {
            return 0.0;
        }

        let current_coverage = (covered_lines as f64 / total_lines as f64) * 100.0;

        // Estimate additional coverage from new tests
        // Heuristic: Each test case is estimated to cover 5-10 lines on average
        let estimated_new_lines = new_tests.len() * 7;
        let estimated_covered = (covered_lines + estimated_new_lines).min(total_lines);

        let estimated_coverage = (estimated_covered as f64 / total_lines as f64) * 100.0;

        // Return the improvement, capped at 100%
        estimated_coverage.min(100.0).max(current_coverage)
    }
}

impl Default for CoverageAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

/// Coverage report containing coverage data for multiple files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageReport {
    pub files: HashMap<String, FileCoverage>,
}

/// Coverage data for a single file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileCoverage {
    /// Line number -> hit count
    pub lines: HashMap<usize, usize>,
    /// Branch ID -> hit count
    pub branches: HashMap<String, usize>,
    /// Function name -> coverage info
    pub functions: HashMap<String, FunctionCoverage>,
}

/// Coverage information for a function
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCoverage {
    pub line: usize,
    pub hit_count: usize,
}

/// A gap in code coverage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageGap {
    pub file_path: String,
    pub gap_type: GapType,
    pub start_line: usize,
    pub end_line: usize,
    pub context: String,
}

/// Type of coverage gap
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum GapType {
    Line,
    Branch,
    Function,
}

/// A coverage gap with priority information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrioritizedGap {
    pub gap: CoverageGap,
    pub priority_score: f64,
    pub reason: String,
}

// V8/c8 format structures
#[derive(Debug, Deserialize)]
struct V8Coverage {
    result: Vec<V8ScriptCoverage>,
}

#[derive(Debug, Deserialize)]
struct V8ScriptCoverage {
    url: String,
    functions: Vec<V8FunctionCoverage>,
}

#[derive(Debug, Deserialize)]
struct V8FunctionCoverage {
    #[serde(rename = "functionName")]
    function_name: String,
    ranges: Vec<V8Range>,
    #[serde(rename = "isBlockCoverage")]
    is_block_coverage: bool,
}

#[derive(Debug, Deserialize)]
struct V8Range {
    #[serde(rename = "startOffset")]
    start_offset: usize,
    #[serde(rename = "endOffset")]
    end_offset: usize,
    count: usize,
}

// Istanbul format structures
#[derive(Debug, Deserialize)]
struct IstanbulFileCoverage {
    /// Statement coverage: statement_id -> hit_count
    s: HashMap<String, usize>,
    /// Branch coverage: branch_id -> hit_count
    b: HashMap<String, usize>,
    /// Function coverage: function_name -> function_data
    f: HashMap<String, IstanbulFunctionData>,
}

#[derive(Debug, Deserialize)]
struct IstanbulFunctionData {
    line: usize,
    #[serde(rename = "hitCount")]
    hit_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_coverage_analyzer_creation() {
        // Verify the analyzer can be created and the find_gaps method is callable
        let analyzer = CoverageAnalyzer::new();
        let empty_report = CoverageReport { files: std::collections::HashMap::new() };
        let gaps = analyzer.find_gaps(&empty_report);
        assert!(gaps.is_empty());
    }

    #[test]
    fn test_parse_lcov_format() {
        let lcov_data = r#"TN:
SF:/path/to/file.js
FN:1,myFunction
FN:10,anotherFunction
FNDA:5,myFunction
FNDA:0,anotherFunction
DA:1,5
DA:2,5
DA:3,0
DA:10,0
DA:11,0
BRDA:3,0,0,3
BRDA:3,0,1,0
end_of_record
"#;

        let analyzer = CoverageAnalyzer::new();
        let report = analyzer.parse_lcov(lcov_data).unwrap();

        assert_eq!(report.files.len(), 1);
        let file_coverage = report.files.get("/path/to/file.js").unwrap();

        // Check line coverage
        assert_eq!(file_coverage.lines.get(&1), Some(&5));
        assert_eq!(file_coverage.lines.get(&3), Some(&0));

        // Check function coverage
        assert_eq!(file_coverage.functions.len(), 2);
        assert_eq!(
            file_coverage.functions.get("myFunction").unwrap().hit_count,
            5
        );
        assert_eq!(
            file_coverage
                .functions
                .get("anotherFunction")
                .unwrap()
                .hit_count,
            0
        );

        // Check branch coverage
        assert_eq!(file_coverage.branches.get("3:0:0"), Some(&3));
        assert_eq!(file_coverage.branches.get("3:0:1"), Some(&0));
    }

    #[test]
    fn test_parse_istanbul_json() {
        let istanbul_data = r#"{
  "/path/to/file.js": {
    "s": {
      "1": 5,
      "2": 0,
      "3": 3
    },
    "b": {
      "0": 2,
      "1": 0
    },
    "f": {
      "myFunction": {
        "line": 1,
        "hitCount": 5
      },
      "uncoveredFunction": {
        "line": 10,
        "hitCount": 0
      }
    }
  }
}"#;

        let analyzer = CoverageAnalyzer::new();
        let report = analyzer.parse_istanbul_json(istanbul_data).unwrap();

        assert_eq!(report.files.len(), 1);
        let file_coverage = report.files.get("/path/to/file.js").unwrap();

        assert_eq!(file_coverage.lines.get(&1), Some(&5));
        assert_eq!(file_coverage.lines.get(&2), Some(&0));
        assert_eq!(file_coverage.branches.get("0"), Some(&2));
        assert_eq!(file_coverage.branches.get("1"), Some(&0));
        assert_eq!(
            file_coverage.functions.get("myFunction").unwrap().hit_count,
            5
        );
    }

    #[test]
    fn test_find_gaps() {
        let mut files = HashMap::new();
        let mut lines = HashMap::new();
        lines.insert(1, 5);
        lines.insert(2, 0);
        lines.insert(3, 0);
        lines.insert(4, 3);

        let mut branches = HashMap::new();
        branches.insert("2:0:0".to_string(), 0);

        let mut functions = HashMap::new();
        functions.insert(
            "uncoveredFunc".to_string(),
            FunctionCoverage {
                line: 10,
                hit_count: 0,
            },
        );

        files.insert(
            "test.js".to_string(),
            FileCoverage {
                lines,
                branches,
                functions,
            },
        );

        let report = CoverageReport { files };
        let analyzer = CoverageAnalyzer::new();
        let gaps = analyzer.find_gaps(&report);

        // Should find: line gap (2-3), branch gap, function gap
        assert!(gaps.len() >= 3);

        let line_gaps: Vec<_> = gaps
            .iter()
            .filter(|g| g.gap_type == GapType::Line)
            .collect();
        let branch_gaps: Vec<_> = gaps
            .iter()
            .filter(|g| g.gap_type == GapType::Branch)
            .collect();
        let function_gaps: Vec<_> = gaps
            .iter()
            .filter(|g| g.gap_type == GapType::Function)
            .collect();

        assert!(!line_gaps.is_empty());
        assert!(!branch_gaps.is_empty());
        assert!(!function_gaps.is_empty());
    }

    #[test]
    fn test_group_consecutive_lines() {
        let analyzer = CoverageAnalyzer::new();

        let lines = vec![1, 2, 3, 5, 6, 10];
        let ranges = analyzer.group_consecutive_lines(&lines);

        assert_eq!(ranges.len(), 3);
        assert_eq!(ranges[0], (1, 3));
        assert_eq!(ranges[1], (5, 6));
        assert_eq!(ranges[2], (10, 10));
    }

    #[test]
    fn test_calculate_priority() {
        let gaps = vec![
            CoverageGap {
                file_path: "test.js".to_string(),
                gap_type: GapType::Function,
                start_line: 1,
                end_line: 1,
                context: "Function myFunc not covered".to_string(),
            },
            CoverageGap {
                file_path: "test.js".to_string(),
                gap_type: GapType::Branch,
                start_line: 5,
                end_line: 5,
                context: "Branch with error handling not covered".to_string(),
            },
            CoverageGap {
                file_path: "test.js".to_string(),
                gap_type: GapType::Line,
                start_line: 10,
                end_line: 12,
                context: "Lines 10-12 not covered".to_string(),
            },
        ];

        let analyzer = CoverageAnalyzer::new();
        let prioritized = analyzer.calculate_priority(&gaps);

        assert_eq!(prioritized.len(), 3);

        // Function gaps should generally have high priority
        let func_priority = prioritized
            .iter()
            .find(|p| p.gap.gap_type == GapType::Function)
            .unwrap();
        assert!(func_priority.priority_score > 10.0);

        // Branch with error handling should have elevated priority
        let branch_priority = prioritized
            .iter()
            .find(|p| p.gap.gap_type == GapType::Branch)
            .unwrap();
        assert!(branch_priority.priority_score > 7.0);

        // Priorities should be in descending order
        for i in 0..prioritized.len() - 1 {
            assert!(prioritized[i].priority_score >= prioritized[i + 1].priority_score);
        }
    }

    #[test]
    fn test_estimate_coverage() {
        let mut files = HashMap::new();
        let mut lines = HashMap::new();

        // 10 lines total, 7 covered
        for i in 1..=10 {
            lines.insert(i, if i <= 7 { 1 } else { 0 });
        }

        files.insert(
            "test.js".to_string(),
            FileCoverage {
                lines,
                branches: HashMap::new(),
                functions: HashMap::new(),
            },
        );

        let report = CoverageReport { files };

        // Current coverage: 70%
        let analyzer = CoverageAnalyzer::new();

        // Add 2 new tests (estimated to cover ~14 lines, but only 3 uncovered exist)
        let new_tests = vec![
            TestCase {
                name: "test1".to_string(),
                target: "func1".to_string(),
                setup: None,
                action: "test()".to_string(),
                assertions: vec![],
                teardown: None,
            },
            TestCase {
                name: "test2".to_string(),
                target: "func2".to_string(),
                setup: None,
                action: "test()".to_string(),
                assertions: vec![],
                teardown: None,
            },
        ];

        let estimated = analyzer.estimate_coverage(&report, &new_tests);

        // Should estimate higher coverage, capped at 100%
        assert!(estimated >= 70.0);
        assert!(estimated <= 100.0);
    }

    #[test]
    fn test_load_coverage_from_file() {
        let lcov_data = r#"TN:
SF:/path/to/file.js
DA:1,5
DA:2,0
end_of_record
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(lcov_data.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let analyzer = CoverageAnalyzer::new();
        let report = analyzer.load_coverage(temp_file.path()).unwrap();

        assert_eq!(report.files.len(), 1);
    }

    #[test]
    fn test_parse_v8_json() {
        let v8_data = r#"{
  "result": [
    {
      "url": "file:///path/to/file.js",
      "functions": [
        {
          "functionName": "myFunction",
          "ranges": [
            {
              "startOffset": 1,
              "endOffset": 5,
              "count": 3
            },
            {
              "startOffset": 6,
              "endOffset": 10,
              "count": 0
            }
          ],
          "isBlockCoverage": true
        }
      ]
    }
  ]
}"#;

        let analyzer = CoverageAnalyzer::new();
        let report = analyzer.parse_v8_json(v8_data).unwrap();

        assert_eq!(report.files.len(), 1);
        let file_coverage = report.files.get("/path/to/file.js").unwrap();

        // Lines 1-5 should be covered
        assert!(file_coverage.lines.get(&1).map_or(false, |&c| c > 0));
    }

    #[test]
    fn test_empty_coverage_report() {
        let report = CoverageReport {
            files: HashMap::new(),
        };

        let analyzer = CoverageAnalyzer::new();
        let gaps = analyzer.find_gaps(&report);

        assert_eq!(gaps.len(), 0);
    }

    #[test]
    fn test_fully_covered_file() {
        let mut files = HashMap::new();
        let mut lines = HashMap::new();
        lines.insert(1, 5);
        lines.insert(2, 3);
        lines.insert(3, 2);

        files.insert(
            "test.js".to_string(),
            FileCoverage {
                lines,
                branches: HashMap::new(),
                functions: HashMap::new(),
            },
        );

        let report = CoverageReport { files };
        let analyzer = CoverageAnalyzer::new();
        let gaps = analyzer.find_gaps(&report);

        // Should find no gaps for fully covered file
        assert_eq!(gaps.len(), 0);
    }

    #[test]
    fn test_priority_score_factors() {
        let analyzer = CoverageAnalyzer::new();

        // Function gap should have high base score
        let func_gap = CoverageGap {
            file_path: "test.js".to_string(),
            gap_type: GapType::Function,
            start_line: 1,
            end_line: 1,
            context: "Function test".to_string(),
        };
        let func_score = analyzer.calculate_gap_priority(&func_gap);
        assert!(func_score >= 10.0);

        // Error handling should boost score
        let error_gap = CoverageGap {
            file_path: "test.js".to_string(),
            gap_type: GapType::Branch,
            start_line: 5,
            end_line: 5,
            context: "Error handling branch".to_string(),
        };
        let error_score = analyzer.calculate_gap_priority(&error_gap);

        let normal_gap = CoverageGap {
            file_path: "test.js".to_string(),
            gap_type: GapType::Branch,
            start_line: 5,
            end_line: 5,
            context: "Normal branch".to_string(),
        };
        let normal_score = analyzer.calculate_gap_priority(&normal_gap);

        assert!(error_score > normal_score);

        // Async code should boost score
        let async_gap = CoverageGap {
            file_path: "test.js".to_string(),
            gap_type: GapType::Line,
            start_line: 10,
            end_line: 10,
            context: "Async await call".to_string(),
        };
        let async_score = analyzer.calculate_gap_priority(&async_gap);

        let sync_gap = CoverageGap {
            file_path: "test.js".to_string(),
            gap_type: GapType::Line,
            start_line: 10,
            end_line: 10,
            context: "Sync call".to_string(),
        };
        let sync_score = analyzer.calculate_gap_priority(&sync_gap);

        assert!(async_score > sync_score);
    }
}
