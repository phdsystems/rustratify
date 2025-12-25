//! Terminal API - Consumer-facing service contract
//!
//! This is Layer 2 (L2) of the SEA pattern implementation.
//! Provides the `TerminalService` trait that consumers use.

// Explicit type-kind modules
pub mod errors;
pub mod models;
pub mod traits;

// Re-export API types
pub use errors::*;
pub use models::*;
pub use traits::*;

// Re-export SPI types that consumers need (shared types)
pub use terminal_spi::{
    // Shared models
    SessionId, TerminalSize,
    // Events (consumers receive these)
    TerminalEvent, OutputEvent, ResizedEvent, ExitedEvent, ErrorEvent,
    // Settings (consumer-facing configuration)
    TerminalSettings, TerminalAppearance, TerminalTheme, TerminalBehavior,
    CursorStyle, BellStyle,
    // Config types consumers may need
    ShellConfig, EnvironmentConfig, LocalPtyConfig,
};

// Re-export SPI traits for users who want to implement custom providers
pub use terminal_spi::{ExecutionEnvironment, SessionHandle, TerminalSettingsProvider};
