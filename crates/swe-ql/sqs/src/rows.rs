//! Row types for SQS query results

use serde::{Deserialize, Serialize};

/// Secret row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretRow {
    pub id: String,
    pub name: String,
    pub vault: String,
    pub version: u32,
    pub created_at: String,
    pub expires_at: Option<String>,
    pub rotated_at: Option<String>,
    pub accessed_at: Option<String>,
}

impl SecretRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "name",
            "vault",
            "version",
            "created_at",
            "expires_at",
            "rotated_at",
            "accessed_at",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "vault" => Some(self.vault.clone()),
            "version" => Some(self.version.to_string()),
            "created_at" => Some(self.created_at.clone()),
            "expires_at" => self.expires_at.clone(),
            "rotated_at" => self.rotated_at.clone(),
            "accessed_at" => self.accessed_at.clone(),
            _ => None,
        }
    }
}

/// Vault row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultRow {
    pub id: String,
    pub name: String,
    pub vault_type: String,
    pub status: String,
    pub secrets_count: u32,
    pub created_at: String,
}

impl VaultRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "name", "type", "status", "secrets_count", "created_at"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "type" => Some(self.vault_type.clone()),
            "status" => Some(self.status.clone()),
            "secrets_count" => Some(self.secrets_count.to_string()),
            "created_at" => Some(self.created_at.clone()),
            _ => None,
        }
    }
}

/// Rotation row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RotationRow {
    pub id: String,
    pub secret_id: String,
    pub status: String,
    pub scheduled_at: String,
    pub completed_at: Option<String>,
    pub next_rotation: Option<String>,
}

impl RotationRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "secret_id",
            "status",
            "scheduled_at",
            "completed_at",
            "next_rotation",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "secret_id" => Some(self.secret_id.clone()),
            "status" => Some(self.status.clone()),
            "scheduled_at" => Some(self.scheduled_at.clone()),
            "completed_at" => self.completed_at.clone(),
            "next_rotation" => self.next_rotation.clone(),
            _ => None,
        }
    }
}

/// Access log row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessLogRow {
    pub id: String,
    pub secret_id: String,
    pub accessor: String,
    pub action: String,
    pub timestamp: String,
    pub ip_address: String,
}

impl AccessLogRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "secret_id",
            "accessor",
            "action",
            "timestamp",
            "ip_address",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "secret_id" => Some(self.secret_id.clone()),
            "accessor" => Some(self.accessor.clone()),
            "action" => Some(self.action.clone()),
            "timestamp" => Some(self.timestamp.clone()),
            "ip_address" => Some(self.ip_address.clone()),
            _ => None,
        }
    }
}

/// Policy row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyRow {
    pub id: String,
    pub name: String,
    pub vault: String,
    pub permissions: String,
    pub principals: String,
    pub created_at: String,
}

impl PolicyRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "name",
            "vault",
            "permissions",
            "principals",
            "created_at",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "vault" => Some(self.vault.clone()),
            "permissions" => Some(self.permissions.clone()),
            "principals" => Some(self.principals.clone()),
            "created_at" => Some(self.created_at.clone()),
            _ => None,
        }
    }
}

/// Generic row enum for query results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SqsRow {
    Secret(SecretRow),
    Vault(VaultRow),
    Rotation(RotationRow),
    AccessLog(AccessLogRow),
    Policy(PolicyRow),
}

impl SqsRow {
    pub fn get(&self, column: &str) -> Option<String> {
        match self {
            SqsRow::Secret(r) => r.get(column),
            SqsRow::Vault(r) => r.get(column),
            SqsRow::Rotation(r) => r.get(column),
            SqsRow::AccessLog(r) => r.get(column),
            SqsRow::Policy(r) => r.get(column),
        }
    }
}
