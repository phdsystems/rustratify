//! L4: Core - Implementation layer (NOT directly exposed to consumers).
//!
//! This layer contains all implementations: concrete types, utilities, functions.
//! Depends on: L1 (common), L2 (spi), L3 (api)
//!
//! IMPORTANT: While this module's items are `pub` (to allow re-export from the facade),
//! the module itself should NOT be exposed directly to external consumers.
//! All access should go through lib.rs (L5: Facade).

// SEA Core Modules
// SEA Core Modules
// pub mod config; // REMOVED: Using rustboot-config instead
pub mod error;
pub mod registry;
// pub mod stream; // REMOVED: Using rustboot-streams instead
pub mod testing;

// Public re-exports (for facade to re-export)
// Config types now from rustboot-config (see lib.rs)
pub use error::{ProviderError, ProviderResult, RegistryError, RegistryResult, RustratifyError, RustratifyResult};
pub use registry::{Registry, RegistryBuilder};
// Stream utilities now from rustboot-streams (see lib.rs)
pub use testing::{MockProvider, MockProviderBuilder, TestRegistryBuilder};

