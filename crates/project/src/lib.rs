//! Project - Project management and task running

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProjectType {
    Rust,
    Node,
    Python,
    Go,
    Java,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub name: String,
    pub path: PathBuf,
    pub project_type: ProjectType,
    pub version: Option<String>,
    pub description: Option<String>,
    pub dependencies: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectTask {
    pub name: String,
    pub command: String,
    pub description: Option<String>,
    pub working_dir: Option<PathBuf>,
}

pub struct ProjectManager {
    projects: HashMap<PathBuf, ProjectMetadata>,
}

impl ProjectManager {
    pub fn new() -> Self {
        Self {
            projects: HashMap::new(),
        }
    }

    pub fn detect_project_type(path: &str) -> ProjectType {
        let path = PathBuf::from(path);

        if path.join("Cargo.toml").exists() {
            ProjectType::Rust
        } else if path.join("package.json").exists() {
            ProjectType::Node
        } else if path.join("pyproject.toml").exists() || path.join("setup.py").exists() {
            ProjectType::Python
        } else if path.join("go.mod").exists() {
            ProjectType::Go
        } else if path.join("pom.xml").exists() || path.join("build.gradle").exists() {
            ProjectType::Java
        } else {
            ProjectType::Unknown
        }
    }

    pub fn load(&mut self, path: &str) -> Result<ProjectMetadata, String> {
        let path_buf = PathBuf::from(path);
        let project_type = Self::detect_project_type(path);

        let metadata = ProjectMetadata {
            name: path_buf
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string(),
            path: path_buf.clone(),
            project_type,
            version: None,
            description: None,
            dependencies: Vec::new(),
        };

        self.projects.insert(path_buf, metadata.clone());
        Ok(metadata)
    }

    pub fn get_tasks(&self, path: &str) -> Result<Vec<ProjectTask>, String> {
        let path_buf = PathBuf::from(path);
        let project_type = Self::detect_project_type(path);

        let tasks = match project_type {
            ProjectType::Rust => vec![
                ProjectTask {
                    name: "build".to_string(),
                    command: "cargo build".to_string(),
                    description: Some("Build the project".to_string()),
                    working_dir: Some(path_buf.clone()),
                },
                ProjectTask {
                    name: "test".to_string(),
                    command: "cargo test".to_string(),
                    description: Some("Run tests".to_string()),
                    working_dir: Some(path_buf.clone()),
                },
                ProjectTask {
                    name: "run".to_string(),
                    command: "cargo run".to_string(),
                    description: Some("Run the project".to_string()),
                    working_dir: Some(path_buf),
                },
            ],
            ProjectType::Node => vec![
                ProjectTask {
                    name: "install".to_string(),
                    command: "npm install".to_string(),
                    description: Some("Install dependencies".to_string()),
                    working_dir: Some(path_buf.clone()),
                },
                ProjectTask {
                    name: "build".to_string(),
                    command: "npm run build".to_string(),
                    description: Some("Build the project".to_string()),
                    working_dir: Some(path_buf.clone()),
                },
                ProjectTask {
                    name: "test".to_string(),
                    command: "npm test".to_string(),
                    description: Some("Run tests".to_string()),
                    working_dir: Some(path_buf),
                },
            ],
            ProjectType::Python => vec![
                ProjectTask {
                    name: "install".to_string(),
                    command: "pip install -e .".to_string(),
                    description: Some("Install package".to_string()),
                    working_dir: Some(path_buf.clone()),
                },
                ProjectTask {
                    name: "test".to_string(),
                    command: "pytest".to_string(),
                    description: Some("Run tests".to_string()),
                    working_dir: Some(path_buf),
                },
            ],
            _ => Vec::new(),
        };

        Ok(tasks)
    }

    pub fn run_task(&self, _path: &str, task: &ProjectTask) -> Result<String, String> {
        // In a real implementation, this would execute the command
        Ok(format!("Running task: {}", task.command))
    }
}

impl Default for ProjectManager {
    fn default() -> Self {
        Self::new()
    }
}
