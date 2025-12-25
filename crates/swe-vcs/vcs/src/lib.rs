//! VCS - Version Control System integration (SEA Pattern Facade)
//!
//! This crate provides version control system integration capabilities
//! following the SEA (Stratified Encapsulation Architecture) pattern.
//!
//! # Architecture Layers
//!
//! - **vcs-spi**: Provider traits and shared types (models, errors)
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

// Re-export consumer-facing types from API
pub use vcs_api::{
    Commit, DiffHunk, FileDiff, FileStatus, FileStatusEntry, VcsError, VcsService, VcsStatus,
};

// Re-export SPI for implementors
pub mod spi {
    //! Service Provider Interface for implementing custom VCS backends
    pub use vcs_spi::VcsProvider;
}

// Re-export core implementations
pub use vcs_core::{DefaultVcsService, Git2Provider};

/// Convenience function to create a default VCS service with Git support
pub fn create_service() -> impl VcsService {
    DefaultVcsService::new(Git2Provider::new())
}
