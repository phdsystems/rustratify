use serde::{Deserialize, Serialize};

// ============================================================================
// Value Types
// ============================================================================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Value {
    String(StringValue),
    Regex(RegexValue),
    Glob(GlobValue),
    Range(RangeValue),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StringValue {
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegexValue {
    pub pattern: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GlobValue {
    pub pattern: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RangeValue {
    pub start: Option<String>,
    pub end: Option<String>,
}

impl StringValue {
    pub fn new(value: String) -> Self {
        Self { value }
    }
}

impl RegexValue {
    pub fn new(pattern: String) -> Self {
        Self { pattern }
    }
}

impl GlobValue {
    pub fn new(pattern: String) -> Self {
        Self { pattern }
    }
}

impl RangeValue {
    pub fn new(start: Option<String>, end: Option<String>) -> Self {
        Self { start, end }
    }

    /// Check if this is an open-ended range (no start)
    pub fn is_open_start(&self) -> bool {
        self.start.is_none()
    }

    /// Check if this is an open-ended range (no end)
    pub fn is_open_end(&self) -> bool {
        self.end.is_none()
    }
}

// ============================================================================
// Query Result Types
// ============================================================================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueryResult {
    pub matches: Vec<FileMatch>,
    pub total_count: usize,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileMatch {
    pub path: String,
    pub line_matches: Vec<LineMatch>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineMatch {
    pub line_number: usize,
    pub content: String,
    pub highlights: Vec<Highlight>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Highlight {
    pub start: usize,
    pub end: usize,
}

impl QueryResult {
    pub fn new(matches: Vec<FileMatch>, total_count: usize, truncated: bool) -> Self {
        Self {
            matches,
            total_count,
            truncated,
        }
    }

    pub fn empty() -> Self {
        Self {
            matches: Vec::new(),
            total_count: 0,
            truncated: false,
        }
    }
}

impl FileMatch {
    pub fn new(path: String, line_matches: Vec<LineMatch>) -> Self {
        Self { path, line_matches }
    }
}

impl LineMatch {
    pub fn new(line_number: usize, content: String, highlights: Vec<Highlight>) -> Self {
        Self {
            line_number,
            content,
            highlights,
        }
    }
}

impl Highlight {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Returns the length of the highlight
    pub fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Returns true if the highlight is empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Value type tests
    #[test]
    fn test_string_value_new() {
        let val = StringValue::new("hello".to_string());
        assert_eq!(val.value, "hello");
    }

    #[test]
    fn test_regex_value_new() {
        let val = RegexValue::new(r"\d+".to_string());
        assert_eq!(val.pattern, r"\d+");
    }

    #[test]
    fn test_glob_value_new() {
        let val = GlobValue::new("**/*.rs".to_string());
        assert_eq!(val.pattern, "**/*.rs");
    }

    #[test]
    fn test_range_value_new() {
        let val = RangeValue::new(Some("10".to_string()), Some("100".to_string()));
        assert_eq!(val.start, Some("10".to_string()));
        assert_eq!(val.end, Some("100".to_string()));
    }

    #[test]
    fn test_range_value_open_start() {
        let val = RangeValue::new(None, Some("100".to_string()));
        assert!(val.is_open_start());
        assert!(!val.is_open_end());
    }

    #[test]
    fn test_range_value_open_end() {
        let val = RangeValue::new(Some("10".to_string()), None);
        assert!(!val.is_open_start());
        assert!(val.is_open_end());
    }

    #[test]
    fn test_value_variants() {
        let string_val = Value::String(StringValue::new("test".to_string()));
        assert!(matches!(string_val, Value::String(_)));

        let regex_val = Value::Regex(RegexValue::new(r"^\d+$".to_string()));
        assert!(matches!(regex_val, Value::Regex(_)));

        let glob_val = Value::Glob(GlobValue::new("*.txt".to_string()));
        assert!(matches!(glob_val, Value::Glob(_)));

        let range_val = Value::Range(RangeValue::new(Some("1".to_string()), Some("10".to_string())));
        assert!(matches!(range_val, Value::Range(_)));
    }

    // Query result tests
    #[test]
    fn test_highlight_new() {
        let h = Highlight::new(5, 10);
        assert_eq!(h.start, 5);
        assert_eq!(h.end, 10);
    }

    #[test]
    fn test_highlight_len() {
        let h = Highlight::new(0, 5);
        assert_eq!(h.len(), 5);
    }

    #[test]
    fn test_highlight_is_empty() {
        let empty = Highlight::new(5, 5);
        assert!(empty.is_empty());

        let non_empty = Highlight::new(0, 1);
        assert!(!non_empty.is_empty());
    }

    #[test]
    fn test_line_match_new() {
        let highlights = vec![Highlight::new(0, 5), Highlight::new(10, 15)];
        let line = LineMatch::new(42, "Hello world test".to_string(), highlights);

        assert_eq!(line.line_number, 42);
        assert_eq!(line.content, "Hello world test");
        assert_eq!(line.highlights.len(), 2);
    }

    #[test]
    fn test_file_match_new() {
        let line1 = LineMatch::new(1, "first line".to_string(), vec![]);
        let line2 = LineMatch::new(5, "fifth line".to_string(), vec![Highlight::new(0, 5)]);

        let file = FileMatch::new("/path/to/file.rs".to_string(), vec![line1, line2]);

        assert_eq!(file.path, "/path/to/file.rs");
        assert_eq!(file.line_matches.len(), 2);
    }

    #[test]
    fn test_query_result_new() {
        let file1 = FileMatch::new("file1.rs".to_string(), vec![]);
        let file2 = FileMatch::new("file2.rs".to_string(), vec![]);

        let result = QueryResult::new(vec![file1, file2], 10, true);

        assert_eq!(result.matches.len(), 2);
        assert_eq!(result.total_count, 10);
        assert!(result.truncated);
    }

    #[test]
    fn test_query_result_empty() {
        let result = QueryResult::empty();

        assert!(result.matches.is_empty());
        assert_eq!(result.total_count, 0);
        assert!(!result.truncated);
    }
}
