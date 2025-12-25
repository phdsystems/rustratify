//! ql-spi: Service Provider Interface for backends
//!
//! This crate defines traits that backends must implement.

mod git;
mod file;
mod docker;

pub use git::{GitBackend, GitCliBackend};
pub use git::{CommitData, BranchData, TagData, StatusData, RemoteData, StashData};
pub use file::FileBackend;
pub use docker::DockerBackend;
pub use docker::{
    ContainerData, ContainerFilters,
    ImageData, ImageFilters,
    VolumeData, VolumeFilters,
    NetworkData, NetworkFilters,
    ServiceData,
};

// Re-export from ql-api for convenience
pub use ql_api::{QlError, Result, QueryResult};
