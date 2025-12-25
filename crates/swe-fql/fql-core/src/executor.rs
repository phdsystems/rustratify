//! Query executor - coordinates file searching based on AST
//!
//! This module implements the actual file searching logic for FQL queries.
//! It walks the filesystem, evaluates the AST against each file, and returns
//! matching results with line-level details.

use fql_common::{
    AstNode, BinaryOp, BinaryOperator, FieldExpr, FieldOperator, FileMatch, FqlError, Highlight,
    LineMatch, QueryResult, TextSearch, UnaryOp, UnaryOperator,
};
use globset::Glob;
use grep_regex::RegexMatcher;
use grep_searcher::sinks::UTF8;
use grep_searcher::Searcher;
use ignore::WalkBuilder;
use regex::Regex;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Configuration for query execution
#[derive(Debug, Clone)]
pub struct ExecutorConfig {
    /// Root directory to search in
    pub root_path: PathBuf,
    /// Maximum number of results to return
    pub max_results: Option<usize>,
    /// Whether to include hidden files
    pub include_hidden: bool,
    /// Maximum file size to search (in bytes)
    pub max_file_size: Option<u64>,
}

impl Default for ExecutorConfig {
    fn default() -> Self {
        Self {
            root_path: PathBuf::from("."),
            max_results: Some(1000),
            include_hidden: false,
            max_file_size: Some(10 * 1024 * 1024), // 10MB
        }
    }
}

impl ExecutorConfig {
    pub fn new(root_path: impl Into<PathBuf>) -> Self {
        Self {
            root_path: root_path.into(),
            ..Default::default()
        }
    }

    pub fn with_max_results(mut self, max: usize) -> Self {
        self.max_results = Some(max);
        self
    }

    pub fn with_include_hidden(mut self, include: bool) -> Self {
        self.include_hidden = include;
        self
    }
}

/// Result of evaluating a file against the AST
#[derive(Debug, Clone)]
struct FileEvalResult {
    /// Whether the file matches the query
    matches: bool,
    /// Line matches found in content searches
    line_matches: Vec<LineMatch>,
}

impl FileEvalResult {
    fn matched() -> Self {
        Self {
            matches: true,
            line_matches: Vec::new(),
        }
    }

    fn not_matched() -> Self {
        Self {
            matches: false,
            line_matches: Vec::new(),
        }
    }

    fn with_lines(line_matches: Vec<LineMatch>) -> Self {
        Self {
            matches: !line_matches.is_empty(),
            line_matches,
        }
    }
}

/// Executor that searches files based on FQL queries
pub struct Executor {
    config: ExecutorConfig,
}

impl Executor {
    /// Create a new executor with default configuration
    pub fn new() -> Self {
        Self {
            config: ExecutorConfig::default(),
        }
    }

    /// Create an executor with a specific root path
    pub fn with_root(root_path: impl Into<std::path::PathBuf>) -> Self {
        Self {
            config: ExecutorConfig::new(root_path),
        }
    }

    /// Create an executor with custom configuration
    pub fn with_config(config: ExecutorConfig) -> Self {
        Self { config }
    }

    /// Execute an AST query and return results
    pub fn execute(&self, ast: &AstNode) -> Result<QueryResult, FqlError> {
        let mut matches: Vec<FileMatch> = Vec::new();
        let mut total_count = 0;
        let truncated;

        // Build the file walker
        let walker = WalkBuilder::new(&self.config.root_path)
            .hidden(!self.config.include_hidden)
            .git_ignore(true)
            .git_global(true)
            .git_exclude(true)
            .build();

        // Walk files and evaluate each one
        for entry in walker.flatten() {
            let path = entry.path();

            // Skip directories
            if path.is_dir() {
                continue;
            }

            // Check file size limit
            if let Some(max_size) = self.config.max_file_size {
                if let Ok(metadata) = path.metadata() {
                    if metadata.len() > max_size {
                        continue;
                    }
                }
            }

            // Evaluate the file against the AST
            let result = self.evaluate_file(path, ast)?;

            if result.matches {
                total_count += 1;

                // Check result limit
                if let Some(max) = self.config.max_results {
                    if matches.len() >= max {
                        continue; // Keep counting but don't add more
                    }
                }

                let relative_path = path
                    .strip_prefix(&self.config.root_path)
                    .unwrap_or(path)
                    .to_string_lossy()
                    .to_string();

                matches.push(FileMatch::new(relative_path, result.line_matches));
            }
        }

        truncated = self
            .config
            .max_results
            .map(|max| total_count > max)
            .unwrap_or(false);

        Ok(QueryResult::new(matches, total_count, truncated))
    }

    /// Evaluate a single file against the AST
    fn evaluate_file(&self, path: &Path, ast: &AstNode) -> Result<FileEvalResult, FqlError> {
        match ast {
            AstNode::FieldExpr(field) => self.evaluate_field_expr(path, field),
            AstNode::TextSearch(search) => self.evaluate_text_search(path, search),
            AstNode::BinaryOp(op) => self.evaluate_binary_op(path, op),
            AstNode::UnaryOp(op) => self.evaluate_unary_op(path, op),
        }
    }

    /// Evaluate a field expression
    fn evaluate_field_expr(
        &self,
        path: &Path,
        field: &FieldExpr,
    ) -> Result<FileEvalResult, FqlError> {
        match field.field.to_lowercase().as_str() {
            "path" => self.match_path(path, &field.value, &field.operator),
            "name" => self.match_name(path, &field.value, &field.operator),
            "ext" | "extension" => self.match_extension(path, &field.value, &field.operator),
            "content" => self.search_content(path, &field.value, &field.operator),
            "size" => self.match_size(path, &field.value, &field.operator),
            _ => Err(FqlError::InvalidField(field.field.clone())),
        }
    }

    /// Match file path against a pattern
    fn match_path(
        &self,
        path: &Path,
        pattern: &str,
        operator: &FieldOperator,
    ) -> Result<FileEvalResult, FqlError> {
        let relative_path = path
            .strip_prefix(&self.config.root_path)
            .unwrap_or(path)
            .to_string_lossy();

        let matches = match operator {
            FieldOperator::Equals => relative_path == pattern,
            FieldOperator::Contains => relative_path.contains(pattern),
            FieldOperator::Matches => {
                let glob = Glob::new(pattern)
                    .map_err(|e| FqlError::InvalidPattern(format!("Invalid glob: {}", e)))?;
                let matcher = glob.compile_matcher();
                matcher.is_match(relative_path.as_ref())
            }
        };

        Ok(if matches {
            FileEvalResult::matched()
        } else {
            FileEvalResult::not_matched()
        })
    }

    /// Match file name against a pattern
    fn match_name(
        &self,
        path: &Path,
        pattern: &str,
        operator: &FieldOperator,
    ) -> Result<FileEvalResult, FqlError> {
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default();

        let matches = match operator {
            FieldOperator::Equals => file_name == pattern,
            FieldOperator::Contains => file_name.contains(pattern),
            FieldOperator::Matches => {
                let glob = Glob::new(pattern)
                    .map_err(|e| FqlError::InvalidPattern(format!("Invalid glob: {}", e)))?;
                let matcher = glob.compile_matcher();
                matcher.is_match(file_name.as_ref())
            }
        };

        Ok(if matches {
            FileEvalResult::matched()
        } else {
            FileEvalResult::not_matched()
        })
    }

    /// Match file extension
    fn match_extension(
        &self,
        path: &Path,
        pattern: &str,
        operator: &FieldOperator,
    ) -> Result<FileEvalResult, FqlError> {
        let extension = path
            .extension()
            .map(|e| e.to_string_lossy())
            .unwrap_or_default();

        // Remove leading dot if present in pattern
        let pattern = pattern.trim_start_matches('.');

        let matches = match operator {
            FieldOperator::Equals => extension.eq_ignore_ascii_case(pattern),
            FieldOperator::Contains => extension
                .to_lowercase()
                .contains(&pattern.to_lowercase()),
            FieldOperator::Matches => {
                let glob = Glob::new(pattern)
                    .map_err(|e| FqlError::InvalidPattern(format!("Invalid glob: {}", e)))?;
                let matcher = glob.compile_matcher();
                matcher.is_match(extension.as_ref())
            }
        };

        Ok(if matches {
            FileEvalResult::matched()
        } else {
            FileEvalResult::not_matched()
        })
    }

    /// Match file size
    fn match_size(
        &self,
        path: &Path,
        value: &str,
        operator: &FieldOperator,
    ) -> Result<FileEvalResult, FqlError> {
        let target_size: u64 = value
            .parse()
            .map_err(|_| FqlError::InvalidPattern(format!("Invalid size: {}", value)))?;

        let actual_size = path
            .metadata()
            .map(|m| m.len())
            .unwrap_or(0);

        let matches = match operator {
            FieldOperator::Equals => actual_size == target_size,
            FieldOperator::Contains => actual_size >= target_size, // >= for "contains"
            FieldOperator::Matches => actual_size >= target_size,   // >= for "matches"
        };

        Ok(if matches {
            FileEvalResult::matched()
        } else {
            FileEvalResult::not_matched()
        })
    }

    /// Search file content
    fn search_content(
        &self,
        path: &Path,
        pattern: &str,
        _operator: &FieldOperator,
    ) -> Result<FileEvalResult, FqlError> {
        // Try to read the file
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => return Ok(FileEvalResult::not_matched()), // Skip binary/unreadable files
        };

        // Build regex matcher
        let matcher = RegexMatcher::new(pattern)
            .map_err(|e| FqlError::InvalidPattern(format!("Invalid regex: {}", e)))?;

        let mut line_matches = Vec::new();
        let mut searcher = Searcher::new();

        let _ = searcher.search_slice(
            &matcher,
            content.as_bytes(),
            UTF8(|line_number, line| {
                // Find all matches in this line
                let mut highlights = Vec::new();
                let mut last_end = 0;

                // Use regex to find all matches
                if let Ok(regex) = Regex::new(pattern) {
                    for m in regex.find_iter(line) {
                        if m.start() >= last_end {
                            highlights.push(Highlight::new(m.start(), m.end()));
                            last_end = m.end();
                        }
                    }
                }

                line_matches.push(LineMatch::new(
                    line_number as usize,
                    line.trim_end().to_string(),
                    highlights,
                ));

                Ok(true)
            }),
        );

        Ok(FileEvalResult::with_lines(line_matches))
    }

    /// Evaluate a text search (content search without field)
    fn evaluate_text_search(
        &self,
        path: &Path,
        search: &TextSearch,
    ) -> Result<FileEvalResult, FqlError> {
        let pattern = if search.is_phrase {
            regex::escape(&search.query)
        } else {
            search.query.clone()
        };

        self.search_content(path, &pattern, &FieldOperator::Contains)
    }

    /// Evaluate a binary operation (AND, OR)
    fn evaluate_binary_op(
        &self,
        path: &Path,
        op: &BinaryOp,
    ) -> Result<FileEvalResult, FqlError> {
        let left_result = self.evaluate_file(path, &op.left)?;
        let right_result = self.evaluate_file(path, &op.right)?;

        match op.operator {
            BinaryOperator::And => {
                if left_result.matches && right_result.matches {
                    // Merge line matches from both sides
                    let mut all_lines = left_result.line_matches;
                    all_lines.extend(right_result.line_matches);
                    // Deduplicate by line number
                    let mut seen: HashSet<usize> = HashSet::new();
                    all_lines.retain(|lm| seen.insert(lm.line_number));
                    all_lines.sort_by_key(|lm| lm.line_number);
                    Ok(FileEvalResult {
                        matches: true,
                        line_matches: all_lines,
                    })
                } else {
                    Ok(FileEvalResult::not_matched())
                }
            }
            BinaryOperator::Or => {
                if left_result.matches || right_result.matches {
                    // Merge line matches from both sides
                    let mut all_lines = left_result.line_matches;
                    all_lines.extend(right_result.line_matches);
                    // Deduplicate by line number
                    let mut seen: HashSet<usize> = HashSet::new();
                    all_lines.retain(|lm| seen.insert(lm.line_number));
                    all_lines.sort_by_key(|lm| lm.line_number);
                    Ok(FileEvalResult {
                        matches: true,
                        line_matches: all_lines,
                    })
                } else {
                    Ok(FileEvalResult::not_matched())
                }
            }
        }
    }

    /// Evaluate a unary operation (NOT)
    fn evaluate_unary_op(
        &self,
        path: &Path,
        op: &UnaryOp,
    ) -> Result<FileEvalResult, FqlError> {
        let inner_result = self.evaluate_file(path, &op.operand)?;

        match op.operator {
            UnaryOperator::Not => Ok(if inner_result.matches {
                FileEvalResult::not_matched()
            } else {
                FileEvalResult::matched()
            }),
        }
    }

    /// Generate an explanation of how a query would be executed
    pub fn explain(&self, ast: &AstNode) -> String {
        format!("Query execution plan:\n{}", self.explain_node(ast, 0))
    }

    /// Recursively explain an AST node
    fn explain_node(&self, node: &AstNode, indent: usize) -> String {
        let prefix = "  ".repeat(indent);
        match node {
            AstNode::FieldExpr(field) => {
                format!(
                    "{}Field filter: {} {:?} {}",
                    prefix, field.field, field.operator, field.value
                )
            }
            AstNode::BinaryOp(op) => {
                format!(
                    "{}{:?} operation:\n{}\n{}",
                    prefix,
                    op.operator,
                    self.explain_node(&op.left, indent + 1),
                    self.explain_node(&op.right, indent + 1)
                )
            }
            AstNode::UnaryOp(op) => {
                format!(
                    "{}{:?} operation:\n{}",
                    prefix,
                    op.operator,
                    self.explain_node(&op.operand, indent + 1)
                )
            }
            AstNode::TextSearch(search) => {
                format!(
                    "{}Text search: {} (phrase: {})",
                    prefix, search.query, search.is_phrase
                )
            }
        }
    }
}

impl Default for Executor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::TempDir;

    /// Create a test directory with sample files
    fn create_test_dir() -> TempDir {
        let dir = TempDir::new().unwrap();

        // Create directory structure
        fs::create_dir_all(dir.path().join("src")).unwrap();
        fs::create_dir_all(dir.path().join("tests")).unwrap();
        fs::create_dir_all(dir.path().join("docs")).unwrap();

        // Create Rust files
        let mut file = File::create(dir.path().join("src/main.rs")).unwrap();
        writeln!(file, "fn main() {{").unwrap();
        writeln!(file, "    println!(\"Hello, world!\");").unwrap();
        writeln!(file, "    // TODO: Add more features").unwrap();
        writeln!(file, "}}").unwrap();

        let mut file = File::create(dir.path().join("src/lib.rs")).unwrap();
        writeln!(file, "pub mod utils;").unwrap();
        writeln!(file, "").unwrap();
        writeln!(file, "pub fn add(a: i32, b: i32) -> i32 {{").unwrap();
        writeln!(file, "    a + b").unwrap();
        writeln!(file, "}}").unwrap();

        let mut file = File::create(dir.path().join("src/utils.rs")).unwrap();
        writeln!(file, "pub fn helper() {{").unwrap();
        writeln!(file, "    // FIXME: This needs work").unwrap();
        writeln!(file, "}}").unwrap();

        // Create TypeScript files
        let mut file = File::create(dir.path().join("src/index.ts")).unwrap();
        writeln!(file, "export function greet(name: string): string {{").unwrap();
        writeln!(file, "    return `Hello, ${{name}}!`;").unwrap();
        writeln!(file, "}}").unwrap();

        // Create test files - various naming conventions
        let mut file = File::create(dir.path().join("tests/main_test.rs")).unwrap();
        writeln!(file, "#[test]").unwrap();
        writeln!(file, "fn test_main() {{").unwrap();
        writeln!(file, "    assert!(true);").unwrap();
        writeln!(file, "}}").unwrap();

        let mut file = File::create(dir.path().join("tests/utils_test.rs")).unwrap();
        writeln!(file, "#[test]").unwrap();
        writeln!(file, "fn test_utils() {{ assert!(true); }}").unwrap();

        // E2E test files
        let mut file = File::create(dir.path().join("tests/login_e2e.rs")).unwrap();
        writeln!(file, "#[test]").unwrap();
        writeln!(file, "fn test_login_flow() {{ assert!(true); }}").unwrap();

        let mut file = File::create(dir.path().join("tests/checkout_e2e.ts")).unwrap();
        writeln!(file, "describe('checkout', () => {{").unwrap();
        writeln!(file, "  it('completes checkout', () => {{}});").unwrap();
        writeln!(file, "}});").unwrap();

        // Integration test files
        let mut file = File::create(dir.path().join("tests/api_integration.rs")).unwrap();
        writeln!(file, "#[test]").unwrap();
        writeln!(file, "fn test_api_integration() {{ assert!(true); }}").unwrap();

        let mut file = File::create(dir.path().join("tests/db_integration.ts")).unwrap();
        writeln!(file, "describe('database', () => {{").unwrap();
        writeln!(file, "  it('connects to db', () => {{}});").unwrap();
        writeln!(file, "}});").unwrap();

        // Create doc files
        let mut file = File::create(dir.path().join("docs/README.md")).unwrap();
        writeln!(file, "# Project Documentation").unwrap();
        writeln!(file, "").unwrap();
        writeln!(file, "This is a test project.").unwrap();

        // Create JSON file
        let mut file = File::create(dir.path().join("package.json")).unwrap();
        writeln!(file, "{{").unwrap();
        writeln!(file, "  \"name\": \"test-project\",").unwrap();
        writeln!(file, "  \"version\": \"1.0.0\"").unwrap();
        writeln!(file, "}}").unwrap();

        dir
    }

    // ==================== Basic Executor Tests ====================

    #[test]
    fn test_executor_new() {
        let executor = Executor::new();
        assert!(executor.config.max_results.is_some());
    }

    #[test]
    fn test_executor_default() {
        let executor = Executor::default();
        assert!(executor.config.max_results.is_some());
    }

    #[test]
    fn test_executor_with_config() {
        let config = ExecutorConfig::new("/tmp").with_max_results(50);
        let executor = Executor::with_config(config);
        assert_eq!(executor.config.max_results, Some(50));
    }

    // ==================== Path Matching Tests ====================

    #[test]
    fn test_path_glob_match() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Matches,
            "*.rs".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert!(result.matches.len() >= 3); // main.rs, lib.rs, utils.rs, main_test.rs
    }

    #[test]
    fn test_path_nested_glob() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Matches,
            "src/*.rs".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 3); // main.rs, lib.rs, utils.rs in src/
    }

    #[test]
    fn test_path_double_star_glob() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Matches,
            "**/*.rs".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert!(result.matches.len() >= 4); // All .rs files
    }

    #[test]
    fn test_path_contains() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Contains,
            "src".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert!(result.matches.len() >= 4); // All files in src/
    }

    #[test]
    fn test_path_equals() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Equals,
            "package.json".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 1);
        assert!(result.matches[0].path.contains("package.json"));
    }

    // ==================== Extension Matching Tests ====================

    #[test]
    fn test_extension_equals() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "ext".to_string(),
            FieldOperator::Equals,
            "ts".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 3); // index.ts, checkout_e2e.ts, db_integration.ts
    }

    #[test]
    fn test_extension_with_dot() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "ext".to_string(),
            FieldOperator::Equals,
            ".md".to_string(), // With leading dot
        ));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 1); // README.md
    }

    #[test]
    fn test_extension_case_insensitive() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "ext".to_string(),
            FieldOperator::Equals,
            "RS".to_string(), // Uppercase
        ));

        let result = executor.execute(&ast).unwrap();
        assert!(result.matches.len() >= 4); // All .rs files
    }

    // ==================== Name Matching Tests ====================

    #[test]
    fn test_name_equals() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "name".to_string(),
            FieldOperator::Equals,
            "main.rs".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 1);
    }

    #[test]
    fn test_name_contains() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "name".to_string(),
            FieldOperator::Contains,
            "main".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert!(result.matches.len() >= 2); // main.rs, main_test.rs
    }

    #[test]
    fn test_name_glob() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "name".to_string(),
            FieldOperator::Matches,
            "*_test.rs".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 2); // main_test.rs, utils_test.rs
    }

    #[test]
    fn test_name_glob_e2e() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "name".to_string(),
            FieldOperator::Matches,
            "*_e2e.*".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 2); // login_e2e.rs, checkout_e2e.ts
    }

    #[test]
    fn test_name_glob_integration() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "name".to_string(),
            FieldOperator::Matches,
            "*_integration.*".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 2); // api_integration.rs, db_integration.ts
    }

    #[test]
    fn test_name_glob_all_test_patterns() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        // Find all test files: *_test.*, *_e2e.*, *_integration.*
        let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::Or,
            AstNode::BinaryOp(Box::new(BinaryOp::new(
                BinaryOperator::Or,
                AstNode::FieldExpr(FieldExpr::new(
                    "name".to_string(),
                    FieldOperator::Matches,
                    "*_test.*".to_string(),
                )),
                AstNode::FieldExpr(FieldExpr::new(
                    "name".to_string(),
                    FieldOperator::Matches,
                    "*_e2e.*".to_string(),
                )),
            ))),
            AstNode::FieldExpr(FieldExpr::new(
                "name".to_string(),
                FieldOperator::Matches,
                "*_integration.*".to_string(),
            )),
        )));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 6); // 2 _test + 2 _e2e + 2 _integration
    }

    // ==================== Content Search Tests ====================

    #[test]
    fn test_content_simple() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "content".to_string(),
            FieldOperator::Contains,
            "TODO".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 1); // main.rs has TODO
        assert!(!result.matches[0].line_matches.is_empty());
    }

    #[test]
    fn test_content_regex() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "content".to_string(),
            FieldOperator::Matches,
            "TODO|FIXME".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert!(result.matches.len() >= 2); // main.rs has TODO, utils.rs has FIXME
    }

    #[test]
    fn test_content_with_highlights() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "content".to_string(),
            FieldOperator::Contains,
            "println".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert!(!result.matches.is_empty());

        // Check that highlights are present
        let file_match = &result.matches[0];
        assert!(!file_match.line_matches.is_empty());
        let line_match = &file_match.line_matches[0];
        assert!(!line_match.highlights.is_empty());
    }

    #[test]
    fn test_content_function_pattern() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "content".to_string(),
            FieldOperator::Matches,
            r"fn \w+".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert!(result.matches.len() >= 3); // Multiple files have fn definitions
    }

    // ==================== Text Search Tests ====================

    #[test]
    fn test_text_search() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::TextSearch(TextSearch::new("Hello".to_string(), false));

        let result = executor.execute(&ast).unwrap();
        assert!(!result.matches.is_empty());
    }

    #[test]
    fn test_text_search_phrase() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::TextSearch(TextSearch::new("Hello, world!".to_string(), true));

        let result = executor.execute(&ast).unwrap();
        assert!(!result.matches.is_empty());
    }

    // ==================== Boolean Operator Tests ====================

    #[test]
    fn test_and_operator() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        // path:*.rs AND content:fn
        let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::And,
            AstNode::FieldExpr(FieldExpr::new(
                "path".to_string(),
                FieldOperator::Matches,
                "*.rs".to_string(),
            )),
            AstNode::FieldExpr(FieldExpr::new(
                "content".to_string(),
                FieldOperator::Contains,
                "fn".to_string(),
            )),
        )));

        let result = executor.execute(&ast).unwrap();
        assert!(result.matches.len() >= 2); // .rs files with fn
    }

    #[test]
    fn test_or_operator() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        // ext:ts OR ext:md
        let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::Or,
            AstNode::FieldExpr(FieldExpr::new(
                "ext".to_string(),
                FieldOperator::Equals,
                "ts".to_string(),
            )),
            AstNode::FieldExpr(FieldExpr::new(
                "ext".to_string(),
                FieldOperator::Equals,
                "md".to_string(),
            )),
        )));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 4); // index.ts, checkout_e2e.ts, db_integration.ts, README.md
    }

    #[test]
    fn test_not_operator() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        // path:*.rs AND NOT content:TODO
        let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::And,
            AstNode::FieldExpr(FieldExpr::new(
                "path".to_string(),
                FieldOperator::Matches,
                "*.rs".to_string(),
            )),
            AstNode::UnaryOp(Box::new(UnaryOp::new(
                UnaryOperator::Not,
                AstNode::FieldExpr(FieldExpr::new(
                    "content".to_string(),
                    FieldOperator::Contains,
                    "TODO".to_string(),
                )),
            ))),
        )));

        let result = executor.execute(&ast).unwrap();
        // Should match .rs files without TODO (lib.rs, utils.rs, main_test.rs)
        assert!(result.matches.len() >= 3);
    }

    #[test]
    fn test_complex_nested_query() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        // (ext:rs OR ext:ts) AND content:fn
        let ext_or = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::Or,
            AstNode::FieldExpr(FieldExpr::new(
                "ext".to_string(),
                FieldOperator::Equals,
                "rs".to_string(),
            )),
            AstNode::FieldExpr(FieldExpr::new(
                "ext".to_string(),
                FieldOperator::Equals,
                "ts".to_string(),
            )),
        )));

        let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::And,
            ext_or,
            AstNode::FieldExpr(FieldExpr::new(
                "content".to_string(),
                FieldOperator::Contains,
                "fn".to_string(),
            )),
        )));

        let result = executor.execute(&ast).unwrap();
        assert!(!result.matches.is_empty());
    }

    // ==================== Size Matching Tests ====================

    #[test]
    fn test_size_equals() {
        let dir = create_test_dir();

        // Create a file with known size
        let test_file = dir.path().join("sized.txt");
        let content = "12345"; // 5 bytes
        fs::write(&test_file, content).unwrap();

        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "size".to_string(),
            FieldOperator::Equals,
            "5".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert!(result.matches.iter().any(|m| m.path.contains("sized.txt")));
    }

    // ==================== Error Handling Tests ====================

    #[test]
    fn test_invalid_field_error() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "invalid_field".to_string(),
            FieldOperator::Equals,
            "value".to_string(),
        ));

        let result = executor.execute(&ast);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), FqlError::InvalidField(_)));
    }

    #[test]
    fn test_invalid_glob_error() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Matches,
            "[invalid".to_string(), // Invalid glob
        ));

        let result = executor.execute(&ast);
        assert!(result.is_err());
    }

    // ==================== Result Limiting Tests ====================

    #[test]
    fn test_max_results_truncation() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path()).with_max_results(2);
        let executor = Executor::with_config(config);

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Matches,
            "*".to_string(),
        ));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 2);
        assert!(result.truncated);
        assert!(result.total_count > 2);
    }

    // ==================== Explain Tests ====================

    #[test]
    fn test_explain_field_expr() {
        let executor = Executor::new();

        let ast = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Matches,
            "*.rs".to_string(),
        ));

        let explanation = executor.explain(&ast);
        assert!(explanation.contains("Field filter"));
        assert!(explanation.contains("path"));
        assert!(explanation.contains("Matches"));
    }

    #[test]
    fn test_explain_binary_op() {
        let executor = Executor::new();

        let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::And,
            AstNode::FieldExpr(FieldExpr::new(
                "path".to_string(),
                FieldOperator::Matches,
                "*.rs".to_string(),
            )),
            AstNode::FieldExpr(FieldExpr::new(
                "content".to_string(),
                FieldOperator::Contains,
                "TODO".to_string(),
            )),
        )));

        let explanation = executor.explain(&ast);
        assert!(explanation.contains("And operation"));
        assert!(explanation.contains("path"));
        assert!(explanation.contains("content"));
    }

    #[test]
    fn test_explain_unary_op() {
        let executor = Executor::new();

        let ast = AstNode::UnaryOp(Box::new(UnaryOp::new(
            UnaryOperator::Not,
            AstNode::FieldExpr(FieldExpr::new(
                "ext".to_string(),
                FieldOperator::Equals,
                "txt".to_string(),
            )),
        )));

        let explanation = executor.explain(&ast);
        assert!(explanation.contains("Not operation"));
        assert!(explanation.contains("ext"));
    }

    // ==================== Integration Tests ====================

    #[test]
    fn test_integration_find_rust_files_with_tests() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        // Find all Rust test files
        let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::And,
            AstNode::FieldExpr(FieldExpr::new(
                "ext".to_string(),
                FieldOperator::Equals,
                "rs".to_string(),
            )),
            AstNode::FieldExpr(FieldExpr::new(
                "content".to_string(),
                FieldOperator::Contains,
                "#\\[test\\]".to_string(),
            )),
        )));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 4); // main_test.rs, utils_test.rs, login_e2e.rs, api_integration.rs
    }

    #[test]
    fn test_integration_find_documentation() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        // Find markdown files in docs/
        let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::And,
            AstNode::FieldExpr(FieldExpr::new(
                "path".to_string(),
                FieldOperator::Contains,
                "docs".to_string(),
            )),
            AstNode::FieldExpr(FieldExpr::new(
                "ext".to_string(),
                FieldOperator::Equals,
                "md".to_string(),
            )),
        )));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 1); // docs/README.md
    }

    #[test]
    fn test_integration_exclude_tests() {
        let dir = create_test_dir();
        let config = ExecutorConfig::new(dir.path());
        let executor = Executor::with_config(config);

        // Find Rust files NOT in tests/
        let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::And,
            AstNode::FieldExpr(FieldExpr::new(
                "ext".to_string(),
                FieldOperator::Equals,
                "rs".to_string(),
            )),
            AstNode::UnaryOp(Box::new(UnaryOp::new(
                UnaryOperator::Not,
                AstNode::FieldExpr(FieldExpr::new(
                    "path".to_string(),
                    FieldOperator::Contains,
                    "tests".to_string(),
                )),
            ))),
        )));

        let result = executor.execute(&ast).unwrap();
        assert_eq!(result.matches.len(), 3); // src/*.rs only
    }
}
