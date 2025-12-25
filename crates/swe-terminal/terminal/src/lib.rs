//! SWE Terminal - Terminal management with pluggable execution environments
//!
//! This is Layer 5 (L5) - the public facade of the SEA pattern implementation.
//!
//! # Overview
//!
//! `swe-terminal` provides terminal emulation with support for multiple execution
//! environments (local PTY, SSH, containers). It uses Nushell as the default shell.
//!
//! # Architecture
//!
//! The crate follows the SEA (Separation of Extension from API) pattern:
//!
//! - **L1 (Common)**: Types, configuration, and errors
//! - **L2 (SPI)**: `ExecutionEnvironment` trait for backend implementors
//! - **L3 (API)**: `TerminalService` trait for consumers
//! - **L4 (Core)**: Default implementations
//! - **L5 (Facade)**: This crate - public API entry point
//!
//! # Quick Start
//!
//! ```ignore
//! use swe_terminal::{create_service, TerminalConfig, TerminalSize};
//!
//! #[tokio::main]
//! async fn main() {
//!     let service = create_service();
//!
//!     let session = service
//!         .create_session(TerminalConfig::default(), TerminalSize::default())
//!         .await
//!         .unwrap();
//!
//!     service.write(session, b"ls\n").await.unwrap();
//! }
//! ```
//!
//! # Execution Environments
//!
//! Currently supported:
//! - `LocalPty` - Local pseudo-terminal (default)
//!
//! Planned:
//! - `Ssh` - Remote execution via SSH
//! - `Container` - Docker/Podman execution
//! - `Pipe` - Direct pipe without PTY

// Re-export L1 (Common) types
pub use terminal_common::{
    // Config
    ContainerConfig,
    ContainerRuntime,
    EnvironmentConfig,
    LocalPtyConfig,
    PipeConfig,
    ShellConfig,
    SshConfig,
    TerminalConfig,
    // Errors
    EnvironmentError,
    TerminalError,
    TerminalResult,
    // Events
    ErrorEvent,
    ExitedEvent,
    OutputEvent,
    ResizedEvent,
    TerminalEvent,
    // Types
    SessionId,
    TerminalInfo,
    TerminalSize,
};

// Re-export L2 (SPI) for implementors
pub mod spi {
    //! Service Provider Interface for implementing custom execution environments
    pub use terminal_spi::{
        ExecutionEnvironment, ExecutionEnvironmentExt, RustratifyProvider, SessionHandle,
    };
}

// Re-export L3 (API) consumer traits
pub use terminal_api::{SessionBuilder, TerminalEventStream, TerminalService};

// Re-export L4 (Core) implementations for direct use
pub use terminal_core::{DefaultTerminalService, LocalPtyEnvironment, ShellDiscovery};

/// Create a new terminal service with default configuration
///
/// This is the recommended way to create a terminal service.
/// It includes the LocalPty environment by default.
///
/// # Example
///
/// ```ignore
/// use swe_terminal::{create_service, TerminalService};
///
/// let service = create_service();
/// let sessions = service.list();
/// ```
pub fn create_service() -> DefaultTerminalService {
    DefaultTerminalService::new()
}

/// Create a terminal service with a custom environment registry
///
/// Use this when you need to register custom execution environments.
///
/// # Example
///
/// ```ignore
/// use swe_terminal::{create_service_with_registry, spi::ExecutionEnvironment};
///
/// let mut registry = rustratify::Registry::new();
/// // Register custom environments...
/// let service = create_service_with_registry(registry);
/// ```
pub fn create_service_with_registry(
    registry: terminal_core::EnvironmentRegistry,
) -> DefaultTerminalService {
    DefaultTerminalService::with_registry(registry)
}

// Legacy compatibility - re-export types under old names
// TODO: Remove after migration is complete

/// Legacy alias for TerminalInfo
#[deprecated(since = "0.2.0", note = "Use TerminalInfo directly")]
pub type TerminalInfoLegacy = TerminalInfo;
