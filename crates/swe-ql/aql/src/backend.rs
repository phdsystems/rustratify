//! Artifacts Backend trait definition

use async_trait::async_trait;
use ql_api::Result;
use serde::{Deserialize, Serialize};

/// Filters for package queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageFilters {
    pub name_pattern: Option<String>,
    pub registry: Option<String>,
    pub version: Option<String>,
    pub min_downloads: Option<u64>,
}

/// Filters for image queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageFilters {
    pub repository: Option<String>,
    pub tag: Option<String>,
    pub digest: Option<String>,
}

/// Filters for release queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseFilters {
    pub status: Option<String>,
    pub version: Option<String>,
}

/// Filters for dependency queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyFilters {
    pub package: Option<String>,
    pub direct_only: bool,
    pub with_vulnerabilities: bool,
}

/// Filters for registry queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryFilters {
    pub reg_type: Option<String>,
    pub status: Option<String>,
}

/// Package data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageData {
    pub id: String,
    pub name: String,
    pub version: String,
    pub registry: String,
    pub downloads: u64,
    pub size: u64,
    pub published_at: String,
    pub author: String,
}

/// Image data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageData {
    pub id: String,
    pub repository: String,
    pub tag: String,
    pub digest: String,
    pub size: u64,
    pub created_at: String,
    pub pulled_at: Option<String>,
    pub layers: u32,
}

/// Release data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseData {
    pub id: String,
    pub version: String,
    pub status: String,
    pub created_at: String,
    pub published_at: Option<String>,
    pub assets_count: u32,
    pub downloads: u64,
}

/// Dependency data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyData {
    pub id: String,
    pub package: String,
    pub version: String,
    pub dep_type: String,
    pub direct: bool,
    pub vulnerabilities: u32,
}

/// Registry data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryData {
    pub id: String,
    pub name: String,
    pub reg_type: String,
    pub url: String,
    pub packages_count: u64,
    pub status: String,
}

/// Trait for artifacts backends (npm, cargo, docker, maven, etc.)
#[async_trait]
pub trait ArtifactsBackend: Send + Sync {
    /// Query packages with filters
    async fn query_packages(&self, filters: Option<&PackageFilters>) -> Result<Vec<PackageData>>;

    /// Query container images with filters
    async fn query_images(&self, filters: Option<&ImageFilters>) -> Result<Vec<ImageData>>;

    /// Query releases with filters
    async fn query_releases(&self, filters: Option<&ReleaseFilters>) -> Result<Vec<ReleaseData>>;

    /// Query dependencies with filters
    async fn query_dependencies(&self, filters: Option<&DependencyFilters>) -> Result<Vec<DependencyData>>;

    /// Query registries with filters
    async fn query_registries(&self, filters: Option<&RegistryFilters>) -> Result<Vec<RegistryData>>;

    /// Publish a package to a registry
    async fn publish_package(&self, package_name: &str, version: &str, registry: &str) -> Result<()>;

    /// Deprecate a package version
    async fn deprecate_package(&self, package_name: &str, version: &str) -> Result<()>;

    /// Promote an image to a different tag or registry
    async fn promote_image(&self, image_id: &str, new_tag: &str) -> Result<()>;

    /// Delete a specific version of a package or image
    async fn delete_version(&self, artifact_id: &str, version: &str) -> Result<()>;
}

/// Mock implementation of ArtifactsBackend for testing and development
#[derive(Debug, Clone)]
pub struct MockArtifactsBackend;

impl MockArtifactsBackend {
    /// Create a new mock backend
    pub fn new() -> Self {
        Self
    }
}

impl Default for MockArtifactsBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ArtifactsBackend for MockArtifactsBackend {
    async fn query_packages(&self, _filters: Option<&PackageFilters>) -> Result<Vec<PackageData>> {
        Ok(vec![
            PackageData {
                id: "pkg-1".to_string(),
                name: "serde".to_string(),
                version: "1.0.195".to_string(),
                registry: "crates.io".to_string(),
                downloads: 15234567,
                size: 45678,
                published_at: "2025-12-01T10:00:00Z".to_string(),
                author: "dtolnay".to_string(),
            },
            PackageData {
                id: "pkg-2".to_string(),
                name: "tokio".to_string(),
                version: "1.35.1".to_string(),
                registry: "crates.io".to_string(),
                downloads: 12345678,
                size: 123456,
                published_at: "2025-11-15T14:30:00Z".to_string(),
                author: "tokio-rs".to_string(),
            },
            PackageData {
                id: "pkg-3".to_string(),
                name: "react".to_string(),
                version: "18.2.0".to_string(),
                registry: "npm".to_string(),
                downloads: 98765432,
                size: 234567,
                published_at: "2025-10-20T08:15:00Z".to_string(),
                author: "facebook".to_string(),
            },
        ])
    }

    async fn query_images(&self, _filters: Option<&ImageFilters>) -> Result<Vec<ImageData>> {
        Ok(vec![
            ImageData {
                id: "img-1".to_string(),
                repository: "nginx".to_string(),
                tag: "latest".to_string(),
                digest: "sha256:abc123def456".to_string(),
                size: 142857600,
                created_at: "2025-12-20T12:00:00Z".to_string(),
                pulled_at: Some("2025-12-24T09:30:00Z".to_string()),
                layers: 7,
            },
            ImageData {
                id: "img-2".to_string(),
                repository: "postgres".to_string(),
                tag: "16-alpine".to_string(),
                digest: "sha256:def789ghi012".to_string(),
                size: 234567890,
                created_at: "2025-12-18T15:45:00Z".to_string(),
                pulled_at: Some("2025-12-23T11:20:00Z".to_string()),
                layers: 5,
            },
            ImageData {
                id: "img-3".to_string(),
                repository: "redis".to_string(),
                tag: "7.2".to_string(),
                digest: "sha256:ghi345jkl678".to_string(),
                size: 98765432,
                created_at: "2025-12-15T10:00:00Z".to_string(),
                pulled_at: None,
                layers: 6,
            },
        ])
    }

    async fn query_releases(&self, _filters: Option<&ReleaseFilters>) -> Result<Vec<ReleaseData>> {
        Ok(vec![
            ReleaseData {
                id: "rel-1".to_string(),
                version: "v1.2.3".to_string(),
                status: "published".to_string(),
                created_at: "2025-12-20T10:00:00Z".to_string(),
                published_at: Some("2025-12-20T14:30:00Z".to_string()),
                assets_count: 5,
                downloads: 12345,
            },
            ReleaseData {
                id: "rel-2".to_string(),
                version: "v1.2.4-beta".to_string(),
                status: "draft".to_string(),
                created_at: "2025-12-23T08:00:00Z".to_string(),
                published_at: None,
                assets_count: 3,
                downloads: 0,
            },
            ReleaseData {
                id: "rel-3".to_string(),
                version: "v1.2.2".to_string(),
                status: "deprecated".to_string(),
                created_at: "2025-11-15T12:00:00Z".to_string(),
                published_at: Some("2025-11-15T15:00:00Z".to_string()),
                assets_count: 5,
                downloads: 45678,
            },
        ])
    }

    async fn query_dependencies(&self, _filters: Option<&DependencyFilters>) -> Result<Vec<DependencyData>> {
        Ok(vec![
            DependencyData {
                id: "dep-1".to_string(),
                package: "serde".to_string(),
                version: "1.0.195".to_string(),
                dep_type: "runtime".to_string(),
                direct: true,
                vulnerabilities: 0,
            },
            DependencyData {
                id: "dep-2".to_string(),
                package: "tokio".to_string(),
                version: "1.35.1".to_string(),
                dep_type: "runtime".to_string(),
                direct: true,
                vulnerabilities: 0,
            },
            DependencyData {
                id: "dep-3".to_string(),
                package: "serde_json".to_string(),
                version: "1.0.111".to_string(),
                dep_type: "runtime".to_string(),
                direct: false,
                vulnerabilities: 1,
            },
            DependencyData {
                id: "dep-4".to_string(),
                package: "async-trait".to_string(),
                version: "0.1.77".to_string(),
                dep_type: "dev".to_string(),
                direct: true,
                vulnerabilities: 0,
            },
        ])
    }

    async fn query_registries(&self, _filters: Option<&RegistryFilters>) -> Result<Vec<RegistryData>> {
        Ok(vec![
            RegistryData {
                id: "reg-1".to_string(),
                name: "crates.io".to_string(),
                reg_type: "cargo".to_string(),
                url: "https://crates.io".to_string(),
                packages_count: 123456,
                status: "active".to_string(),
            },
            RegistryData {
                id: "reg-2".to_string(),
                name: "npm".to_string(),
                reg_type: "npm".to_string(),
                url: "https://registry.npmjs.org".to_string(),
                packages_count: 2345678,
                status: "active".to_string(),
            },
            RegistryData {
                id: "reg-3".to_string(),
                name: "docker-hub".to_string(),
                reg_type: "docker".to_string(),
                url: "https://hub.docker.com".to_string(),
                packages_count: 9876543,
                status: "active".to_string(),
            },
        ])
    }

    async fn publish_package(&self, package_name: &str, version: &str, registry: &str) -> Result<()> {
        // In a real implementation, this would publish the package to the registry
        if package_name.is_empty() {
            return Err(ql_api::QlError::Other("Package name cannot be empty".into()));
        }
        if version.is_empty() {
            return Err(ql_api::QlError::Other("Version cannot be empty".into()));
        }
        if registry.is_empty() {
            return Err(ql_api::QlError::Other("Registry cannot be empty".into()));
        }
        Ok(())
    }

    async fn deprecate_package(&self, package_name: &str, version: &str) -> Result<()> {
        // In a real implementation, this would deprecate the package version
        if package_name.is_empty() {
            return Err(ql_api::QlError::Other("Package name cannot be empty".into()));
        }
        if version.is_empty() {
            return Err(ql_api::QlError::Other("Version cannot be empty".into()));
        }
        Ok(())
    }

    async fn promote_image(&self, image_id: &str, new_tag: &str) -> Result<()> {
        // In a real implementation, this would promote the image
        if image_id.is_empty() {
            return Err(ql_api::QlError::Other("Image ID cannot be empty".into()));
        }
        if new_tag.is_empty() {
            return Err(ql_api::QlError::Other("New tag cannot be empty".into()));
        }
        Ok(())
    }

    async fn delete_version(&self, artifact_id: &str, version: &str) -> Result<()> {
        // In a real implementation, this would delete the version
        if artifact_id.is_empty() {
            return Err(ql_api::QlError::Other("Artifact ID cannot be empty".into()));
        }
        if version.is_empty() {
            return Err(ql_api::QlError::Other("Version cannot be empty".into()));
        }
        Ok(())
    }
}
