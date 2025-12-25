//! Row types for IQL query results

use serde::{Deserialize, Serialize};

/// Instance row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceRow {
    pub id: String,
    pub name: String,
    pub instance_type: String,
    pub status: String,
    pub public_ip: Option<String>,
    pub private_ip: Option<String>,
    pub region: String,
    pub zone: Option<String>,
    pub created_at: String,
}

impl InstanceRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "name",
            "type",
            "status",
            "public_ip",
            "private_ip",
            "region",
            "zone",
            "created_at",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "type" => Some(self.instance_type.clone()),
            "status" => Some(self.status.clone()),
            "public_ip" => self.public_ip.clone(),
            "private_ip" => self.private_ip.clone(),
            "region" => Some(self.region.clone()),
            "zone" => self.zone.clone(),
            "created_at" => Some(self.created_at.clone()),
            _ => None,
        }
    }
}

/// VPC row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VpcRow {
    pub id: String,
    pub name: String,
    pub cidr: String,
    pub status: String,
    pub region: String,
    pub is_default: bool,
}

impl VpcRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "name", "cidr", "status", "region", "is_default"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "cidr" => Some(self.cidr.clone()),
            "status" => Some(self.status.clone()),
            "region" => Some(self.region.clone()),
            "is_default" => Some(self.is_default.to_string()),
            _ => None,
        }
    }
}

/// Subnet row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubnetRow {
    pub id: String,
    pub name: String,
    pub vpc_id: String,
    pub cidr: String,
    pub zone: String,
    pub available_ips: u32,
}

impl SubnetRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "name", "vpc_id", "cidr", "zone", "available_ips"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "vpc_id" => Some(self.vpc_id.clone()),
            "cidr" => Some(self.cidr.clone()),
            "zone" => Some(self.zone.clone()),
            "available_ips" => Some(self.available_ips.to_string()),
            _ => None,
        }
    }
}

/// Security group row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityGroupRow {
    pub id: String,
    pub name: String,
    pub vpc_id: String,
    pub description: String,
    pub inbound_rules: String,
    pub outbound_rules: String,
}

impl SecurityGroupRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "name",
            "vpc_id",
            "description",
            "inbound_rules",
            "outbound_rules",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "vpc_id" => Some(self.vpc_id.clone()),
            "description" => Some(self.description.clone()),
            "inbound_rules" => Some(self.inbound_rules.clone()),
            "outbound_rules" => Some(self.outbound_rules.clone()),
            _ => None,
        }
    }
}

/// Load balancer row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadBalancerRow {
    pub id: String,
    pub name: String,
    pub lb_type: String,
    pub scheme: String,
    pub dns_name: String,
    pub status: String,
    pub listeners: String,
}

impl LoadBalancerRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "name",
            "type",
            "scheme",
            "dns_name",
            "status",
            "listeners",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "type" => Some(self.lb_type.clone()),
            "scheme" => Some(self.scheme.clone()),
            "dns_name" => Some(self.dns_name.clone()),
            "status" => Some(self.status.clone()),
            "listeners" => Some(self.listeners.clone()),
            _ => None,
        }
    }
}

/// Storage row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageRow {
    pub id: String,
    pub name: String,
    pub storage_type: String,
    pub size_gb: u64,
    pub status: String,
    pub iops: Option<u32>,
    pub encrypted: bool,
    pub attached_to: Option<String>,
}

impl StorageRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "name",
            "type",
            "size_gb",
            "status",
            "iops",
            "encrypted",
            "attached_to",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "type" => Some(self.storage_type.clone()),
            "size_gb" => Some(self.size_gb.to_string()),
            "status" => Some(self.status.clone()),
            "iops" => self.iops.map(|i| i.to_string()),
            "encrypted" => Some(self.encrypted.to_string()),
            "attached_to" => self.attached_to.clone(),
            _ => None,
        }
    }
}

/// DNS record row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsRecordRow {
    pub name: String,
    pub record_type: String,
    pub value: String,
    pub ttl: u32,
    pub zone: String,
}

impl DnsRecordRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "type", "value", "ttl", "zone"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "type" => Some(self.record_type.clone()),
            "value" => Some(self.value.clone()),
            "ttl" => Some(self.ttl.to_string()),
            "zone" => Some(self.zone.clone()),
            _ => None,
        }
    }
}

/// Certificate row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CertificateRow {
    pub id: String,
    pub domain: String,
    pub status: String,
    pub issuer: String,
    pub expires_at: String,
    pub auto_renew: bool,
}

impl CertificateRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "domain",
            "status",
            "issuer",
            "expires_at",
            "auto_renew",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "domain" => Some(self.domain.clone()),
            "status" => Some(self.status.clone()),
            "issuer" => Some(self.issuer.clone()),
            "expires_at" => Some(self.expires_at.clone()),
            "auto_renew" => Some(self.auto_renew.to_string()),
            _ => None,
        }
    }
}

/// Database row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseRow {
    pub id: String,
    pub name: String,
    pub engine: String,
    pub version: String,
    pub status: String,
    pub endpoint: String,
    pub size: String,
    pub multi_az: bool,
}

impl DatabaseRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "name",
            "engine",
            "version",
            "status",
            "endpoint",
            "size",
            "multi_az",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "engine" => Some(self.engine.clone()),
            "version" => Some(self.version.clone()),
            "status" => Some(self.status.clone()),
            "endpoint" => Some(self.endpoint.clone()),
            "size" => Some(self.size.clone()),
            "multi_az" => Some(self.multi_az.to_string()),
            _ => None,
        }
    }
}

/// Cache row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheRow {
    pub id: String,
    pub name: String,
    pub engine: String,
    pub node_type: String,
    pub status: String,
    pub endpoint: String,
    pub nodes: u32,
}

impl CacheRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "name",
            "engine",
            "node_type",
            "status",
            "endpoint",
            "nodes",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "engine" => Some(self.engine.clone()),
            "node_type" => Some(self.node_type.clone()),
            "status" => Some(self.status.clone()),
            "endpoint" => Some(self.endpoint.clone()),
            "nodes" => Some(self.nodes.to_string()),
            _ => None,
        }
    }
}

/// Generic row enum for query results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IqlRow {
    Instance(InstanceRow),
    Vpc(VpcRow),
    Subnet(SubnetRow),
    SecurityGroup(SecurityGroupRow),
    LoadBalancer(LoadBalancerRow),
    Storage(StorageRow),
    DnsRecord(DnsRecordRow),
    Certificate(CertificateRow),
    Database(DatabaseRow),
    Cache(CacheRow),
}

impl IqlRow {
    pub fn get(&self, column: &str) -> Option<String> {
        match self {
            IqlRow::Instance(r) => r.get(column),
            IqlRow::Vpc(r) => r.get(column),
            IqlRow::Subnet(r) => r.get(column),
            IqlRow::SecurityGroup(r) => r.get(column),
            IqlRow::LoadBalancer(r) => r.get(column),
            IqlRow::Storage(r) => r.get(column),
            IqlRow::DnsRecord(r) => r.get(column),
            IqlRow::Certificate(r) => r.get(column),
            IqlRow::Database(r) => r.get(column),
            IqlRow::Cache(r) => r.get(column),
        }
    }
}
