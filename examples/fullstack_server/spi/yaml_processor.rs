//! YAML file processor implementation

use super::FileProcessor;
use crate::common::ProcessingResult;
use rustratify::Provider;
use std::any::Any;

/// Processor for YAML files
#[derive(Debug)]
pub struct YamlProcessor {
    name: String,
}

impl YamlProcessor {
    /// Create a new YAML processor
    pub fn new() -> Self {
        Self {
            name: "yaml-processor".to_string(),
        }
    }
}

impl Default for YamlProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl FileProcessor for YamlProcessor {
    fn process(&self, content: &str) -> Result<ProcessingResult, String> {
        match serde_yaml::from_str::<serde_yaml::Value>(content) {
            Ok(yaml) => {
                let json = serde_json::to_string_pretty(&yaml)
                    .unwrap_or_else(|_| "Failed to convert to JSON".to_string());
                Ok(ProcessingResult {
                    processor: self.name.clone(),
                    file_type: "YAML".to_string(),
                    status: "success".to_string(),
                    output: json,
                    metadata: "Valid YAML (converted to JSON)".to_string(),
                })
            }
            Err(e) => Err(format!("Invalid YAML: {}", e)),
        }
    }
}

impl Provider for YamlProcessor {
    fn name(&self) -> &str {
        &self.name
    }

    fn extensions(&self) -> &[&str] {
        &[".yaml", ".yml"]
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
