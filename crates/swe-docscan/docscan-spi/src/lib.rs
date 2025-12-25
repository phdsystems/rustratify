//! L2: Provider traits for documentation scanner
//!
//! This crate defines the provider interfaces that implementations must fulfill.
//! It also contains shared model types used across all layers.

mod config;
mod error;
mod models;
mod traits;

// Re-export for backward compatibility (will be removed)
#[deprecated(since = "0.1.0", note = "Import from models module instead")]
mod scanner;

pub use config::*;
pub use error::*;
pub use models::*;
pub use traits::*;

// Re-export for backward compatibility
#[allow(deprecated)]
pub use scanner::*;
