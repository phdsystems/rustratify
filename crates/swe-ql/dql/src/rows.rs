//! Row types for DQL query results

use serde::{Deserialize, Serialize};

/// Container row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerRow {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub state: String,
    pub ports: String,
    pub created: String,
    pub size: Option<String>,
}

impl ContainerRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "name", "image", "status", "state", "ports", "created", "size"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "image" => Some(self.image.clone()),
            "status" => Some(self.status.clone()),
            "state" => Some(self.state.clone()),
            "ports" => Some(self.ports.clone()),
            "created" => Some(self.created.clone()),
            "size" => self.size.clone(),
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
    pub size: String,
    pub created: String,
    pub dangling: bool,
}

impl ImageRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "repository", "tag", "size", "created", "dangling"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "repository" => Some(self.repository.clone()),
            "tag" => Some(self.tag.clone()),
            "size" => Some(self.size.clone()),
            "created" => Some(self.created.clone()),
            "dangling" => Some(self.dangling.to_string()),
            _ => None,
        }
    }
}

/// Volume row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeRow {
    pub name: String,
    pub driver: String,
    pub mountpoint: String,
    pub scope: String,
}

impl VolumeRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "driver", "mountpoint", "scope"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "driver" => Some(self.driver.clone()),
            "mountpoint" => Some(self.mountpoint.clone()),
            "scope" => Some(self.scope.clone()),
            _ => None,
        }
    }
}

/// Network row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkRow {
    pub id: String,
    pub name: String,
    pub driver: String,
    pub scope: String,
    pub internal: bool,
}

impl NetworkRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "name", "driver", "scope", "internal"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "driver" => Some(self.driver.clone()),
            "scope" => Some(self.scope.clone()),
            "internal" => Some(self.internal.to_string()),
            _ => None,
        }
    }
}

/// Service row returned from SELECT queries (Docker Compose)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceRow {
    pub name: String,
    pub image: String,
    pub status: String,
    pub ports: String,
    pub replicas: String,
}

impl ServiceRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "image", "status", "ports", "replicas"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "image" => Some(self.image.clone()),
            "status" => Some(self.status.clone()),
            "ports" => Some(self.ports.clone()),
            "replicas" => Some(self.replicas.clone()),
            _ => None,
        }
    }
}

/// Generic row enum for query results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DqlRow {
    Container(ContainerRow),
    Image(ImageRow),
    Volume(VolumeRow),
    Network(NetworkRow),
    Service(ServiceRow),
}

impl DqlRow {
    pub fn get(&self, column: &str) -> Option<String> {
        match self {
            DqlRow::Container(r) => r.get(column),
            DqlRow::Image(r) => r.get(column),
            DqlRow::Volume(r) => r.get(column),
            DqlRow::Network(r) => r.get(column),
            DqlRow::Service(r) => r.get(column),
        }
    }
}
