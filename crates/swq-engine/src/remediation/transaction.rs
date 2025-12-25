//! File transaction support for safe modifications with rollback capability

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::fs;
use crate::api::error::SwqError;

/// Represents a pending file modification
#[derive(Debug, Clone)]
pub struct FileModification {
    pub file_path: PathBuf,
    pub original_content: String,
    pub new_content: String,
    pub description: String,
}

/// Transaction-based file modification with rollback support
pub struct FileTransaction {
    modifications: Vec<FileModification>,
    backups: HashMap<PathBuf, String>,
    committed: bool,
}

impl FileTransaction {
    /// Create a new file transaction
    pub fn new() -> Self {
        Self {
            modifications: Vec::new(),
            backups: HashMap::new(),
            committed: false,
        }
    }

    /// Stage a file modification for later commit
    pub fn stage_modification(
        &mut self,
        file_path: impl AsRef<Path>,
        new_content: String,
        description: impl Into<String>,
    ) -> Result<(), SwqError> {
        let file_path = file_path.as_ref().to_path_buf();
        let original_content = fs::read_to_string(&file_path).map_err(SwqError::Io)?;

        self.modifications.push(FileModification {
            file_path,
            original_content,
            new_content,
            description: description.into(),
        });

        Ok(())
    }

    /// Stage a modification with explicit original content (for previews)
    pub fn stage_with_original(
        &mut self,
        file_path: impl AsRef<Path>,
        original_content: String,
        new_content: String,
        description: impl Into<String>,
    ) {
        self.modifications.push(FileModification {
            file_path: file_path.as_ref().to_path_buf(),
            original_content,
            new_content,
            description: description.into(),
        });
    }

    /// Get all staged modifications
    pub fn get_modifications(&self) -> &[FileModification] {
        &self.modifications
    }

    /// Preview all modifications as diffs
    pub fn preview(&self) -> Vec<ModificationPreview> {
        self.modifications
            .iter()
            .map(|m| {
                let diff = similar::TextDiff::from_lines(&m.original_content, &m.new_content)
                    .unified_diff()
                    .header(&m.file_path.to_string_lossy(), &m.file_path.to_string_lossy())
                    .to_string();

                ModificationPreview {
                    file_path: m.file_path.clone(),
                    description: m.description.clone(),
                    diff,
                    lines_added: m.new_content.lines().count() as i32
                        - m.original_content.lines().count() as i32,
                }
            })
            .collect()
    }

    /// Commit all staged modifications
    pub fn commit(&mut self) -> Result<CommitResult, SwqError> {
        if self.committed {
            return Err(SwqError::Analysis("Transaction already committed".into()));
        }

        let mut applied = Vec::new();
        let mut failed = Vec::new();

        // Create backups first
        for modification in &self.modifications {
            if !self.backups.contains_key(&modification.file_path) {
                self.backups.insert(
                    modification.file_path.clone(),
                    modification.original_content.clone(),
                );
            }
        }

        // Apply modifications
        for modification in &self.modifications {
            match fs::write(&modification.file_path, &modification.new_content) {
                Ok(()) => {
                    applied.push(modification.file_path.clone());
                }
                Err(e) => {
                    failed.push((modification.file_path.clone(), e.to_string()));
                    // Rollback on failure
                    self.rollback_partial(&applied)?;
                    return Err(SwqError::Io(e));
                }
            }
        }

        self.committed = true;

        Ok(CommitResult {
            files_modified: applied.len(),
            applied,
            failed,
        })
    }

    /// Rollback all modifications to original state
    pub fn rollback(&mut self) -> Result<usize, SwqError> {
        let mut count = 0;

        for (path, content) in &self.backups {
            fs::write(path, content).map_err(SwqError::Io)?;
            count += 1;
        }

        self.backups.clear();
        self.modifications.clear();
        self.committed = false;

        Ok(count)
    }

    /// Rollback specific files (internal use for partial failures)
    fn rollback_partial(&self, files: &[PathBuf]) -> Result<(), SwqError> {
        for path in files {
            if let Some(content) = self.backups.get(path) {
                fs::write(path, content).map_err(SwqError::Io)?;
            }
        }
        Ok(())
    }

    /// Check if transaction has uncommitted changes
    pub fn has_changes(&self) -> bool {
        !self.modifications.is_empty() && !self.committed
    }

    /// Get number of staged modifications
    pub fn modification_count(&self) -> usize {
        self.modifications.len()
    }

    /// Clear all staged modifications without applying
    pub fn clear(&mut self) {
        self.modifications.clear();
        self.backups.clear();
        self.committed = false;
    }
}

impl Default for FileTransaction {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for FileTransaction {
    fn drop(&mut self) {
        // Warn if transaction is dropped with uncommitted changes
        if self.has_changes() {
            tracing::warn!(
                "FileTransaction dropped with {} uncommitted modifications",
                self.modifications.len()
            );
        }
    }
}

/// Preview of a modification before commit
#[derive(Debug, Clone)]
pub struct ModificationPreview {
    pub file_path: PathBuf,
    pub description: String,
    pub diff: String,
    pub lines_added: i32,
}

/// Result of committing a transaction
#[derive(Debug, Clone)]
pub struct CommitResult {
    pub files_modified: usize,
    pub applied: Vec<PathBuf>,
    pub failed: Vec<(PathBuf, String)>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_stage_and_commit() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "original content").unwrap();

        let mut tx = FileTransaction::new();
        tx.stage_modification(&file_path, "new content".to_string(), "test change")
            .unwrap();

        assert_eq!(tx.modification_count(), 1);
        assert!(tx.has_changes());

        let result = tx.commit().unwrap();
        assert_eq!(result.files_modified, 1);

        let content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(content, "new content");
    }

    #[test]
    fn test_rollback() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "original content").unwrap();

        let mut tx = FileTransaction::new();
        tx.stage_modification(&file_path, "new content".to_string(), "test change")
            .unwrap();
        tx.commit().unwrap();

        tx.rollback().unwrap();

        let content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(content, "original content");
    }

    #[test]
    fn test_preview() {
        let mut tx = FileTransaction::new();
        tx.stage_with_original(
            "/test/file.rs",
            "line 1\nline 2\n".to_string(),
            "line 1\nline 2\nline 3\n".to_string(),
            "added line 3",
        );

        let previews = tx.preview();
        assert_eq!(previews.len(), 1);
        assert_eq!(previews[0].lines_added, 1);
        assert!(previews[0].diff.contains("+line 3"));
    }
}
