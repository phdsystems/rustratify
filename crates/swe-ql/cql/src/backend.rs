//! CI/CD Backend trait definition

use async_trait::async_trait;
use ql_api::Result;
use serde::{Deserialize, Serialize};

/// Filters for pipeline queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineFilters {
    pub status: Option<String>,
    pub branch: Option<String>,
}

/// Filters for build queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildFilters {
    pub pipeline_id: Option<String>,
    pub status: Option<String>,
}

/// Filters for job queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobFilters {
    pub build_id: Option<String>,
    pub status: Option<String>,
    pub stage: Option<String>,
}

/// Filters for artifact queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactFilters {
    pub build_id: Option<String>,
}

/// Filters for deployment queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentFilters {
    pub environment: Option<String>,
    pub status: Option<String>,
}

/// Pipeline data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineData {
    pub id: String,
    pub name: String,
    pub status: String,
    pub branch: String,
    pub last_run: String,
    pub duration: String,
    pub stages: u32,
}

/// Build data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildData {
    pub id: String,
    pub pipeline_id: String,
    pub number: u32,
    pub status: String,
    pub commit: String,
    pub author: String,
    pub started_at: String,
    pub duration: String,
}

/// Job data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobData {
    pub id: String,
    pub build_id: String,
    pub name: String,
    pub status: String,
    pub stage: String,
    pub runner: String,
    pub started_at: String,
    pub duration: String,
}

/// Artifact data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactData {
    pub id: String,
    pub build_id: String,
    pub name: String,
    pub path: String,
    pub size: String,
    pub expires_at: String,
}

/// Deployment data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentData {
    pub id: String,
    pub environment: String,
    pub status: String,
    pub version: String,
    pub deployed_by: String,
    pub deployed_at: String,
}

/// Environment data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentData {
    pub name: String,
    pub status: String,
    pub url: String,
    pub last_deployment: String,
    pub auto_deploy: bool,
}

/// Trait for CI/CD backends (Jenkins, GitLab CI, GitHub Actions, etc.)
#[async_trait]
pub trait CicdBackend: Send + Sync {
    /// Query pipelines with filters
    async fn query_pipelines(&self, filters: Option<&PipelineFilters>) -> Result<Vec<PipelineData>>;

    /// Query builds with filters
    async fn query_builds(&self, filters: Option<&BuildFilters>) -> Result<Vec<BuildData>>;

    /// Query jobs with filters
    async fn query_jobs(&self, filters: Option<&JobFilters>) -> Result<Vec<JobData>>;

    /// Query artifacts with filters
    async fn query_artifacts(&self, filters: Option<&ArtifactFilters>) -> Result<Vec<ArtifactData>>;

    /// Query deployments with filters
    async fn query_deployments(&self, filters: Option<&DeploymentFilters>) -> Result<Vec<DeploymentData>>;

    /// Query environments
    async fn query_environments(&self) -> Result<Vec<EnvironmentData>>;

    /// Trigger a pipeline
    async fn trigger_pipeline(&self, pipeline_id: &str, branch: Option<&str>) -> Result<()>;

    /// Cancel a build
    async fn cancel_build(&self, build_id: &str) -> Result<()>;

    /// Retry a job
    async fn retry_job(&self, job_id: &str) -> Result<()>;

    /// Approve a deployment
    async fn approve_deployment(&self, deployment_id: &str) -> Result<()>;
}

/// Mock implementation of CicdBackend for testing and development
#[derive(Debug, Clone)]
pub struct MockCicdBackend;

impl MockCicdBackend {
    /// Create a new mock backend
    pub fn new() -> Self {
        Self
    }
}

impl Default for MockCicdBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl CicdBackend for MockCicdBackend {
    async fn query_pipelines(&self, _filters: Option<&PipelineFilters>) -> Result<Vec<PipelineData>> {
        Ok(vec![
            PipelineData {
                id: "pipeline-1".to_string(),
                name: "main-ci-pipeline".to_string(),
                status: "success".to_string(),
                branch: "main".to_string(),
                last_run: "2025-12-24T10:00:00Z".to_string(),
                duration: "5m 23s".to_string(),
                stages: 4,
            },
            PipelineData {
                id: "pipeline-2".to_string(),
                name: "feature-ci-pipeline".to_string(),
                status: "running".to_string(),
                branch: "feature/new-api".to_string(),
                last_run: "2025-12-24T10:05:00Z".to_string(),
                duration: "3m 12s".to_string(),
                stages: 3,
            },
            PipelineData {
                id: "pipeline-3".to_string(),
                name: "hotfix-ci-pipeline".to_string(),
                status: "failed".to_string(),
                branch: "hotfix/security-patch".to_string(),
                last_run: "2025-12-24T09:45:00Z".to_string(),
                duration: "2m 45s".to_string(),
                stages: 4,
            },
        ])
    }

    async fn query_builds(&self, _filters: Option<&BuildFilters>) -> Result<Vec<BuildData>> {
        Ok(vec![
            BuildData {
                id: "build-101".to_string(),
                pipeline_id: "pipeline-1".to_string(),
                number: 245,
                status: "success".to_string(),
                commit: "a1b2c3d".to_string(),
                author: "john.doe@example.com".to_string(),
                started_at: "2025-12-24T10:00:00Z".to_string(),
                duration: "5m 23s".to_string(),
            },
            BuildData {
                id: "build-102".to_string(),
                pipeline_id: "pipeline-2".to_string(),
                number: 42,
                status: "running".to_string(),
                commit: "e4f5g6h".to_string(),
                author: "jane.smith@example.com".to_string(),
                started_at: "2025-12-24T10:05:00Z".to_string(),
                duration: "3m 12s".to_string(),
            },
            BuildData {
                id: "build-103".to_string(),
                pipeline_id: "pipeline-3".to_string(),
                number: 18,
                status: "failed".to_string(),
                commit: "i7j8k9l".to_string(),
                author: "bob.wilson@example.com".to_string(),
                started_at: "2025-12-24T09:45:00Z".to_string(),
                duration: "2m 45s".to_string(),
            },
        ])
    }

    async fn query_jobs(&self, _filters: Option<&JobFilters>) -> Result<Vec<JobData>> {
        Ok(vec![
            JobData {
                id: "job-1001".to_string(),
                build_id: "build-101".to_string(),
                name: "test".to_string(),
                status: "success".to_string(),
                stage: "test".to_string(),
                runner: "runner-01".to_string(),
                started_at: "2025-12-24T10:01:00Z".to_string(),
                duration: "2m 15s".to_string(),
            },
            JobData {
                id: "job-1002".to_string(),
                build_id: "build-101".to_string(),
                name: "build".to_string(),
                status: "success".to_string(),
                stage: "build".to_string(),
                runner: "runner-02".to_string(),
                started_at: "2025-12-24T10:03:15Z".to_string(),
                duration: "1m 45s".to_string(),
            },
            JobData {
                id: "job-1003".to_string(),
                build_id: "build-102".to_string(),
                name: "test".to_string(),
                status: "running".to_string(),
                stage: "test".to_string(),
                runner: "runner-03".to_string(),
                started_at: "2025-12-24T10:06:00Z".to_string(),
                duration: "1m 30s".to_string(),
            },
        ])
    }

    async fn query_artifacts(&self, _filters: Option<&ArtifactFilters>) -> Result<Vec<ArtifactData>> {
        Ok(vec![
            ArtifactData {
                id: "artifact-501".to_string(),
                build_id: "build-101".to_string(),
                name: "app-binary".to_string(),
                path: "/artifacts/app-binary-v1.2.3".to_string(),
                size: "45.2 MB".to_string(),
                expires_at: "2026-01-24T10:00:00Z".to_string(),
            },
            ArtifactData {
                id: "artifact-502".to_string(),
                build_id: "build-101".to_string(),
                name: "test-results".to_string(),
                path: "/artifacts/test-results.xml".to_string(),
                size: "1.5 MB".to_string(),
                expires_at: "2025-12-31T10:00:00Z".to_string(),
            },
            ArtifactData {
                id: "artifact-503".to_string(),
                build_id: "build-102".to_string(),
                name: "coverage-report".to_string(),
                path: "/artifacts/coverage.html".to_string(),
                size: "2.3 MB".to_string(),
                expires_at: "2025-12-31T10:05:00Z".to_string(),
            },
        ])
    }

    async fn query_deployments(&self, _filters: Option<&DeploymentFilters>) -> Result<Vec<DeploymentData>> {
        Ok(vec![
            DeploymentData {
                id: "deploy-301".to_string(),
                environment: "production".to_string(),
                status: "success".to_string(),
                version: "v1.2.3".to_string(),
                deployed_by: "john.doe@example.com".to_string(),
                deployed_at: "2025-12-24T09:30:00Z".to_string(),
            },
            DeploymentData {
                id: "deploy-302".to_string(),
                environment: "staging".to_string(),
                status: "success".to_string(),
                version: "v1.2.4-rc1".to_string(),
                deployed_by: "jane.smith@example.com".to_string(),
                deployed_at: "2025-12-24T10:00:00Z".to_string(),
            },
            DeploymentData {
                id: "deploy-303".to_string(),
                environment: "development".to_string(),
                status: "pending".to_string(),
                version: "v1.2.4-rc2".to_string(),
                deployed_by: "bob.wilson@example.com".to_string(),
                deployed_at: "2025-12-24T10:10:00Z".to_string(),
            },
        ])
    }

    async fn query_environments(&self) -> Result<Vec<EnvironmentData>> {
        Ok(vec![
            EnvironmentData {
                name: "production".to_string(),
                status: "healthy".to_string(),
                url: "https://app.example.com".to_string(),
                last_deployment: "2025-12-24T09:30:00Z".to_string(),
                auto_deploy: false,
            },
            EnvironmentData {
                name: "staging".to_string(),
                status: "healthy".to_string(),
                url: "https://staging.example.com".to_string(),
                last_deployment: "2025-12-24T10:00:00Z".to_string(),
                auto_deploy: true,
            },
            EnvironmentData {
                name: "development".to_string(),
                status: "deploying".to_string(),
                url: "https://dev.example.com".to_string(),
                last_deployment: "2025-12-24T10:10:00Z".to_string(),
                auto_deploy: true,
            },
        ])
    }

    async fn trigger_pipeline(&self, pipeline_id: &str, _branch: Option<&str>) -> Result<()> {
        if pipeline_id.is_empty() {
            return Err(ql_api::QlError::Other("Pipeline ID cannot be empty".into()));
        }
        Ok(())
    }

    async fn cancel_build(&self, build_id: &str) -> Result<()> {
        if build_id.is_empty() {
            return Err(ql_api::QlError::Other("Build ID cannot be empty".into()));
        }
        Ok(())
    }

    async fn retry_job(&self, job_id: &str) -> Result<()> {
        if job_id.is_empty() {
            return Err(ql_api::QlError::Other("Job ID cannot be empty".into()));
        }
        Ok(())
    }

    async fn approve_deployment(&self, deployment_id: &str) -> Result<()> {
        if deployment_id.is_empty() {
            return Err(ql_api::QlError::Other("Deployment ID cannot be empty".into()));
        }
        Ok(())
    }
}
