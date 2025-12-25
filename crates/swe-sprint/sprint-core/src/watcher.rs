//! File watching implementation for sprint directories.
//!
//! This module provides file watching capabilities to detect changes to sprint
//! board and backlog markdown files, enabling real-time updates in the UI.

use notify::{
    Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
    event::{ModifyKind, CreateKind, RemoveKind},
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, RwLock};
use std::collections::HashMap;

/// File change event types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileChangeEvent {
    /// A file was created.
    Created(PathBuf),
    /// A file was modified.
    Modified(PathBuf),
    /// A file was deleted.
    Deleted(PathBuf),
    /// A file was renamed.
    Renamed { from: PathBuf, to: PathBuf },
}

/// Configuration for the file watcher.
#[derive(Debug, Clone)]
pub struct WatcherConfig {
    /// Debounce duration to prevent event floods
    pub debounce_duration: Duration,
    /// File patterns to watch (e.g., "*.md")
    pub watch_patterns: Vec<String>,
    /// File patterns to ignore (e.g., "*.tmp", "*.swp")
    pub ignore_patterns: Vec<String>,
    /// Whether to watch directories recursively
    pub recursive: bool,
}

impl Default for WatcherConfig {
    fn default() -> Self {
        Self {
            debounce_duration: Duration::from_millis(300),
            watch_patterns: vec!["*.md".to_string()],
            ignore_patterns: vec![
                "*.tmp".to_string(),
                "*.swp".to_string(),
                "*~".to_string(),
                ".*.sw?".to_string(),
            ],
            recursive: true,
        }
    }
}

/// File watcher for sprint directories.
///
/// This implementation watches sprint and backlog directories for file changes,
/// debouncing rapid changes and filtering events based on configuration.
pub struct SprintFileWatcher {
    config: WatcherConfig,
    watcher: Option<RecommendedWatcher>,
    event_tx: mpsc::UnboundedSender<FileChangeEvent>,
    event_rx: Arc<RwLock<mpsc::UnboundedReceiver<FileChangeEvent>>>,
    pending_events: Arc<RwLock<HashMap<PathBuf, Instant>>>,
    watched_paths: Arc<RwLock<Vec<PathBuf>>>,
}

impl SprintFileWatcher {
    /// Creates a new file watcher with default configuration.
    pub fn new() -> Self {
        Self::with_config(WatcherConfig::default())
    }

    /// Creates a new file watcher with custom configuration.
    pub fn with_config(config: WatcherConfig) -> Self {
        let (event_tx, event_rx) = mpsc::unbounded_channel();

        Self {
            config,
            watcher: None,
            event_tx,
            event_rx: Arc::new(RwLock::new(event_rx)),
            pending_events: Arc::new(RwLock::new(HashMap::new())),
            watched_paths: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Starts watching a directory.
    ///
    /// # Arguments
    ///
    /// * `path` - The directory path to watch
    ///
    /// # Errors
    ///
    /// Returns an error if the watcher cannot be initialized or the path is invalid.
    pub fn watch(&mut self, path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
        let path = path.as_ref().to_path_buf();

        // Create the watcher if it doesn't exist
        if self.watcher.is_none() {
            let event_tx = self.event_tx.clone();
            let config = self.config.clone();
            let pending_events = Arc::clone(&self.pending_events);

            let watcher = RecommendedWatcher::new(
                move |result: Result<Event, notify::Error>| {
                    if let Ok(event) = result {
                        let event_tx = event_tx.clone();
                        let config = config.clone();
                        let pending_events = Arc::clone(&pending_events);

                        // Process the event asynchronously
                        tokio::spawn(async move {
                            Self::process_event(event, event_tx, &config, pending_events).await;
                        });
                    }
                },
                notify::Config::default(),
            )?;

            self.watcher = Some(watcher);
        }

        // Add the path to the watcher
        if let Some(watcher) = &mut self.watcher {
            let mode = if self.config.recursive {
                RecursiveMode::Recursive
            } else {
                RecursiveMode::NonRecursive
            };
            watcher.watch(&path, mode)?;

            // Track the watched path
            let mut watched = self.watched_paths.blocking_write();
            watched.push(path);
        }

        Ok(())
    }

    /// Stops watching a directory.
    ///
    /// # Arguments
    ///
    /// * `path` - The directory path to stop watching
    pub fn unwatch(&mut self, path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
        let path = path.as_ref();

        if let Some(watcher) = &mut self.watcher {
            watcher.unwatch(path)?;

            // Remove from tracked paths
            let mut watched = self.watched_paths.blocking_write();
            watched.retain(|p| p != path);
        }

        Ok(())
    }

    /// Receives the next file change event.
    ///
    /// This method blocks until an event is available.
    pub async fn recv(&self) -> Option<FileChangeEvent> {
        let mut rx = self.event_rx.write().await;
        rx.recv().await
    }

    /// Tries to receive a file change event without blocking.
    pub async fn try_recv(&self) -> Result<FileChangeEvent, mpsc::error::TryRecvError> {
        let mut rx = self.event_rx.write().await;
        rx.try_recv()
    }

    /// Processes a file system event.
    async fn process_event(
        event: Event,
        event_tx: mpsc::UnboundedSender<FileChangeEvent>,
        config: &WatcherConfig,
        pending_events: Arc<RwLock<HashMap<PathBuf, Instant>>>,
    ) {
        // Extract paths from the event
        let paths: Vec<PathBuf> = event.paths.clone();

        // Filter out ignored files
        let paths: Vec<_> = paths
            .into_iter()
            .filter(|path| Self::should_process_path(path, config))
            .collect();

        if paths.is_empty() {
            return;
        }

        // Determine the event type
        let change_event = match event.kind {
            EventKind::Create(CreateKind::File) => {
                if let Some(path) = paths.first() {
                    Some(FileChangeEvent::Created(path.clone()))
                } else {
                    None
                }
            }
            EventKind::Modify(ModifyKind::Data(_)) | EventKind::Modify(ModifyKind::Any) => {
                if let Some(path) = paths.first() {
                    Some(FileChangeEvent::Modified(path.clone()))
                } else {
                    None
                }
            }
            EventKind::Remove(RemoveKind::File) => {
                if let Some(path) = paths.first() {
                    Some(FileChangeEvent::Deleted(path.clone()))
                } else {
                    None
                }
            }
            EventKind::Modify(ModifyKind::Name(_)) => {
                if paths.len() >= 2 {
                    Some(FileChangeEvent::Renamed {
                        from: paths[0].clone(),
                        to: paths[1].clone(),
                    })
                } else {
                    None
                }
            }
            _ => None,
        };

        if let Some(change_event) = change_event {
            // Apply debouncing
            let path = match &change_event {
                FileChangeEvent::Created(p)
                | FileChangeEvent::Modified(p)
                | FileChangeEvent::Deleted(p) => p.clone(),
                FileChangeEvent::Renamed { to, .. } => to.clone(),
            };

            let now = Instant::now();
            let mut pending = pending_events.write().await;

            if let Some(last_event_time) = pending.get(&path) {
                if now.duration_since(*last_event_time) < config.debounce_duration {
                    // Skip this event - too soon after the last one
                    return;
                }
            }

            // Update the last event time
            pending.insert(path, now);

            // Send the event
            let _ = event_tx.send(change_event);
        }
    }

    /// Checks if a path should be processed based on watch and ignore patterns.
    fn should_process_path(path: &Path, config: &WatcherConfig) -> bool {
        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

        // Check ignore patterns first
        for pattern in &config.ignore_patterns {
            if Self::matches_pattern(file_name, pattern) {
                return false;
            }
        }

        // Check watch patterns
        if config.watch_patterns.is_empty() {
            return true;
        }

        for pattern in &config.watch_patterns {
            if Self::matches_pattern(file_name, pattern) {
                return true;
            }
        }

        false
    }

    /// Simple pattern matching for file names (supports * wildcard).
    fn matches_pattern(name: &str, pattern: &str) -> bool {
        if pattern == "*" {
            return true;
        }

        if pattern.starts_with("*.") {
            let extension = &pattern[2..];
            return name.ends_with(extension);
        }

        if pattern.ends_with("*") {
            let prefix = &pattern[..pattern.len() - 1];
            return name.starts_with(prefix);
        }

        if pattern.contains('*') {
            let parts: Vec<&str> = pattern.split('*').collect();
            if parts.len() == 2 {
                return name.starts_with(parts[0]) && name.ends_with(parts[1]);
            }
        }

        name == pattern
    }
}

impl Default for SprintFileWatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for SprintFileWatcher {
    fn drop(&mut self) {
        // The watcher will be automatically stopped when dropped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pattern_matching() {
        assert!(SprintFileWatcher::matches_pattern("test.md", "*.md"));
        assert!(SprintFileWatcher::matches_pattern("test.md", "*"));
        assert!(!SprintFileWatcher::matches_pattern("test.md", "*.txt"));
        assert!(SprintFileWatcher::matches_pattern("test.tmp", "*.tmp"));
        assert!(SprintFileWatcher::matches_pattern(".test.swp", ".*.swp"));
    }

    #[test]
    fn test_should_process_path() {
        let config = WatcherConfig::default();

        assert!(SprintFileWatcher::should_process_path(
            Path::new("sprint.md"),
            &config
        ));

        assert!(!SprintFileWatcher::should_process_path(
            Path::new("test.tmp"),
            &config
        ));

        assert!(!SprintFileWatcher::should_process_path(
            Path::new(".test.swp"),
            &config
        ));
    }

    #[tokio::test]
    async fn test_watcher_creation() {
        let watcher = SprintFileWatcher::new();
        assert!(watcher.watcher.is_none());
    }
}
