//! Documentation configuration types
//!
//! This module contains configuration types for documentation validation.

use serde::{Deserialize, Serialize};

/// Configuration for documentation validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentationConfig {
    /// Compulsory files for project root
    pub root_compulsory: Vec<String>,
    /// Compulsory files for each module
    pub module_compulsory: Vec<String>,
    /// Whether to require TLDR after title
    pub require_tldr: bool,
    /// Minimum sections to require TOC
    pub require_toc_min_sections: usize,
    /// Directories to scan for modules (e.g., "crates")
    pub module_directories: Vec<String>,
    /// File patterns to identify module roots (e.g., "Cargo.toml")
    pub module_markers: Vec<String>,
    /// SDLC phase folders (e.g., "1-requirements", "2-planning")
    pub sdlc_folders: Vec<String>,
    /// Allowed subfolders within SDLC folders
    pub allowed_subfolders: Vec<String>,
    /// Whether to validate folder structure
    pub validate_folders: bool,
    /// Whether to validate internal file links
    pub validate_links: bool,
    /// Whether to validate anchor links
    pub validate_anchors: bool,
    /// Whether to validate external URLs
    pub validate_external_urls: bool,
}

impl Default for DocumentationConfig {
    fn default() -> Self {
        Self {
            root_compulsory: vec![
                "README.md".to_string(),
                "doc/overview.md".to_string(),
                "doc/1-requirements/brd.md".to_string(),
                "doc/4-development/developer-guide.md".to_string(),
                "doc/6-operation/ops-manual.md".to_string(),
            ],
            module_compulsory: vec![
                "README.md".to_string(),
                "doc/overview.md".to_string(),
                "doc/3-design/architecture.md".to_string(),
                "doc/3-design/dataflow.md".to_string(),
                "doc/3-design/sequence.md".to_string(),
                "doc/3-design/workflow.md".to_string(),
                "doc/3-design/toolchain.md".to_string(),
                "doc/4-development/developer-guide.md".to_string(),
                "doc/4-development/setup-guide.md".to_string(),
                "doc/5-testing/testing-strategy.md".to_string(),
            ],
            require_tldr: true,
            require_toc_min_sections: 3,
            module_directories: vec!["crates".to_string()],
            module_markers: vec!["Cargo.toml".to_string()],
            sdlc_folders: vec![
                "1-requirements".to_string(),
                "2-planning".to_string(),
                "3-design".to_string(),
                "4-development".to_string(),
                "5-testing".to_string(),
                "6-operation".to_string(),
            ],
            allowed_subfolders: vec![
                "adr".to_string(),
                "papers".to_string(),
                "guides".to_string(),
                "uxui".to_string(),
            ],
            validate_folders: true,
            validate_links: true,
            validate_anchors: true,
            validate_external_urls: false,
        }
    }
}

impl DocumentationConfig {
    /// Create a new configuration with custom settings
    pub fn new() -> Self {
        Self::default()
    }

    /// Builder method to set root compulsory files
    pub fn with_root_compulsory(mut self, files: Vec<String>) -> Self {
        self.root_compulsory = files;
        self
    }

    /// Builder method to set module compulsory files
    pub fn with_module_compulsory(mut self, files: Vec<String>) -> Self {
        self.module_compulsory = files;
        self
    }

    /// Builder method to set module directories
    pub fn with_module_directories(mut self, dirs: Vec<String>) -> Self {
        self.module_directories = dirs;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = DocumentationConfig::default();
        assert_eq!(config.root_compulsory.len(), 5);
        assert_eq!(config.module_compulsory.len(), 10);
        assert!(config.require_tldr);
        assert_eq!(config.require_toc_min_sections, 3);
    }

    #[test]
    fn test_builder() {
        let config = DocumentationConfig::new()
            .with_root_compulsory(vec!["README.md".to_string()])
            .with_module_directories(vec!["packages".to_string()]);

        assert_eq!(config.root_compulsory.len(), 1);
        assert_eq!(config.module_directories[0], "packages");
    }
}
