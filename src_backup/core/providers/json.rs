//! JSON file processor implementation

use crate::spi::FileProcessor;
use crate::common::ProcessingResult;
use crate::Provider;
use std::any::Any;

/// Processor for JSON files
#[derive(Debug)]
pub struct JsonProcessor {
    name: String,
}

impl JsonProcessor {
    /// Create a new JSON processor
    pub fn new() -> Self {
        Self {
            name: "json-processor".to_string(),
        }
    }
}

impl Default for JsonProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl FileProcessor for JsonProcessor {
    fn process(&self, content: &str) -> Result<ProcessingResult, String> {
        match serde_json::from_str::<serde_json::Value>(content) {
            Ok(json) => {
                let pretty = serde_json::to_string_pretty(&json)
                    .unwrap_or_else(|_| "Failed to format JSON".to_string());
                Ok(ProcessingResult {
                    processor: self.name.clone(),
                    file_type: "JSON".to_string(),
                    status: "success".to_string(),
                    output: pretty,
                    metadata: format!(
                        "Valid JSON with {} root keys",
                        json.as_object().map(|o| o.len()).unwrap_or(0)
                    ),
                })
            }
            Err(e) => Err(format!("Invalid JSON: {}", e)),
        }
    }
}

impl Provider for JsonProcessor {
    fn name(&self) -> &str {
        &self.name
    }

    fn extensions(&self) -> &[&str] {
        &[".json"]
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
