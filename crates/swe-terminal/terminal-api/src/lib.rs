//! Terminal API - Consumer-facing service contract
//!
//! This is Layer 3 (L3) of the SEA pattern implementation.
//! Provides the `TerminalService` trait that consumers use.

use async_trait::async_trait;
use futures_core::Stream;
use std::pin::Pin;
use terminal_common::{
    SessionId, TerminalConfig, TerminalEvent, TerminalInfo, TerminalResult,
    TerminalSize,
};

mod settings;

/// Type alias for the terminal event stream
pub type TerminalEventStream = Pin<Box<dyn Stream<Item = TerminalEvent> + Send>>;

pub use settings::*;

/// Terminal service trait - the main consumer API
///
/// This is the primary interface for managing terminal sessions.
/// Consumers should use this trait rather than interacting with
/// execution environments directly.
#[async_trait]
pub trait TerminalService: Send + Sync {
    /// Create a new terminal session
    ///
    /// # Arguments
    /// * `config` - Terminal configuration (shell + environment)
    /// * `size` - Initial terminal size
    ///
    /// # Returns
    /// The session ID for the new terminal
    async fn create_session(
        &self,
        config: TerminalConfig,
        size: TerminalSize,
    ) -> TerminalResult<SessionId>;

    /// Write data to a terminal session
    ///
    /// # Arguments
    /// * `id` - Session ID
    /// * `data` - Data to write (typically user input)
    async fn write(&self, id: SessionId, data: &[u8]) -> TerminalResult<()>;

    /// Get the event stream for a terminal session
    ///
    /// Returns an async stream that yields terminal events (output, resize, exit).
    /// This is the primary way to receive data from the terminal.
    ///
    /// # Arguments
    /// * `id` - Session ID
    fn event_stream(&self, id: SessionId) -> TerminalResult<TerminalEventStream>;

    /// Resize a terminal session
    ///
    /// # Arguments
    /// * `id` - Session ID
    /// * `size` - New terminal size
    async fn resize(&self, id: SessionId, size: TerminalSize) -> TerminalResult<()>;

    /// Close a terminal session
    ///
    /// # Arguments
    /// * `id` - Session ID
    async fn close(&self, id: SessionId) -> TerminalResult<()>;

    /// List all active terminal sessions
    fn list(&self) -> Vec<TerminalInfo>;

    /// Get information about a specific session
    fn get(&self, id: SessionId) -> Option<TerminalInfo>;

    /// Check if a session exists and is active
    fn is_active(&self, id: SessionId) -> bool;
}

/// Builder for creating terminal sessions with a fluent API
pub struct SessionBuilder {
    config: TerminalConfig,
    size: TerminalSize,
}

impl SessionBuilder {
    pub fn new() -> Self {
        Self {
            config: TerminalConfig::default(),
            size: TerminalSize::default(),
        }
    }

    pub fn with_config(mut self, config: TerminalConfig) -> Self {
        self.config = config;
        self
    }

    pub fn with_size(mut self, rows: u16, cols: u16) -> Self {
        self.size = TerminalSize::new(rows, cols);
        self
    }

    pub fn config(&self) -> &TerminalConfig {
        &self.config
    }

    pub fn size(&self) -> TerminalSize {
        self.size
    }

    /// Build and create the session using the provided service
    pub async fn build<S: TerminalService + ?Sized>(
        self,
        service: &S,
    ) -> TerminalResult<SessionId> {
        service.create_session(self.config, self.size).await
    }
}

impl Default for SessionBuilder {
    fn default() -> Self {
        Self::new()
    }
}

// Re-export SPI types that consumers might need
pub use terminal_spi::{ExecutionEnvironment, SessionHandle};
