//! Security Backend trait definition

use async_trait::async_trait;
use ql_api::Result;
use serde::{Deserialize, Serialize};

/// Filters for vulnerability queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VulnerabilityFilters {
    pub severity: Option<String>,
    pub status: Option<String>,
    pub package: Option<String>,
    pub cve_id: Option<String>,
}

/// Filters for CVE queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CveFilters {
    pub severity: Option<String>,
    pub cvss_min: Option<f64>,
    pub cvss_max: Option<f64>,
    pub published_after: Option<String>,
}

/// Filters for scan queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanFilters {
    pub scan_type: Option<String>,
    pub status: Option<String>,
    pub severity: Option<String>,
}

/// Filters for policy queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyFilters {
    pub policy_type: Option<String>,
    pub status: Option<String>,
}

/// Filters for finding queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingFilters {
    pub scan_id: Option<String>,
    pub severity: Option<String>,
    pub status: Option<String>,
}

/// Filters for advisory queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvisoryFilters {
    pub severity: Option<String>,
    pub package: Option<String>,
    pub published_after: Option<String>,
}

/// Vulnerability data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VulnerabilityData {
    pub id: String,
    pub cve_id: String,
    pub severity: String,
    pub status: String,
    pub package: String,
    pub version: String,
    pub fixed_version: Option<String>,
    pub discovered_at: String,
}

/// CVE data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CveData {
    pub id: String,
    pub description: String,
    pub severity: String,
    pub cvss_score: f64,
    pub published_at: String,
    pub references: Vec<String>,
}

/// Scan data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanData {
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

/// Policy data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyData {
    pub id: String,
    pub name: String,
    pub policy_type: String,
    pub status: String,
    pub rules_count: u32,
    pub violations: u32,
}

/// Finding data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingData {
    pub id: String,
    pub scan_id: String,
    pub rule_id: String,
    pub severity: String,
    pub file: String,
    pub line: Option<u32>,
    pub message: String,
    pub status: String,
}

/// Advisory data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvisoryData {
    pub id: String,
    pub title: String,
    pub severity: String,
    pub affected_packages: Vec<String>,
    pub published_at: String,
    pub patched_versions: Vec<String>,
}

/// Trait for security backends (vulnerability scanners, security tools, etc.)
#[async_trait]
pub trait SecurityBackend: Send + Sync {
    /// Query vulnerabilities with filters
    async fn query_vulnerabilities(
        &self,
        filters: Option<&VulnerabilityFilters>,
    ) -> Result<Vec<VulnerabilityData>>;

    /// Query CVEs with filters
    async fn query_cves(&self, filters: Option<&CveFilters>) -> Result<Vec<CveData>>;

    /// Query scans with filters
    async fn query_scans(&self, filters: Option<&ScanFilters>) -> Result<Vec<ScanData>>;

    /// Query policies with filters
    async fn query_policies(&self, filters: Option<&PolicyFilters>) -> Result<Vec<PolicyData>>;

    /// Query findings with filters
    async fn query_findings(&self, filters: Option<&FindingFilters>) -> Result<Vec<FindingData>>;

    /// Query advisories with filters
    async fn query_advisories(
        &self,
        filters: Option<&AdvisoryFilters>,
    ) -> Result<Vec<AdvisoryData>>;

    /// Trigger a security scan
    async fn scan(&self, target: &str, scan_type: &str) -> Result<String>;

    /// Suppress a vulnerability
    async fn suppress_vulnerability(&self, vuln_id: &str, reason: &str) -> Result<()>;

    /// Remediate a vulnerability
    async fn remediate(&self, vuln_id: &str, action: &str) -> Result<()>;

    /// Create a security exception
    async fn create_exception(
        &self,
        vuln_id: &str,
        expiry: &str,
        justification: &str,
    ) -> Result<()>;
}

/// Mock implementation of SecurityBackend for testing and development
#[derive(Debug, Clone)]
pub struct MockSecurityBackend;

impl MockSecurityBackend {
    /// Create a new mock backend
    pub fn new() -> Self {
        Self
    }
}

impl Default for MockSecurityBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SecurityBackend for MockSecurityBackend {
    async fn query_vulnerabilities(
        &self,
        _filters: Option<&VulnerabilityFilters>,
    ) -> Result<Vec<VulnerabilityData>> {
        Ok(vec![
            VulnerabilityData {
                id: "vuln-001".to_string(),
                cve_id: "CVE-2024-1234".to_string(),
                severity: "critical".to_string(),
                status: "open".to_string(),
                package: "openssl".to_string(),
                version: "1.1.1k".to_string(),
                fixed_version: Some("1.1.1w".to_string()),
                discovered_at: "2024-12-01T10:00:00Z".to_string(),
            },
            VulnerabilityData {
                id: "vuln-002".to_string(),
                cve_id: "CVE-2024-5678".to_string(),
                severity: "high".to_string(),
                status: "open".to_string(),
                package: "nodejs".to_string(),
                version: "18.0.0".to_string(),
                fixed_version: Some("18.19.0".to_string()),
                discovered_at: "2024-12-15T14:30:00Z".to_string(),
            },
            VulnerabilityData {
                id: "vuln-003".to_string(),
                cve_id: "CVE-2024-9012".to_string(),
                severity: "medium".to_string(),
                status: "suppressed".to_string(),
                package: "lodash".to_string(),
                version: "4.17.15".to_string(),
                fixed_version: Some("4.17.21".to_string()),
                discovered_at: "2024-11-20T08:15:00Z".to_string(),
            },
        ])
    }

    async fn query_cves(&self, _filters: Option<&CveFilters>) -> Result<Vec<CveData>> {
        Ok(vec![
            CveData {
                id: "CVE-2024-1234".to_string(),
                description: "Remote code execution vulnerability in OpenSSL".to_string(),
                severity: "critical".to_string(),
                cvss_score: 9.8,
                published_at: "2024-12-01T00:00:00Z".to_string(),
                references: vec![
                    "https://nvd.nist.gov/vuln/detail/CVE-2024-1234".to_string(),
                    "https://www.openssl.org/news/secadv/20241201.txt".to_string(),
                ],
            },
            CveData {
                id: "CVE-2024-5678".to_string(),
                description: "Path traversal vulnerability in Node.js".to_string(),
                severity: "high".to_string(),
                cvss_score: 7.5,
                published_at: "2024-12-15T00:00:00Z".to_string(),
                references: vec![
                    "https://nvd.nist.gov/vuln/detail/CVE-2024-5678".to_string(),
                    "https://nodejs.org/en/blog/vulnerability/december-2024-security-releases/"
                        .to_string(),
                ],
            },
            CveData {
                id: "CVE-2024-9012".to_string(),
                description: "Prototype pollution in lodash".to_string(),
                severity: "medium".to_string(),
                cvss_score: 5.3,
                published_at: "2024-11-20T00:00:00Z".to_string(),
                references: vec![
                    "https://nvd.nist.gov/vuln/detail/CVE-2024-9012".to_string(),
                    "https://github.com/lodash/lodash/security/advisories".to_string(),
                ],
            },
        ])
    }

    async fn query_scans(&self, _filters: Option<&ScanFilters>) -> Result<Vec<ScanData>> {
        Ok(vec![
            ScanData {
                id: "scan-001".to_string(),
                scan_type: "container".to_string(),
                status: "completed".to_string(),
                started_at: "2024-12-24T08:00:00Z".to_string(),
                completed_at: Some("2024-12-24T08:15:00Z".to_string()),
                findings_count: 15,
                critical: 2,
                high: 5,
                medium: 6,
                low: 2,
            },
            ScanData {
                id: "scan-002".to_string(),
                scan_type: "code".to_string(),
                status: "completed".to_string(),
                started_at: "2024-12-24T07:00:00Z".to_string(),
                completed_at: Some("2024-12-24T07:45:00Z".to_string()),
                findings_count: 8,
                critical: 0,
                high: 2,
                medium: 4,
                low: 2,
            },
            ScanData {
                id: "scan-003".to_string(),
                scan_type: "dependency".to_string(),
                status: "running".to_string(),
                started_at: "2024-12-24T09:30:00Z".to_string(),
                completed_at: None,
                findings_count: 0,
                critical: 0,
                high: 0,
                medium: 0,
                low: 0,
            },
        ])
    }

    async fn query_policies(&self, _filters: Option<&PolicyFilters>) -> Result<Vec<PolicyData>> {
        Ok(vec![
            PolicyData {
                id: "policy-001".to_string(),
                name: "Zero Critical Vulnerabilities".to_string(),
                policy_type: "vulnerability".to_string(),
                status: "active".to_string(),
                rules_count: 3,
                violations: 2,
            },
            PolicyData {
                id: "policy-002".to_string(),
                name: "Secure Code Standards".to_string(),
                policy_type: "code".to_string(),
                status: "active".to_string(),
                rules_count: 15,
                violations: 8,
            },
            PolicyData {
                id: "policy-003".to_string(),
                name: "Container Security Baseline".to_string(),
                policy_type: "container".to_string(),
                status: "active".to_string(),
                rules_count: 10,
                violations: 5,
            },
        ])
    }

    async fn query_findings(
        &self,
        _filters: Option<&FindingFilters>,
    ) -> Result<Vec<FindingData>> {
        Ok(vec![
            FindingData {
                id: "finding-001".to_string(),
                scan_id: "scan-002".to_string(),
                rule_id: "RULE-SQL-001".to_string(),
                severity: "high".to_string(),
                file: "src/database/query.rs".to_string(),
                line: Some(145),
                message: "Potential SQL injection vulnerability".to_string(),
                status: "open".to_string(),
            },
            FindingData {
                id: "finding-002".to_string(),
                scan_id: "scan-002".to_string(),
                rule_id: "RULE-XSS-001".to_string(),
                severity: "medium".to_string(),
                file: "src/api/handlers.rs".to_string(),
                line: Some(78),
                message: "Unescaped user input in response".to_string(),
                status: "open".to_string(),
            },
            FindingData {
                id: "finding-003".to_string(),
                scan_id: "scan-001".to_string(),
                rule_id: "RULE-CONTAINER-001".to_string(),
                severity: "critical".to_string(),
                file: "Dockerfile".to_string(),
                line: Some(5),
                message: "Running container as root user".to_string(),
                status: "resolved".to_string(),
            },
        ])
    }

    async fn query_advisories(
        &self,
        _filters: Option<&AdvisoryFilters>,
    ) -> Result<Vec<AdvisoryData>> {
        Ok(vec![
            AdvisoryData {
                id: "advisory-001".to_string(),
                title: "Critical Security Update for OpenSSL".to_string(),
                severity: "critical".to_string(),
                affected_packages: vec!["openssl".to_string(), "libssl".to_string()],
                published_at: "2024-12-01T00:00:00Z".to_string(),
                patched_versions: vec!["1.1.1w".to_string(), "3.0.12".to_string()],
            },
            AdvisoryData {
                id: "advisory-002".to_string(),
                title: "Security Fix for Node.js Path Traversal".to_string(),
                severity: "high".to_string(),
                affected_packages: vec!["nodejs".to_string()],
                published_at: "2024-12-15T00:00:00Z".to_string(),
                patched_versions: vec!["18.19.0".to_string(), "20.11.0".to_string()],
            },
            AdvisoryData {
                id: "advisory-003".to_string(),
                title: "Lodash Prototype Pollution Fix".to_string(),
                severity: "medium".to_string(),
                affected_packages: vec!["lodash".to_string()],
                published_at: "2024-11-20T00:00:00Z".to_string(),
                patched_versions: vec!["4.17.21".to_string()],
            },
        ])
    }

    async fn scan(&self, target: &str, scan_type: &str) -> Result<String> {
        if target.is_empty() {
            return Err(ql_api::QlError::Other("Target cannot be empty".into()));
        }
        if scan_type.is_empty() {
            return Err(ql_api::QlError::Other("Scan type cannot be empty".into()));
        }
        // Generate a random scan ID
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hash, Hasher};
        let mut hasher = RandomState::new().build_hasher();
        target.hash(&mut hasher);
        scan_type.hash(&mut hasher);
        let hash = hasher.finish();
        Ok(format!("scan-{:x}", hash & 0xFFFFFFFF))
    }

    async fn suppress_vulnerability(&self, vuln_id: &str, reason: &str) -> Result<()> {
        if vuln_id.is_empty() {
            return Err(ql_api::QlError::Other(
                "Vulnerability ID cannot be empty".into(),
            ));
        }
        if reason.is_empty() {
            return Err(ql_api::QlError::Other("Reason cannot be empty".into()));
        }
        Ok(())
    }

    async fn remediate(&self, vuln_id: &str, action: &str) -> Result<()> {
        if vuln_id.is_empty() {
            return Err(ql_api::QlError::Other(
                "Vulnerability ID cannot be empty".into(),
            ));
        }
        if action.is_empty() {
            return Err(ql_api::QlError::Other("Action cannot be empty".into()));
        }
        Ok(())
    }

    async fn create_exception(
        &self,
        vuln_id: &str,
        expiry: &str,
        justification: &str,
    ) -> Result<()> {
        if vuln_id.is_empty() {
            return Err(ql_api::QlError::Other(
                "Vulnerability ID cannot be empty".into(),
            ));
        }
        if expiry.is_empty() {
            return Err(ql_api::QlError::Other("Expiry cannot be empty".into()));
        }
        if justification.is_empty() {
            return Err(ql_api::QlError::Other("Justification cannot be empty".into()));
        }
        Ok(())
    }
}
