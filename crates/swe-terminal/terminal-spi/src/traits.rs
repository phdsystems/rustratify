//! Provider traits for terminal execution environments

use async_trait::async_trait;
use futures::stream::BoxStream;
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

use crate::config::{EnvironmentConfig, ShellConfig};
use crate::errors::EnvironmentError;
use crate::events::TerminalEvent;
use crate::models::{SessionHandle, TerminalSize};

/// Base provider trait for registry integration
///
/// All execution environments must implement this trait to be
/// registered and discovered by the terminal service.
pub trait Provider: Send + Sync {
    /// Returns the unique name of this provider
    fn name(&self) -> &str;

    /// Returns self as Any for downcasting
    fn as_any(&self) -> &dyn Any;
}

/// Execution environment trait - defines where terminal commands run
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
pub struct EnvironmentRegistry {
    providers: HashMap<String, Arc<dyn ExecutionEnvironment>>,
}

impl EnvironmentRegistry {
    /// Create a new empty registry
    pub fn new() -> Self {
        Self {
            providers: HashMap::new(),
        }
    }

    /// Register an execution environment
    pub fn register(&mut self, env: Arc<dyn ExecutionEnvironment>) {
        self.providers.insert(env.name().to_string(), env);
    }

    /// Get an environment by name
    pub fn get(&self, name: &str) -> Option<Arc<dyn ExecutionEnvironment>> {
        self.providers.get(name).cloned()
    }

    /// List all registered environment names
    pub fn list(&self) -> Vec<&str> {
        self.providers.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for EnvironmentRegistry {
    fn default() -> Self {
        Self::new()
    }
}
