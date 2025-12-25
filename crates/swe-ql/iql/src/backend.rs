//! Infrastructure backend trait definition

use async_trait::async_trait;
use ql_api::Result;
use crate::rows::*;

/// Filters for querying instances
#[derive(Debug, Clone, Default)]
pub struct InstanceFilters {
    pub status: Option<String>,
    pub region: Option<String>,
    pub zone: Option<String>,
    pub instance_type: Option<String>,
}

/// Filters for querying storage
#[derive(Debug, Clone, Default)]
pub struct StorageFilters {
    pub attached_to: Option<String>,
    pub status: Option<String>,
}

/// Filters for querying DNS records
#[derive(Debug, Clone, Default)]
pub struct DnsFilters {
    pub zone: Option<String>,
    pub record_type: Option<String>,
}

/// Security group rule update
#[derive(Debug, Clone)]
pub struct SecurityGroupRules {
    pub inbound: Vec<SecurityRule>,
    pub outbound: Vec<SecurityRule>,
}

/// Individual security rule
#[derive(Debug, Clone)]
pub struct SecurityRule {
    pub protocol: String,
    pub port_range: String,
    pub source: String,
    pub description: Option<String>,
}

/// Infrastructure backend trait
///
/// Implement this trait to provide infrastructure query and management capabilities
/// for different cloud providers (AWS, Azure, GCP, etc.)
#[async_trait]
pub trait InfrastructureBackend: Send + Sync {
    // Query operations

    /// Query instances with optional filters
    async fn query_instances(&self, filters: Option<&InstanceFilters>) -> Result<Vec<InstanceRow>>;

    /// Query VPCs
    async fn query_vpcs(&self) -> Result<Vec<VpcRow>>;

    /// Query subnets, optionally filtered by VPC ID
    async fn query_subnets(&self, vpc_id: Option<&str>) -> Result<Vec<SubnetRow>>;

    /// Query security groups, optionally filtered by VPC ID
    async fn query_security_groups(&self, vpc_id: Option<&str>) -> Result<Vec<SecurityGroupRow>>;

    /// Query load balancers
    async fn query_load_balancers(&self) -> Result<Vec<LoadBalancerRow>>;

    /// Query storage volumes with optional filters
    async fn query_storage(&self, filters: Option<&StorageFilters>) -> Result<Vec<StorageRow>>;

    /// Query DNS records with optional filters
    async fn query_dns_records(&self, filters: Option<&DnsFilters>) -> Result<Vec<DnsRecordRow>>;

    /// Query SSL/TLS certificates
    async fn query_certificates(&self) -> Result<Vec<CertificateRow>>;

    /// Query managed databases
    async fn query_databases(&self) -> Result<Vec<DatabaseRow>>;

    /// Query cache clusters
    async fn query_caches(&self) -> Result<Vec<CacheRow>>;

    // Instance management operations

    /// Start an instance by ID
    async fn start_instance(&self, id: &str) -> Result<()>;

    /// Stop an instance by ID
    async fn stop_instance(&self, id: &str) -> Result<()>;

    /// Terminate an instance by ID
    async fn terminate_instance(&self, id: &str) -> Result<()>;

    // Storage operations

    /// Create a snapshot of a volume
    async fn create_snapshot(&self, volume_id: &str) -> Result<String>;

    /// Delete a snapshot by ID
    async fn delete_snapshot(&self, snapshot_id: &str) -> Result<()>;

    // Security operations

    /// Update security group rules
    async fn update_security_group(&self, id: &str, rules: SecurityGroupRules) -> Result<()>;

    // Database operations

    /// Scale a database to a new instance size
    async fn scale_database(&self, id: &str, new_size: &str) -> Result<()>;

    // Cache operations

    /// Invalidate cache entries matching a pattern
    async fn invalidate_cache(&self, id: &str, pattern: &str) -> Result<()>;
}

use std::sync::{Arc, Mutex};

/// Operation log entry for tracking write operations
#[derive(Debug, Clone)]
pub struct OperationLog {
    pub operation: String,
    pub resource_id: String,
    pub details: Option<String>,
    pub timestamp: String,
}

/// Mock infrastructure backend for testing
pub struct MockInfrastructureBackend {
    /// Log of all write operations performed
    operation_log: Arc<Mutex<Vec<OperationLog>>>,
}

impl MockInfrastructureBackend {
    pub fn new() -> Self {
        Self {
            operation_log: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Get the operation log for testing purposes
    pub fn get_operation_log(&self) -> Vec<OperationLog> {
        self.operation_log.lock().unwrap().clone()
    }

    /// Clear the operation log
    pub fn clear_operation_log(&self) {
        self.operation_log.lock().unwrap().clear();
    }

    fn log_operation(&self, operation: String, resource_id: String, details: Option<String>) {
        let log_entry = OperationLog {
            operation,
            resource_id,
            details,
            timestamp: chrono::Utc::now().to_rfc3339(),
        };
        self.operation_log.lock().unwrap().push(log_entry);
    }
}

impl Default for MockInfrastructureBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl InfrastructureBackend for MockInfrastructureBackend {
    async fn query_instances(&self, _filters: Option<&InstanceFilters>) -> Result<Vec<InstanceRow>> {
        Ok(vec![
            InstanceRow {
                id: "i-1234567890abcdef0".to_string(),
                name: "web-server-1".to_string(),
                instance_type: "t3.medium".to_string(),
                status: "running".to_string(),
                public_ip: Some("54.123.45.67".to_string()),
                private_ip: Some("10.0.1.10".to_string()),
                region: "us-east-1".to_string(),
                zone: Some("us-east-1a".to_string()),
                created_at: "2024-01-15T10:30:00Z".to_string(),
            },
            InstanceRow {
                id: "i-0987654321fedcba0".to_string(),
                name: "db-server-1".to_string(),
                instance_type: "r5.large".to_string(),
                status: "running".to_string(),
                public_ip: None,
                private_ip: Some("10.0.2.20".to_string()),
                region: "us-east-1".to_string(),
                zone: Some("us-east-1b".to_string()),
                created_at: "2024-01-15T11:00:00Z".to_string(),
            },
            InstanceRow {
                id: "i-abcdef1234567890f".to_string(),
                name: "api-server-1".to_string(),
                instance_type: "t3.large".to_string(),
                status: "stopped".to_string(),
                public_ip: Some("54.123.45.68".to_string()),
                private_ip: Some("10.0.1.15".to_string()),
                region: "us-east-1".to_string(),
                zone: Some("us-east-1a".to_string()),
                created_at: "2024-01-16T09:00:00Z".to_string(),
            },
        ])
    }

    async fn query_vpcs(&self) -> Result<Vec<VpcRow>> {
        Ok(vec![
            VpcRow {
                id: "vpc-0123456789abcdef0".to_string(),
                name: "main-vpc".to_string(),
                cidr: "10.0.0.0/16".to_string(),
                status: "available".to_string(),
                region: "us-east-1".to_string(),
                is_default: false,
            },
            VpcRow {
                id: "vpc-1234567890abcdef1".to_string(),
                name: "staging-vpc".to_string(),
                cidr: "10.1.0.0/16".to_string(),
                status: "available".to_string(),
                region: "us-east-1".to_string(),
                is_default: false,
            },
            VpcRow {
                id: "vpc-abcdef0123456789a".to_string(),
                name: "default-vpc".to_string(),
                cidr: "172.31.0.0/16".to_string(),
                status: "available".to_string(),
                region: "us-east-1".to_string(),
                is_default: true,
            },
        ])
    }

    async fn query_subnets(&self, _vpc_id: Option<&str>) -> Result<Vec<SubnetRow>> {
        Ok(vec![
            SubnetRow {
                id: "subnet-01234567".to_string(),
                name: "public-subnet-1a".to_string(),
                vpc_id: "vpc-0123456789abcdef0".to_string(),
                cidr: "10.0.1.0/24".to_string(),
                zone: "us-east-1a".to_string(),
                available_ips: 251,
            },
            SubnetRow {
                id: "subnet-89abcdef".to_string(),
                name: "private-subnet-1b".to_string(),
                vpc_id: "vpc-0123456789abcdef0".to_string(),
                cidr: "10.0.2.0/24".to_string(),
                zone: "us-east-1b".to_string(),
                available_ips: 251,
            },
            SubnetRow {
                id: "subnet-12345abc".to_string(),
                name: "public-subnet-1c".to_string(),
                vpc_id: "vpc-0123456789abcdef0".to_string(),
                cidr: "10.0.3.0/24".to_string(),
                zone: "us-east-1c".to_string(),
                available_ips: 200,
            },
        ])
    }

    async fn query_security_groups(&self, _vpc_id: Option<&str>) -> Result<Vec<SecurityGroupRow>> {
        Ok(vec![
            SecurityGroupRow {
                id: "sg-0123456789abcdef0".to_string(),
                name: "web-sg".to_string(),
                vpc_id: "vpc-0123456789abcdef0".to_string(),
                description: "Security group for web servers".to_string(),
                inbound_rules: "tcp:80:0.0.0.0/0, tcp:443:0.0.0.0/0".to_string(),
                outbound_rules: "all:all:0.0.0.0/0".to_string(),
            },
            SecurityGroupRow {
                id: "sg-1234567890abcdef1".to_string(),
                name: "db-sg".to_string(),
                vpc_id: "vpc-0123456789abcdef0".to_string(),
                description: "Security group for database servers".to_string(),
                inbound_rules: "tcp:5432:10.0.0.0/16, tcp:3306:10.0.0.0/16".to_string(),
                outbound_rules: "all:all:0.0.0.0/0".to_string(),
            },
            SecurityGroupRow {
                id: "sg-abcdef0123456789a".to_string(),
                name: "ssh-sg".to_string(),
                vpc_id: "vpc-0123456789abcdef0".to_string(),
                description: "Security group for SSH access".to_string(),
                inbound_rules: "tcp:22:203.0.113.0/24".to_string(),
                outbound_rules: "all:all:0.0.0.0/0".to_string(),
            },
        ])
    }

    async fn query_load_balancers(&self) -> Result<Vec<LoadBalancerRow>> {
        Ok(vec![
            LoadBalancerRow {
                id: "arn:aws:elasticloadbalancing:us-east-1:123456789012:loadbalancer/app/my-alb/50dc6c495c0c9188".to_string(),
                name: "my-alb".to_string(),
                lb_type: "application".to_string(),
                scheme: "internet-facing".to_string(),
                dns_name: "my-alb-1234567890.us-east-1.elb.amazonaws.com".to_string(),
                status: "active".to_string(),
                listeners: "HTTP:80, HTTPS:443".to_string(),
            },
            LoadBalancerRow {
                id: "arn:aws:elasticloadbalancing:us-east-1:123456789012:loadbalancer/net/my-nlb/abcd1234efgh5678".to_string(),
                name: "my-nlb".to_string(),
                lb_type: "network".to_string(),
                scheme: "internal".to_string(),
                dns_name: "my-nlb-abcd1234.us-east-1.elb.amazonaws.com".to_string(),
                status: "active".to_string(),
                listeners: "TCP:443, TCP:3306".to_string(),
            },
            LoadBalancerRow {
                id: "arn:aws:elasticloadbalancing:us-east-1:123456789012:loadbalancer/app/staging-alb/xyz789abc123def4".to_string(),
                name: "staging-alb".to_string(),
                lb_type: "application".to_string(),
                scheme: "internet-facing".to_string(),
                dns_name: "staging-alb-xyz789.us-east-1.elb.amazonaws.com".to_string(),
                status: "provisioning".to_string(),
                listeners: "HTTP:80".to_string(),
            },
        ])
    }

    async fn query_storage(&self, _filters: Option<&StorageFilters>) -> Result<Vec<StorageRow>> {
        Ok(vec![
            StorageRow {
                id: "vol-0123456789abcdef0".to_string(),
                name: "web-data".to_string(),
                storage_type: "gp3".to_string(),
                size_gb: 100,
                status: "in-use".to_string(),
                iops: Some(3000),
                encrypted: true,
                attached_to: Some("i-1234567890abcdef0".to_string()),
            },
            StorageRow {
                id: "vol-0987654321fedcba0".to_string(),
                name: "db-data".to_string(),
                storage_type: "io2".to_string(),
                size_gb: 500,
                status: "in-use".to_string(),
                iops: Some(10000),
                encrypted: true,
                attached_to: Some("i-0987654321fedcba0".to_string()),
            },
            StorageRow {
                id: "vol-abc123def456789gh".to_string(),
                name: "backup-volume".to_string(),
                storage_type: "sc1".to_string(),
                size_gb: 1000,
                status: "available".to_string(),
                iops: None,
                encrypted: true,
                attached_to: None,
            },
        ])
    }

    async fn query_dns_records(&self, _filters: Option<&DnsFilters>) -> Result<Vec<DnsRecordRow>> {
        Ok(vec![
            DnsRecordRow {
                name: "www.example.com".to_string(),
                record_type: "A".to_string(),
                value: "54.123.45.67".to_string(),
                ttl: 300,
                zone: "example.com".to_string(),
            },
            DnsRecordRow {
                name: "api.example.com".to_string(),
                record_type: "CNAME".to_string(),
                value: "my-alb-1234567890.us-east-1.elb.amazonaws.com".to_string(),
                ttl: 300,
                zone: "example.com".to_string(),
            },
            DnsRecordRow {
                name: "example.com".to_string(),
                record_type: "MX".to_string(),
                value: "10 mail.example.com".to_string(),
                ttl: 3600,
                zone: "example.com".to_string(),
            },
        ])
    }

    async fn query_certificates(&self) -> Result<Vec<CertificateRow>> {
        Ok(vec![
            CertificateRow {
                id: "arn:aws:acm:us-east-1:123456789012:certificate/12345678-1234-1234-1234-123456789012".to_string(),
                domain: "*.example.com".to_string(),
                status: "ISSUED".to_string(),
                issuer: "Amazon".to_string(),
                expires_at: "2025-01-15T00:00:00Z".to_string(),
                auto_renew: true,
            },
            CertificateRow {
                id: "arn:aws:acm:us-east-1:123456789012:certificate/87654321-4321-4321-4321-210987654321".to_string(),
                domain: "api.example.com".to_string(),
                status: "ISSUED".to_string(),
                issuer: "Amazon".to_string(),
                expires_at: "2025-06-20T00:00:00Z".to_string(),
                auto_renew: true,
            },
            CertificateRow {
                id: "arn:aws:acm:us-east-1:123456789012:certificate/abcdefab-abcd-abcd-abcd-abcdefabcdef".to_string(),
                domain: "staging.example.com".to_string(),
                status: "PENDING_VALIDATION".to_string(),
                issuer: "Amazon".to_string(),
                expires_at: "2025-03-01T00:00:00Z".to_string(),
                auto_renew: false,
            },
        ])
    }

    async fn query_databases(&self) -> Result<Vec<DatabaseRow>> {
        Ok(vec![
            DatabaseRow {
                id: "mydb-instance-1".to_string(),
                name: "production-db".to_string(),
                engine: "postgres".to_string(),
                version: "15.4".to_string(),
                status: "available".to_string(),
                endpoint: "mydb-instance-1.c1234567890.us-east-1.rds.amazonaws.com:5432".to_string(),
                size: "db.r5.large".to_string(),
                multi_az: true,
            },
            DatabaseRow {
                id: "mydb-instance-2".to_string(),
                name: "analytics-db".to_string(),
                engine: "mysql".to_string(),
                version: "8.0.35".to_string(),
                status: "available".to_string(),
                endpoint: "mydb-instance-2.c0987654321.us-east-1.rds.amazonaws.com:3306".to_string(),
                size: "db.m5.xlarge".to_string(),
                multi_az: false,
            },
            DatabaseRow {
                id: "mydb-instance-3".to_string(),
                name: "staging-db".to_string(),
                engine: "postgres".to_string(),
                version: "14.9".to_string(),
                status: "backing-up".to_string(),
                endpoint: "mydb-instance-3.cabcdefghij.us-east-1.rds.amazonaws.com:5432".to_string(),
                size: "db.t3.medium".to_string(),
                multi_az: false,
            },
        ])
    }

    async fn query_caches(&self) -> Result<Vec<CacheRow>> {
        Ok(vec![
            CacheRow {
                id: "my-redis-cluster".to_string(),
                name: "session-cache".to_string(),
                engine: "redis".to_string(),
                node_type: "cache.r5.large".to_string(),
                status: "available".to_string(),
                endpoint: "my-redis-cluster.abc123.0001.use1.cache.amazonaws.com:6379".to_string(),
                nodes: 3,
            },
            CacheRow {
                id: "memcached-cluster".to_string(),
                name: "app-cache".to_string(),
                engine: "memcached".to_string(),
                node_type: "cache.m5.large".to_string(),
                status: "available".to_string(),
                endpoint: "memcached-cluster.def456.cfg.use1.cache.amazonaws.com:11211".to_string(),
                nodes: 2,
            },
            CacheRow {
                id: "redis-staging".to_string(),
                name: "staging-cache".to_string(),
                engine: "redis".to_string(),
                node_type: "cache.t3.micro".to_string(),
                status: "creating".to_string(),
                endpoint: "redis-staging.ghi789.0001.use1.cache.amazonaws.com:6379".to_string(),
                nodes: 1,
            },
        ])
    }

    async fn start_instance(&self, id: &str) -> Result<()> {
        self.log_operation(
            "start_instance".to_string(),
            id.to_string(),
            Some("Instance started successfully".to_string()),
        );
        Ok(())
    }

    async fn stop_instance(&self, id: &str) -> Result<()> {
        self.log_operation(
            "stop_instance".to_string(),
            id.to_string(),
            Some("Instance stopped successfully".to_string()),
        );
        Ok(())
    }

    async fn terminate_instance(&self, id: &str) -> Result<()> {
        self.log_operation(
            "terminate_instance".to_string(),
            id.to_string(),
            Some("Instance terminated successfully".to_string()),
        );
        Ok(())
    }

    async fn create_snapshot(&self, volume_id: &str) -> Result<String> {
        let snapshot_id = format!("snap-{}", uuid::Uuid::new_v4().simple());
        self.log_operation(
            "create_snapshot".to_string(),
            volume_id.to_string(),
            Some(format!("Snapshot created: {}", snapshot_id)),
        );
        Ok(snapshot_id)
    }

    async fn delete_snapshot(&self, snapshot_id: &str) -> Result<()> {
        self.log_operation(
            "delete_snapshot".to_string(),
            snapshot_id.to_string(),
            Some("Snapshot deleted successfully".to_string()),
        );
        Ok(())
    }

    async fn update_security_group(&self, id: &str, rules: SecurityGroupRules) -> Result<()> {
        let details = format!(
            "Updated with {} inbound rules and {} outbound rules",
            rules.inbound.len(),
            rules.outbound.len()
        );
        self.log_operation(
            "update_security_group".to_string(),
            id.to_string(),
            Some(details),
        );
        Ok(())
    }

    async fn scale_database(&self, id: &str, new_size: &str) -> Result<()> {
        self.log_operation(
            "scale_database".to_string(),
            id.to_string(),
            Some(format!("Database scaled to {}", new_size)),
        );
        Ok(())
    }

    async fn invalidate_cache(&self, id: &str, pattern: &str) -> Result<()> {
        self.log_operation(
            "invalidate_cache".to_string(),
            id.to_string(),
            Some(format!("Cache invalidated with pattern: {}", pattern)),
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_operation_logging_start_instance() {
        let backend = MockInfrastructureBackend::new();
        backend.start_instance("i-1234567890abcdef0").await.unwrap();

        let log = backend.get_operation_log();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].operation, "start_instance");
        assert_eq!(log[0].resource_id, "i-1234567890abcdef0");
    }

    #[tokio::test]
    async fn test_operation_logging_stop_instance() {
        let backend = MockInfrastructureBackend::new();
        backend.stop_instance("i-1234567890abcdef0").await.unwrap();

        let log = backend.get_operation_log();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].operation, "stop_instance");
    }

    #[tokio::test]
    async fn test_operation_logging_terminate_instance() {
        let backend = MockInfrastructureBackend::new();
        backend.terminate_instance("i-1234567890abcdef0").await.unwrap();

        let log = backend.get_operation_log();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].operation, "terminate_instance");
    }

    #[tokio::test]
    async fn test_operation_logging_create_snapshot() {
        let backend = MockInfrastructureBackend::new();
        let snapshot_id = backend.create_snapshot("vol-1234567890abcdef0").await.unwrap();

        assert!(snapshot_id.starts_with("snap-"));
        let log = backend.get_operation_log();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].operation, "create_snapshot");
        assert_eq!(log[0].resource_id, "vol-1234567890abcdef0");
        assert!(log[0].details.as_ref().unwrap().contains(&snapshot_id));
    }

    #[tokio::test]
    async fn test_operation_logging_scale_database() {
        let backend = MockInfrastructureBackend::new();
        backend.scale_database("mydb-instance-1", "db.r5.xlarge").await.unwrap();

        let log = backend.get_operation_log();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].operation, "scale_database");
        assert_eq!(log[0].resource_id, "mydb-instance-1");
        assert!(log[0].details.as_ref().unwrap().contains("db.r5.xlarge"));
    }

    #[tokio::test]
    async fn test_operation_logging_invalidate_cache() {
        let backend = MockInfrastructureBackend::new();
        backend.invalidate_cache("my-cache", "/users/*").await.unwrap();

        let log = backend.get_operation_log();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].operation, "invalidate_cache");
        assert_eq!(log[0].resource_id, "my-cache");
        assert!(log[0].details.as_ref().unwrap().contains("/users/*"));
    }

    #[tokio::test]
    async fn test_operation_logging_update_security_group() {
        let backend = MockInfrastructureBackend::new();
        let rules = SecurityGroupRules {
            inbound: vec![
                SecurityRule {
                    protocol: "tcp".to_string(),
                    port_range: "80".to_string(),
                    source: "0.0.0.0/0".to_string(),
                    description: Some("HTTP".to_string()),
                },
            ],
            outbound: vec![
                SecurityRule {
                    protocol: "all".to_string(),
                    port_range: "all".to_string(),
                    source: "0.0.0.0/0".to_string(),
                    description: None,
                },
            ],
        };
        backend.update_security_group("sg-1234567890abcdef0", rules).await.unwrap();

        let log = backend.get_operation_log();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].operation, "update_security_group");
        assert!(log[0].details.as_ref().unwrap().contains("1 inbound"));
        assert!(log[0].details.as_ref().unwrap().contains("1 outbound"));
    }

    #[tokio::test]
    async fn test_operation_logging_multiple_operations() {
        let backend = MockInfrastructureBackend::new();

        backend.start_instance("i-1234567890abcdef0").await.unwrap();
        backend.create_snapshot("vol-1234567890abcdef0").await.unwrap();
        backend.scale_database("mydb-instance-1", "db.r5.xlarge").await.unwrap();

        let log = backend.get_operation_log();
        assert_eq!(log.len(), 3);
        assert_eq!(log[0].operation, "start_instance");
        assert_eq!(log[1].operation, "create_snapshot");
        assert_eq!(log[2].operation, "scale_database");
    }

    #[tokio::test]
    async fn test_clear_operation_log() {
        let backend = MockInfrastructureBackend::new();

        backend.start_instance("i-1234567890abcdef0").await.unwrap();
        assert_eq!(backend.get_operation_log().len(), 1);

        backend.clear_operation_log();
        assert_eq!(backend.get_operation_log().len(), 0);
    }

    #[tokio::test]
    async fn test_mock_data_completeness() {
        let backend = MockInfrastructureBackend::new();

        // All resource types should return at least 2-3 items
        assert!(backend.query_instances(None).await.unwrap().len() >= 2);
        assert!(backend.query_vpcs().await.unwrap().len() >= 2);
        assert!(backend.query_subnets(None).await.unwrap().len() >= 2);
        assert!(backend.query_security_groups(None).await.unwrap().len() >= 2);
        assert!(backend.query_load_balancers().await.unwrap().len() >= 2);
        assert!(backend.query_storage(None).await.unwrap().len() >= 2);
        assert!(backend.query_dns_records(None).await.unwrap().len() >= 2);
        assert!(backend.query_certificates().await.unwrap().len() >= 2);
        assert!(backend.query_databases().await.unwrap().len() >= 2);
        assert!(backend.query_caches().await.unwrap().len() >= 2);
    }
}
