//! Secret provider implementations

mod env;

#[cfg(feature = "dotenv")]
mod dotenv;

#[cfg(feature = "dotenv")]
mod envfile;

#[cfg(feature = "keychain")]
mod keychain;

#[cfg(feature = "vault")]
mod vault;

pub use env::EnvSecretProvider;

#[cfg(feature = "dotenv")]
pub use dotenv::DotEnvProvider;

#[cfg(feature = "dotenv")]
pub use envfile::EnvFile;

#[cfg(feature = "keychain")]
pub use keychain::KeychainProvider;

#[cfg(feature = "vault")]
pub use vault::{VaultProvider, VaultProviderBuilder};
