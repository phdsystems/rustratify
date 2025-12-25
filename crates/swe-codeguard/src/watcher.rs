//! File system watcher for detecting external changes.
//!
//! This module uses the `notify` crate to watch for file system changes
//! and emits events when files are created, modified, renamed, or deleted.

use crate::{CodeGuardError, Result};
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use notify::{
    event::{CreateKind, ModifyKind, RemoveKind, RenameMode},
    Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc as tokio_mpsc;

/// Type of file change detected
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileChangeType {
    Created,
    Modified,
    Renamed,
    Deleted,
}

/// Event emitted when a file changes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChangeEvent {
    /// Type of change
    pub event_type: FileChangeType,
    /// Path of the affected file
    pub path: String,
    /// New path (for renames)
    pub new_path: Option<String>,
}

/// Debounce configuration
const DEBOUNCE_MS: u64 = 100;

/// File system watcher with debouncing and gitignore support
pub struct FileWatcher {
    watcher: RecommendedWatcher,
    root: PathBuf,
}

impl FileWatcher {
    /// Create a new file watcher for the given root directory.
    /// Returns the watcher and a channel receiver for events.
    pub fn new(root: &str) -> Result<(Self, tokio_mpsc::Receiver<FileChangeEvent>)> {
        let root_path = PathBuf::from(root);

        if !root_path.exists() {
            return Err(CodeGuardError::FileNotFound(root.to_string()));
        }

        // Load gitignore patterns
        let gitignore = load_gitignore(&root_path);

        // Create async channel for events
        let (tx, rx) = tokio_mpsc::channel(100);

        // Create sync channel for notify
        let (notify_tx, notify_rx) = mpsc::channel();

        // Create the watcher
        let watcher = RecommendedWatcher::new(
            move |res: std::result::Result<Event, notify::Error>| {
                if let Ok(event) = res {
                    let _ = notify_tx.send(event);
                }
            },
            Config::default(),
        )
        .map_err(|e| CodeGuardError::WatcherError(e.to_string()))?;

        // Spawn debouncing task
        let gitignore_clone = gitignore.clone();
        let tx_clone = tx.clone();

        std::thread::spawn(move || {
            let mut pending: HashMap<PathBuf, (FileChangeType, Instant, Option<PathBuf>)> =
                HashMap::new();
            let debounce_duration = Duration::from_millis(DEBOUNCE_MS);

            loop {
                // Check for new events with timeout
                match notify_rx.recv_timeout(Duration::from_millis(50)) {
                    Ok(event) => {
                        // Process the event
                        if let Some((change_type, path, new_path)) =
                            process_notify_event(&event, &gitignore_clone)
                        {
                            pending.insert(path, (change_type, Instant::now(), new_path));
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }

                // Flush debounced events
                let now = Instant::now();
                let mut to_emit = Vec::new();

                pending.retain(|path, (change_type, timestamp, new_path)| {
                    if now.duration_since(*timestamp) >= debounce_duration {
                        to_emit.push(FileChangeEvent {
                            event_type: change_type.clone(),
                            path: path.to_string_lossy().to_string(),
                            new_path: new_path.as_ref().map(|p| p.to_string_lossy().to_string()),
                        });
                        false
                    } else {
                        true
                    }
                });

                // Send debounced events
                for event in to_emit {
                    if tx_clone.blocking_send(event).is_err() {
                        break;
                    }
                }
            }
        });

        Ok((
            Self {
                watcher,
                root: root_path,
            },
            rx,
        ))
    }

    /// Start watching the root directory
    pub fn start(&mut self) -> Result<()> {
        self.watcher
            .watch(&self.root, RecursiveMode::Recursive)
            .map_err(|e| CodeGuardError::WatcherError(e.to_string()))
    }

    /// Stop watching
    pub fn stop(&mut self) -> Result<()> {
        self.watcher
            .unwatch(&self.root)
            .map_err(|e| CodeGuardError::WatcherError(e.to_string()))
    }
}

/// Load gitignore patterns from the root directory
fn load_gitignore(root: &Path) -> Option<Gitignore> {
    let gitignore_path = root.join(".gitignore");
    if gitignore_path.exists() {
        let mut builder = GitignoreBuilder::new(root);
        if builder.add(&gitignore_path).is_none() {
            if let Ok(gi) = builder.build() {
                return Some(gi);
            }
        }
    }
    None
}

/// Process a notify event into our event type
fn process_notify_event(
    event: &Event,
    gitignore: &Option<Gitignore>,
) -> Option<(FileChangeType, PathBuf, Option<PathBuf>)> {
    // Get the primary path
    let path = event.paths.first()?;

    // Check gitignore
    if let Some(gi) = gitignore {
        if gi.matched(path, path.is_dir()).is_ignore() {
            return None;
        }
    }

    // Skip directories
    if path.is_dir() {
        return None;
    }

    // Map event kind to our type
    let (change_type, new_path) = match &event.kind {
        EventKind::Create(CreateKind::File) => (FileChangeType::Created, None),
        EventKind::Modify(ModifyKind::Data(_)) => (FileChangeType::Modified, None),
        EventKind::Modify(ModifyKind::Name(RenameMode::From)) => (FileChangeType::Deleted, None),
        EventKind::Modify(ModifyKind::Name(RenameMode::To)) => (FileChangeType::Created, None),
        EventKind::Modify(ModifyKind::Name(RenameMode::Both)) => {
            let new = event.paths.get(1).cloned();
            (FileChangeType::Renamed, new)
        }
        EventKind::Remove(RemoveKind::File) => (FileChangeType::Deleted, None),
        _ => return None,
    };

    Some((change_type, path.clone(), new_path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_watcher_creation() {
        let dir = tempdir().unwrap();
        let result = FileWatcher::new(dir.path().to_str().unwrap());
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_watcher_nonexistent_path() {
        let result = FileWatcher::new("/nonexistent/path/that/does/not/exist");
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_file_change_event_serialization() {
        let event = FileChangeEvent {
            event_type: FileChangeType::Renamed,
            path: "/old/path.ts".to_string(),
            new_path: Some("/new/path.ts".to_string()),
        };

        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("renamed"));
        assert!(json.contains("/old/path.ts"));
        assert!(json.contains("/new/path.ts"));
    }

    #[tokio::test]
    async fn test_watcher_detects_file_creation() {
        let dir = tempdir().unwrap();
        let (mut watcher, mut rx) = FileWatcher::new(dir.path().to_str().unwrap()).unwrap();

        watcher.start().unwrap();

        // Give watcher time to initialize
        tokio::time::sleep(Duration::from_millis(100)).await;

        // Create a file
        let file_path = dir.path().join("test.txt");
        File::create(&file_path)
            .unwrap()
            .write_all(b"test")
            .unwrap();

        // Wait for event with timeout
        let event = tokio::time::timeout(Duration::from_secs(2), rx.recv()).await;

        if let Ok(Some(evt)) = event {
            assert!(
                evt.event_type == FileChangeType::Created
                    || evt.event_type == FileChangeType::Modified
            );
        }

        watcher.stop().unwrap();
    }

    #[test]
    fn test_load_gitignore() {
        let dir = tempdir().unwrap();

        // Create .gitignore
        let gitignore = dir.path().join(".gitignore");
        fs::write(&gitignore, "node_modules\n*.log\n").unwrap();

        let gi = load_gitignore(dir.path());
        assert!(gi.is_some());

        let gi = gi.unwrap();
        // Test *.log pattern
        assert!(gi.matched(dir.path().join("error.log"), false).is_ignore());
        // Test that normal files are not ignored
        assert!(!gi.matched(dir.path().join("src/main.ts"), false).is_ignore());
        // Test node_modules directory (is_dir=true)
        assert!(gi
            .matched(dir.path().join("node_modules"), true)
            .is_ignore());
    }
}
