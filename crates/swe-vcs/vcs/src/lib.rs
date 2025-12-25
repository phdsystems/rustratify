//! VCS - Version Control System integration (SEA Pattern Facade)
//!
//! This crate provides version control system integration capabilities
//! following the SEA (Service-Extension-API) architecture pattern.
//!
//! # Architecture Layers
//!
//! - **vcs-common**: Core types and error definitions
//! - **vcs-spi**: Provider trait for VCS implementations
//! - **vcs-api**: Async service trait for client consumption
//! - **vcs-core**: Implementation (Git2Provider, DefaultVcsService)
//! - **vcs** (this crate): Facade that re-exports all public APIs
//!
//! # Example
//!
//! ```no_run
//! use swe_vcs::{create_service, VcsService};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let mut service = create_service();
//!     service.open("/path/to/repo").await?;
//!
//!     let status = service.status().await?;
//!     println!("Branch: {}", status.branch);
//!     println!("Files changed: {}", status.files.len());
//!
//!     Ok(())
//! }
//! ```

// Re-export common types and errors
pub use vcs_common::*;

// Re-export API traits
pub use vcs_api::*;

// Re-export SPI for implementors
pub use vcs_spi::VcsProvider;

// Re-export core implementations
pub use vcs_core::{DefaultVcsService, Git2Provider};

/// Convenience function to create a default VCS service with Git support
pub fn create_service() -> impl VcsService {
    DefaultVcsService::new(Git2Provider::new())
}
