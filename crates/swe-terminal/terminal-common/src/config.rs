//! Configuration types for terminal sessions

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Complete terminal configuration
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
            environment: EnvironmentConfig::LocalPty(LocalPtyConfig::default()),
        }
    }
}

/// Shell configuration - what shell to run
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ShellConfig {
    /// Path to the shell binary (None = auto-detect Nushell)
    pub binary_path: Option<PathBuf>,
    /// Additional arguments to pass to the shell
    pub args: Vec<String>,
}

impl ShellConfig {
    /// Create a new shell config with explicit binary path
    pub fn with_binary(path: impl Into<PathBuf>) -> Self {
        Self {
            binary_path: Some(path.into()),
            args: Vec::new(),
        }
    }

    /// Add arguments to the shell config
    pub fn with_args(mut self, args: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.args = args.into_iter().map(Into::into).collect();
        self
    }
}

/// Environment configuration - where to run the shell
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EnvironmentConfig {
    /// Local PTY (pseudo-terminal) - current default
    LocalPty(LocalPtyConfig),
    /// SSH remote execution (future)
    Ssh(SshConfig),
    /// Container execution (future)
    Container(ContainerConfig),
    /// Direct pipe execution without PTY (future)
    Pipe(PipeConfig),
}

/// Configuration for local PTY execution
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LocalPtyConfig {
    /// Initial working directory
    pub cwd: Option<PathBuf>,
}

impl LocalPtyConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_cwd(mut self, cwd: impl Into<PathBuf>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }
}

/// Configuration for SSH remote execution (future)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshConfig {
    /// SSH host
    pub host: String,
    /// SSH port (default: 22)
    pub port: u16,
    /// SSH username
    pub username: String,
    /// Path to private key file
    pub key_path: Option<PathBuf>,
    /// Remote working directory
    pub cwd: Option<PathBuf>,
}

impl Default for SshConfig {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: 22,
            username: String::new(),
            key_path: None,
            cwd: None,
        }
    }
}

/// Configuration for container execution (future)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerConfig {
    /// Container runtime (docker, podman)
    pub runtime: ContainerRuntime,
    /// Container ID or name
    pub container: String,
    /// Working directory inside container
    pub cwd: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContainerRuntime {
    Docker,
    Podman,
}

impl Default for ContainerConfig {
    fn default() -> Self {
        Self {
            runtime: ContainerRuntime::Docker,
            container: String::new(),
            cwd: None,
        }
    }
}

/// Configuration for pipe-based execution without PTY (future)
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PipeConfig {
    /// Working directory
    pub cwd: Option<PathBuf>,
}
