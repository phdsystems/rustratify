//! File metadata provider interface

use async_trait::async_trait;
use fql_common::{FqlError, Result};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Metadata information about a file
#[derive(Debug, Clone)]
pub struct FileMetadata {
    /// Path to the file
    pub path: PathBuf,
    /// File size in bytes
    pub size: u64,
    /// Last modified time
    pub modified: SystemTime,
    /// Creation time (if available)
    pub created: Option<SystemTime>,
    /// Last accessed time (if available)
    pub accessed: Option<SystemTime>,
    /// Whether the file is a directory
    pub is_dir: bool,
    /// Whether the file is a symlink
    pub is_symlink: bool,
    /// Whether the file is readonly
    pub is_readonly: bool,
    /// File permissions (Unix mode bits)
    pub permissions: Option<u32>,
}

/// Provider trait for accessing and filtering based on file metadata
#[async_trait]
pub trait MetadataProvider: Send + Sync {
    /// Get metadata for a specific file
    ///
    /// # Arguments
    /// * `path` - Path to the file
    ///
    /// # Returns
    /// File metadata information
    async fn get_metadata(&self, path: &Path) -> Result<FileMetadata>;

    /// Filter files by size range
    ///
    /// # Arguments
    /// * `paths` - Files to filter
    /// * `min` - Minimum size in bytes (inclusive, optional)
    /// * `max` - Maximum size in bytes (inclusive, optional)
    ///
    /// # Returns
    /// Vector of files matching the size criteria
    async fn filter_by_size(
        &self,
        paths: &[PathBuf],
        min: Option<u64>,
        max: Option<u64>,
    ) -> Result<Vec<PathBuf>>;

    /// Filter files by modification time range
    ///
    /// # Arguments
    /// * `paths` - Files to filter
    /// * `after` - Only include files modified after this time (optional)
    /// * `before` - Only include files modified before this time (optional)
    ///
    /// # Returns
    /// Vector of files matching the modification time criteria
    async fn filter_by_modified(
        &self,
        paths: &[PathBuf],
        after: Option<SystemTime>,
        before: Option<SystemTime>,
    ) -> Result<Vec<PathBuf>>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_file_metadata_creation() {
        let now = SystemTime::now();
        let metadata = FileMetadata {
            path: PathBuf::from("/test/file.rs"),
            size: 1024,
            modified: now,
            created: Some(now),
            accessed: Some(now),
            is_dir: false,
            is_symlink: false,
            is_readonly: false,
            permissions: Some(0o644),
        };
        assert_eq!(metadata.path, PathBuf::from("/test/file.rs"));
        assert_eq!(metadata.size, 1024);
        assert_eq!(metadata.modified, now);
        assert_eq!(metadata.created, Some(now));
        assert_eq!(metadata.accessed, Some(now));
        assert!(!metadata.is_dir);
        assert!(!metadata.is_symlink);
        assert!(!metadata.is_readonly);
        assert_eq!(metadata.permissions, Some(0o644));
    }

    #[test]
    fn test_file_metadata_directory() {
        let now = SystemTime::now();
        let metadata = FileMetadata {
            path: PathBuf::from("/test/dir"),
            size: 4096,
            modified: now,
            created: Some(now),
            accessed: None,
            is_dir: true,
            is_symlink: false,
            is_readonly: false,
            permissions: Some(0o755),
        };
        assert!(metadata.is_dir);
        assert!(!metadata.is_symlink);
        assert_eq!(metadata.permissions, Some(0o755));
    }

    #[test]
    fn test_file_metadata_symlink() {
        let now = SystemTime::now();
        let metadata = FileMetadata {
            path: PathBuf::from("/test/link"),
            size: 0,
            modified: now,
            created: None,
            accessed: None,
            is_dir: false,
            is_symlink: true,
            is_readonly: false,
            permissions: Some(0o777),
        };
        assert!(metadata.is_symlink);
        assert!(!metadata.is_dir);
    }

    #[test]
    fn test_file_metadata_readonly() {
        let now = SystemTime::now();
        let metadata = FileMetadata {
            path: PathBuf::from("/test/readonly.txt"),
            size: 512,
            modified: now,
            created: Some(now),
            accessed: Some(now),
            is_dir: false,
            is_symlink: false,
            is_readonly: true,
            permissions: Some(0o444),
        };
        assert!(metadata.is_readonly);
        assert_eq!(metadata.permissions, Some(0o444));
    }

    #[test]
    fn test_file_metadata_no_permissions() {
        let now = SystemTime::now();
        let metadata = FileMetadata {
            path: PathBuf::from("/test/file.txt"),
            size: 100,
            modified: now,
            created: None,
            accessed: None,
            is_dir: false,
            is_symlink: false,
            is_readonly: false,
            permissions: None,
        };
        assert_eq!(metadata.permissions, None);
    }

    #[test]
    fn test_file_metadata_zero_size() {
        let now = SystemTime::now();
        let metadata = FileMetadata {
            path: PathBuf::from("/test/empty.txt"),
            size: 0,
            modified: now,
            created: Some(now),
            accessed: Some(now),
            is_dir: false,
            is_symlink: false,
            is_readonly: false,
            permissions: Some(0o644),
        };
        assert_eq!(metadata.size, 0);
    }

    #[test]
    fn test_file_metadata_large_size() {
        let now = SystemTime::now();
        let large_size = u64::MAX;
        let metadata = FileMetadata {
            path: PathBuf::from("/test/large.bin"),
            size: large_size,
            modified: now,
            created: Some(now),
            accessed: Some(now),
            is_dir: false,
            is_symlink: false,
            is_readonly: false,
            permissions: Some(0o644),
        };
        assert_eq!(metadata.size, large_size);
    }

    #[test]
    fn test_file_metadata_clone() {
        let now = SystemTime::now();
        let metadata1 = FileMetadata {
            path: PathBuf::from("/test/file.rs"),
            size: 2048,
            modified: now,
            created: Some(now),
            accessed: Some(now),
            is_dir: false,
            is_symlink: false,
            is_readonly: false,
            permissions: Some(0o755),
        };
        let metadata2 = metadata1.clone();
        assert_eq!(metadata2.path, metadata1.path);
        assert_eq!(metadata2.size, metadata1.size);
        assert_eq!(metadata2.modified, metadata1.modified);
        assert_eq!(metadata2.created, metadata1.created);
        assert_eq!(metadata2.accessed, metadata1.accessed);
        assert_eq!(metadata2.is_dir, metadata1.is_dir);
        assert_eq!(metadata2.is_symlink, metadata1.is_symlink);
        assert_eq!(metadata2.is_readonly, metadata1.is_readonly);
        assert_eq!(metadata2.permissions, metadata1.permissions);
    }

    #[test]
    fn test_file_metadata_time_values() {
        let now = SystemTime::now();
        let past = now - Duration::from_secs(3600);
        let metadata = FileMetadata {
            path: PathBuf::from("/test/old.txt"),
            size: 256,
            modified: past,
            created: Some(past),
            accessed: Some(now),
            is_dir: false,
            is_symlink: false,
            is_readonly: false,
            permissions: Some(0o644),
        };
        assert_eq!(metadata.modified, past);
        assert_eq!(metadata.created, Some(past));
        assert_eq!(metadata.accessed, Some(now));
        assert!(metadata.accessed.unwrap() > metadata.created.unwrap());
    }

    #[test]
    fn test_file_metadata_empty_path() {
        let now = SystemTime::now();
        let metadata = FileMetadata {
            path: PathBuf::from(""),
            size: 0,
            modified: now,
            created: None,
            accessed: None,
            is_dir: false,
            is_symlink: false,
            is_readonly: false,
            permissions: None,
        };
        assert_eq!(metadata.path, PathBuf::from(""));
    }

    #[test]
    fn test_file_metadata_various_permission_modes() {
        let now = SystemTime::now();

        // Executable file
        let exec_metadata = FileMetadata {
            path: PathBuf::from("/test/script.sh"),
            size: 100,
            modified: now,
            created: Some(now),
            accessed: Some(now),
            is_dir: false,
            is_symlink: false,
            is_readonly: false,
            permissions: Some(0o755),
        };
        assert_eq!(exec_metadata.permissions, Some(0o755));

        // Write-only (unusual but valid)
        let write_only = FileMetadata {
            path: PathBuf::from("/test/write.txt"),
            size: 50,
            modified: now,
            created: Some(now),
            accessed: Some(now),
            is_dir: false,
            is_symlink: false,
            is_readonly: false,
            permissions: Some(0o222),
        };
        assert_eq!(write_only.permissions, Some(0o222));
    }
}
