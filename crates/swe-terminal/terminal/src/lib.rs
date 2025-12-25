//! SWE Terminal - Terminal management with pluggable execution environments
//!
//! This is Layer 4 (L4) - the public facade of the SEA pattern implementation.
//!
//! # Overview
//!
//! `swe-terminal` provides terminal emulation with support for multiple execution
//! environments (local PTY, SSH, containers). It uses Nushell as the default shell.
//!
//! # Architecture
//!
//! The crate follows the 4-layer SEA (Stratified Encapsulation Architecture) pattern:
//!
//! - **L1 (SPI)**: Provider traits and shared types
//! - **L2 (API)**: Consumer contracts and consumer-facing types
//! - **L3 (Core)**: Default implementations
//! - **L4 (Facade)**: This crate - public API entry point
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

// Re-export consumer-facing types from API
pub use terminal_api::{
    // Consumer config (from API)
    TerminalConfig,
    // Errors (from API, wraps SPI errors)
    TerminalError,
    TerminalResult,
    // Consumer models (from API)
    TerminalInfo,
    SessionBuilder,
    // Service trait (from API)
    TerminalEventStream,
    TerminalService,
};

// Re-export shared types from SPI (via API re-exports)
pub use terminal_spi::{
    // Config types
    ContainerConfig,
    ContainerRuntime,
    EnvironmentConfig,
    LocalPtyConfig,
    PipeConfig,
    ShellConfig,
    SshConfig,
    // Events
    ErrorEvent,
    ExitedEvent,
    OutputEvent,
    ResizedEvent,
    TerminalEvent,
    // Models
    SessionId,
    TerminalSize,
    // Settings
    TerminalSettings,
    TerminalAppearance,
    TerminalTheme,
    TerminalBehavior,
    CursorStyle,
    BellStyle,
    // Provider error
    EnvironmentError,
};

// Re-export SPI for implementors
pub mod spi {
    //! Service Provider Interface for implementing custom execution environments
    pub use terminal_spi::{
        ExecutionEnvironment, ExecutionEnvironmentExt, EnvironmentRegistry,
        Provider, SessionHandle, TerminalSettingsProvider,
    };
}

// Re-export Core implementations for direct use
pub use terminal_core::{DefaultTerminalService, LocalPtyEnvironment, ShellDiscovery, FileSettingsProvider};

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
