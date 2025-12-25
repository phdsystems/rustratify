//! Terminal Settings Implementation - file-based settings persistence
//!
//! This is Layer 4 (L4) of the SEA pattern implementation.

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use terminal_common::{TerminalSettings, TerminalTheme};
use terminal_spi::TerminalSettingsProvider;

/// File-based settings provider
///
/// Persists terminal settings to a TOML file.
/// Settings are cached in memory and synchronized to disk on updates.
pub struct FileSettingsProvider {
    /// Path to the settings file
    file_path: PathBuf,
    /// Current settings (cached in memory)
    settings: Arc<RwLock<TerminalSettings>>,
}

impl FileSettingsProvider {
    /// Create a new file settings provider
    ///
    /// # Arguments
    /// * `file_path` - Path to the settings TOML file
    ///
    /// If the file doesn't exist, default settings will be used and
    /// the file will be created on the first update.
    pub fn new(file_path: impl Into<PathBuf>) -> Self {
        let file_path = file_path.into();
        let settings = Self::load_from_file(&file_path);

        Self {
            file_path,
            settings: Arc::new(RwLock::new(settings)),
        }
    }

    /// Load settings from file, or return defaults if file doesn't exist
    fn load_from_file(path: &PathBuf) -> TerminalSettings {
        if !path.exists() {
            tracing::debug!("Settings file not found at {:?}, using defaults", path);
            return TerminalSettings::default();
        }

        match fs::read_to_string(path) {
            Ok(content) => match toml::from_str(&content) {
                Ok(settings) => {
                    tracing::info!("Loaded settings from {:?}", path);
                    settings
                }
                Err(e) => {
                    tracing::warn!(
                        "Failed to parse settings file {:?}: {}. Using defaults.",
                        path,
                        e
                    );
                    TerminalSettings::default()
                }
            },
            Err(e) => {
                tracing::warn!(
                    "Failed to read settings file {:?}: {}. Using defaults.",
                    path,
                    e
                );
                TerminalSettings::default()
            }
        }
    }

    /// Save settings to file
    fn save_to_file(&self, settings: &TerminalSettings) -> Result<(), String> {
        // Create parent directory if it doesn't exist
        if let Some(parent) = self.file_path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                format!("Failed to create settings directory: {}", e)
            })?;
        }

        // Serialize to TOML
        let toml_content = toml::to_string_pretty(settings)
            .map_err(|e| format!("Failed to serialize settings: {}", e))?;

        // Write to file
        fs::write(&self.file_path, toml_content)
            .map_err(|e| format!("Failed to write settings file: {}", e))?;

        tracing::info!("Saved settings to {:?}", self.file_path);
        Ok(())
    }

    /// Get the file path
    pub fn file_path(&self) -> &PathBuf {
        &self.file_path
    }
}

impl TerminalSettingsProvider for FileSettingsProvider {
    fn get_settings(&self) -> TerminalSettings {
        self.settings
            .read()
            .expect("Settings lock poisoned")
            .clone()
    }

    fn update_settings(&mut self, settings: TerminalSettings) -> Result<(), String> {
        // Save to file first
        self.save_to_file(&settings)?;

        // Update in-memory cache
        *self.settings.write().expect("Settings lock poisoned") = settings;

        Ok(())
    }

    fn available_themes(&self) -> Vec<TerminalTheme> {
        vec![TerminalTheme::dark(), TerminalTheme::light()]
    }

    fn reset_to_defaults(&mut self) {
        let defaults = TerminalSettings::default();
        *self.settings.write().expect("Settings lock poisoned") = defaults;
    }
}

impl Default for FileSettingsProvider {
    fn default() -> Self {
        // Default to ~/.config/swe-studio/terminal-settings.toml
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("swe-studio");
        let file_path = config_dir.join("terminal-settings.toml");

        Self::new(file_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_file_settings_provider_new() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("settings.toml");

        let provider = FileSettingsProvider::new(&file_path);
        let settings = provider.get_settings();

        // Should get defaults when file doesn't exist
        assert_eq!(settings.appearance.font_size, 12.0);
    }

    #[test]
    fn test_file_settings_provider_update() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("settings.toml");

        let mut provider = FileSettingsProvider::new(&file_path);
        let mut settings = provider.get_settings();

        // Update settings
        settings.appearance.font_size = 14.0;
        provider.update_settings(settings.clone()).unwrap();

        // Verify file was created
        assert!(file_path.exists());

        // Reload and verify
        let provider2 = FileSettingsProvider::new(&file_path);
        let loaded = provider2.get_settings();
        assert_eq!(loaded.appearance.font_size, 14.0);
    }

    #[test]
    fn test_available_themes() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("settings.toml");

        let provider = FileSettingsProvider::new(&file_path);
        let themes = provider.available_themes();

        assert_eq!(themes.len(), 2);
        assert_eq!(themes[0].name, "Dark");
        assert_eq!(themes[1].name, "Light");
    }

    #[test]
    fn test_reset_to_defaults() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("settings.toml");

        let mut provider = FileSettingsProvider::new(&file_path);
        let mut settings = provider.get_settings();

        // Modify settings
        settings.appearance.font_size = 20.0;
        provider.update_settings(settings).unwrap();

        // Reset
        provider.reset_to_defaults();

        // Verify defaults
        let settings = provider.get_settings();
        assert_eq!(settings.appearance.font_size, 12.0);
    }

    #[test]
    fn test_invalid_toml_file() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("settings.toml");

        // Write invalid TOML
        fs::write(&file_path, "invalid toml content {{{").unwrap();

        // Should fall back to defaults
        let provider = FileSettingsProvider::new(&file_path);
        let settings = provider.get_settings();
        assert_eq!(settings.appearance.font_size, 12.0);
    }
}
