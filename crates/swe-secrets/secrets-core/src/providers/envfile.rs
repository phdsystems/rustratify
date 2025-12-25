//! EnvFile parser with comment preservation
//!
//! Provides a structured representation of .env files that preserves:
//! - Comments (both standalone and inline)
//! - Empty lines
//! - Original formatting

use std::fmt;
use std::path::Path;

/// A line in an .env file
#[derive(Debug, Clone, PartialEq)]
pub enum EnvLine {
    /// A comment line (starts with #)
    Comment(String),
    /// An empty line
    Empty,
    /// A key-value pair with optional inline comment
    KeyValue {
        key: String,
        value: String,
        /// Original quote style used (None, Some('"'), Some('\''))
        quote: Option<char>,
        /// Inline comment after the value
        inline_comment: Option<String>,
    },
}

impl EnvLine {
    /// Create a new key-value line
    pub fn key_value(key: impl Into<String>, value: impl Into<String>) -> Self {
        EnvLine::KeyValue {
            key: key.into(),
            value: value.into(),
            quote: None,
            inline_comment: None,
        }
    }

    /// Create a key-value with double quotes
    pub fn key_value_quoted(key: impl Into<String>, value: impl Into<String>) -> Self {
        EnvLine::KeyValue {
            key: key.into(),
            value: value.into(),
            quote: Some('"'),
            inline_comment: None,
        }
    }

    /// Get the key if this is a KeyValue line
    pub fn key(&self) -> Option<&str> {
        match self {
            EnvLine::KeyValue { key, .. } => Some(key),
            _ => None,
        }
    }

    /// Get the value if this is a KeyValue line
    pub fn value(&self) -> Option<&str> {
        match self {
            EnvLine::KeyValue { value, .. } => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for EnvLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EnvLine::Comment(text) => write!(f, "{}", text),
            EnvLine::Empty => Ok(()),
            EnvLine::KeyValue {
                key,
                value,
                quote,
                inline_comment,
            } => {
                let formatted_value = match quote {
                    Some('"') => format!("\"{}\"", value.replace('\n', "\\n")),
                    Some('\'') => format!("'{}'", value),
                    Some(_) | None => {
                        // Quote if value contains special characters
                        if value.contains(' ')
                            || value.contains('#')
                            || value.contains('\n')
                            || value.contains('"')
                            || value.contains('\'')
                        {
                            format!("\"{}\"", value.replace('\n', "\\n").replace('"', "\\\""))
                        } else {
                            value.clone()
                        }
                    }
                };

                match inline_comment {
                    Some(comment) => write!(f, "{}={} {}", key, formatted_value, comment),
                    None => write!(f, "{}={}", key, formatted_value),
                }
            }
        }
    }
}

/// A parsed .env file that preserves structure
#[derive(Debug, Clone, Default)]
pub struct EnvFile {
    /// Lines in the file (preserves order and comments)
    lines: Vec<EnvLine>,
}

impl EnvFile {
    /// Create a new empty env file
    pub fn new() -> Self {
        Self { lines: Vec::new() }
    }

    /// Parse an env file from string content
    pub fn parse(content: &str) -> Self {
        let mut lines = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();

            if trimmed.is_empty() {
                lines.push(EnvLine::Empty);
            } else if trimmed.starts_with('#') {
                lines.push(EnvLine::Comment(line.to_string()));
            } else if let Some(pos) = line.find('=') {
                let key = line[..pos].trim().to_string();
                let rest = &line[pos + 1..];

                // Parse value and potential inline comment
                let (value, quote, inline_comment) = Self::parse_value(rest);

                if !key.is_empty() {
                    lines.push(EnvLine::KeyValue {
                        key,
                        value,
                        quote,
                        inline_comment,
                    });
                }
            }
            // Skip malformed lines
        }

        Self { lines }
    }

    /// Parse a value, handling quotes and inline comments
    fn parse_value(input: &str) -> (String, Option<char>, Option<String>) {
        let trimmed = input.trim_start();

        // Check for quoted value
        if trimmed.starts_with('"') {
            // Double-quoted value
            if let Some(end) = Self::find_closing_quote(trimmed, '"') {
                let value = trimmed[1..end].to_string();
                let value = value.replace("\\n", "\n").replace("\\\"", "\"");
                let rest = trimmed[end + 1..].trim();
                let inline_comment = if rest.starts_with('#') {
                    Some(rest.to_string())
                } else {
                    None
                };
                return (value, Some('"'), inline_comment);
            }
        } else if trimmed.starts_with('\'') {
            // Single-quoted value
            if let Some(end) = Self::find_closing_quote(trimmed, '\'') {
                let value = trimmed[1..end].to_string();
                let rest = trimmed[end + 1..].trim();
                let inline_comment = if rest.starts_with('#') {
                    Some(rest.to_string())
                } else {
                    None
                };
                return (value, Some('\''), inline_comment);
            }
        }

        // Unquoted value - look for inline comment
        if let Some(hash_pos) = trimmed.find(" #") {
            let value = trimmed[..hash_pos].trim().to_string();
            let comment = trimmed[hash_pos + 1..].to_string();
            (value, None, Some(comment))
        } else {
            (trimmed.to_string(), None, None)
        }
    }

    /// Find the closing quote position
    fn find_closing_quote(s: &str, quote: char) -> Option<usize> {
        let mut chars = s.chars().enumerate().skip(1);
        let mut escaped = false;

        while let Some((i, c)) = chars.next() {
            if escaped {
                escaped = false;
                continue;
            }
            if c == '\\' {
                escaped = true;
                continue;
            }
            if c == quote {
                return Some(i);
            }
        }
        None
    }

    /// Load an env file from disk
    pub fn load(path: impl AsRef<Path>) -> std::io::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        Ok(Self::parse(&content))
    }

    /// Save the env file to disk
    ///
    /// On Unix, uses atomic write (temp file + rename).
    /// On Windows, falls back to direct write if atomic fails (due to file locking issues).
    pub fn save(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        let path = path.as_ref();
        let content = self.to_string();

        // Try atomic write first (temp file + rename)
        let parent = path.parent().unwrap_or(Path::new("."));
        let temp_path = parent.join(format!(
            ".env.tmp.{}",
            std::process::id()
        ));

        // Write to temp file
        if let Err(e) = std::fs::write(&temp_path, &content) {
            // If temp write fails, try direct write
            tracing::warn!(
                error = %e,
                path = ?path,
                "Atomic write failed at temp file stage, trying direct write"
            );
            return self.save_direct(path, &content);
        }

        // Sync to ensure data is on disk
        if let Ok(file) = std::fs::File::open(&temp_path) {
            let _ = file.sync_all();
        }

        // Try atomic rename
        match std::fs::rename(&temp_path, path) {
            Ok(()) => {
                // Sync parent directory (optional but safer)
                if let Ok(dir) = std::fs::File::open(parent) {
                    let _ = dir.sync_all();
                }
                Ok(())
            }
            Err(e) => {
                // On Windows, rename often fails due to file locking
                // Fall back to direct write
                tracing::warn!(
                    error = %e,
                    path = ?path,
                    "Atomic rename failed, falling back to direct write"
                );

                // Clean up temp file
                let _ = std::fs::remove_file(&temp_path);

                // Try direct write
                self.save_direct(path, &content)
            }
        }
    }

    /// Direct write without atomic rename (fallback for Windows)
    fn save_direct(&self, path: &Path, content: &str) -> std::io::Result<()> {
        use std::fs::OpenOptions;
        use std::io::Write;

        // Open file with write and truncate
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)?;

        file.write_all(content.as_bytes())?;
        file.sync_all()?;

        Ok(())
    }

    /// Get a value by key
    pub fn get(&self, key: &str) -> Option<&str> {
        for line in &self.lines {
            if let EnvLine::KeyValue { key: k, value, .. } = line {
                if k == key {
                    return Some(value);
                }
            }
        }
        None
    }

    /// Check if a key exists
    pub fn has(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// Set a value (create or update)
    ///
    /// Returns the operation performed (Create or Update)
    pub fn set(&mut self, key: &str, value: &str) -> secrets_common::CrudOperation {
        // Check if key exists
        for line in &mut self.lines {
            if let EnvLine::KeyValue {
                key: k,
                value: v,
                quote,
                ..
            } = line
            {
                if k == key {
                    *v = value.to_string();
                    // Use double quotes if value contains special chars
                    if value.contains('\n') || value.contains(' ') || value.contains('#') {
                        *quote = Some('"');
                    }
                    return secrets_common::CrudOperation::Update;
                }
            }
        }

        // Key doesn't exist, add it
        let needs_quotes =
            value.contains('\n') || value.contains(' ') || value.contains('#') || value.is_empty();
        self.lines.push(EnvLine::KeyValue {
            key: key.to_string(),
            value: value.to_string(),
            quote: if needs_quotes { Some('"') } else { None },
            inline_comment: None,
        });

        secrets_common::CrudOperation::Create
    }

    /// Delete a key
    ///
    /// Returns true if the key was found and deleted
    pub fn delete(&mut self, key: &str) -> bool {
        let original_len = self.lines.len();
        self.lines.retain(|line| {
            if let EnvLine::KeyValue { key: k, .. } = line {
                k != key
            } else {
                true
            }
        });
        self.lines.len() < original_len
    }

    /// List all keys
    pub fn keys(&self) -> Vec<&str> {
        self.lines
            .iter()
            .filter_map(|line| line.key())
            .collect()
    }

    /// Get all key-value pairs
    pub fn entries(&self) -> Vec<(&str, &str)> {
        self.lines
            .iter()
            .filter_map(|line| match line {
                EnvLine::KeyValue { key, value, .. } => Some((key.as_str(), value.as_str())),
                _ => None,
            })
            .collect()
    }
}

impl fmt::Display for EnvFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, line) in self.lines.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{}", line)?;
        }
        // Ensure file ends with newline
        if !self.lines.is_empty() {
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple() {
        let content = "KEY1=value1\nKEY2=value2";
        let env = EnvFile::parse(content);

        assert_eq!(env.get("KEY1"), Some("value1"));
        assert_eq!(env.get("KEY2"), Some("value2"));
    }

    #[test]
    fn test_parse_with_comments() {
        let content = "# Header comment\nKEY1=value1\n# Middle comment\nKEY2=value2";
        let env = EnvFile::parse(content);

        assert_eq!(env.get("KEY1"), Some("value1"));
        assert_eq!(env.get("KEY2"), Some("value2"));
        assert_eq!(env.lines.len(), 4);
    }

    #[test]
    fn test_parse_with_quotes() {
        let content = "KEY1=\"quoted value\"\nKEY2='single quoted'";
        let env = EnvFile::parse(content);

        assert_eq!(env.get("KEY1"), Some("quoted value"));
        assert_eq!(env.get("KEY2"), Some("single quoted"));
    }

    #[test]
    fn test_parse_with_newlines() {
        let content = "KEY1=\"line1\\nline2\"";
        let env = EnvFile::parse(content);

        assert_eq!(env.get("KEY1"), Some("line1\nline2"));
    }

    #[test]
    fn test_set_create() {
        let mut env = EnvFile::new();
        let op = env.set("NEW_KEY", "new_value");

        assert_eq!(op, secrets_common::CrudOperation::Create);
        assert_eq!(env.get("NEW_KEY"), Some("new_value"));
    }

    #[test]
    fn test_set_update() {
        let content = "KEY1=original";
        let mut env = EnvFile::parse(content);
        let op = env.set("KEY1", "updated");

        assert_eq!(op, secrets_common::CrudOperation::Update);
        assert_eq!(env.get("KEY1"), Some("updated"));
    }

    #[test]
    fn test_delete() {
        let content = "KEY1=value1\nKEY2=value2";
        let mut env = EnvFile::parse(content);

        assert!(env.delete("KEY1"));
        assert!(!env.has("KEY1"));
        assert!(env.has("KEY2"));
        assert!(!env.delete("NONEXISTENT"));
    }

    #[test]
    fn test_preserve_comments() {
        let content = "# Header\nKEY1=value1\n# Footer";
        let env = EnvFile::parse(content);
        let output = env.to_string();

        assert!(output.contains("# Header"));
        assert!(output.contains("# Footer"));
        assert!(output.contains("KEY1=value1"));
    }

    #[test]
    fn test_roundtrip() {
        let content = "# Config file\n\nKEY1=value1\nKEY2=\"quoted value\"\n# Comment\nKEY3=value3\n";
        let env = EnvFile::parse(content);
        let output = env.to_string();

        // Re-parse and verify
        let env2 = EnvFile::parse(&output);
        assert_eq!(env.get("KEY1"), env2.get("KEY1"));
        assert_eq!(env.get("KEY2"), env2.get("KEY2"));
        assert_eq!(env.get("KEY3"), env2.get("KEY3"));
    }

    #[test]
    fn test_keys() {
        let content = "KEY1=v1\n# comment\nKEY2=v2\nKEY3=v3";
        let env = EnvFile::parse(content);
        let keys = env.keys();

        assert_eq!(keys.len(), 3);
        assert!(keys.contains(&"KEY1"));
        assert!(keys.contains(&"KEY2"));
        assert!(keys.contains(&"KEY3"));
    }
}
