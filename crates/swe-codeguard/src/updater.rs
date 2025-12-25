//! Import path updater.
//!
//! This module provides functionality to update import paths in source files
//! after a file has been renamed or moved.

use crate::patterns::{get_patterns, Language};
use crate::{CodeGuardError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Result of updating imports
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateResult {
    /// Number of files successfully updated
    pub files_updated: usize,
    /// Files that failed to update with error messages
    pub errors: Vec<UpdateError>,
}

/// Error updating a specific file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateError {
    /// Path of the file that failed
    pub file: String,
    /// Error message
    pub error: String,
}

/// Update import paths in affected files after a rename/move operation.
///
/// # Arguments
/// * `root` - Project root directory
/// * `old_path` - Original file path (relative to root)
/// * `new_path` - New file path (relative to root)
/// * `affected_files` - List of files that import the old path
pub fn update_imports(
    root: &str,
    old_path: &str,
    new_path: &str,
    affected_files: &[String],
) -> Result<UpdateResult> {
    let root_path = Path::new(root);
    let old = Path::new(old_path);
    let new = Path::new(new_path);

    // Get the old and new file stems (without extension)
    let old_stem = old
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| CodeGuardError::InvalidPath(old_path.to_string()))?;

    let new_stem = new
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| CodeGuardError::InvalidPath(new_path.to_string()))?;

    let mut files_updated = 0;
    let mut errors = Vec::new();

    for file_path in affected_files {
        let path = Path::new(file_path);

        // Detect language
        let language = match Language::from_path(path) {
            Some(lang) => lang,
            None => {
                errors.push(UpdateError {
                    file: file_path.clone(),
                    error: "Unsupported file type".to_string(),
                });
                continue;
            }
        };

        // Read file content
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) => {
                errors.push(UpdateError {
                    file: file_path.clone(),
                    error: format!("Failed to read file: {}", e),
                });
                continue;
            }
        };

        // Calculate new import path
        let source_dir = path.parent().unwrap_or(Path::new(""));
        let new_import_path = calculate_import_path(source_dir, new, root_path, language);

        // Update the content
        let updated_content =
            update_file_content(&content, old_stem, old, &new_import_path, new_stem, language);

        // Write back if changed
        if updated_content != content {
            match fs::write(path, &updated_content) {
                Ok(_) => files_updated += 1,
                Err(e) => {
                    errors.push(UpdateError {
                        file: file_path.clone(),
                        error: format!("Failed to write file: {}", e),
                    });
                }
            }
        }
    }

    Ok(UpdateResult {
        files_updated,
        errors,
    })
}

/// Calculate the import path from source file to target file
fn calculate_import_path(
    source_dir: &Path,
    target: &Path,
    root: &Path,
    language: Language,
) -> String {
    // Make paths relative to root
    let source_rel = source_dir.strip_prefix(root).unwrap_or(source_dir);
    let target_rel = target.strip_prefix(root).unwrap_or(target);

    // Get target without extension for JS/TS imports
    let target_stem = match language {
        Language::TypeScript | Language::JavaScript => target_rel.with_extension(""),
        _ => target_rel.to_path_buf(),
    };

    // Calculate relative path from source to target
    let relative = pathdiff::diff_paths(&target_stem, source_rel);

    match relative {
        Some(rel) => {
            let rel_str = rel.to_string_lossy().to_string();

            // Ensure relative path starts with ./ or ../
            if !rel_str.starts_with("./") && !rel_str.starts_with("../") {
                format!("./{}", rel_str)
            } else {
                rel_str
            }
        }
        None => {
            // Fallback to target name
            target
                .file_stem()
                .and_then(|s| s.to_str())
                .map(|s| format!("./{}", s))
                .unwrap_or_default()
        }
    }
}

/// Update import statements in file content
fn update_file_content(
    content: &str,
    old_stem: &str,
    old_path: &Path,
    new_import_path: &str,
    new_stem: &str,
    language: Language,
) -> String {
    let patterns = match get_patterns(language) {
        Some(p) => p,
        None => return content.to_string(),
    };

    let mut result = content.to_string();

    for pattern in &patterns.patterns {
        // Find all matches and replace
        let mut replacements = Vec::new();

        for captures in pattern.regex.captures_iter(&result) {
            if let Some(import_match) = captures.get(pattern.path_group) {
                let import_path = import_match.as_str();

                // Check if this import references the old file
                if should_update_import(import_path, old_stem, old_path) {
                    let full_match = captures.get(0).unwrap();
                    let old_import = full_match.as_str();

                    // Create new import statement by replacing the path
                    let new_import = old_import.replace(import_path, new_import_path);

                    replacements.push((old_import.to_string(), new_import));
                }
            }
        }

        // Apply replacements
        for (old, new) in replacements {
            result = result.replace(&old, &new);
        }
    }

    // Handle Rust mod declarations specially
    if language == Language::Rust {
        let mod_pattern = format!(r"mod\s+{}\s*;", regex::escape(old_stem));
        if let Ok(re) = regex::Regex::new(&mod_pattern) {
            result = re
                .replace_all(&result, format!("mod {};", new_stem))
                .to_string();
        }
    }

    result
}

/// Check if an import path should be updated
fn should_update_import(import_path: &str, old_stem: &str, old_path: &Path) -> bool {
    // Direct name match
    if import_path == old_stem {
        return true;
    }

    // Check if import ends with the old file stem
    let import_stem = Path::new(import_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(import_path);

    if import_stem == old_stem {
        return true;
    }

    // Check for path match
    let old_str = old_path.to_string_lossy();
    import_path.ends_with(&*old_str)
        || import_path.ends_with(old_stem)
        || import_path.contains(&format!("/{}", old_stem))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_calculate_import_path() {
        let root = Path::new("/project");

        // Same directory
        let source = Path::new("/project/src/components");
        let target = Path::new("/project/src/components/NewButton.tsx");
        let path = calculate_import_path(source, target, root, Language::TypeScript);
        assert_eq!(path, "./NewButton");

        // Parent directory
        let source = Path::new("/project/src/pages");
        let target = Path::new("/project/src/components/Button.tsx");
        let path = calculate_import_path(source, target, root, Language::TypeScript);
        assert_eq!(path, "../components/Button");

        // Child directory
        let source = Path::new("/project/src");
        let target = Path::new("/project/src/components/Button.tsx");
        let path = calculate_import_path(source, target, root, Language::TypeScript);
        assert_eq!(path, "./components/Button");
    }

    #[test]
    fn test_update_typescript_imports() {
        let content = r#"import { Button } from './Button';
import { Header } from './Header';
export { Button } from './Button';
"#;

        let updated = update_file_content(
            content,
            "Button",
            Path::new("src/Button.tsx"),
            "./PrimaryButton",
            "PrimaryButton",
            Language::TypeScript,
        );

        assert!(updated.contains("from './PrimaryButton'"));
        assert!(updated.contains("from './Header'")); // Unchanged
        assert_eq!(updated.matches("PrimaryButton").count(), 2); // Both import and export
    }

    #[test]
    fn test_update_rust_mod() {
        let content = r#"mod parser;
mod lexer;

use parser::Parser;
"#;

        let updated = update_file_content(
            content,
            "parser",
            Path::new("src/parser.rs"),
            "json_parser",
            "json_parser",
            Language::Rust,
        );

        assert!(updated.contains("mod json_parser;"));
        assert!(updated.contains("mod lexer;")); // Unchanged
    }

    #[test]
    fn test_update_imports_integration() {
        let dir = tempdir().unwrap();
        let root = dir.path();

        // Create directory structure
        fs::create_dir(root.join("src")).unwrap();
        fs::create_dir(root.join("src/components")).unwrap();

        // Create the file that will import
        let app = root.join("src/App.tsx");
        File::create(&app)
            .unwrap()
            .write_all(b"import { Button } from './components/Button';\n\nconst App = () => <Button />;")
            .unwrap();

        // Run update
        let result = update_imports(
            root.to_str().unwrap(),
            "src/components/Button.tsx",
            "src/components/PrimaryButton.tsx",
            &[app.to_string_lossy().to_string()],
        )
        .unwrap();

        assert_eq!(result.files_updated, 1);
        assert!(result.errors.is_empty());

        // Verify the file was updated
        let updated = fs::read_to_string(&app).unwrap();
        assert!(updated.contains("./components/PrimaryButton"));
    }

    #[test]
    fn test_should_update_import() {
        assert!(should_update_import(
            "./Button",
            "Button",
            Path::new("src/Button.tsx")
        ));
        assert!(should_update_import(
            "../components/Button",
            "Button",
            Path::new("src/components/Button.tsx")
        ));
        assert!(!should_update_import(
            "./Header",
            "Button",
            Path::new("src/Button.tsx")
        ));
    }
}
