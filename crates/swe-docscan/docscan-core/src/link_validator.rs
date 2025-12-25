//! Markdown link validation implementation

use std::path::Path;
use regex::Regex;
use docscan_common::{BrokenLink, BrokenLinkReason, DocumentationConfig, LinkType};
use docscan_spi::{ExtractedLink, LinkValidator, ScanResult};

/// Implementation of LinkValidator for markdown files
pub struct MarkdownLinkValidator {
    /// Regex pattern for extracting markdown links: [text](target)
    link_pattern: Regex,
    /// Regex pattern for extracting markdown headings
    heading_pattern: Regex,
}

impl MarkdownLinkValidator {
    /// Create a new MarkdownLinkValidator
    pub fn new() -> Self {
        Self {
            link_pattern: Regex::new(r"\[([^\]]+)\]\(([^)]+)\)").expect("Invalid regex pattern"),
            heading_pattern: Regex::new(r"^#{1,6}\s+(.+)$").expect("Invalid heading regex"),
        }
    }

    /// Classify a link by its target
    fn classify_link(target: &str) -> LinkType {
        if target.starts_with("http://") || target.starts_with("https://") {
            LinkType::ExternalUrl
        } else if target.starts_with('#') {
            LinkType::Anchor
        } else if target.contains('#') {
            LinkType::CrossFileAnchor
        } else {
            LinkType::InternalFile
        }
    }

    /// Normalize a heading to anchor format
    /// "## My Section Name" → "my-section-name"
    fn normalize_heading_to_anchor(heading: &str) -> String {
        heading
            .trim()
            .to_lowercase()
            .replace(' ', "-")
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
            .collect()
    }

    /// Extract all headings from markdown content as normalized anchors
    fn extract_anchors(&self, content: &str) -> Vec<String> {
        let mut anchors = Vec::new();

        for line in content.lines() {
            if let Some(captures) = self.heading_pattern.captures(line) {
                if let Some(heading_text) = captures.get(1) {
                    let anchor = Self::normalize_heading_to_anchor(heading_text.as_str());
                    anchors.push(anchor);
                }
            }
        }

        anchors
    }

    /// Resolve a relative path from a source file
    fn resolve_path(source_file: &Path, target: &str) -> std::path::PathBuf {
        let source_dir = source_file.parent().unwrap_or_else(|| Path::new("."));
        source_dir.join(target)
    }

    /// Validate an internal file link
    fn validate_internal_file(
        &self,
        source_file: &Path,
        target: &str,
        _project_root: &Path,
    ) -> Option<BrokenLinkReason> {
        let resolved_path = Self::resolve_path(source_file, target);

        if !resolved_path.exists() {
            Some(BrokenLinkReason::FileNotFound)
        } else {
            None
        }
    }

    /// Validate an anchor link (within the same file)
    fn validate_anchor(
        &self,
        content: &str,
        anchor: &str,
    ) -> Option<BrokenLinkReason> {
        let anchors = self.extract_anchors(content);
        let normalized_anchor = anchor.trim_start_matches('#');

        if !anchors.contains(&normalized_anchor.to_string()) {
            Some(BrokenLinkReason::AnchorNotFound)
        } else {
            None
        }
    }

    /// Validate a cross-file anchor link
    fn validate_cross_file_anchor(
        &self,
        source_file: &Path,
        target: &str,
        _project_root: &Path,
    ) -> Option<BrokenLinkReason> {
        // Split target into file path and anchor
        let parts: Vec<&str> = target.splitn(2, '#').collect();
        if parts.len() != 2 {
            return Some(BrokenLinkReason::InvalidPath);
        }

        let file_path = parts[0];
        let anchor = parts[1];

        // First, check if the file exists
        let resolved_path = Self::resolve_path(source_file, file_path);
        if !resolved_path.exists() {
            return Some(BrokenLinkReason::FileNotFound);
        }

        // Read the target file and check for the anchor
        if let Ok(target_content) = std::fs::read_to_string(&resolved_path) {
            let anchors = self.extract_anchors(&target_content);
            if !anchors.contains(&anchor.to_string()) {
                return Some(BrokenLinkReason::AnchorNotFound);
            }
        } else {
            return Some(BrokenLinkReason::FileNotFound);
        }

        None
    }
}

impl Default for MarkdownLinkValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl LinkValidator for MarkdownLinkValidator {
    fn extract_links(&self, content: &str) -> Vec<ExtractedLink> {
        let mut links = Vec::new();

        for (line_number, line) in content.lines().enumerate() {
            for capture in self.link_pattern.captures_iter(line) {
                if let (Some(text), Some(target)) = (capture.get(1), capture.get(2)) {
                    let text = text.as_str().to_string();
                    let target = target.as_str().to_string();
                    let link_type = Self::classify_link(&target);

                    links.push(ExtractedLink {
                        text,
                        target,
                        line_number: line_number + 1, // 1-indexed
                        link_type,
                    });
                }
            }
        }

        links
    }

    fn validate_file_links(
        &self,
        file_path: &Path,
        content: &str,
        project_root: &Path,
        config: &DocumentationConfig,
    ) -> ScanResult<Vec<BrokenLink>> {
        let links = self.extract_links(content);
        let mut broken_links = Vec::new();

        for link in links {
            // Skip external URLs unless configured to validate them
            if link.link_type == LinkType::ExternalUrl {
                if !config.validate_external_urls {
                    continue;
                }
                // For now, we skip external URL validation even if enabled
                // (would require HTTP requests)
                continue;
            }

            let reason = match link.link_type {
                LinkType::InternalFile => {
                    self.validate_internal_file(file_path, &link.target, project_root)
                }
                LinkType::Anchor => {
                    self.validate_anchor(content, &link.target)
                }
                LinkType::CrossFileAnchor => {
                    self.validate_cross_file_anchor(file_path, &link.target, project_root)
                }
                LinkType::ExternalUrl => {
                    // Already handled above
                    continue;
                }
            };

            if let Some(reason) = reason {
                broken_links.push(BrokenLink {
                    source_file: file_path.to_string_lossy().to_string(),
                    line_number: link.line_number,
                    link_text: link.text,
                    link_target: link.target,
                    link_type: link.link_type,
                    reason,
                });
            }
        }

        Ok(broken_links)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_link() {
        assert_eq!(
            MarkdownLinkValidator::classify_link("https://example.com"),
            LinkType::ExternalUrl
        );
        assert_eq!(
            MarkdownLinkValidator::classify_link("http://example.com"),
            LinkType::ExternalUrl
        );
        assert_eq!(
            MarkdownLinkValidator::classify_link("#introduction"),
            LinkType::Anchor
        );
        assert_eq!(
            MarkdownLinkValidator::classify_link("./doc.md#section"),
            LinkType::CrossFileAnchor
        );
        assert_eq!(
            MarkdownLinkValidator::classify_link("./doc.md"),
            LinkType::InternalFile
        );
    }

    #[test]
    fn test_normalize_heading_to_anchor() {
        assert_eq!(
            MarkdownLinkValidator::normalize_heading_to_anchor("My Section Name"),
            "my-section-name"
        );
        assert_eq!(
            MarkdownLinkValidator::normalize_heading_to_anchor("API Reference (v2.0)"),
            "api-reference-v20"
        );
        assert_eq!(
            MarkdownLinkValidator::normalize_heading_to_anchor("Getting Started!"),
            "getting-started"
        );
    }

    #[test]
    fn test_extract_links() {
        let validator = MarkdownLinkValidator::new();
        let content = r#"
# Test Document

This is a [link to a file](./doc.md) and an [external link](https://example.com).
Here's an [anchor link](#section) and a [cross-file anchor](./other.md#heading).
"#;

        let links = validator.extract_links(content);
        assert_eq!(links.len(), 4);

        assert_eq!(links[0].text, "link to a file");
        assert_eq!(links[0].target, "./doc.md");
        assert_eq!(links[0].link_type, LinkType::InternalFile);

        assert_eq!(links[1].text, "external link");
        assert_eq!(links[1].target, "https://example.com");
        assert_eq!(links[1].link_type, LinkType::ExternalUrl);

        assert_eq!(links[2].text, "anchor link");
        assert_eq!(links[2].target, "#section");
        assert_eq!(links[2].link_type, LinkType::Anchor);

        assert_eq!(links[3].text, "cross-file anchor");
        assert_eq!(links[3].target, "./other.md#heading");
        assert_eq!(links[3].link_type, LinkType::CrossFileAnchor);
    }

    #[test]
    fn test_extract_anchors() {
        let validator = MarkdownLinkValidator::new();
        let content = r#"
# Main Title
## Section One
### Subsection
## Another Section
"#;

        let anchors = validator.extract_anchors(content);
        assert_eq!(anchors.len(), 4);
        assert!(anchors.contains(&"main-title".to_string()));
        assert!(anchors.contains(&"section-one".to_string()));
        assert!(anchors.contains(&"subsection".to_string()));
        assert!(anchors.contains(&"another-section".to_string()));
    }

    #[test]
    fn test_validate_anchor() {
        let validator = MarkdownLinkValidator::new();
        let content = r#"
# Introduction
## Getting Started
## Advanced Topics
"#;

        // Valid anchors
        assert!(validator.validate_anchor(content, "#introduction").is_none());
        assert!(validator.validate_anchor(content, "#getting-started").is_none());
        assert!(validator.validate_anchor(content, "#advanced-topics").is_none());

        // Invalid anchor
        assert_eq!(
            validator.validate_anchor(content, "#nonexistent"),
            Some(BrokenLinkReason::AnchorNotFound)
        );
    }
}
