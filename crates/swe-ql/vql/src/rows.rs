//! Row types for VQL query results

use serde::{Deserialize, Serialize};

/// Vulnerability row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VulnerabilityRow {
    pub id: String,
    pub cve_id: String,
    pub severity: String,
    pub status: String,
    pub package: String,
    pub version: String,
    pub fixed_version: Option<String>,
    pub discovered_at: String,
}

impl VulnerabilityRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "cve_id",
            "severity",
            "status",
            "package",
            "version",
            "fixed_version",
            "discovered_at",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "cve_id" => Some(self.cve_id.clone()),
            "severity" => Some(self.severity.clone()),
            "status" => Some(self.status.clone()),
            "package" => Some(self.package.clone()),
            "version" => Some(self.version.clone()),
            "fixed_version" => self.fixed_version.clone(),
            "discovered_at" => Some(self.discovered_at.clone()),
            _ => None,
        }
    }
}

/// CVE row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CveRow {
    pub id: String,
    pub description: String,
    pub severity: String,
    pub cvss_score: f64,
    pub published_at: String,
    pub references: String,
}

impl CveRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "description",
            "severity",
            "cvss_score",
            "published_at",
            "references",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "description" => Some(self.description.clone()),
            "severity" => Some(self.severity.clone()),
            "cvss_score" => Some(self.cvss_score.to_string()),
            "published_at" => Some(self.published_at.clone()),
            "references" => Some(self.references.clone()),
            _ => None,
        }
    }
}

/// Scan row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanRow {
    pub id: String,
    pub scan_type: String,
    pub status: String,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub findings_count: u32,
    pub critical: u32,
    pub high: u32,
    pub medium: u32,
    pub low: u32,
}

impl ScanRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "type",
            "status",
            "started_at",
            "completed_at",
            "findings_count",
            "critical",
            "high",
            "medium",
            "low",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "type" => Some(self.scan_type.clone()),
            "status" => Some(self.status.clone()),
            "started_at" => Some(self.started_at.clone()),
            "completed_at" => self.completed_at.clone(),
            "findings_count" => Some(self.findings_count.to_string()),
            "critical" => Some(self.critical.to_string()),
            "high" => Some(self.high.to_string()),
            "medium" => Some(self.medium.to_string()),
            "low" => Some(self.low.to_string()),
            _ => None,
        }
    }
}

/// Policy row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyRow {
    pub id: String,
    pub name: String,
    pub policy_type: String,
    pub status: String,
    pub rules_count: u32,
    pub violations: u32,
}

impl PolicyRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "name",
            "type",
            "status",
            "rules_count",
            "violations",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "type" => Some(self.policy_type.clone()),
            "status" => Some(self.status.clone()),
            "rules_count" => Some(self.rules_count.to_string()),
            "violations" => Some(self.violations.to_string()),
            _ => None,
        }
    }
}

/// Finding row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingRow {
    pub id: String,
    pub scan_id: String,
    pub rule_id: String,
    pub severity: String,
    pub file: String,
    pub line: Option<u32>,
    pub message: String,
    pub status: String,
}

impl FindingRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "scan_id",
            "rule_id",
            "severity",
            "file",
            "line",
            "message",
            "status",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "scan_id" => Some(self.scan_id.clone()),
            "rule_id" => Some(self.rule_id.clone()),
            "severity" => Some(self.severity.clone()),
            "file" => Some(self.file.clone()),
            "line" => self.line.map(|l| l.to_string()),
            "message" => Some(self.message.clone()),
            "status" => Some(self.status.clone()),
            _ => None,
        }
    }
}

/// Advisory row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvisoryRow {
    pub id: String,
    pub title: String,
    pub severity: String,
    pub affected_packages: String,
    pub published_at: String,
    pub patched_versions: String,
}

impl AdvisoryRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "title",
            "severity",
            "affected_packages",
            "published_at",
            "patched_versions",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "title" => Some(self.title.clone()),
            "severity" => Some(self.severity.clone()),
            "affected_packages" => Some(self.affected_packages.clone()),
            "published_at" => Some(self.published_at.clone()),
            "patched_versions" => Some(self.patched_versions.clone()),
            _ => None,
        }
    }
}

/// Generic row enum for query results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VqlRow {
    Vulnerability(VulnerabilityRow),
    Cve(CveRow),
    Scan(ScanRow),
    Policy(PolicyRow),
    Finding(FindingRow),
    Advisory(AdvisoryRow),
}

impl VqlRow {
    pub fn get(&self, column: &str) -> Option<String> {
        match self {
            VqlRow::Vulnerability(r) => r.get(column),
            VqlRow::Cve(r) => r.get(column),
            VqlRow::Scan(r) => r.get(column),
            VqlRow::Policy(r) => r.get(column),
            VqlRow::Finding(r) => r.get(column),
            VqlRow::Advisory(r) => r.get(column),
        }
    }
}
