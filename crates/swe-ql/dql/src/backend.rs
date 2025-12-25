//! Docker CLI Backend implementation

use async_trait::async_trait;
use ql_api::{QlError, Result};
use ql_spi::{
    ContainerData, ContainerFilters, DockerBackend, ImageData, ImageFilters, NetworkData,
    NetworkFilters, ServiceData, VolumeData, VolumeFilters,
};
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

/// Docker CLI backend implementation
pub struct DockerCliBackend {
    docker_cmd: String,
}

impl DockerCliBackend {
    pub fn new() -> Result<Self> {
        // Verify docker is available
        let output = std::process::Command::new("docker")
            .arg("--version")
            .output()
            .map_err(|_| QlError::Backend("Docker is not available".into()))?;

        if !output.status.success() {
            return Err(QlError::Backend("Docker is not available".into()));
        }

        Ok(Self {
            docker_cmd: "docker".to_string(),
        })
    }

    async fn run_docker(&self, args: &[&str]) -> Result<String> {
        let output = Command::new(&self.docker_cmd)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .map_err(|e| QlError::Backend(format!("Failed to run docker: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(QlError::Backend(format!("Docker error: {}", stderr)));
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }
}

impl Default for DockerCliBackend {
    fn default() -> Self {
        Self::new().expect("Docker should be available")
    }
}

#[async_trait]
impl DockerBackend for DockerCliBackend {
    async fn query_containers(
        &self,
        filters: Option<&ContainerFilters>,
    ) -> Result<Vec<ContainerData>> {
        let args = vec!["ps", "-a", "--format", "{{json .}}"];

        if let Some(f) = filters {
            if let Some(ref _status) = f.status {
                // TODO: Add filter support
                // args.push("--filter");
                // args.push(&format!("status={}", status));
            }
        }

        let output = self.run_docker(&args).await?;
        let mut containers = Vec::new();

        for line in output.lines() {
            if line.trim().is_empty() {
                continue;
            }
            // Parse Docker JSON format
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
                containers.push(ContainerData {
                    id: json["ID"].as_str().unwrap_or("").to_string(),
                    name: json["Names"].as_str().unwrap_or("").to_string(),
                    image: json["Image"].as_str().unwrap_or("").to_string(),
                    status: json["Status"].as_str().unwrap_or("").to_string(),
                    state: json["State"].as_str().unwrap_or("").to_string(),
                    ports: json["Ports"].as_str().unwrap_or("").to_string().split(',').map(|s| s.to_string()).collect(),
                    created: json["CreatedAt"].as_str().unwrap_or("").to_string(),
                    size: json["Size"].as_str().and_then(|s| s.parse().ok()),
                    labels: std::collections::HashMap::new(),
                });
            }
        }

        Ok(containers)
    }

    async fn query_images(&self, _filters: Option<&ImageFilters>) -> Result<Vec<ImageData>> {
        let output = self.run_docker(&["images", "--format", "{{json .}}"]).await?;
        let mut images = Vec::new();

        for line in output.lines() {
            if line.trim().is_empty() {
                continue;
            }
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
                images.push(ImageData {
                    id: json["ID"].as_str().unwrap_or("").to_string(),
                    repository: json["Repository"].as_str().unwrap_or("").to_string(),
                    tag: json["Tag"].as_str().unwrap_or("").to_string(),
                    size: parse_size(json["Size"].as_str().unwrap_or("0")),
                    created: json["CreatedAt"].as_str().unwrap_or("").to_string(),
                    dangling: json["Repository"].as_str().unwrap_or("") == "<none>",
                    labels: std::collections::HashMap::new(),
                });
            }
        }

        Ok(images)
    }

    async fn query_volumes(&self, _filters: Option<&VolumeFilters>) -> Result<Vec<VolumeData>> {
        let output = self.run_docker(&["volume", "ls", "--format", "{{json .}}"]).await?;
        let mut volumes = Vec::new();

        for line in output.lines() {
            if line.trim().is_empty() {
                continue;
            }
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
                volumes.push(VolumeData {
                    name: json["Name"].as_str().unwrap_or("").to_string(),
                    driver: json["Driver"].as_str().unwrap_or("").to_string(),
                    mountpoint: json["Mountpoint"].as_str().unwrap_or("").to_string(),
                    scope: json["Scope"].as_str().unwrap_or("").to_string(),
                    labels: std::collections::HashMap::new(),
                });
            }
        }

        Ok(volumes)
    }

    async fn query_networks(&self, _filters: Option<&NetworkFilters>) -> Result<Vec<NetworkData>> {
        let output = self.run_docker(&["network", "ls", "--format", "{{json .}}"]).await?;
        let mut networks = Vec::new();

        for line in output.lines() {
            if line.trim().is_empty() {
                continue;
            }
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
                networks.push(NetworkData {
                    id: json["ID"].as_str().unwrap_or("").to_string(),
                    name: json["Name"].as_str().unwrap_or("").to_string(),
                    driver: json["Driver"].as_str().unwrap_or("").to_string(),
                    scope: json["Scope"].as_str().unwrap_or("").to_string(),
                    internal: json["Internal"].as_bool().unwrap_or(false),
                    ipam_subnet: None,
                    ipam_gateway: None,
                    labels: std::collections::HashMap::new(),
                });
            }
        }

        Ok(networks)
    }

    async fn query_services(&self, _compose_file: Option<&Path>) -> Result<Vec<ServiceData>> {
        // TODO: Support compose_file parameter
        let args = vec!["compose", "ps", "--format", "json"];

        let output = self.run_docker(&args).await.unwrap_or_default();
        let mut services = Vec::new();

        // Docker compose ps --format json returns an array
        if let Ok(json_array) = serde_json::from_str::<Vec<serde_json::Value>>(&output) {
            for json in json_array {
                services.push(ServiceData {
                    name: json["Name"].as_str().unwrap_or("").to_string(),
                    image: json["Image"].as_str().unwrap_or("").to_string(),
                    status: json["State"].as_str().unwrap_or("").to_string(),
                    ports: json["Publishers"]
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .map(|p| format!("{}:{}", p["PublishedPort"], p["TargetPort"]))
                                .collect()
                        })
                        .unwrap_or_default(),
                    replicas: "1".to_string(),
                });
            }
        }

        Ok(services)
    }

    async fn start_container(&self, name: &str) -> Result<()> {
        self.run_docker(&["start", name]).await?;
        Ok(())
    }

    async fn stop_container(&self, name: &str) -> Result<()> {
        self.run_docker(&["stop", name]).await?;
        Ok(())
    }

    async fn restart_container(&self, name: &str) -> Result<()> {
        self.run_docker(&["restart", name]).await?;
        Ok(())
    }

    async fn remove_container(&self, name: &str, force: bool) -> Result<()> {
        if force {
            self.run_docker(&["rm", "-f", name]).await?;
        } else {
            self.run_docker(&["rm", name]).await?;
        }
        Ok(())
    }

    async fn exec_container(&self, name: &str, cmd: &str) -> Result<String> {
        // Split command into parts
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        let mut args = vec!["exec", name];
        args.extend(parts);
        self.run_docker(&args).await
    }

    async fn pull_image(&self, name: &str) -> Result<()> {
        self.run_docker(&["pull", name]).await?;
        Ok(())
    }

    async fn remove_image(&self, name: &str) -> Result<()> {
        self.run_docker(&["rmi", name]).await?;
        Ok(())
    }

    async fn build_image(&self, tag: &str, dockerfile: &Path) -> Result<()> {
        let dockerfile_str = dockerfile.to_string_lossy();
        let context = dockerfile
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| ".".to_string());

        self.run_docker(&["build", "-t", tag, "-f", &dockerfile_str, &context])
            .await?;
        Ok(())
    }

    async fn create_volume(&self, name: &str) -> Result<()> {
        self.run_docker(&["volume", "create", name]).await?;
        Ok(())
    }

    async fn remove_volume(&self, name: &str) -> Result<()> {
        self.run_docker(&["volume", "rm", name]).await?;
        Ok(())
    }

    async fn create_network(&self, name: &str, driver: &str) -> Result<()> {
        self.run_docker(&["network", "create", "--driver", driver, name])
            .await?;
        Ok(())
    }

    async fn remove_network(&self, name: &str) -> Result<()> {
        self.run_docker(&["network", "rm", name]).await?;
        Ok(())
    }

    async fn compose_up(&self, file: &Path, detach: bool) -> Result<()> {
        let file_str = file.to_string_lossy();
        if detach {
            self.run_docker(&["compose", "-f", &file_str, "up", "-d"])
                .await?;
        } else {
            self.run_docker(&["compose", "-f", &file_str, "up"]).await?;
        }
        Ok(())
    }

    async fn compose_down(&self, file: &Path) -> Result<()> {
        let file_str = file.to_string_lossy();
        self.run_docker(&["compose", "-f", &file_str, "down"])
            .await?;
        Ok(())
    }

    async fn compose_restart(&self, file: &Path, service: Option<&str>) -> Result<()> {
        let file_str = file.to_string_lossy();
        if let Some(svc) = service {
            self.run_docker(&["compose", "-f", &file_str, "restart", svc])
                .await?;
        } else {
            self.run_docker(&["compose", "-f", &file_str, "restart"])
                .await?;
        }
        Ok(())
    }
}

/// Parse size string like "1.5GB" to bytes
fn parse_size(s: &str) -> u64 {
    let s = s.trim();
    let (num_str, unit) = if s.ends_with("GB") {
        (&s[..s.len() - 2], 1024 * 1024 * 1024)
    } else if s.ends_with("MB") {
        (&s[..s.len() - 2], 1024 * 1024)
    } else if s.ends_with("KB") || s.ends_with("kB") {
        (&s[..s.len() - 2], 1024)
    } else if s.ends_with("B") {
        (&s[..s.len() - 1], 1)
    } else {
        (s, 1)
    };

    num_str
        .trim()
        .parse::<f64>()
        .map(|n| (n * unit as f64) as u64)
        .unwrap_or(0)
}
