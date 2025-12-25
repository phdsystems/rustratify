//! Consumer-facing models for terminal operations

use serde::{Deserialize, Serialize};
use terminal_spi::{EnvironmentConfig, SessionId, ShellConfig, TerminalSize};

/// Complete terminal configuration for consumers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalConfig {
    /// Shell configuration (what shell to run)
    pub shell: ShellConfig,
    /// Environment configuration (where to run)
    pub environment: EnvironmentConfig,
}

impl Default for TerminalConfig {
    fn default() -> Self {
        Self {
            shell: ShellConfig::default(),
            environment: EnvironmentConfig::LocalPty(terminal_spi::LocalPtyConfig::default()),
        }
    }
}

/// Information about an active terminal session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalInfo {
    /// Unique session identifier
    pub id: SessionId,
    /// Display title for the terminal
    pub title: String,
    /// Current working directory (if known)
    pub cwd: Option<String>,
    /// Whether the session is currently active
    pub active: bool,
}

impl TerminalInfo {
    pub fn new(id: SessionId, title: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            cwd: None,
            active: true,
        }
    }

    pub fn with_cwd(mut self, cwd: impl Into<String>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }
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
    pub async fn build<S: super::traits::TerminalService + ?Sized>(
        self,
        service: &S,
    ) -> super::errors::TerminalResult<SessionId> {
        service.create_session(self.config, self.size).await
    }
}

impl Default for SessionBuilder {
    fn default() -> Self {
        Self::new()
    }
}
