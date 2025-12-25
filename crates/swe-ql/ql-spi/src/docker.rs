//! Docker backend traits

use async_trait::async_trait;
use ql_api::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Docker backend for container/image/volume/network operations
#[async_trait]
pub trait DockerBackend: Send + Sync {
    // Queries
    /// Query containers with optional filters
    async fn query_containers(&self, filters: Option<&ContainerFilters>) -> Result<Vec<ContainerData>>;

    /// Query images with optional filters
    async fn query_images(&self, filters: Option<&ImageFilters>) -> Result<Vec<ImageData>>;

    /// Query volumes with optional filters
    async fn query_volumes(&self, filters: Option<&VolumeFilters>) -> Result<Vec<VolumeData>>;

    /// Query networks with optional filters
    async fn query_networks(&self, filters: Option<&NetworkFilters>) -> Result<Vec<NetworkData>>;

    /// Query compose services
    async fn query_services(&self, compose_file: Option<&Path>) -> Result<Vec<ServiceData>>;

    // Container lifecycle
    /// Start a container
    async fn start_container(&self, name: &str) -> Result<()>;

    /// Stop a container
    async fn stop_container(&self, name: &str) -> Result<()>;

    /// Restart a container
    async fn restart_container(&self, name: &str) -> Result<()>;

    /// Remove a container
    async fn remove_container(&self, name: &str, force: bool) -> Result<()>;

    /// Execute command in container
    async fn exec_container(&self, name: &str, cmd: &str) -> Result<String>;

    // Image operations
    /// Pull an image
    async fn pull_image(&self, name: &str) -> Result<()>;

    /// Remove an image
    async fn remove_image(&self, name: &str) -> Result<()>;

    /// Build an image from Dockerfile
    async fn build_image(&self, tag: &str, dockerfile: &Path) -> Result<()>;

    // Volume operations
    /// Create a volume
    async fn create_volume(&self, name: &str) -> Result<()>;

    /// Remove a volume
    async fn remove_volume(&self, name: &str) -> Result<()>;

    // Network operations
    /// Create a network
    async fn create_network(&self, name: &str, driver: &str) -> Result<()>;

    /// Remove a network
    async fn remove_network(&self, name: &str) -> Result<()>;

    // Compose operations
    /// Start compose stack
    async fn compose_up(&self, file: &Path, detach: bool) -> Result<()>;

    /// Stop compose stack
    async fn compose_down(&self, file: &Path) -> Result<()>;

    /// Restart compose services
    async fn compose_restart(&self, file: &Path, service: Option<&str>) -> Result<()>;
}

// Filter types

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ContainerFilters {
    pub name: Option<String>,
    pub status: Option<String>,
    pub image: Option<String>,
    pub network: Option<String>,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImageFilters {
    pub name: Option<String>,
    pub tag: Option<String>,
    pub dangling: Option<bool>,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VolumeFilters {
    pub name: Option<String>,
    pub driver: Option<String>,
    pub dangling: Option<bool>,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NetworkFilters {
    pub name: Option<String>,
    pub driver: Option<String>,
    pub scope: Option<String>,
    pub label: Option<String>,
}

// Data types returned by backends

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerData {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub state: String,
    pub ports: Vec<String>,
    pub created: String,
    pub size: Option<u64>,
    pub labels: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageData {
    pub id: String,
    pub repository: String,
    pub tag: String,
    pub size: u64,
    pub created: String,
    pub dangling: bool,
    pub labels: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeData {
    pub name: String,
    pub driver: String,
    pub mountpoint: String,
    pub scope: String,
    pub labels: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkData {
    pub id: String,
    pub name: String,
    pub driver: String,
    pub scope: String,
    pub internal: bool,
    pub ipam_subnet: Option<String>,
    pub ipam_gateway: Option<String>,
    pub labels: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceData {
    pub name: String,
    pub image: String,
    pub status: String,
    pub ports: Vec<String>,
    pub replicas: String,
}
