//! Terminal Core - Implementation layer
//!
//! This is Layer 4 (L4) of the SEA pattern implementation.
//! Contains the actual implementations of execution environments and services.

mod environments;
mod service;
mod settings;
mod shell;

pub use environments::local_pty::LocalPtyEnvironment;
pub use environments::{default_registry, EnvironmentRegistry};
pub use service::DefaultTerminalService;
pub use settings::FileSettingsProvider;
pub use shell::ShellDiscovery;
