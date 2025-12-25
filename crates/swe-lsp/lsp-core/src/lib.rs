//! LSP Core - Implementation of LSP client and providers

mod client;
mod manager;
mod providers;
mod registry;

pub use client::JsonRpcClient;
pub use manager::LspServiceImpl;
pub use providers::{GenericProvider, BUILTIN_SERVERS};
pub use registry::ProviderRegistry;
