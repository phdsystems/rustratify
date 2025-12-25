//! Row types for CQL query results

use serde::{Deserialize, Serialize};

/// Pipeline row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineRow {
    pub id: String,
    pub name: String,
    pub status: String,
    pub branch: String,
    pub last_run: String,
    pub duration: String,
    pub stages: u32,
}

impl PipelineRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "name", "status", "branch", "last_run", "duration", "stages"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "status" => Some(self.status.clone()),
            "branch" => Some(self.branch.clone()),
            "last_run" => Some(self.last_run.clone()),
            "duration" => Some(self.duration.clone()),
            "stages" => Some(self.stages.to_string()),
            _ => None,
        }
    }
}

/// Build row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildRow {
    pub id: String,
    pub pipeline_id: String,
    pub number: u32,
    pub status: String,
    pub commit: String,
    pub author: String,
    pub started_at: String,
    pub duration: String,
}

impl BuildRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "pipeline_id", "number", "status", "commit", "author", "started_at", "duration"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "pipeline_id" => Some(self.pipeline_id.clone()),
            "number" => Some(self.number.to_string()),
            "status" => Some(self.status.clone()),
            "commit" => Some(self.commit.clone()),
            "author" => Some(self.author.clone()),
            "started_at" => Some(self.started_at.clone()),
            "duration" => Some(self.duration.clone()),
            _ => None,
        }
    }
}

/// Job row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRow {
    pub id: String,
    pub build_id: String,
    pub name: String,
    pub status: String,
    pub stage: String,
    pub runner: String,
    pub started_at: String,
    pub duration: String,
}

impl JobRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "build_id", "name", "status", "stage", "runner", "started_at", "duration"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "build_id" => Some(self.build_id.clone()),
            "name" => Some(self.name.clone()),
            "status" => Some(self.status.clone()),
            "stage" => Some(self.stage.clone()),
            "runner" => Some(self.runner.clone()),
            "started_at" => Some(self.started_at.clone()),
            "duration" => Some(self.duration.clone()),
            _ => None,
        }
    }
}

/// Artifact row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactRow {
    pub id: String,
    pub build_id: String,
    pub name: String,
    pub path: String,
    pub size: String,
    pub expires_at: String,
}

impl ArtifactRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "build_id", "name", "path", "size", "expires_at"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "build_id" => Some(self.build_id.clone()),
            "name" => Some(self.name.clone()),
            "path" => Some(self.path.clone()),
            "size" => Some(self.size.clone()),
            "expires_at" => Some(self.expires_at.clone()),
            _ => None,
        }
    }
}

/// Deployment row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentRow {
    pub id: String,
    pub environment: String,
    pub status: String,
    pub version: String,
    pub deployed_by: String,
    pub deployed_at: String,
}

impl DeploymentRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "environment", "status", "version", "deployed_by", "deployed_at"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "environment" => Some(self.environment.clone()),
            "status" => Some(self.status.clone()),
            "version" => Some(self.version.clone()),
            "deployed_by" => Some(self.deployed_by.clone()),
            "deployed_at" => Some(self.deployed_at.clone()),
            _ => None,
        }
    }
}

/// Environment row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentRow {
    pub name: String,
    pub status: String,
    pub url: String,
    pub last_deployment: String,
    pub auto_deploy: bool,
}

impl EnvironmentRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "status", "url", "last_deployment", "auto_deploy"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "status" => Some(self.status.clone()),
            "url" => Some(self.url.clone()),
            "last_deployment" => Some(self.last_deployment.clone()),
            "auto_deploy" => Some(self.auto_deploy.to_string()),
            _ => None,
        }
    }
}

/// Generic row enum for query results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CqlRow {
    Pipeline(PipelineRow),
    Build(BuildRow),
    Job(JobRow),
    Artifact(ArtifactRow),
    Deployment(DeploymentRow),
    Environment(EnvironmentRow),
}

impl CqlRow {
    pub fn get(&self, column: &str) -> Option<String> {
        match self {
            CqlRow::Pipeline(r) => r.get(column),
            CqlRow::Build(r) => r.get(column),
            CqlRow::Job(r) => r.get(column),
            CqlRow::Artifact(r) => r.get(column),
            CqlRow::Deployment(r) => r.get(column),
            CqlRow::Environment(r) => r.get(column),
        }
    }
}
