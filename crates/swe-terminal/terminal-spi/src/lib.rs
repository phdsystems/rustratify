//! Terminal SPI - Service Provider Interface for execution environments
//!
//! This is Layer 2 (L2) of the SEA pattern implementation.
//! Provides the `ExecutionEnvironment` trait that backends must implement.

use async_trait::async_trait;
use futures::stream::BoxStream;
use rustratify::Provider;
use terminal_common::{
    EnvironmentConfig, EnvironmentError, ShellConfig, TerminalEvent, TerminalSize,
};

mod settings;

// Re-export rustratify Provider for implementors
pub use rustratify::Provider as RustratifyProvider;
pub use settings::*;

/// Handle to a session within an execution environment
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionHandle(pub u64);

impl SessionHandle {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

/// Execution environment trait - defines where terminal commands run
///
/// Extends `rustratify::Provider` for registry integration.
///
/// Implementors provide different ways to execute a shell:
/// - `LocalPtyEnvironment` - Local pseudo-terminal (default)
/// - `SshEnvironment` - Remote execution via SSH (future)
/// - `ContainerEnvironment` - Container execution (future)
/// - `PipeEnvironment` - Direct pipe without PTY (future)
#[async_trait]
pub trait ExecutionEnvironment: Provider + Send + Sync {
    /// Returns the environment configuration
    fn config(&self) -> &EnvironmentConfig;

    /// Spawn a new shell session in this environment
    ///
    /// # Arguments
    /// * `shell` - Shell configuration (binary path, args)
    /// * `size` - Initial terminal size
    ///
    /// # Returns
    /// A handle to the spawned session
    async fn spawn(
        &self,
        shell: &ShellConfig,
        size: TerminalSize,
    ) -> Result<SessionHandle, EnvironmentError>;

    /// Write data to a session's stdin
    async fn write(&self, handle: SessionHandle, data: &[u8]) -> Result<(), EnvironmentError>;

    /// Get an async stream of events from the session
    ///
    /// This is the primary way to receive output from the terminal.
    /// The stream yields `TerminalEvent::Output` for stdout/stderr data,
    /// `TerminalEvent::Exited` when the session ends, etc.
    fn event_stream(&self, handle: SessionHandle) -> BoxStream<'static, TerminalEvent>;

    /// Resize the terminal
    async fn resize(
        &self,
        handle: SessionHandle,
        size: TerminalSize,
    ) -> Result<(), EnvironmentError>;

    /// Close a session
    async fn close(&self, handle: SessionHandle) -> Result<(), EnvironmentError>;

    /// Check if a session is still active
    async fn is_active(&self, handle: SessionHandle) -> bool;
}

/// Extension trait for environment type checking
pub trait ExecutionEnvironmentExt: ExecutionEnvironment {
    /// Check if this environment supports the given configuration type
    fn supports(&self, config: &EnvironmentConfig) -> bool {
        std::mem::discriminant(self.config()) == std::mem::discriminant(config)
    }
}

impl<T: ExecutionEnvironment> ExecutionEnvironmentExt for T {}

/// Registry for execution environments
pub type EnvironmentRegistry = rustratify::Registry<dyn ExecutionEnvironment>;
