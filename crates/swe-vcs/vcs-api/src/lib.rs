//! VCS API - Consumer-facing service trait
//!
//! This layer defines:
//! - Service traits (VcsService)
//! - Re-exports shared types from SPI

pub mod traits;

pub use traits::*;

// Re-export shared types from SPI for consumer convenience
pub use vcs_spi::{
    Commit, DiffHunk, FileDiff, FileStatus, FileStatusEntry, VcsError, VcsStatus,
};
