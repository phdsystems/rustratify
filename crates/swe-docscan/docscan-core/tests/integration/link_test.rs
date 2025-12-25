//! Integration tests for link validation
//!
//! These tests verify that link extraction and validation work correctly
//! with real markdown files and filesystem structures.

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use tempfile::tempdir;

use docscan_common::{BrokenLinkReason, LinkType};
use docscan_spi::LinkValidator;
use docscan_core::link_validator::MarkdownLinkValidator;

/// Helper to create a test file with content
fn create_test_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    let mut file = File::create(path).unwrap();
    file.write_all(content.as_bytes()).unwrap();
}

// ============================================================================
// extract_links tests
// ============================================================================

#[test]
fn test_extract_internal_file_links() {
    let validator = MarkdownLinkValidator::new();
    let content = r#"
# Documentation

Check out the [API docs](./api.md) for details.
Also see [guide](../guides/setup-guide.md) and [another file](doc/overview.md).
"#;

    let links = validator.extract_links(content);

    // Filter for internal file links
    let internal_links: Vec<_> = links.iter()
        .filter(|l| l.link_type == LinkType::InternalFile)
        .collect();

    assert_eq!(internal_links.len(), 3);
    assert_eq!(internal_links[0].target, "./api.md");
    assert_eq!(internal_links[1].target, "../guides/setup-guide.md");
    assert_eq!(internal_links[2].target, "doc/overview.md");
}

#[test]
fn test_extract_anchor_links() {
    let validator = MarkdownLinkValidator::new();
    let content = r#"
# Table of Contents

- [Introduction](#introduction)
- [Getting Started](#getting-started)
- [Advanced Topics](#advanced-topics)

## Introduction
Some content here.
"#;

    let links = validator.extract_links(content);

    let anchor_links: Vec<_> = links.iter()
        .filter(|l| l.link_type == LinkType::Anchor)
        .collect();

    assert_eq!(anchor_links.len(), 3);
    assert_eq!(anchor_links[0].target, "#introduction");
    assert_eq!(anchor_links[1].target, "#getting-started");
    assert_eq!(anchor_links[2].target, "#advanced-topics");
}

#[test]
fn test_extract_cross_file_anchors() {
    let validator = MarkdownLinkValidator::new();
    let content = r#"
# Main Document

See the [installation section](./setup-guide.md#installation) for details.
Also check [configuration](../config.md#settings) and [API usage](api/reference.md#methods).
"#;

    let links = validator.extract_links(content);

    let cross_file_links: Vec<_> = links.iter()
        .filter(|l| l.link_type == LinkType::CrossFileAnchor)
        .collect();

    assert_eq!(cross_file_links.len(), 3);
    assert_eq!(cross_file_links[0].target, "./setup-guide.md#installation");
    assert_eq!(cross_file_links[1].target, "../config.md#settings");
    assert_eq!(cross_file_links[2].target, "api/reference.md#methods");
}

#[test]
fn test_extract_external_urls() {
    let validator = MarkdownLinkValidator::new();
    let content = r#"
# External Resources

Visit [our website](https://example.com) and check the [documentation](http://docs.example.org/guide).
Also see [GitHub](https://github.com/example/repo) for the source code.
"#;

    let links = validator.extract_links(content);

    let external_links: Vec<_> = links.iter()
        .filter(|l| l.link_type == LinkType::ExternalUrl)
        .collect();

    assert_eq!(external_links.len(), 3);
    assert_eq!(external_links[0].target, "https://example.com");
    assert_eq!(external_links[1].target, "http://docs.example.org/guide");
    assert_eq!(external_links[2].target, "https://github.com/example/repo");
}

#[test]
fn test_extract_multiple_links_on_one_line() {
    let validator = MarkdownLinkValidator::new();
    let content = "See [file1](./a.md), [file2](./b.md), and [file3](./c.md) for more info.";

    let links = validator.extract_links(content);

    assert_eq!(links.len(), 3);
    assert_eq!(links[0].target, "./a.md");
    assert_eq!(links[1].target, "./b.md");
    assert_eq!(links[2].target, "./c.md");
    // All should be on line 1
    assert_eq!(links[0].line_number, 1);
    assert_eq!(links[1].line_number, 1);
    assert_eq!(links[2].line_number, 1);
}

#[test]
fn test_extract_links_across_multiple_lines() {
    let validator = MarkdownLinkValidator::new();
    let content = r#"# Title

Line 1 has a [link to file](./file.md).
Line 2 has an [anchor](#section).
Line 3 has a [URL](https://example.com).
"#;

    let links = validator.extract_links(content);

    assert_eq!(links.len(), 3);
    assert_eq!(links[0].line_number, 3); // First link is on line 3
    assert_eq!(links[1].line_number, 4); // Second link is on line 4
    assert_eq!(links[2].line_number, 5); // Third link is on line 5
}

#[test]
fn test_extract_links_with_text_containing_special_chars() {
    let validator = MarkdownLinkValidator::new();
    let content = r#"
Check [API (v2.0)](./api.md) and [installation: step-by-step](./setup-guide.md).
"#;

    let links = validator.extract_links(content);

    assert_eq!(links.len(), 2);
    assert_eq!(links[0].text, "API (v2.0)");
    assert_eq!(links[1].text, "installation: step-by-step");
}

// ============================================================================
// validate_file_links tests
// ============================================================================

#[test]
fn test_validate_file_links_valid_internal_link() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    // Create main file and a target file
    let main_file = project_path.join("README.md");
    let target_file = project_path.join("api.md");

    create_test_file(&main_file, "# Main\n\nSee [API](./api.md) for details.");
    create_test_file(&target_file, "# API\n\nAPI documentation.");

    let validator = MarkdownLinkValidator::new();
    let content = fs::read_to_string(&main_file).unwrap();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, &content, project_path, &config)
        .expect("Validation should succeed");

    assert_eq!(broken_links.len(), 0, "Valid internal link should not be broken");
}

#[test]
fn test_validate_file_links_invalid_internal_link() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    // Create main file but NOT the target file
    let main_file = project_path.join("README.md");
    create_test_file(&main_file, "# Main\n\nSee [API](./api.md) for details.");

    let validator = MarkdownLinkValidator::new();
    let content = fs::read_to_string(&main_file).unwrap();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, &content, project_path, &config)
        .expect("Validation should succeed");

    assert_eq!(broken_links.len(), 1);
    assert_eq!(broken_links[0].link_type, LinkType::InternalFile);
    assert_eq!(broken_links[0].reason, BrokenLinkReason::FileNotFound);
    assert_eq!(broken_links[0].link_target, "./api.md");
}

#[test]
fn test_validate_file_links_valid_anchor() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    let main_file = project_path.join("README.md");
    let content = r#"# Main Title

## Introduction

See the [introduction](#introduction) section.
"#;
    create_test_file(&main_file, content);

    let validator = MarkdownLinkValidator::new();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, content, project_path, &config)
        .expect("Validation should succeed");

    assert_eq!(broken_links.len(), 0, "Valid anchor should not be broken");
}

#[test]
fn test_validate_file_links_invalid_anchor() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    let main_file = project_path.join("README.md");
    let content = r#"# Main Title

## Introduction

See the [missing section](#nonexistent) for more.
"#;
    create_test_file(&main_file, content);

    let validator = MarkdownLinkValidator::new();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, content, project_path, &config)
        .expect("Validation should succeed");

    assert_eq!(broken_links.len(), 1);
    assert_eq!(broken_links[0].link_type, LinkType::Anchor);
    assert_eq!(broken_links[0].reason, BrokenLinkReason::AnchorNotFound);
    assert_eq!(broken_links[0].link_target, "#nonexistent");
}

#[test]
fn test_validate_file_links_cross_file_anchor_both_valid() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    let main_file = project_path.join("README.md");
    let api_file = project_path.join("api.md");

    create_test_file(&main_file, "# Main\n\nSee [API reference](./api.md#reference) for details.");
    create_test_file(&api_file, "# API\n\n## Reference\n\nAPI docs here.");

    let validator = MarkdownLinkValidator::new();
    let content = fs::read_to_string(&main_file).unwrap();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, &content, project_path, &config)
        .expect("Validation should succeed");

    assert_eq!(broken_links.len(), 0, "Valid cross-file anchor should not be broken");
}

#[test]
fn test_validate_file_links_cross_file_anchor_missing_file() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    let main_file = project_path.join("README.md");
    create_test_file(&main_file, "# Main\n\nSee [API reference](./api.md#reference) for details.");
    // Don't create api.md

    let validator = MarkdownLinkValidator::new();
    let content = fs::read_to_string(&main_file).unwrap();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, &content, project_path, &config)
        .expect("Validation should succeed");

    assert_eq!(broken_links.len(), 1);
    assert_eq!(broken_links[0].link_type, LinkType::CrossFileAnchor);
    assert_eq!(broken_links[0].reason, BrokenLinkReason::FileNotFound);
    assert_eq!(broken_links[0].link_target, "./api.md#reference");
}

#[test]
fn test_validate_file_links_cross_file_anchor_missing_anchor() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    let main_file = project_path.join("README.md");
    let api_file = project_path.join("api.md");

    create_test_file(&main_file, "# Main\n\nSee [API reference](./api.md#nonexistent) for details.");
    create_test_file(&api_file, "# API\n\n## Reference\n\nAPI docs here.");

    let validator = MarkdownLinkValidator::new();
    let content = fs::read_to_string(&main_file).unwrap();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, &content, project_path, &config)
        .expect("Validation should succeed");

    assert_eq!(broken_links.len(), 1);
    assert_eq!(broken_links[0].link_type, LinkType::CrossFileAnchor);
    assert_eq!(broken_links[0].reason, BrokenLinkReason::AnchorNotFound);
    assert_eq!(broken_links[0].link_target, "./api.md#nonexistent");
}

#[test]
fn test_validate_file_links_multiple_broken_links() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    let main_file = project_path.join("README.md");
    let content = r#"# Main

Check [missing file](./missing.md) and [invalid anchor](#nonexistent).
Also see [missing cross-file](./other.md#section).
"#;
    create_test_file(&main_file, content);

    let validator = MarkdownLinkValidator::new();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, content, project_path, &config)
        .expect("Validation should succeed");

    assert_eq!(broken_links.len(), 3);

    // First broken link: missing file
    assert_eq!(broken_links[0].link_type, LinkType::InternalFile);
    assert_eq!(broken_links[0].reason, BrokenLinkReason::FileNotFound);

    // Second broken link: invalid anchor
    assert_eq!(broken_links[1].link_type, LinkType::Anchor);
    assert_eq!(broken_links[1].reason, BrokenLinkReason::AnchorNotFound);

    // Third broken link: missing cross-file
    assert_eq!(broken_links[2].link_type, LinkType::CrossFileAnchor);
    assert_eq!(broken_links[2].reason, BrokenLinkReason::FileNotFound);
}

#[test]
fn test_validate_file_links_nested_directories() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    let doc_dir = project_path.join("doc");
    let guides_dir = doc_dir.join("guides");
    fs::create_dir_all(&guides_dir).unwrap();

    let main_file = doc_dir.join("README.md");
    let guide_file = guides_dir.join("setup-guide.md");

    create_test_file(&main_file, "# Docs\n\nSee [setup guide](./guides/setup-guide.md) for details.");
    create_test_file(&guide_file, "# Setup\n\nSetup instructions.");

    let validator = MarkdownLinkValidator::new();
    let content = fs::read_to_string(&main_file).unwrap();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, &content, project_path, &config)
        .expect("Validation should succeed");

    assert_eq!(broken_links.len(), 0, "Valid nested directory link should not be broken");
}

#[test]
fn test_validate_file_links_relative_parent_directory() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    let doc_dir = project_path.join("doc");
    fs::create_dir_all(&doc_dir).unwrap();

    let root_readme = project_path.join("README.md");
    let doc_overview = doc_dir.join("overview.md");

    create_test_file(&root_readme, "# Project\n\nProject root.");
    create_test_file(&doc_overview, "# Overview\n\nSee [main README](../README.md) for project info.");

    let validator = MarkdownLinkValidator::new();
    let content = fs::read_to_string(&doc_overview).unwrap();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&doc_overview, &content, project_path, &config)
        .expect("Validation should succeed");

    assert_eq!(broken_links.len(), 0, "Valid parent directory link should not be broken");
}

#[test]
fn test_validate_file_links_external_urls_skipped() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    let main_file = project_path.join("README.md");
    let content = r#"# Main

Visit [our website](https://example.com) and [GitHub](https://github.com/example).
"#;
    create_test_file(&main_file, content);

    let validator = MarkdownLinkValidator::new();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, content, project_path, &config)
        .expect("Validation should succeed");

    // External URLs should be skipped (not validated)
    assert_eq!(broken_links.len(), 0, "External URLs should not be validated");
}

#[test]
fn test_validate_file_links_line_numbers_correct() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    let main_file = project_path.join("README.md");
    let content = r#"# Title

Some text on line 3.
A [broken link](./missing.md) on line 4.
More text on line 5.
Another [broken anchor](#nonexistent) on line 6.
"#;
    create_test_file(&main_file, content);

    let validator = MarkdownLinkValidator::new();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, content, project_path, &config)
        .expect("Validation should succeed");

    assert_eq!(broken_links.len(), 2);
    assert_eq!(broken_links[0].line_number, 4);
    assert_eq!(broken_links[1].line_number, 6);
}

#[test]
fn test_validate_file_links_preserves_link_text() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    let main_file = project_path.join("README.md");
    let content = "# Main\n\nSee the [API Documentation](./api.md) for more information.";
    create_test_file(&main_file, content);

    let validator = MarkdownLinkValidator::new();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, content, project_path, &config)
        .expect("Validation should succeed");

    assert_eq!(broken_links.len(), 1);
    assert_eq!(broken_links[0].link_text, "API Documentation");
}

#[test]
fn test_validate_file_links_with_mixed_valid_and_broken() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    let main_file = project_path.join("README.md");
    let valid_file = project_path.join("valid.md");

    let content = r#"# Main

- [Valid link](./valid.md)
- [Broken link](./broken.md)
- [Valid anchor](#main)
- [Broken anchor](#missing)
"#;

    create_test_file(&main_file, content);
    create_test_file(&valid_file, "# Valid\n\nValid file.");

    let validator = MarkdownLinkValidator::new();
    let config = docscan_common::DocumentationConfig::default();

    let broken_links = validator
        .validate_file_links(&main_file, content, project_path, &config)
        .expect("Validation should succeed");

    // Should only report the 2 broken links
    assert_eq!(broken_links.len(), 2);
    assert_eq!(broken_links[0].link_target, "./broken.md");
    assert_eq!(broken_links[1].link_target, "#missing");
}
