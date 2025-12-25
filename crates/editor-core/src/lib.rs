//! Editor Core - File management and search functionality

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchMatch {
    pub path: String,
    pub line: usize,
    pub column: usize,
    pub content: String,
    pub context_before: Vec<String>,
    pub context_after: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BufferInfo {
    pub path: String,
    pub content: String,
    pub modified: bool,
    pub language: Option<String>,
}

pub struct FileManager {
    buffers: Arc<Mutex<HashMap<String, BufferInfo>>>,
}

impl FileManager {
    pub fn new() -> Self {
        Self {
            buffers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn open(&self, path: &str) -> Result<BufferInfo, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        let info = BufferInfo {
            path: path.to_string(),
            content,
            modified: false,
            language: detect_language(path),
        };

        let mut buffers = self.buffers.lock().unwrap();
        buffers.insert(path.to_string(), info.clone());

        Ok(info)
    }

    pub fn save(&self, path: &str, content: &str) -> Result<(), String> {
        std::fs::write(path, content)
            .map_err(|e| format!("Failed to write file: {}", e))?;

        let mut buffers = self.buffers.lock().unwrap();
        if let Some(buffer) = buffers.get_mut(path) {
            buffer.content = content.to_string();
            buffer.modified = false;
        }

        Ok(())
    }

    pub fn update(&self, path: &str, content: &str) -> Result<(), String> {
        let mut buffers = self.buffers.lock().unwrap();
        if let Some(buffer) = buffers.get_mut(path) {
            buffer.content = content.to_string();
            buffer.modified = true;
            Ok(())
        } else {
            Err("Buffer not found".to_string())
        }
    }

    pub fn close(&self, path: &str) -> Result<(), String> {
        let mut buffers = self.buffers.lock().unwrap();
        buffers.remove(path);
        Ok(())
    }

    pub fn get_info(&self, path: &str) -> Option<BufferInfo> {
        let buffers = self.buffers.lock().unwrap();
        buffers.get(path).cloned()
    }
}

impl Default for FileManager {
    fn default() -> Self {
        Self::new()
    }
}

pub struct FileSearch;

impl FileSearch {
    pub fn new() -> Self {
        Self
    }

    pub fn search(&self, root: &str, query: &str, case_sensitive: bool) -> Vec<SearchMatch> {
        let mut matches = Vec::new();
        Self::search_dir(root, query, case_sensitive, &mut matches);
        matches
    }

    fn search_dir(dir: &str, query: &str, case_sensitive: bool, matches: &mut Vec<SearchMatch>) {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();
                if path.is_dir() {
                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                        if !name.starts_with('.') && name != "node_modules" && name != "target" {
                            Self::search_dir(path.to_str().unwrap_or(""), query, case_sensitive, matches);
                        }
                    }
                } else if let Ok(content) = std::fs::read_to_string(&path) {
                    for (line_num, line) in content.lines().enumerate() {
                        let found = if case_sensitive {
                            line.contains(query)
                        } else {
                            line.to_lowercase().contains(&query.to_lowercase())
                        };

                        if found {
                            if let Some(col) = if case_sensitive {
                                line.find(query)
                            } else {
                                line.to_lowercase().find(&query.to_lowercase())
                            } {
                                matches.push(SearchMatch {
                                    path: path.to_string_lossy().to_string(),
                                    line: line_num + 1,
                                    column: col + 1,
                                    content: line.to_string(),
                                    context_before: Vec::new(),
                                    context_after: Vec::new(),
                                });
                            }
                        }
                    }
                }
            }
        }
    }
}

impl Default for FileSearch {
    fn default() -> Self {
        Self::new()
    }
}

fn detect_language(path: &str) -> Option<String> {
    let ext = PathBuf::from(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())?;

    match ext.as_str() {
        "rs" => Some("rust".to_string()),
        "ts" | "tsx" => Some("typescript".to_string()),
        "js" | "jsx" => Some("javascript".to_string()),
        "py" => Some("python".to_string()),
        "go" => Some("go".to_string()),
        "java" => Some("java".to_string()),
        "c" | "h" => Some("c".to_string()),
        "cpp" | "hpp" | "cc" => Some("cpp".to_string()),
        "json" => Some("json".to_string()),
        "toml" => Some("toml".to_string()),
        "yaml" | "yml" => Some("yaml".to_string()),
        "md" => Some("markdown".to_string()),
        "html" => Some("html".to_string()),
        "css" => Some("css".to_string()),
        _ => None,
    }
}
