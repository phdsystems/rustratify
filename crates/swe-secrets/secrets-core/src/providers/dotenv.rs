//! .env file secret provider with CRUD support
//!
//! This provider reads and writes secrets from .env files,
//! preserving comments and formatting.

use super::envfile::EnvFile;
use secrets_common::{
    CrudOperation, Secret, SecretKey, SecretSource, SecretValue, SecretWriteResult, SecretsError,
    SecretsResult,
};
use secrets_spi::SecretProvider;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

/// Secret provider that reads from and writes to .env files
///
/// Supports full CRUD operations:
/// - **Create**: Add new secrets to the file
/// - **Read**: Get secrets from the file
/// - **Update**: Modify existing secrets
/// - **Delete**: Remove secrets from the file
///
/// All operations preserve comments and formatting in the file.
#[derive(Debug)]
pub struct DotEnvProvider {
    /// Path to the .env file
    path: PathBuf,
    /// Parsed env file with structure preservation
    env_file: RwLock<EnvFile>,
}

impl DotEnvProvider {
    /// Create a provider from a specific .env file path
    ///
    /// # Errors
    ///
    /// Returns an error if the file doesn't exist or can't be read.
    pub fn new(path: impl AsRef<Path>) -> SecretsResult<Self> {
        let path = path.as_ref().to_path_buf();
        let env_file = EnvFile::load(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                SecretsError::NotFound(format!(".env file not found: {}", path.display()))
            } else {
                SecretsError::Io(e)
            }
        })?;

        Ok(Self {
            path,
            env_file: RwLock::new(env_file),
        })
    }

    /// Create a provider for a new .env file (creates empty file if not exists)
    ///
    /// Use this when you want to create a new .env file or work with
    /// a potentially non-existent file.
    pub fn new_or_create(path: impl AsRef<Path>) -> SecretsResult<Self> {
        let path = path.as_ref().to_path_buf();

        let env_file = if path.exists() {
            EnvFile::load(&path).map_err(SecretsError::Io)?
        } else {
            // Create parent directories if needed
            if let Some(parent) = path.parent() {
                if !parent.exists() {
                    std::fs::create_dir_all(parent).map_err(SecretsError::Io)?;
                }
            }
            // Create empty file
            std::fs::write(&path, "").map_err(SecretsError::Io)?;
            EnvFile::new()
        };

        Ok(Self {
            path,
            env_file: RwLock::new(env_file),
        })
    }

    /// Create a provider from the default .env file in the current directory
    pub fn from_default() -> SecretsResult<Self> {
        Self::new(".env")
    }

    /// Try to create from default, returning None if file doesn't exist
    pub fn try_from_default() -> Option<Self> {
        Self::from_default().ok()
    }

    /// Get the path to the .env file
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reload the .env file from disk
    pub fn reload(&self) -> SecretsResult<()> {
        let env_file = EnvFile::load(&self.path).map_err(SecretsError::Io)?;
        let mut guard = self.env_file.write().map_err(|_| {
            SecretsError::PersistenceFailed("Failed to acquire write lock".to_string())
        })?;
        *guard = env_file;
        Ok(())
    }

    /// Save the current state to disk
    fn save(&self) -> SecretsResult<()> {
        let guard = self.env_file.read().map_err(|_| {
            SecretsError::PersistenceFailed("Failed to acquire read lock".to_string())
        })?;
        guard.save(&self.path).map_err(|e| {
            SecretsError::PersistenceFailed(format!("Failed to save .env file: {}", e))
        })?;
        Ok(())
    }

    /// Create the secret source for this provider
    fn source(&self) -> SecretSource {
        SecretSource::DotEnv(self.path.clone())
    }

    /// Legacy parse method for compatibility
    pub fn parse_dotenv(content: &str) -> std::collections::HashMap<String, String> {
        let env_file = EnvFile::parse(content);
        env_file
            .entries()
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }
}

impl SecretProvider for DotEnvProvider {
    fn name(&self) -> &str {
        "dotenv"
    }

    fn is_configured(&self) -> bool {
        self.path.exists()
    }

    fn get(&self, key: &SecretKey) -> SecretsResult<Option<Secret>> {
        let guard = self.env_file.read().map_err(|_| {
            SecretsError::PersistenceFailed("Failed to acquire read lock".to_string())
        })?;

        match guard.get(key.name()) {
            Some(value) if !value.is_empty() => {
                tracing::debug!(provider = "dotenv", key = %key, "Secret found");
                Ok(Some(Secret::new(
                    key.clone(),
                    SecretValue::new(value),
                    self.source(),
                )))
            }
            Some(_) => {
                tracing::debug!(provider = "dotenv", key = %key, "Secret is empty");
                Ok(None)
            }
            None => {
                tracing::debug!(provider = "dotenv", key = %key, "Secret not found");
                Ok(None)
            }
        }
    }

    fn has(&self, key: &SecretKey) -> bool {
        let guard = match self.env_file.read() {
            Ok(g) => g,
            Err(_) => return false,
        };
        guard
            .get(key.name())
            .map(|v| !v.is_empty())
            .unwrap_or(false)
    }

    fn list_keys(&self) -> SecretsResult<Vec<SecretKey>> {
        let guard = self.env_file.read().map_err(|_| {
            SecretsError::PersistenceFailed("Failed to acquire read lock".to_string())
        })?;
        Ok(guard.keys().into_iter().map(SecretKey::new).collect())
    }

    fn priority(&self) -> u32 {
        // .env files have medium priority
        150
    }

    fn refresh(&self) -> SecretsResult<()> {
        self.reload()
    }

    fn supports_write(&self) -> bool {
        true
    }

    fn create(&self, key: &SecretKey, value: &SecretValue) -> SecretsResult<SecretWriteResult> {
        let mut guard = self.env_file.write().map_err(|_| {
            SecretsError::PersistenceFailed("Failed to acquire write lock".to_string())
        })?;

        // Check if key already exists
        if guard.has(key.name()) {
            return Err(SecretsError::AlreadyExists(format!(
                "Secret '{}' already exists in {}",
                key,
                self.path.display()
            )));
        }

        // Create the secret
        guard.set(key.name(), value.expose());
        drop(guard); // Release lock before saving

        // Save to disk
        self.save()?;

        tracing::info!(provider = "dotenv", key = %key, "Secret created");
        Ok(SecretWriteResult::new(
            key.clone(),
            CrudOperation::Create,
            self.source(),
        ))
    }

    fn update(&self, key: &SecretKey, value: &SecretValue) -> SecretsResult<SecretWriteResult> {
        let mut guard = self.env_file.write().map_err(|_| {
            SecretsError::PersistenceFailed("Failed to acquire write lock".to_string())
        })?;

        // Check if key exists
        if !guard.has(key.name()) {
            return Err(SecretsError::NotFound(format!(
                "Secret '{}' not found in {}",
                key,
                self.path.display()
            )));
        }

        // Update the secret
        guard.set(key.name(), value.expose());
        drop(guard); // Release lock before saving

        // Save to disk
        self.save()?;

        tracing::info!(provider = "dotenv", key = %key, "Secret updated");
        Ok(SecretWriteResult::new(
            key.clone(),
            CrudOperation::Update,
            self.source(),
        ))
    }

    fn set(&self, key: &SecretKey, value: &SecretValue) -> SecretsResult<SecretWriteResult> {
        let mut guard = self.env_file.write().map_err(|_| {
            SecretsError::PersistenceFailed("Failed to acquire write lock".to_string())
        })?;

        let operation = guard.set(key.name(), value.expose());
        drop(guard); // Release lock before saving

        // Save to disk
        self.save()?;

        tracing::info!(provider = "dotenv", key = %key, op = %operation, "Secret set");
        Ok(SecretWriteResult::new(key.clone(), operation, self.source()))
    }

    fn delete(&self, key: &SecretKey) -> SecretsResult<SecretWriteResult> {
        let mut guard = self.env_file.write().map_err(|_| {
            SecretsError::PersistenceFailed("Failed to acquire write lock".to_string())
        })?;

        // Check if key exists
        if !guard.delete(key.name()) {
            return Err(SecretsError::NotFound(format!(
                "Secret '{}' not found in {}",
                key,
                self.path.display()
            )));
        }
        drop(guard); // Release lock before saving

        // Save to disk
        self.save()?;

        tracing::info!(provider = "dotenv", key = %key, "Secret deleted");
        Ok(SecretWriteResult::new(
            key.clone(),
            CrudOperation::Delete,
            self.source(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_env(content: &str) -> (TempDir, PathBuf) {
        let temp_dir = TempDir::new().unwrap();
        let env_path = temp_dir.path().join(".env");
        std::fs::write(&env_path, content).unwrap();
        (temp_dir, env_path)
    }

    #[test]
    fn test_new_provider() {
        let (_temp, path) = create_test_env("KEY1=value1\nKEY2=value2");
        let provider = DotEnvProvider::new(&path).unwrap();

        assert_eq!(provider.get(&SecretKey::new("KEY1")).unwrap().unwrap().value.expose(), "value1");
        assert_eq!(provider.get(&SecretKey::new("KEY2")).unwrap().unwrap().value.expose(), "value2");
    }

    #[test]
    fn test_new_or_create() {
        let temp_dir = TempDir::new().unwrap();
        let env_path = temp_dir.path().join("subdir").join(".env");

        // File doesn't exist yet
        assert!(!env_path.exists());

        let provider = DotEnvProvider::new_or_create(&env_path).unwrap();

        // File should now exist
        assert!(env_path.exists());

        // Should be able to create secrets
        provider.create(&SecretKey::new("NEW_KEY"), &SecretValue::new("new_value")).unwrap();
        assert_eq!(provider.get(&SecretKey::new("NEW_KEY")).unwrap().unwrap().value.expose(), "new_value");
    }

    #[test]
    fn test_create_secret() {
        let (_temp, path) = create_test_env("EXISTING=value");
        let provider = DotEnvProvider::new(&path).unwrap();

        // Create new secret
        let result = provider.create(&SecretKey::new("NEW_KEY"), &SecretValue::new("new_value")).unwrap();
        assert_eq!(result.operation, CrudOperation::Create);

        // Verify it exists
        assert_eq!(provider.get(&SecretKey::new("NEW_KEY")).unwrap().unwrap().value.expose(), "new_value");

        // Verify persisted to disk
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("NEW_KEY=new_value"));
    }

    #[test]
    fn test_create_already_exists() {
        let (_temp, path) = create_test_env("EXISTING=value");
        let provider = DotEnvProvider::new(&path).unwrap();

        // Try to create existing secret
        let result = provider.create(&SecretKey::new("EXISTING"), &SecretValue::new("new_value"));
        assert!(matches!(result, Err(SecretsError::AlreadyExists(_))));
    }

    #[test]
    fn test_update_secret() {
        let (_temp, path) = create_test_env("EXISTING=original");
        let provider = DotEnvProvider::new(&path).unwrap();

        // Update existing secret
        let result = provider.update(&SecretKey::new("EXISTING"), &SecretValue::new("updated")).unwrap();
        assert_eq!(result.operation, CrudOperation::Update);

        // Verify updated
        assert_eq!(provider.get(&SecretKey::new("EXISTING")).unwrap().unwrap().value.expose(), "updated");
    }

    #[test]
    fn test_update_not_found() {
        let (_temp, path) = create_test_env("EXISTING=value");
        let provider = DotEnvProvider::new(&path).unwrap();

        // Try to update non-existent secret
        let result = provider.update(&SecretKey::new("NONEXISTENT"), &SecretValue::new("value"));
        assert!(matches!(result, Err(SecretsError::NotFound(_))));
    }

    #[test]
    fn test_set_creates() {
        let (_temp, path) = create_test_env("");
        let provider = DotEnvProvider::new(&path).unwrap();

        let result = provider.set(&SecretKey::new("NEW_KEY"), &SecretValue::new("value")).unwrap();
        assert_eq!(result.operation, CrudOperation::Create);
    }

    #[test]
    fn test_set_updates() {
        let (_temp, path) = create_test_env("EXISTING=original");
        let provider = DotEnvProvider::new(&path).unwrap();

        let result = provider.set(&SecretKey::new("EXISTING"), &SecretValue::new("updated")).unwrap();
        assert_eq!(result.operation, CrudOperation::Update);
    }

    #[test]
    fn test_delete_secret() {
        let (_temp, path) = create_test_env("KEY1=value1\nKEY2=value2");
        let provider = DotEnvProvider::new(&path).unwrap();

        // Delete secret
        let result = provider.delete(&SecretKey::new("KEY1")).unwrap();
        assert_eq!(result.operation, CrudOperation::Delete);

        // Verify deleted
        assert!(provider.get(&SecretKey::new("KEY1")).unwrap().is_none());
        assert!(provider.get(&SecretKey::new("KEY2")).unwrap().is_some());

        // Verify persisted
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(!content.contains("KEY1"));
        assert!(content.contains("KEY2"));
    }

    #[test]
    fn test_delete_not_found() {
        let (_temp, path) = create_test_env("EXISTING=value");
        let provider = DotEnvProvider::new(&path).unwrap();

        let result = provider.delete(&SecretKey::new("NONEXISTENT"));
        assert!(matches!(result, Err(SecretsError::NotFound(_))));
    }

    #[test]
    fn test_preserves_comments() {
        let content = "# Header comment\nKEY1=value1\n# Middle comment\nKEY2=value2\n";
        let (_temp, path) = create_test_env(content);
        let provider = DotEnvProvider::new(&path).unwrap();

        // Update a key
        provider.update(&SecretKey::new("KEY1"), &SecretValue::new("updated")).unwrap();

        // Check comments are preserved
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(saved.contains("# Header comment"));
        assert!(saved.contains("# Middle comment"));
        assert!(saved.contains("KEY1=updated"));
    }

    #[test]
    fn test_supports_write() {
        let (_temp, path) = create_test_env("");
        let provider = DotEnvProvider::new(&path).unwrap();

        assert!(provider.supports_write());
    }

    #[test]
    fn test_refresh() {
        let (_temp, path) = create_test_env("KEY1=original");
        let provider = DotEnvProvider::new(&path).unwrap();

        // Modify file externally
        std::fs::write(&path, "KEY1=modified\n").unwrap();

        // Refresh
        provider.refresh().unwrap();

        // Verify updated
        assert_eq!(provider.get(&SecretKey::new("KEY1")).unwrap().unwrap().value.expose(), "modified");
    }

    #[test]
    fn test_list_keys() {
        let (_temp, path) = create_test_env("KEY1=v1\nKEY2=v2\nKEY3=v3");
        let provider = DotEnvProvider::new(&path).unwrap();

        let keys = provider.list_keys().unwrap();
        assert_eq!(keys.len(), 3);
        assert!(keys.iter().any(|k| k.name() == "KEY1"));
        assert!(keys.iter().any(|k| k.name() == "KEY2"));
        assert!(keys.iter().any(|k| k.name() == "KEY3"));
    }

    #[test]
    fn test_quoted_values() {
        let (_temp, path) = create_test_env("");
        let provider = DotEnvProvider::new(&path).unwrap();

        // Create secret with spaces
        provider.create(&SecretKey::new("SPACED"), &SecretValue::new("hello world")).unwrap();

        // Verify persisted with quotes
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("SPACED=\"hello world\""));

        // Verify can read back
        assert_eq!(provider.get(&SecretKey::new("SPACED")).unwrap().unwrap().value.expose(), "hello world");
    }

    #[test]
    fn test_multiline_values() {
        let (_temp, path) = create_test_env("");
        let provider = DotEnvProvider::new(&path).unwrap();

        // Create secret with newline
        provider.create(&SecretKey::new("MULTILINE"), &SecretValue::new("line1\nline2")).unwrap();

        // Verify persisted with escaped newline
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("MULTILINE=\"line1\\nline2\""));

        // Verify can read back
        assert_eq!(provider.get(&SecretKey::new("MULTILINE")).unwrap().unwrap().value.expose(), "line1\nline2");
    }
}
