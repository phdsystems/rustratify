//! Filesystem metadata backend implementation
//!
//! This module provides filesystem-based metadata operations for FQL queries.

use async_trait::async_trait;
use fql_common::{ExecutionError, FqlError, Result};
use fql_spi::metadata::{FileMetadata, MetadataProvider};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Filesystem metadata provider implementation
#[derive(Debug, Clone)]
pub struct FsMetadataProvider;

impl FsMetadataProvider {
    /// Create a new filesystem metadata provider
    pub fn new() -> Self {
        Self
    }
}

impl Default for FsMetadataProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl MetadataProvider for FsMetadataProvider {
    async fn get_metadata(&self, path: &Path) -> Result<FileMetadata> {
        // Use tokio::task::spawn_blocking for filesystem operations to avoid blocking the async runtime
        let path = path.to_path_buf();
        tokio::task::spawn_blocking(move || {
            let metadata = std::fs::metadata(&path).map_err(|e| {
                FqlError::Execution(ExecutionError::new(
                    format!("Failed to get metadata for {:?}: {}", path, e),
                    Some("fs".to_string()),
                ))
            })?;

            let file_type = metadata.file_type();
            let is_symlink = file_type.is_symlink();
            let is_dir = file_type.is_dir();

            // Get readonly status from permissions
            let permissions = metadata.permissions();
            let is_readonly = permissions.readonly();

            // Get Unix permissions if available
            #[cfg(unix)]
            let permissions_mode = {
                use std::os::unix::fs::PermissionsExt;
                Some(permissions.mode())
            };
            #[cfg(not(unix))]
            let permissions_mode = None;

            // Get modified time (required)
            let modified = metadata.modified().map_err(|e| {
                FqlError::Execution(ExecutionError::new(
                    format!("Failed to get modified time for {:?}: {}", path, e),
                    Some("fs".to_string()),
                ))
            })?;

            // Get created time (optional, may not be available on all platforms)
            let created = metadata.created().ok();

            // Get accessed time (optional)
            let accessed = metadata.accessed().ok();

            Ok(FileMetadata {
                path,
                size: metadata.len(),
                modified,
                created,
                accessed,
                is_dir,
                is_symlink,
                is_readonly,
                permissions: permissions_mode,
            })
        })
        .await
        .map_err(|e| {
            FqlError::Execution(ExecutionError::new(
                format!("Task join error: {}", e),
                Some("fs".to_string()),
            ))
        })?
    }

    async fn filter_by_size(
        &self,
        paths: &[PathBuf],
        min: Option<u64>,
        max: Option<u64>,
    ) -> Result<Vec<PathBuf>> {
        let paths = paths.to_vec();
        tokio::task::spawn_blocking(move || {
            let mut result = Vec::new();

            for path in paths {
                match std::fs::metadata(&path) {
                    Ok(metadata) => {
                        let size = metadata.len();
                        let matches = match (min, max) {
                            (Some(min_size), Some(max_size)) => size >= min_size && size <= max_size,
                            (Some(min_size), None) => size >= min_size,
                            (None, Some(max_size)) => size <= max_size,
                            (None, None) => true,
                        };

                        if matches {
                            result.push(path);
                        }
                    }
                    Err(_) => {
                        // Skip files with permission errors or that no longer exist
                        continue;
                    }
                }
            }

            Ok(result)
        })
        .await
        .map_err(|e| {
            FqlError::Execution(ExecutionError::new(
                format!("Task join error: {}", e),
                Some("fs".to_string()),
            ))
        })?
    }

    async fn filter_by_modified(
        &self,
        paths: &[PathBuf],
        after: Option<SystemTime>,
        before: Option<SystemTime>,
    ) -> Result<Vec<PathBuf>> {
        let paths = paths.to_vec();
        tokio::task::spawn_blocking(move || {
            let mut result = Vec::new();

            for path in paths {
                match std::fs::metadata(&path) {
                    Ok(metadata) => {
                        match metadata.modified() {
                            Ok(modified) => {
                                let matches = match (after, before) {
                                    (Some(after_time), Some(before_time)) => {
                                        modified >= after_time && modified <= before_time
                                    }
                                    (Some(after_time), None) => modified >= after_time,
                                    (None, Some(before_time)) => modified <= before_time,
                                    (None, None) => true,
                                };

                                if matches {
                                    result.push(path);
                                }
                            }
                            Err(_) => {
                                // Skip files where we can't get modified time
                                continue;
                            }
                        }
                    }
                    Err(_) => {
                        // Skip files with permission errors or that no longer exist
                        continue;
                    }
                }
            }

            Ok(result)
        })
        .await
        .map_err(|e| {
            FqlError::Execution(ExecutionError::new(
                format!("Task join error: {}", e),
                Some("fs".to_string()),
            ))
        })?
    }
}

/// Parse a size string like "100kb", "5mb", "1gb" into bytes
///
/// Supported suffixes (case-insensitive):
/// - b, bytes: bytes
/// - k, kb, kib: kilobytes (1024 bytes)
/// - m, mb, mib: megabytes (1024^2 bytes)
/// - g, gb, gib: gigabytes (1024^3 bytes)
/// - t, tb, tib: terabytes (1024^4 bytes)
///
/// # Examples
/// ```
/// use fql_core::backends::fs::parse_size_string;
///
/// assert_eq!(parse_size_string("100").unwrap(), 100);
/// assert_eq!(parse_size_string("100b").unwrap(), 100);
/// assert_eq!(parse_size_string("1kb").unwrap(), 1024);
/// assert_eq!(parse_size_string("1MB").unwrap(), 1048576);
/// assert_eq!(parse_size_string("1gb").unwrap(), 1073741824);
/// ```
pub fn parse_size_string(size_str: &str) -> Result<u64> {
    let size_str = size_str.trim().to_lowercase();

    // Try to parse as plain number first
    if let Ok(num) = size_str.parse::<u64>() {
        return Ok(num);
    }

    // Split into number and suffix
    let mut num_part = String::new();
    let mut suffix_part = String::new();
    let mut in_suffix = false;

    for ch in size_str.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            if in_suffix {
                return Err(FqlError::Execution(ExecutionError::new(
                    format!("Invalid size format: {}", size_str),
                    Some("fs".to_string()),
                )));
            }
            num_part.push(ch);
        } else if ch.is_ascii_alphabetic() {
            in_suffix = true;
            suffix_part.push(ch);
        } else if !ch.is_whitespace() {
            return Err(FqlError::Execution(ExecutionError::new(
                format!("Invalid character in size string: {}", ch),
                Some("fs".to_string()),
            )));
        }
    }

    let num: f64 = num_part.parse().map_err(|e| {
        FqlError::Execution(ExecutionError::new(
            format!("Failed to parse number part '{}': {}", num_part, e),
            Some("fs".to_string()),
        ))
    })?;

    let multiplier = match suffix_part.as_str() {
        "" | "b" | "bytes" => 1u64,
        "k" | "kb" | "kib" => 1024u64,
        "m" | "mb" | "mib" => 1024u64 * 1024,
        "g" | "gb" | "gib" => 1024u64 * 1024 * 1024,
        "t" | "tb" | "tib" => 1024u64 * 1024 * 1024 * 1024,
        _ => {
            return Err(FqlError::Execution(ExecutionError::new(
                format!("Unknown size suffix: {}", suffix_part),
                Some("fs".to_string()),
            )))
        }
    };

    Ok((num * multiplier as f64) as u64)
}

/// Parse a time string like "7d", "2h", "30m" into a SystemTime relative to now
///
/// Supported suffixes:
/// - s, sec, seconds: seconds
/// - m, min, minutes: minutes
/// - h, hour, hours: hours
/// - d, day, days: days
/// - w, week, weeks: weeks
///
/// # Examples
/// ```no_run
/// use fql_core::backends::fs::parse_time_string;
/// use std::time::{SystemTime, Duration};
///
/// // Parse "7d" as 7 days ago
/// let time = parse_time_string("7d").unwrap();
/// assert!(time < SystemTime::now());
/// ```
pub fn parse_time_string(time_str: &str) -> Result<SystemTime> {
    let time_str = time_str.trim().to_lowercase();

    // Split into number and suffix
    let mut num_part = String::new();
    let mut suffix_part = String::new();
    let mut in_suffix = false;

    for ch in time_str.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            if in_suffix {
                return Err(FqlError::Execution(ExecutionError::new(
                    format!("Invalid time format: {}", time_str),
                    Some("fs".to_string()),
                )));
            }
            num_part.push(ch);
        } else if ch.is_ascii_alphabetic() {
            in_suffix = true;
            suffix_part.push(ch);
        } else if !ch.is_whitespace() {
            return Err(FqlError::Execution(ExecutionError::new(
                format!("Invalid character in time string: {}", ch),
                Some("fs".to_string()),
            )));
        }
    }

    let num: u64 = num_part.parse().map_err(|e| {
        FqlError::Execution(ExecutionError::new(
            format!("Failed to parse number part '{}': {}", num_part, e),
            Some("fs".to_string()),
        ))
    })?;

    let seconds = match suffix_part.as_str() {
        "s" | "sec" | "seconds" => num,
        "m" | "min" | "minutes" => num * 60,
        "h" | "hour" | "hours" => num * 60 * 60,
        "d" | "day" | "days" => num * 60 * 60 * 24,
        "w" | "week" | "weeks" => num * 60 * 60 * 24 * 7,
        _ => {
            return Err(FqlError::Execution(ExecutionError::new(
                format!("Unknown time suffix: {}", suffix_part),
                Some("fs".to_string()),
            )))
        }
    };

    SystemTime::now()
        .checked_sub(Duration::from_secs(seconds))
        .ok_or_else(|| {
            FqlError::Execution(ExecutionError::new(
                format!("Time calculation overflow for '{}'", time_str),
                Some("fs".to_string()),
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use std::time::{Duration, SystemTime};

    #[tokio::test]
    async fn test_get_metadata() {
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("test_get_metadata.txt");

        // Create a test file
        let mut file = File::create(&test_file).unwrap();
        file.write_all(b"test content").unwrap();
        drop(file);

        let provider = FsMetadataProvider::new();
        let metadata = provider.get_metadata(&test_file).await.unwrap();

        assert_eq!(metadata.path, test_file);
        assert_eq!(metadata.size, 12);
        assert!(!metadata.is_dir);
        assert!(!metadata.is_symlink);

        // Cleanup
        fs::remove_file(&test_file).unwrap();
    }

    #[tokio::test]
    async fn test_get_metadata_directory() {
        let temp_dir = std::env::temp_dir();
        let test_dir = temp_dir.join("test_get_metadata_dir");

        // Create a test directory
        fs::create_dir_all(&test_dir).unwrap();

        let provider = FsMetadataProvider::new();
        let metadata = provider.get_metadata(&test_dir).await.unwrap();

        assert_eq!(metadata.path, test_dir);
        assert!(metadata.is_dir);
        assert!(!metadata.is_symlink);

        // Cleanup
        fs::remove_dir(&test_dir).unwrap();
    }

    #[tokio::test]
    async fn test_get_metadata_nonexistent() {
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("nonexistent_file_xyz.txt");

        let provider = FsMetadataProvider::new();
        let result = provider.get_metadata(&test_file).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_filter_by_size() {
        let temp_dir = std::env::temp_dir();
        let test_file1 = temp_dir.join("test_filter_size1.txt");
        let test_file2 = temp_dir.join("test_filter_size2.txt");
        let test_file3 = temp_dir.join("test_filter_size3.txt");

        // Create test files with different sizes
        fs::write(&test_file1, "a".repeat(100)).unwrap(); // 100 bytes
        fs::write(&test_file2, "a".repeat(500)).unwrap(); // 500 bytes
        fs::write(&test_file3, "a".repeat(1000)).unwrap(); // 1000 bytes

        let paths = vec![
            test_file1.clone(),
            test_file2.clone(),
            test_file3.clone(),
        ];

        let provider = FsMetadataProvider::new();

        // Test min filter
        let result = provider
            .filter_by_size(&paths, Some(200), None)
            .await
            .unwrap();
        assert_eq!(result.len(), 2);
        assert!(result.contains(&test_file2));
        assert!(result.contains(&test_file3));

        // Test max filter
        let result = provider
            .filter_by_size(&paths, None, Some(600))
            .await
            .unwrap();
        assert_eq!(result.len(), 2);
        assert!(result.contains(&test_file1));
        assert!(result.contains(&test_file2));

        // Test range filter
        let result = provider
            .filter_by_size(&paths, Some(200), Some(600))
            .await
            .unwrap();
        assert_eq!(result.len(), 1);
        assert!(result.contains(&test_file2));

        // Cleanup
        fs::remove_file(&test_file1).unwrap();
        fs::remove_file(&test_file2).unwrap();
        fs::remove_file(&test_file3).unwrap();
    }

    #[tokio::test]
    async fn test_filter_by_modified() {
        let temp_dir = std::env::temp_dir();
        let test_file1 = temp_dir.join("test_filter_mod1.txt");
        let test_file2 = temp_dir.join("test_filter_mod2.txt");

        // Create test files
        fs::write(&test_file1, "test1").unwrap();

        // Sleep to ensure different modification times
        tokio::time::sleep(Duration::from_millis(100)).await;
        let mid_time = SystemTime::now();
        tokio::time::sleep(Duration::from_millis(100)).await;

        fs::write(&test_file2, "test2").unwrap();

        let paths = vec![test_file1.clone(), test_file2.clone()];

        let provider = FsMetadataProvider::new();

        // Test after filter - should only include test_file2
        let result = provider
            .filter_by_modified(&paths, Some(mid_time), None)
            .await
            .unwrap();
        assert_eq!(result.len(), 1);
        assert!(result.contains(&test_file2));

        // Test before filter - should only include test_file1
        let result = provider
            .filter_by_modified(&paths, None, Some(mid_time))
            .await
            .unwrap();
        assert_eq!(result.len(), 1);
        assert!(result.contains(&test_file1));

        // Cleanup
        fs::remove_file(&test_file1).unwrap();
        fs::remove_file(&test_file2).unwrap();
    }

    #[test]
    fn test_parse_size_string() {
        assert_eq!(parse_size_string("100").unwrap(), 100);
        assert_eq!(parse_size_string("100b").unwrap(), 100);
        assert_eq!(parse_size_string("100 bytes").unwrap(), 100);
        assert_eq!(parse_size_string("1kb").unwrap(), 1024);
        assert_eq!(parse_size_string("1KB").unwrap(), 1024);
        assert_eq!(parse_size_string("1 mb").unwrap(), 1048576);
        assert_eq!(parse_size_string("1.5kb").unwrap(), 1536);
        assert_eq!(parse_size_string("2gb").unwrap(), 2147483648);
        assert_eq!(parse_size_string("1tb").unwrap(), 1099511627776);

        // Test invalid inputs
        assert!(parse_size_string("abc").is_err());
        assert!(parse_size_string("100xyz").is_err());
        assert!(parse_size_string("10k20").is_err());
    }

    #[test]
    fn test_parse_time_string() {
        let now = SystemTime::now();

        // Test seconds
        let time = parse_time_string("60s").unwrap();
        let expected = now - Duration::from_secs(60);
        // Allow 1 second tolerance for test execution time
        assert!(time.duration_since(expected).unwrap_or(Duration::ZERO) < Duration::from_secs(1));

        // Test minutes
        let time = parse_time_string("5m").unwrap();
        let expected = now - Duration::from_secs(5 * 60);
        assert!(time.duration_since(expected).unwrap_or(Duration::ZERO) < Duration::from_secs(1));

        // Test hours
        let time = parse_time_string("2h").unwrap();
        let expected = now - Duration::from_secs(2 * 60 * 60);
        assert!(time.duration_since(expected).unwrap_or(Duration::ZERO) < Duration::from_secs(1));

        // Test days
        let time = parse_time_string("7d").unwrap();
        let expected = now - Duration::from_secs(7 * 24 * 60 * 60);
        assert!(time.duration_since(expected).unwrap_or(Duration::ZERO) < Duration::from_secs(1));

        // Test weeks
        let time = parse_time_string("2w").unwrap();
        let expected = now - Duration::from_secs(2 * 7 * 24 * 60 * 60);
        assert!(time.duration_since(expected).unwrap_or(Duration::ZERO) < Duration::from_secs(1));

        // Test invalid inputs
        assert!(parse_time_string("abc").is_err());
        assert!(parse_time_string("10xyz").is_err());
    }

    #[tokio::test]
    async fn test_filter_graceful_error_handling() {
        let temp_dir = std::env::temp_dir();
        let existing_file = temp_dir.join("test_filter_existing.txt");
        let nonexistent_file = temp_dir.join("nonexistent_xyz_abc.txt");

        // Create one file
        fs::write(&existing_file, "test").unwrap();

        let paths = vec![existing_file.clone(), nonexistent_file];

        let provider = FsMetadataProvider::new();

        // Should gracefully skip the nonexistent file
        let result = provider
            .filter_by_size(&paths, Some(0), None)
            .await
            .unwrap();
        assert_eq!(result.len(), 1);
        assert!(result.contains(&existing_file));

        // Cleanup
        fs::remove_file(&existing_file).unwrap();
    }
}
