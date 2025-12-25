//! Output formatting for scan results

use crate::types::{OutputFormat, ScanResult};
use colored::Colorize;
use serde::Serialize;
use std::io::{self, Write};

/// Report scan results to stdout
pub fn report(result: &ScanResult, format: OutputFormat) -> io::Result<()> {
    let stdout = io::stdout();
    let mut handle = stdout.lock();

    match format {
        OutputFormat::Terminal => report_terminal(&mut handle, result),
        OutputFormat::Json => report_json(&mut handle, result),
        OutputFormat::Github => report_github(&mut handle, result),
    }
}

/// Terminal output with colors
fn report_terminal<W: Write>(writer: &mut W, result: &ScanResult) -> io::Result<()> {
    if result.violations.is_empty() {
        writeln!(writer, "{}", "No mock violations found.".green())?;
        writeln!(writer)?;
        report_summary(writer, result)?;
        return Ok(());
    }

    for violation in &result.violations {
        writeln!(writer, "{}", "VIOLATION: Mock in integration/contract test".red().bold())?;
        writeln!(
            writer,
            "  {}: {}:{}:{}",
            "File".bright_black(),
            violation.file_path.display(),
            violation.line,
            violation.column
        )?;
        writeln!(
            writer,
            "  {}: {} ({})",
            "Pattern".bright_black(),
            violation.pattern_type.description(),
            violation.test_type
        )?;
        writeln!(writer)?;
        writeln!(
            writer,
            "    {} {} {}",
            format!("{:>4}", violation.line).bright_black(),
            "|".bright_black(),
            violation.code_snippet
        )?;
        writeln!(
            writer,
            "         {}",
            "^".repeat(violation.code_snippet.len().min(40)).red()
        )?;
        writeln!(writer)?;
    }

    report_summary(writer, result)
}

fn report_summary<W: Write>(writer: &mut W, result: &ScanResult) -> io::Result<()> {
    let counts = &result.file_counts;
    writeln!(writer, "{}", "Summary".bold())?;
    writeln!(
        writer,
        "  Test files scanned: {} (unit: {}, integration: {}, e2e: {}, contract: {}, unknown: {})",
        counts.total(),
        counts.unit,
        counts.integration,
        counts.e2e,
        counts.contract,
        counts.unknown
    )?;

    if result.has_violations() {
        writeln!(
            writer,
            "  {}: {}",
            "Violations found".red().bold(),
            result.violation_count()
        )?;
    }

    Ok(())
}

/// JSON output for programmatic consumption
fn report_json<W: Write>(writer: &mut W, result: &ScanResult) -> io::Result<()> {
    #[derive(Serialize)]
    struct JsonReport<'a> {
        root: String,
        violations: Vec<JsonViolation<'a>>,
        file_counts: JsonFileCounts,
        summary: JsonSummary,
    }

    #[derive(Serialize)]
    struct JsonViolation<'a> {
        file: String,
        line: usize,
        column: usize,
        test_type: &'a str,
        pattern: &'a str,
        message: &'a str,
        snippet: &'a str,
    }

    #[derive(Serialize)]
    struct JsonFileCounts {
        unit: usize,
        integration: usize,
        e2e: usize,
        contract: usize,
        unknown: usize,
        total: usize,
    }

    #[derive(Serialize)]
    struct JsonSummary {
        files_scanned: usize,
        violations_found: usize,
        has_violations: bool,
    }

    let report = JsonReport {
        root: result.root.display().to_string(),
        violations: result
            .violations
            .iter()
            .map(|v| JsonViolation {
                file: v.file_path.display().to_string(),
                line: v.line,
                column: v.column,
                test_type: v.test_type.name(),
                pattern: v.pattern_type.name(),
                message: &v.message,
                snippet: &v.code_snippet,
            })
            .collect(),
        file_counts: JsonFileCounts {
            unit: result.file_counts.unit,
            integration: result.file_counts.integration,
            e2e: result.file_counts.e2e,
            contract: result.file_counts.contract,
            unknown: result.file_counts.unknown,
            total: result.file_counts.total(),
        },
        summary: JsonSummary {
            files_scanned: result.file_counts.total(),
            violations_found: result.violation_count(),
            has_violations: result.has_violations(),
        },
    };

    serde_json::to_writer_pretty(&mut *writer, &report)?;
    writeln!(writer)?;
    Ok(())
}

/// GitHub Actions annotation format
fn report_github<W: Write>(writer: &mut W, result: &ScanResult) -> io::Result<()> {
    for violation in &result.violations {
        writeln!(writer, "{}", violation.to_github_annotation())?;
    }

    // Summary as notice
    if result.has_violations() {
        writeln!(
            writer,
            "::error::swe-testspy found {} mock violation(s) in integration/contract tests",
            result.violation_count()
        )?;
    } else {
        writeln!(
            writer,
            "::notice::swe-testspy scanned {} test files, no violations found",
            result.file_counts.total()
        )?;
    }

    Ok(())
}

/// Report a list of test files
pub fn report_file_list(
    files: &[(std::path::PathBuf, crate::types::TestType)],
    filter: Option<crate::types::TestType>,
) -> io::Result<()> {
    let stdout = io::stdout();
    let mut handle = stdout.lock();

    let filtered: Vec<_> = if let Some(test_type) = filter {
        files.iter().filter(|(_, t)| *t == test_type).collect()
    } else {
        files.iter().collect()
    };

    for (path, test_type) in filtered {
        let type_str = match test_type {
            crate::types::TestType::Unit => "unit".green(),
            crate::types::TestType::Integration => "integration".yellow(),
            crate::types::TestType::E2e => "e2e".blue(),
            crate::types::TestType::Contract => "contract".magenta(),
            crate::types::TestType::Unknown => "unknown".bright_black(),
        };
        writeln!(handle, "[{}] {}", type_str, path.display())?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{FileCounts, MockPatternType, MockViolation, TestType};
    use std::path::PathBuf;

    fn create_test_result() -> ScanResult {
        let mut result = ScanResult::new(PathBuf::from("/test"));
        result.violations.push(MockViolation::new(
            PathBuf::from("tests/api_integration.rs"),
            TestType::Integration,
            7,
            1,
            MockPatternType::Import,
            "use mockall::{mock, predicate::*};".to_string(),
        ));
        result.file_counts = FileCounts {
            unit: 5,
            integration: 3,
            e2e: 1,
            contract: 0,
            unknown: 2,
        };
        result
    }

    #[test]
    fn test_json_output() {
        let result = create_test_result();
        let mut output = Vec::new();
        report_json(&mut output, &result).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("\"violations\""));
        assert!(output_str.contains("api_integration.rs"));
        assert!(output_str.contains("\"line\": 7"));
    }

    #[test]
    fn test_github_output() {
        let result = create_test_result();
        let mut output = Vec::new();
        report_github(&mut output, &result).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("::error file="));
        assert!(output_str.contains("line=7"));
    }

    #[test]
    fn test_terminal_no_violations() {
        let result = ScanResult::new(PathBuf::from("/test"));
        let mut output = Vec::new();
        report_terminal(&mut output, &result).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("No mock violations found"));
    }
}
