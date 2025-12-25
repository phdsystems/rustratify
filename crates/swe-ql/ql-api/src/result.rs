//! Query result types

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Trait for row types
pub trait Row: Send + Sync {
    /// Get column names
    fn columns() -> &'static [&'static str];

    /// Get value by column name
    fn get(&self, column: &str) -> Option<String>;
}

/// Query execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    /// Column names
    pub columns: Vec<String>,
    /// Row data as string values
    pub rows: Vec<Vec<String>>,
    /// Execution statistics
    pub stats: QueryStats,
}

impl QueryResult {
    pub fn empty() -> Self {
        Self {
            columns: vec![],
            rows: vec![],
            stats: QueryStats::default(),
        }
    }

    pub fn new(columns: Vec<String>, rows: Vec<Vec<String>>) -> Self {
        Self {
            columns,
            rows,
            stats: QueryStats::default(),
        }
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn with_stats(mut self, stats: QueryStats) -> Self {
        self.stats = stats;
        self
    }
}

/// Query execution statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryStats {
    /// Total rows scanned
    pub rows_scanned: usize,
    /// Rows returned
    pub rows_returned: usize,
    /// Execution time
    #[serde(with = "duration_millis")]
    pub execution_time: Duration,
}

mod duration_millis {
    use serde::{Deserialize, Deserializer, Serializer};
    use std::time::Duration;

    pub fn serialize<S>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_u64(duration.as_millis() as u64)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Duration, D::Error>
    where
        D: Deserializer<'de>,
    {
        let millis = u64::deserialize(deserializer)?;
        Ok(Duration::from_millis(millis))
    }
}

/// Write operation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WriteResult {
    /// Number of rows affected
    pub rows_affected: usize,
    /// Generated ID (if applicable)
    pub generated_id: Option<String>,
    /// Message
    pub message: String,
}

impl WriteResult {
    pub fn new(rows_affected: usize, message: impl Into<String>) -> Self {
        Self {
            rows_affected,
            generated_id: None,
            message: message.into(),
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.generated_id = Some(id.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_result_empty() {
        let result = QueryResult::empty();
        assert!(result.is_empty());
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_query_result_new() {
        let result = QueryResult::new(
            vec!["id".to_string(), "name".to_string()],
            vec![vec!["1".to_string(), "foo".to_string()]],
        );
        assert_eq!(result.len(), 1);
        assert_eq!(result.columns.len(), 2);
    }

    #[test]
    fn test_write_result() {
        let result = WriteResult::new(1, "Commit created")
            .with_id("abc123");
        assert_eq!(result.rows_affected, 1);
        assert_eq!(result.generated_id, Some("abc123".to_string()));
    }
}
