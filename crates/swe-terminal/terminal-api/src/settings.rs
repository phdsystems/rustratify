//! Terminal Settings API - async service trait for terminal settings
//!
//! This is Layer 3 (L3) of the SEA pattern implementation.

use async_trait::async_trait;
use terminal_spi::settings::{TerminalSettings, TerminalTheme};

/// Terminal settings service trait - consumer-facing API
///
/// This is the primary interface for managing terminal settings.
/// Consumers should use this trait rather than interacting with
/// settings providers directly.
#[async_trait]
pub trait TerminalSettingsService: Send + Sync {
    /// Get the current terminal settings
    ///
    /// # Returns
    /// The current terminal settings
    async fn get_settings(&self) -> TerminalSettings;

    /// Update the terminal settings
    ///
    /// # Arguments
    /// * `settings` - The new settings to apply
    ///
    /// # Returns
    /// Ok(()) on success, Err with message on failure
    async fn update_settings(&self, settings: TerminalSettings) -> Result<(), String>;

    /// Get a list of available themes
    ///
    /// Returns built-in and custom themes that can be applied.
    ///
    /// # Returns
    /// A vector of available terminal themes
    async fn available_themes(&self) -> Vec<TerminalTheme>;

    /// Reset settings to default values
    ///
    /// # Returns
    /// Ok(()) on success, Err with message on failure
    async fn reset_to_defaults(&self) -> Result<(), String>;
}
