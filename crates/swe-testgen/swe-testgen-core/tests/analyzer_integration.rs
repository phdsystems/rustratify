//! Integration tests for code analyzers.
//!
//! These tests verify that analyzers correctly process coverage data
//! and extract meaningful insights from code.

use swe_testgen_core::{
    CoverageAnalyzer, CoverageReport, FileCoverage, FunctionCoverage,
    GapType, CodeAnalyzer,
};
use swe_testgen_spi::TestCase;
use std::collections::HashMap;

// =============================================================================
// Coverage Analyzer Integration Tests
// =============================================================================

fn create_sample_coverage_report() -> CoverageReport {
    let mut files = HashMap::new();

    // File with partial coverage
    let mut lines = HashMap::new();
    lines.insert(1, 5);  // covered
    lines.insert(2, 5);  // covered
    lines.insert(3, 0);  // not covered
    lines.insert(4, 0);  // not covered
    lines.insert(5, 3);  // covered
    lines.insert(10, 0); // not covered
    lines.insert(11, 0); // not covered
    lines.insert(12, 0); // not covered

    let mut functions = HashMap::new();
    functions.insert("add".to_string(), FunctionCoverage {
        line: 1,
        hit_count: 5,
    });
    functions.insert("subtract".to_string(), FunctionCoverage {
        line: 10,
        hit_count: 0,
    });

    files.insert("/src/math.ts".to_string(), FileCoverage {
        lines,
        branches: HashMap::new(),
        functions,
    });

    CoverageReport { files }
}

#[test]
fn test_coverage_analyzer_finds_gaps() {
    let analyzer = CoverageAnalyzer::new();
    let report = create_sample_coverage_report();

    let gaps = analyzer.find_gaps(&report);

    assert!(!gaps.is_empty(), "Should find coverage gaps");

    // Should find the uncovered function
    let function_gaps: Vec<_> = gaps.iter()
        .filter(|g| g.gap_type == GapType::Function)
        .collect();

    assert!(!function_gaps.is_empty(), "Should find uncovered functions");
}

#[test]
fn test_coverage_analyzer_prioritizes_gaps() {
    let analyzer = CoverageAnalyzer::new();
    let report = create_sample_coverage_report();

    let gaps = analyzer.find_gaps(&report);
    let prioritized = analyzer.calculate_priority(&gaps);

    assert!(!prioritized.is_empty(), "Should have prioritized gaps");

    // Check that gaps are sorted by priority (highest first)
    for i in 1..prioritized.len() {
        assert!(
            prioritized[i - 1].priority_score >= prioritized[i].priority_score,
            "Gaps should be sorted by priority descending"
        );
    }

    // Function gaps should have higher priority than line gaps
    let first_gap = &prioritized[0];
    assert!(
        first_gap.priority_score > 0.0,
        "Priority score should be positive"
    );
}

#[test]
fn test_coverage_analyzer_estimates_improvement() {
    let analyzer = CoverageAnalyzer::new();
    let report = create_sample_coverage_report();

    // Create test cases that would cover some gaps
    let new_tests = vec![
        TestCase {
            name: "test subtract".to_string(),
            target: "subtract".to_string(),
            setup: None,
            action: "subtract(10, 5)".to_string(),
            assertions: vec!["result == 5".to_string()],
            teardown: None,
        },
    ];

    let estimated = analyzer.estimate_coverage(&report, &new_tests);

    // Estimated coverage should be reasonable (between 0 and 100)
    assert!(estimated >= 0.0, "Estimated coverage should be >= 0");
    assert!(estimated <= 100.0, "Estimated coverage should be <= 100");
}

#[test]
fn test_coverage_analyzer_handles_empty_report() {
    let analyzer = CoverageAnalyzer::new();
    let report = CoverageReport { files: HashMap::new() };

    let gaps = analyzer.find_gaps(&report);
    assert!(gaps.is_empty(), "Empty report should have no gaps");

    let prioritized = analyzer.calculate_priority(&gaps);
    assert!(prioritized.is_empty(), "Empty gaps should produce empty priorities");
}

#[test]
fn test_coverage_analyzer_handles_fully_covered_file() {
    let analyzer = CoverageAnalyzer::new();

    let mut files = HashMap::new();
    let mut lines = HashMap::new();
    lines.insert(1, 10);
    lines.insert(2, 10);
    lines.insert(3, 10);

    let mut functions = HashMap::new();
    functions.insert("func".to_string(), FunctionCoverage {
        line: 1,
        hit_count: 10,
    });

    files.insert("/src/covered.ts".to_string(), FileCoverage {
        lines,
        branches: HashMap::new(),
        functions,
    });

    let report = CoverageReport { files };
    let gaps = analyzer.find_gaps(&report);

    // Fully covered file should have no gaps
    let line_gaps: Vec<_> = gaps.iter()
        .filter(|g| g.file_path == "/src/covered.ts" && g.gap_type == GapType::Line)
        .collect();

    assert!(line_gaps.is_empty(), "Fully covered file should have no line gaps");
}

// =============================================================================
// Code Analyzer Integration Tests
// =============================================================================

#[test]
fn test_code_analyzer_creation() {
    // Verify analyzer can be created
    let _analyzer = CodeAnalyzer::new();
    // If we get here without panic, the analyzer was created successfully
}

#[test]
fn test_code_analyzer_default() {
    // Default should work the same as new()
    let _analyzer = CodeAnalyzer::default();
    // If we get here without panic, the analyzer was created successfully
}

// =============================================================================
// End-to-End Workflow Tests
// =============================================================================

#[test]
fn test_coverage_to_priority_workflow() {
    let analyzer = CoverageAnalyzer::new();

    // Create a realistic coverage report
    let mut files = HashMap::new();

    // auth.ts - critical file with gaps
    let mut auth_lines = HashMap::new();
    for i in 1..=50 {
        auth_lines.insert(i, if i <= 30 { 5 } else { 0 });
    }
    let mut auth_functions = HashMap::new();
    auth_functions.insert("login".to_string(), FunctionCoverage { line: 1, hit_count: 10 });
    auth_functions.insert("logout".to_string(), FunctionCoverage { line: 20, hit_count: 5 });
    auth_functions.insert("validateToken".to_string(), FunctionCoverage { line: 35, hit_count: 0 });

    files.insert("/src/auth.ts".to_string(), FileCoverage {
        lines: auth_lines,
        branches: HashMap::new(),
        functions: auth_functions,
    });

    // utils.ts - helper file, less critical
    let mut utils_lines = HashMap::new();
    for i in 1..=20 {
        utils_lines.insert(i, if i <= 15 { 3 } else { 0 });
    }
    let mut utils_functions = HashMap::new();
    utils_functions.insert("formatDate".to_string(), FunctionCoverage { line: 1, hit_count: 3 });
    utils_functions.insert("parseConfig".to_string(), FunctionCoverage { line: 16, hit_count: 0 });

    files.insert("/src/utils.ts".to_string(), FileCoverage {
        lines: utils_lines,
        branches: HashMap::new(),
        functions: utils_functions,
    });

    let report = CoverageReport { files };

    // Step 1: Find gaps
    let gaps = analyzer.find_gaps(&report);
    assert!(!gaps.is_empty(), "Should find gaps in partial coverage");

    // Step 2: Prioritize
    let prioritized = analyzer.calculate_priority(&gaps);
    assert!(!prioritized.is_empty(), "Should prioritize gaps");

    // Step 3: Verify function gaps are prioritized higher
    let top_gaps: Vec<_> = prioritized.iter().take(3).collect();

    // At least one of the top gaps should be a function gap
    let has_function_gap = top_gaps.iter().any(|g| g.gap.gap_type == GapType::Function);
    assert!(has_function_gap, "Top priorities should include function gaps");

    // Step 4: Estimate coverage with new tests
    let new_tests = vec![
        TestCase {
            name: "test validateToken".to_string(),
            target: "validateToken".to_string(),
            setup: None,
            action: "validateToken('token')".to_string(),
            assertions: vec!["result.valid".to_string()],
            teardown: None,
        },
    ];

    let estimated = analyzer.estimate_coverage(&report, &new_tests);
    assert!(estimated > 0.0, "Should estimate some coverage");
}
