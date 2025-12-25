//! Terminal Settings Provider SPI - trait for settings persistence
//!
//! This is Layer 2 (L2) of the SEA pattern implementation.

use terminal_common::{TerminalSettings, TerminalTheme};

/// Terminal settings provider trait
///
/// Defines the interface for managing terminal settings.
/// Implementors provide different ways to persist settings:
/// - `FileSettingsProvider` - Persist to TOML file (default)
/// - `MemorySettingsProvider` - In-memory only (testing)
/// - `DatabaseSettingsProvider` - Database persistence (future)
pub trait TerminalSettingsProvider: Send + Sync {
    /// Get the current terminal settings
    fn get_settings(&self) -> TerminalSettings;

    /// Update the terminal settings
    ///
    /// # Arguments
    /// * `settings` - The new settings to apply
    ///
    /// # Returns
    /// Ok(()) on success, Err with message on failure
    fn update_settings(&mut self, settings: TerminalSettings) -> Result<(), String>;

    /// Get a list of available themes
    ///
    /// Returns built-in and custom themes that can be applied.
    fn available_themes(&self) -> Vec<TerminalTheme>;

    /// Reset settings to default values
    fn reset_to_defaults(&mut self);
}
