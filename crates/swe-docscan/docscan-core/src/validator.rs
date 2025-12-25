//! Content validation implementation

use docscan_spi::ContentValidator;

/// Default content validator for markdown files
#[derive(Debug, Default)]
pub struct MarkdownValidator;

impl MarkdownValidator {
    pub fn new() -> Self {
        Self
    }
}

impl ContentValidator for MarkdownValidator {
    fn validate_content(&self, content: &str) -> (bool, bool, usize) {
        let has_tldr = self.has_tldr(content);
        let section_count = self.count_sections(content);
        let has_toc = self.has_toc(content);
        (has_tldr, has_toc, section_count)
    }

    fn has_tldr(&self, content: &str) -> bool {
        let lines: Vec<&str> = content.lines().collect();
        let mut found_title = false;

        // Check first 30 lines for TLDR after title
        for line in lines.iter().take(30) {
            // Check if this is the title (H1)
            if line.starts_with("# ") && !line.starts_with("## ") {
                found_title = true;
                continue;
            }

            // If we found the title, look for TLDR
            if found_title {
                let lower = line.to_lowercase();
                if lower.contains("tldr")
                    || lower.contains("tl;dr")
                    || lower.contains("**tldr")
                    || lower.contains("> **tldr")
                    || lower.contains("> tldr")
                {
                    return true;
                }
            }
        }

        false
    }

    fn has_toc(&self, content: &str) -> bool {
        let lower = content.to_lowercase();

        // Check for explicit TOC section
        if lower.contains("## table of contents")
            || lower.contains("## contents")
            || lower.contains("## toc")
        {
            return true;
        }

        // Check for markdown link list that looks like TOC
        // Must have at least 3 items like "- [Section](#section)"
        let toc_pattern_count = content
            .lines()
            .filter(|line| {
                let trimmed = line.trim();
                (trimmed.starts_with("- [") || trimmed.starts_with("* ["))
                    && trimmed.contains("](#")
            })
            .count();

        toc_pattern_count >= 3
    }

    fn count_sections(&self, content: &str) -> usize {
        content
            .lines()
            .filter(|line| line.starts_with("## ") && !line.starts_with("### "))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_tldr_blockquote() {
        let validator = MarkdownValidator::new();
        let content = r#"# Title

> **TLDR:** This is a summary.

## Section 1
"#;
        assert!(validator.has_tldr(content));
    }

    #[test]
    fn test_has_tldr_lowercase() {
        let validator = MarkdownValidator::new();
        let content = r#"# Title

> tldr: This is a summary.

## Section 1
"#;
        assert!(validator.has_tldr(content));
    }

    #[test]
    fn test_no_tldr() {
        let validator = MarkdownValidator::new();
        let content = r#"# Title

## Section 1

Some content.
"#;
        assert!(!validator.has_tldr(content));
    }

    #[test]
    fn test_has_toc_explicit() {
        let validator = MarkdownValidator::new();
        let content = r#"# Title

## Table of Contents
- [Section 1](#section-1)
- [Section 2](#section-2)

## Section 1
"#;
        assert!(validator.has_toc(content));
    }

    #[test]
    fn test_has_toc_links() {
        let validator = MarkdownValidator::new();
        let content = r#"# Title

- [Section 1](#section-1)
- [Section 2](#section-2)
- [Section 3](#section-3)

## Section 1
"#;
        assert!(validator.has_toc(content));
    }

    #[test]
    fn test_no_toc() {
        let validator = MarkdownValidator::new();
        let content = r#"# Title

## Section 1

Some content.
"#;
        assert!(!validator.has_toc(content));
    }

    #[test]
    fn test_count_sections() {
        let validator = MarkdownValidator::new();
        let content = r#"# Title

## Section 1
### Subsection

## Section 2

## Section 3
"#;
        assert_eq!(validator.count_sections(content), 3);
    }
}
