//! Scan result caching

use std::collections::HashMap;
use std::time::{Duration, Instant};

use parking_lot::Mutex;

use docscan_common::DocumentationReport;

/// Default cache TTL (30 seconds)
const DEFAULT_TTL: Duration = Duration::from_secs(30);

/// Cache entry with timestamp
struct CacheEntry {
    report: DocumentationReport,
    timestamp: Instant,
}

/// Thread-safe cache for scan results
pub struct ScanCache {
    cache: Mutex<HashMap<String, CacheEntry>>,
    ttl: Duration,
}

impl Default for ScanCache {
    fn default() -> Self {
        Self::new()
    }
}

impl ScanCache {
    /// Create a new cache with default TTL
    pub fn new() -> Self {
        Self {
            cache: Mutex::new(HashMap::new()),
            ttl: DEFAULT_TTL,
        }
    }

    /// Create a cache with custom TTL
    pub fn with_ttl(ttl: Duration) -> Self {
        Self {
            cache: Mutex::new(HashMap::new()),
            ttl,
        }
    }

    /// Get a cached report if it exists and hasn't expired
    pub fn get(&self, project_path: &str) -> Option<DocumentationReport> {
        let cache = self.cache.lock();
        if let Some(entry) = cache.get(project_path) {
            if entry.timestamp.elapsed() < self.ttl {
                return Some(entry.report.clone());
            }
        }
        None
    }

    /// Store a report in the cache
    pub fn set(&self, project_path: &str, report: DocumentationReport) {
        let mut cache = self.cache.lock();
        cache.insert(
            project_path.to_string(),
            CacheEntry {
                report,
                timestamp: Instant::now(),
            },
        );
    }

    /// Invalidate a specific cache entry
    pub fn invalidate(&self, project_path: &str) {
        let mut cache = self.cache.lock();
        cache.remove(project_path);
    }

    /// Clear all cached entries
    pub fn clear(&self) {
        let mut cache = self.cache.lock();
        cache.clear();
    }

    /// Remove expired entries
    pub fn cleanup(&self) {
        let mut cache = self.cache.lock();
        cache.retain(|_, entry| entry.timestamp.elapsed() < self.ttl);
    }

    /// Check if a project has a valid cached report
    pub fn contains(&self, project_path: &str) -> bool {
        self.get(project_path).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::sleep;

    #[test]
    fn test_cache_set_get() {
        let cache = ScanCache::new();
        let report = DocumentationReport::new("/project");

        cache.set("/project", report.clone());
        let cached = cache.get("/project");

        assert!(cached.is_some());
        assert_eq!(cached.unwrap().project_path, "/project");
    }

    #[test]
    fn test_cache_expiry() {
        let cache = ScanCache::with_ttl(Duration::from_millis(50));
        let report = DocumentationReport::new("/project");

        cache.set("/project", report);
        assert!(cache.get("/project").is_some());

        sleep(Duration::from_millis(100));
        assert!(cache.get("/project").is_none());
    }

    #[test]
    fn test_cache_invalidate() {
        let cache = ScanCache::new();
        let report = DocumentationReport::new("/project");

        cache.set("/project", report);
        assert!(cache.contains("/project"));

        cache.invalidate("/project");
        assert!(!cache.contains("/project"));
    }

    #[test]
    fn test_cache_clear() {
        let cache = ScanCache::new();
        cache.set("/project1", DocumentationReport::new("/project1"));
        cache.set("/project2", DocumentationReport::new("/project2"));

        cache.clear();

        assert!(!cache.contains("/project1"));
        assert!(!cache.contains("/project2"));
    }
}
