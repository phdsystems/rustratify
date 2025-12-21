//! CSV file processor implementation

use super::FileProcessor;
use crate::common::ProcessingResult;
use rustratify::Provider;
use std::any::Any;

/// Processor for CSV files
#[derive(Debug)]
pub struct CsvProcessor {
    name: String,
}

impl CsvProcessor {
    /// Create a new CSV processor
    pub fn new() -> Self {
        Self {
            name: "csv-processor".to_string(),
        }
    }
}

impl Default for CsvProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl FileProcessor for CsvProcessor {
    fn process(&self, content: &str) -> Result<ProcessingResult, String> {
        let mut reader = csv::Reader::from_reader(content.as_bytes());
        let mut records = Vec::new();
        let headers = reader
            .headers()
            .map(|h| h.iter().map(|s| s.to_string()).collect::<Vec<_>>())
            .unwrap_or_default();

        for result in reader.records() {
            match result {
                Ok(record) => {
                    let row: Vec<String> = record.iter().map(|s| s.to_string()).collect();
                    records.push(row);
                }
                Err(e) => return Err(format!("CSV error: {}", e)),
            }
        }

        // Manually construct JSON output
        let json_output = format!(
            "{{\n  \"headers\": {:?},\n  \"records\": [\n{}\n  ]\n}}",
            headers,
            records
                .iter()
                .map(|row| format!("    {:?}", row))
                .collect::<Vec<_>>()
                .join(",\n")
        );

        Ok(ProcessingResult {
            processor: self.name.clone(),
            file_type: "CSV".to_string(),
            status: "success".to_string(),
            output: json_output,
            metadata: format!("{} rows, {} columns", records.len(), headers.len()),
        })
    }
}

impl Provider for CsvProcessor {
    fn name(&self) -> &str {
        &self.name
    }

    fn extensions(&self) -> &[&str] {
        &[".csv"]
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
