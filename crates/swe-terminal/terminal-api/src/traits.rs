//! Consumer-facing service traits for terminal operations

use async_trait::async_trait;
use futures_core::Stream;
use std::pin::Pin;

use terminal_spi::{SessionId, TerminalEvent, TerminalSize};

use crate::errors::TerminalResult;
use crate::models::{TerminalConfig, TerminalInfo};

/// Type alias for the terminal event stream
pub type TerminalEventStream = Pin<Box<dyn Stream<Item = TerminalEvent> + Send>>;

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
