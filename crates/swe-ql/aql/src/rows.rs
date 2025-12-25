//! Row types for AQL query results

use serde::{Deserialize, Serialize};

/// Package row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageRow {
    pub id: String,
    pub name: String,
    pub version: String,
    pub registry: String,
    pub downloads: u64,
    pub size: u64,
    pub published_at: String,
    pub author: String,
}

impl PackageRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "name",
            "version",
            "registry",
            "downloads",
            "size",
            "published_at",
            "author",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "version" => Some(self.version.clone()),
            "registry" => Some(self.registry.clone()),
            "downloads" => Some(self.downloads.to_string()),
            "size" => Some(self.size.to_string()),
            "published_at" => Some(self.published_at.clone()),
            "author" => Some(self.author.clone()),
            _ => None,
        }
    }
}

/// Image row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageRow {
    pub id: String,
    pub repository: String,
    pub tag: String,
    pub digest: String,
    pub size: u64,
    pub created_at: String,
    pub pulled_at: Option<String>,
    pub layers: u32,
}

impl ImageRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "repository",
            "tag",
            "digest",
            "size",
            "created_at",
            "pulled_at",
            "layers",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "repository" => Some(self.repository.clone()),
            "tag" => Some(self.tag.clone()),
            "digest" => Some(self.digest.clone()),
            "size" => Some(self.size.to_string()),
            "created_at" => Some(self.created_at.clone()),
            "pulled_at" => self.pulled_at.clone(),
            "layers" => Some(self.layers.to_string()),
            _ => None,
        }
    }
}

/// Release row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseRow {
    pub id: String,
    pub version: String,
    pub status: String,
    pub created_at: String,
    pub published_at: Option<String>,
    pub assets_count: u32,
    pub downloads: u64,
}

impl ReleaseRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "version",
            "status",
            "created_at",
            "published_at",
            "assets_count",
            "downloads",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "version" => Some(self.version.clone()),
            "status" => Some(self.status.clone()),
            "created_at" => Some(self.created_at.clone()),
            "published_at" => self.published_at.clone(),
            "assets_count" => Some(self.assets_count.to_string()),
            "downloads" => Some(self.downloads.to_string()),
            _ => None,
        }
    }
}

/// Dependency row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyRow {
    pub id: String,
    pub package: String,
    pub version: String,
    pub dep_type: String,
    pub direct: bool,
    pub vulnerabilities: u32,
}

impl DependencyRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "package",
            "version",
            "type",
            "direct",
            "vulnerabilities",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "package" => Some(self.package.clone()),
            "version" => Some(self.version.clone()),
            "type" => Some(self.dep_type.clone()),
            "direct" => Some(self.direct.to_string()),
            "vulnerabilities" => Some(self.vulnerabilities.to_string()),
            _ => None,
        }
    }
}

/// Registry row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryRow {
    pub id: String,
    pub name: String,
    pub reg_type: String,
    pub url: String,
    pub packages_count: u64,
    pub status: String,
}

impl RegistryRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "name",
            "type",
            "url",
            "packages_count",
            "status",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "type" => Some(self.reg_type.clone()),
            "url" => Some(self.url.clone()),
            "packages_count" => Some(self.packages_count.to_string()),
            "status" => Some(self.status.clone()),
            _ => None,
        }
    }
}

/// Generic row enum for query results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AqlRow {
    Package(PackageRow),
    Image(ImageRow),
    Release(ReleaseRow),
    Dependency(DependencyRow),
    Registry(RegistryRow),
}

impl AqlRow {
    pub fn get(&self, column: &str) -> Option<String> {
        match self {
            AqlRow::Package(r) => r.get(column),
            AqlRow::Image(r) => r.get(column),
            AqlRow::Release(r) => r.get(column),
            AqlRow::Dependency(r) => r.get(column),
            AqlRow::Registry(r) => r.get(column),
        }
    }
}
