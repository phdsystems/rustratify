//! Row types for KQL query results

use serde::{Deserialize, Serialize};

/// Pod row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PodRow {
    pub name: String,
    pub namespace: String,
    pub status: String,
    pub ready: String,
    pub restarts: String,
    pub age: String,
    pub node: String,
    pub ip: String,
}

impl PodRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "namespace", "status", "ready", "restarts", "age", "node", "ip"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "namespace" => Some(self.namespace.clone()),
            "status" => Some(self.status.clone()),
            "ready" => Some(self.ready.clone()),
            "restarts" => Some(self.restarts.clone()),
            "age" => Some(self.age.clone()),
            "node" => Some(self.node.clone()),
            "ip" => Some(self.ip.clone()),
            _ => None,
        }
    }
}

/// Service row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceRow {
    pub name: String,
    pub namespace: String,
    pub type_: String,
    pub cluster_ip: String,
    pub external_ip: String,
    pub ports: String,
    pub age: String,
}

impl ServiceRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "namespace", "type", "cluster_ip", "external_ip", "ports", "age"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "namespace" => Some(self.namespace.clone()),
            "type" => Some(self.type_.clone()),
            "cluster_ip" => Some(self.cluster_ip.clone()),
            "external_ip" => Some(self.external_ip.clone()),
            "ports" => Some(self.ports.clone()),
            "age" => Some(self.age.clone()),
            _ => None,
        }
    }
}

/// Deployment row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentRow {
    pub name: String,
    pub namespace: String,
    pub ready: String,
    pub up_to_date: String,
    pub available: String,
    pub age: String,
}

impl DeploymentRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "namespace", "ready", "up_to_date", "available", "age"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "namespace" => Some(self.namespace.clone()),
            "ready" => Some(self.ready.clone()),
            "up_to_date" => Some(self.up_to_date.clone()),
            "available" => Some(self.available.clone()),
            "age" => Some(self.age.clone()),
            _ => None,
        }
    }
}

/// StatefulSet row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatefulSetRow {
    pub name: String,
    pub namespace: String,
    pub ready: String,
    pub age: String,
}

impl StatefulSetRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "namespace", "ready", "age"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "namespace" => Some(self.namespace.clone()),
            "ready" => Some(self.ready.clone()),
            "age" => Some(self.age.clone()),
            _ => None,
        }
    }
}

/// ConfigMap row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigMapRow {
    pub name: String,
    pub namespace: String,
    pub data_count: String,
    pub age: String,
}

impl ConfigMapRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "namespace", "data_count", "age"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "namespace" => Some(self.namespace.clone()),
            "data_count" => Some(self.data_count.clone()),
            "age" => Some(self.age.clone()),
            _ => None,
        }
    }
}

/// Secret row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretRow {
    pub name: String,
    pub namespace: String,
    pub type_: String,
    pub data_count: String,
    pub age: String,
}

impl SecretRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "namespace", "type", "data_count", "age"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "namespace" => Some(self.namespace.clone()),
            "type" => Some(self.type_.clone()),
            "data_count" => Some(self.data_count.clone()),
            "age" => Some(self.age.clone()),
            _ => None,
        }
    }
}

/// Namespace row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamespaceRow {
    pub name: String,
    pub status: String,
    pub age: String,
}

impl NamespaceRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "status", "age"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "status" => Some(self.status.clone()),
            "age" => Some(self.age.clone()),
            _ => None,
        }
    }
}

/// Node row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeRow {
    pub name: String,
    pub status: String,
    pub roles: String,
    pub age: String,
    pub version: String,
}

impl NodeRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "status", "roles", "age", "version"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "status" => Some(self.status.clone()),
            "roles" => Some(self.roles.clone()),
            "age" => Some(self.age.clone()),
            "version" => Some(self.version.clone()),
            _ => None,
        }
    }
}

/// Ingress row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngressRow {
    pub name: String,
    pub namespace: String,
    pub class: String,
    pub hosts: String,
    pub address: String,
    pub ports: String,
    pub age: String,
}

impl IngressRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "namespace", "class", "hosts", "address", "ports", "age"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "namespace" => Some(self.namespace.clone()),
            "class" => Some(self.class.clone()),
            "hosts" => Some(self.hosts.clone()),
            "address" => Some(self.address.clone()),
            "ports" => Some(self.ports.clone()),
            "age" => Some(self.age.clone()),
            _ => None,
        }
    }
}

/// Job row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRow {
    pub name: String,
    pub namespace: String,
    pub completions: String,
    pub duration: String,
    pub age: String,
}

impl JobRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "namespace", "completions", "duration", "age"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "namespace" => Some(self.namespace.clone()),
            "completions" => Some(self.completions.clone()),
            "duration" => Some(self.duration.clone()),
            "age" => Some(self.age.clone()),
            _ => None,
        }
    }
}

/// CronJob row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CronJobRow {
    pub name: String,
    pub namespace: String,
    pub schedule: String,
    pub suspend: String,
    pub active: String,
    pub last_schedule: String,
    pub age: String,
}

impl CronJobRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "namespace", "schedule", "suspend", "active", "last_schedule", "age"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "namespace" => Some(self.namespace.clone()),
            "schedule" => Some(self.schedule.clone()),
            "suspend" => Some(self.suspend.clone()),
            "active" => Some(self.active.clone()),
            "last_schedule" => Some(self.last_schedule.clone()),
            "age" => Some(self.age.clone()),
            _ => None,
        }
    }
}

/// Generic row enum for query results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KqlRow {
    Pod(PodRow),
    Service(ServiceRow),
    Deployment(DeploymentRow),
    StatefulSet(StatefulSetRow),
    ConfigMap(ConfigMapRow),
    Secret(SecretRow),
    Namespace(NamespaceRow),
    Node(NodeRow),
    Ingress(IngressRow),
    Job(JobRow),
    CronJob(CronJobRow),
}

impl KqlRow {
    pub fn get(&self, column: &str) -> Option<String> {
        match self {
            KqlRow::Pod(r) => r.get(column),
            KqlRow::Service(r) => r.get(column),
            KqlRow::Deployment(r) => r.get(column),
            KqlRow::StatefulSet(r) => r.get(column),
            KqlRow::ConfigMap(r) => r.get(column),
            KqlRow::Secret(r) => r.get(column),
            KqlRow::Namespace(r) => r.get(column),
            KqlRow::Node(r) => r.get(column),
            KqlRow::Ingress(r) => r.get(column),
            KqlRow::Job(r) => r.get(column),
            KqlRow::CronJob(r) => r.get(column),
        }
    }
}
