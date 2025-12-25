use serde::{Deserialize, Serialize};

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

    #[test]
    fn test_query_result_clone() {
        let file = FileMatch::new("test.rs".to_string(), vec![]);
        let result = QueryResult::new(vec![file], 1, false);
        let cloned = result.clone();

        assert_eq!(result, cloned);
    }

    #[test]
    fn test_highlight_serialization() {
        let h = Highlight::new(10, 20);
        let json = serde_json::to_string(&h).unwrap();
        let deserialized: Highlight = serde_json::from_str(&json).unwrap();
        assert_eq!(h, deserialized);
    }

    #[test]
    fn test_line_match_serialization() {
        let line = LineMatch::new(
            100,
            "test content".to_string(),
            vec![Highlight::new(0, 4)],
        );
        let json = serde_json::to_string(&line).unwrap();
        let deserialized: LineMatch = serde_json::from_str(&json).unwrap();
        assert_eq!(line, deserialized);
    }

    #[test]
    fn test_file_match_serialization() {
        let file = FileMatch::new(
            "/src/main.rs".to_string(),
            vec![LineMatch::new(1, "fn main()".to_string(), vec![])],
        );
        let json = serde_json::to_string(&file).unwrap();
        let deserialized: FileMatch = serde_json::from_str(&json).unwrap();
        assert_eq!(file, deserialized);
    }

    #[test]
    fn test_query_result_serialization() {
        let result = QueryResult::new(
            vec![FileMatch::new("test.rs".to_string(), vec![])],
            5,
            false,
        );
        let json = serde_json::to_string(&result).unwrap();
        let deserialized: QueryResult = serde_json::from_str(&json).unwrap();
        assert_eq!(result, deserialized);
    }

    #[test]
    fn test_complex_query_result() {
        let highlights = vec![
            Highlight::new(0, 5),
            Highlight::new(10, 15),
        ];
        let line_match = LineMatch::new(42, "Hello world test".to_string(), highlights);
        let file_match = FileMatch::new("src/lib.rs".to_string(), vec![line_match]);
        let result = QueryResult::new(vec![file_match], 100, true);

        assert_eq!(result.matches.len(), 1);
        assert_eq!(result.matches[0].line_matches.len(), 1);
        assert_eq!(result.matches[0].line_matches[0].highlights.len(), 2);
    }
}
