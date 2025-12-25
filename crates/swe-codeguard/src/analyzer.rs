//! Import reference analysis.
//!
//! This module provides functionality to scan a project and find all files
//! that import/reference a specific target file.

use crate::patterns::{get_patterns, Language};
use crate::{CodeGuardError, Result};
use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Type of reference found
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceType {
    /// ES6 import statement
    Import,
    /// ES6 export/re-export
    Export,
    /// CommonJS require()
    Require,
    /// Dynamic import()
    DynamicImport,
    /// Rust use statement
    RustUse,
    /// Rust mod declaration
    RustMod,
    /// Python import
    PythonImport,
    /// Go import
    GoImport,
    /// Java import
    JavaImport,
    /// Associated test file
    TestFile,
}

/// A reference to a file found in source code
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileReference {
    /// The file containing the reference
    pub source_file: String,
    /// Line number (1-indexed)
    pub line: usize,
    /// The import statement text
    pub import_statement: String,
    /// Type of reference
    pub reference_type: ReferenceType,
    /// The imported path as written in source
    pub imported_path: String,
}

/// Result of analyzing references to a file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactAnalysis {
    /// Files that import/reference the target
    pub importing_files: Vec<FileReference>,
    /// Associated test files
    pub test_files: Vec<String>,
    /// Total number of affected files
    pub total_affected: usize,
}

/// Analyze all references to a target file within a project
pub fn analyze_references(root: &str, target_path: &str) -> Result<ImpactAnalysis> {
    let root_path = Path::new(root);
    let target = Path::new(target_path);

    if !root_path.exists() {
        return Err(CodeGuardError::FileNotFound(root.to_string()));
    }

    // Get target file info
    let target_name = target
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| CodeGuardError::InvalidPath(target_path.to_string()))?;

    let target_language = Language::from_path(target);

    // Make target path relative to root for comparison
    let target_relative = if target.is_absolute() {
        target
            .strip_prefix(root_path)
            .unwrap_or(target)
            .to_string_lossy()
            .to_string()
    } else {
        target_path.to_string()
    };

    let mut importing_files = Vec::new();
    let mut test_files = Vec::new();

    // Walk through all files in the project
    let walker = WalkBuilder::new(root_path)
        .hidden(false)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .build();

    for entry in walker.filter_map(|e| e.ok()) {
        let path = entry.path();

        // Skip directories and the target file itself
        if path.is_dir() {
            continue;
        }

        let file_path_str = path.to_string_lossy().to_string();

        // Skip if this is the target file
        if path.ends_with(&target_relative) || path == target {
            continue;
        }

        // Check if this is a test file for our target
        if let Some(lang) = target_language {
            let test_patterns = lang.test_patterns(target_name);
            let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");

            for pattern in &test_patterns {
                if file_name == pattern || file_path_str.contains(pattern) {
                    test_files.push(file_path_str.clone());
                    break;
                }
            }
        }

        // Detect language of this file
        if let Some(file_lang) = Language::from_path(path) {
            if let Some(patterns) = get_patterns(file_lang) {
                // Read file content
                if let Ok(content) = fs::read_to_string(path) {
                    let source_dir = path.parent().unwrap_or(Path::new(""));

                    for (line_num, line) in content.lines().enumerate() {
                        for pattern in &patterns.patterns {
                            if let Some(captures) = pattern.regex.captures(line) {
                                if let Some(import_match) = captures.get(pattern.path_group) {
                                    let imported_path = import_match.as_str();

                                    // Check if this import references our target
                                    if import_matches_target(
                                        imported_path,
                                        &target_relative,
                                        target_name,
                                        source_dir,
                                        root_path,
                                    ) {
                                        let ref_type = determine_reference_type(
                                            pattern.description,
                                            file_lang,
                                        );

                                        importing_files.push(FileReference {
                                            source_file: file_path_str.clone(),
                                            line: line_num + 1,
                                            import_statement: line.trim().to_string(),
                                            reference_type: ref_type,
                                            imported_path: imported_path.to_string(),
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Remove duplicates from test_files
    test_files.sort();
    test_files.dedup();

    let total_affected = importing_files.len() + test_files.len();

    Ok(ImpactAnalysis {
        importing_files,
        test_files,
        total_affected,
    })
}

/// Check if an import path matches the target file
fn import_matches_target(
    import_path: &str,
    target_relative: &str,
    target_name: &str,
    source_dir: &Path,
    root_path: &Path,
) -> bool {
    // Remove extension from import path for comparison
    let import_stem = Path::new(import_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(import_path);

    // Direct name match (common for Rust modules)
    if import_path == target_name || import_stem == target_name {
        return true;
    }

    // Handle relative paths (./foo, ../foo)
    if import_path.starts_with("./") || import_path.starts_with("../") {
        // Resolve the import relative to source directory
        let resolved = source_dir.join(import_path);

        // Normalize the path
        if let Ok(normalized) = normalize_path(&resolved) {
            let target_full = root_path.join(target_relative);
            if let Ok(target_normalized) = normalize_path(&target_full) {
                // Compare without extensions
                let normalized_stem = normalized.with_extension("");
                let target_stem = target_normalized.with_extension("");

                if normalized_stem == target_stem {
                    return true;
                }
            }
        }

        // Fallback: check if import ends with target name
        if import_path.ends_with(target_name) {
            return true;
        }
    }

    // Check if import path contains the relative target path (without extension)
    let target_stem = Path::new(target_relative)
        .with_extension("")
        .to_string_lossy()
        .to_string();

    import_path.ends_with(&target_stem) || import_path.ends_with(target_name)
}

/// Normalize a path without requiring it to exist
fn normalize_path(path: &Path) -> Result<PathBuf> {
    let mut normalized = PathBuf::new();

    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            std::path::Component::CurDir => {}
            _ => {
                normalized.push(component);
            }
        }
    }

    Ok(normalized)
}

/// Determine the reference type from pattern description and language
fn determine_reference_type(description: &str, language: Language) -> ReferenceType {
    match language {
        Language::TypeScript | Language::JavaScript => match description {
            "ES6 import" | "Side-effect import" => ReferenceType::Import,
            "Re-export" => ReferenceType::Export,
            "CommonJS require" => ReferenceType::Require,
            "Dynamic import" => ReferenceType::DynamicImport,
            _ => ReferenceType::Import,
        },
        Language::Rust => match description {
            "Rust mod declaration" => ReferenceType::RustMod,
            _ => ReferenceType::RustUse,
        },
        Language::Python => ReferenceType::PythonImport,
        Language::Go => ReferenceType::GoImport,
        Language::Java => ReferenceType::JavaImport,
    }
}

/// Find test files associated with a source file
pub fn find_test_files(root: &str, source_path: &str) -> Result<Vec<String>> {
    let root_path = Path::new(root);
    let source = Path::new(source_path);

    let source_name = source
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| CodeGuardError::InvalidPath(source_path.to_string()))?;

    let language = Language::from_path(source)
        .ok_or_else(|| CodeGuardError::InvalidPath("Unsupported file type".to_string()))?;

    let test_patterns = language.test_patterns(source_name);
    let source_dir = source.parent().unwrap_or(Path::new(""));

    let mut test_files = Vec::new();

    for pattern in test_patterns {
        // Check in same directory
        let same_dir = root_path.join(source_dir).join(&pattern);
        if same_dir.exists() {
            test_files.push(same_dir.to_string_lossy().to_string());
        }

        // Check in tests directory at root
        let tests_dir = root_path.join("tests").join(&pattern);
        if tests_dir.exists() {
            test_files.push(tests_dir.to_string_lossy().to_string());
        }
    }

    Ok(test_files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_analyze_typescript_imports() {
        let dir = tempdir().unwrap();
        let root = dir.path();

        // Create target file
        let target = root.join("Button.tsx");
        File::create(&target)
            .unwrap()
            .write_all(b"export const Button = () => <button />")
            .unwrap();

        // Create file that imports the target
        let app = root.join("App.tsx");
        File::create(&app)
            .unwrap()
            .write_all(b"import { Button } from './Button';\n\nexport const App = () => <Button />;")
            .unwrap();

        // Create another importing file
        let page = root.join("Page.tsx");
        File::create(&page)
            .unwrap()
            .write_all(b"import { Button } from './Button';\n\nconst Page = () => <Button />;")
            .unwrap();

        // Create a test file
        let test = root.join("Button.test.tsx");
        File::create(&test)
            .unwrap()
            .write_all(b"import { Button } from './Button';\ntest('renders', () => {});")
            .unwrap();

        let analysis =
            analyze_references(root.to_str().unwrap(), target.to_str().unwrap()).unwrap();

        // Should find 3 imports (App, Page, test file)
        assert_eq!(analysis.importing_files.len(), 3);

        // Should identify test file
        assert!(analysis.test_files.len() >= 1);

        // Check reference types
        assert!(analysis
            .importing_files
            .iter()
            .all(|r| r.reference_type == ReferenceType::Import));
    }

    #[test]
    fn test_analyze_rust_imports() {
        let dir = tempdir().unwrap();
        let root = dir.path();

        // Create src directory
        fs::create_dir(root.join("src")).unwrap();

        // Create target file
        let target = root.join("src/parser.rs");
        File::create(&target)
            .unwrap()
            .write_all(b"pub fn parse() {}")
            .unwrap();

        // Create file that uses the target
        let main = root.join("src/main.rs");
        File::create(&main)
            .unwrap()
            .write_all(b"mod parser;\n\nfn main() { parser::parse(); }")
            .unwrap();

        let analysis =
            analyze_references(root.to_str().unwrap(), target.to_str().unwrap()).unwrap();

        // Should find the mod declaration
        assert!(analysis.importing_files.len() >= 1);
        assert!(analysis
            .importing_files
            .iter()
            .any(|r| r.reference_type == ReferenceType::RustMod));
    }

    #[test]
    fn test_no_references() {
        let dir = tempdir().unwrap();
        let root = dir.path();

        // Create standalone file
        let target = root.join("standalone.tsx");
        File::create(&target)
            .unwrap()
            .write_all(b"export const Foo = 42;")
            .unwrap();

        // Create another file that doesn't import it
        let other = root.join("other.tsx");
        File::create(&other)
            .unwrap()
            .write_all(b"export const Bar = 43;")
            .unwrap();

        let analysis =
            analyze_references(root.to_str().unwrap(), target.to_str().unwrap()).unwrap();

        assert_eq!(analysis.importing_files.len(), 0);
        assert_eq!(analysis.test_files.len(), 0);
        assert_eq!(analysis.total_affected, 0);
    }

    #[test]
    fn test_import_matches_target() {
        let source_dir = Path::new("/project/src/components");
        let root = Path::new("/project");

        // Relative path match
        assert!(import_matches_target(
            "./Button",
            "src/components/Button.tsx",
            "Button",
            source_dir,
            root
        ));

        // Parent directory relative path
        assert!(import_matches_target(
            "../utils/helpers",
            "src/utils/helpers.ts",
            "helpers",
            source_dir,
            root
        ));

        // No match
        assert!(!import_matches_target(
            "./Header",
            "src/components/Button.tsx",
            "Button",
            source_dir,
            root
        ));
    }
}
