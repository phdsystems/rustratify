//! Kubernetes Backend trait and implementation

use async_trait::async_trait;
use ql_api::{QlError, Result};
use crate::rows::*;
use std::process::Stdio;
use tokio::process::Command;

/// Kubernetes backend trait for dependency injection
#[async_trait]
pub trait KubernetesBackend: Send + Sync {
    /// Query pods from the cluster
    async fn query_pods(&self, namespace: Option<&str>) -> Result<Vec<PodRow>>;

    /// Query services from the cluster
    async fn query_services(&self, namespace: Option<&str>) -> Result<Vec<ServiceRow>>;

    /// Query deployments from the cluster
    async fn query_deployments(&self, namespace: Option<&str>) -> Result<Vec<DeploymentRow>>;

    /// Query statefulsets from the cluster
    async fn query_statefulsets(&self, namespace: Option<&str>) -> Result<Vec<StatefulSetRow>>;

    /// Query configmaps from the cluster
    async fn query_configmaps(&self, namespace: Option<&str>) -> Result<Vec<ConfigMapRow>>;

    /// Query secrets from the cluster
    async fn query_secrets(&self, namespace: Option<&str>) -> Result<Vec<SecretRow>>;

    /// Query namespaces from the cluster
    async fn query_namespaces(&self) -> Result<Vec<NamespaceRow>>;

    /// Query nodes from the cluster
    async fn query_nodes(&self) -> Result<Vec<NodeRow>>;

    /// Query ingresses from the cluster
    async fn query_ingresses(&self, namespace: Option<&str>) -> Result<Vec<IngressRow>>;

    /// Query jobs from the cluster
    async fn query_jobs(&self, namespace: Option<&str>) -> Result<Vec<JobRow>>;

    /// Query cronjobs from the cluster
    async fn query_cronjobs(&self, namespace: Option<&str>) -> Result<Vec<CronJobRow>>;

    /// Apply a resource from a file
    async fn apply_resource(&self, file: &str) -> Result<String>;

    /// Delete a resource by name, kind, and namespace
    async fn delete_resource(&self, name: &str, kind: &str, namespace: Option<&str>) -> Result<String>;

    /// Scale a deployment
    async fn scale_deployment(&self, name: &str, namespace: &str, replicas: u32) -> Result<String>;

    /// Restart a deployment (by rolling restart)
    async fn restart_deployment(&self, name: &str, namespace: &str) -> Result<String>;

    /// Get pod logs
    async fn get_pod_logs(&self, name: &str, namespace: &str, container: Option<&str>, tail_lines: Option<u32>) -> Result<String>;

    /// Execute command in a pod
    async fn exec_pod(&self, name: &str, namespace: &str, container: Option<&str>, command: &str) -> Result<String>;
}

/// Kubectl CLI backend implementation
pub struct KubectlBackend {
    kubectl_cmd: String,
}

impl KubectlBackend {
    pub fn new() -> Result<Self> {
        // Verify kubectl is available
        let output = std::process::Command::new("kubectl")
            .arg("version")
            .arg("--client")
            .output()
            .map_err(|_| QlError::Backend("kubectl is not available".into()))?;

        if !output.status.success() {
            return Err(QlError::Backend("kubectl is not available".into()));
        }

        Ok(Self {
            kubectl_cmd: "kubectl".to_string(),
        })
    }

    async fn run_kubectl(&self, args: &[&str]) -> Result<String> {
        let output = Command::new(&self.kubectl_cmd)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .map_err(|e| QlError::Backend(format!("Failed to run kubectl: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(QlError::Backend(format!("kubectl error: {}", stderr)));
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    /// Run kubectl command with Vec<String> args
    pub async fn run_kubectl_cmd(&self, args: &[String]) -> Result<String> {
        let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        self.run_kubectl(&args_ref).await
    }

    fn build_namespace_args(&self, namespace: Option<&str>) -> Vec<String> {
        if let Some(ns) = namespace {
            vec!["-n".to_string(), ns.to_string()]
        } else {
            vec!["--all-namespaces".to_string()]
        }
    }
}

impl Default for KubectlBackend {
    fn default() -> Self {
        Self::new().expect("kubectl should be available")
    }
}

#[async_trait]
impl KubernetesBackend for KubectlBackend {
    async fn query_pods(&self, namespace: Option<&str>) -> Result<Vec<PodRow>> {
        let mut args = vec!["get", "pods", "-o", "json"];
        let ns_args = self.build_namespace_args(namespace);
        let ns_args_str: Vec<&str> = ns_args.iter().map(|s| s.as_str()).collect();
        args.extend(&ns_args_str);

        let output = self.run_kubectl(&args).await?;
        let json: serde_json::Value = serde_json::from_str(&output)
            .map_err(|e| QlError::Backend(format!("Failed to parse JSON: {}", e)))?;

        let mut pods = Vec::new();
        if let Some(items) = json["items"].as_array() {
            for item in items {
                let metadata = &item["metadata"];
                let spec = &item["spec"];
                let status = &item["status"];

                let name = metadata["name"].as_str().unwrap_or("").to_string();
                let ns = metadata["namespace"].as_str().unwrap_or("").to_string();
                let phase = status["phase"].as_str().unwrap_or("").to_string();
                let node = spec["nodeName"].as_str().unwrap_or("").to_string();
                let ip = status["podIP"].as_str().unwrap_or("").to_string();

                // Calculate ready status
                let container_statuses = status["containerStatuses"].as_array();
                let (ready_count, total_count, restarts) = if let Some(statuses) = container_statuses {
                    let total = statuses.len();
                    let ready = statuses.iter().filter(|s| s["ready"].as_bool().unwrap_or(false)).count();
                    let restarts: i64 = statuses.iter()
                        .map(|s| s["restartCount"].as_i64().unwrap_or(0))
                        .sum();
                    (ready, total, restarts.to_string())
                } else {
                    (0, 0, "0".to_string())
                };

                let ready = format!("{}/{}", ready_count, total_count);

                // Calculate age
                let created = metadata["creationTimestamp"].as_str().unwrap_or("");
                let age = calculate_age(created);

                pods.push(PodRow {
                    name,
                    namespace: ns,
                    status: phase,
                    ready,
                    restarts,
                    age,
                    node,
                    ip,
                });
            }
        }

        Ok(pods)
    }

    async fn query_services(&self, namespace: Option<&str>) -> Result<Vec<ServiceRow>> {
        let mut args = vec!["get", "services", "-o", "json"];
        let ns_args = self.build_namespace_args(namespace);
        let ns_args_str: Vec<&str> = ns_args.iter().map(|s| s.as_str()).collect();
        args.extend(&ns_args_str);

        let output = self.run_kubectl(&args).await?;
        let json: serde_json::Value = serde_json::from_str(&output)
            .map_err(|e| QlError::Backend(format!("Failed to parse JSON: {}", e)))?;

        let mut services = Vec::new();
        if let Some(items) = json["items"].as_array() {
            for item in items {
                let metadata = &item["metadata"];
                let spec = &item["spec"];
                let status = &item["status"];

                let name = metadata["name"].as_str().unwrap_or("").to_string();
                let ns = metadata["namespace"].as_str().unwrap_or("").to_string();
                let type_ = spec["type"].as_str().unwrap_or("ClusterIP").to_string();
                let cluster_ip = spec["clusterIP"].as_str().unwrap_or("").to_string();

                // Get external IP
                let external_ip = if type_ == "LoadBalancer" {
                    if let Some(lb_ingress) = status["loadBalancer"]["ingress"].as_array() {
                        lb_ingress.iter()
                            .filter_map(|ing| ing["ip"].as_str())
                            .collect::<Vec<_>>()
                            .join(",")
                    } else {
                        "<pending>".to_string()
                    }
                } else {
                    "<none>".to_string()
                };

                // Get ports
                let ports = if let Some(ports_array) = spec["ports"].as_array() {
                    ports_array.iter()
                        .map(|p| {
                            let port = p["port"].as_i64().unwrap_or(0);
                            let node_port = p["nodePort"].as_i64();
                            let protocol = p["protocol"].as_str().unwrap_or("TCP");
                            if let Some(np) = node_port {
                                format!("{}:{}/{}", port, np, protocol)
                            } else {
                                format!("{}/{}", port, protocol)
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(",")
                } else {
                    "".to_string()
                };

                let created = metadata["creationTimestamp"].as_str().unwrap_or("");
                let age = calculate_age(created);

                services.push(ServiceRow {
                    name,
                    namespace: ns,
                    type_,
                    cluster_ip,
                    external_ip,
                    ports,
                    age,
                });
            }
        }

        Ok(services)
    }

    async fn query_deployments(&self, namespace: Option<&str>) -> Result<Vec<DeploymentRow>> {
        let mut args = vec!["get", "deployments", "-o", "json"];
        let ns_args = self.build_namespace_args(namespace);
        let ns_args_str: Vec<&str> = ns_args.iter().map(|s| s.as_str()).collect();
        args.extend(&ns_args_str);

        let output = self.run_kubectl(&args).await?;
        let json: serde_json::Value = serde_json::from_str(&output)
            .map_err(|e| QlError::Backend(format!("Failed to parse JSON: {}", e)))?;

        let mut deployments = Vec::new();
        if let Some(items) = json["items"].as_array() {
            for item in items {
                let metadata = &item["metadata"];
                let spec = &item["spec"];
                let status = &item["status"];

                let name = metadata["name"].as_str().unwrap_or("").to_string();
                let ns = metadata["namespace"].as_str().unwrap_or("").to_string();
                let desired = spec["replicas"].as_i64().unwrap_or(0);
                let ready_replicas = status["readyReplicas"].as_i64().unwrap_or(0);
                let updated = status["updatedReplicas"].as_i64().unwrap_or(0);
                let available = status["availableReplicas"].as_i64().unwrap_or(0);

                let ready = format!("{}/{}", ready_replicas, desired);
                let up_to_date = updated.to_string();
                let available_str = available.to_string();

                let created = metadata["creationTimestamp"].as_str().unwrap_or("");
                let age = calculate_age(created);

                deployments.push(DeploymentRow {
                    name,
                    namespace: ns,
                    ready,
                    up_to_date,
                    available: available_str,
                    age,
                });
            }
        }

        Ok(deployments)
    }

    async fn query_statefulsets(&self, namespace: Option<&str>) -> Result<Vec<StatefulSetRow>> {
        let mut args = vec!["get", "statefulsets", "-o", "json"];
        let ns_args = self.build_namespace_args(namespace);
        let ns_args_str: Vec<&str> = ns_args.iter().map(|s| s.as_str()).collect();
        args.extend(&ns_args_str);

        let output = self.run_kubectl(&args).await?;
        let json: serde_json::Value = serde_json::from_str(&output)
            .map_err(|e| QlError::Backend(format!("Failed to parse JSON: {}", e)))?;

        let mut statefulsets = Vec::new();
        if let Some(items) = json["items"].as_array() {
            for item in items {
                let metadata = &item["metadata"];
                let spec = &item["spec"];
                let status = &item["status"];

                let name = metadata["name"].as_str().unwrap_or("").to_string();
                let ns = metadata["namespace"].as_str().unwrap_or("").to_string();
                let desired = spec["replicas"].as_i64().unwrap_or(0);
                let ready_replicas = status["readyReplicas"].as_i64().unwrap_or(0);

                let ready = format!("{}/{}", ready_replicas, desired);

                let created = metadata["creationTimestamp"].as_str().unwrap_or("");
                let age = calculate_age(created);

                statefulsets.push(StatefulSetRow {
                    name,
                    namespace: ns,
                    ready,
                    age,
                });
            }
        }

        Ok(statefulsets)
    }

    async fn query_configmaps(&self, namespace: Option<&str>) -> Result<Vec<ConfigMapRow>> {
        let mut args = vec!["get", "configmaps", "-o", "json"];
        let ns_args = self.build_namespace_args(namespace);
        let ns_args_str: Vec<&str> = ns_args.iter().map(|s| s.as_str()).collect();
        args.extend(&ns_args_str);

        let output = self.run_kubectl(&args).await?;
        let json: serde_json::Value = serde_json::from_str(&output)
            .map_err(|e| QlError::Backend(format!("Failed to parse JSON: {}", e)))?;

        let mut configmaps = Vec::new();
        if let Some(items) = json["items"].as_array() {
            for item in items {
                let metadata = &item["metadata"];
                let data = &item["data"];

                let name = metadata["name"].as_str().unwrap_or("").to_string();
                let ns = metadata["namespace"].as_str().unwrap_or("").to_string();
                let data_count = data.as_object().map(|o| o.len()).unwrap_or(0).to_string();

                let created = metadata["creationTimestamp"].as_str().unwrap_or("");
                let age = calculate_age(created);

                configmaps.push(ConfigMapRow {
                    name,
                    namespace: ns,
                    data_count,
                    age,
                });
            }
        }

        Ok(configmaps)
    }

    async fn query_secrets(&self, namespace: Option<&str>) -> Result<Vec<SecretRow>> {
        let mut args = vec!["get", "secrets", "-o", "json"];
        let ns_args = self.build_namespace_args(namespace);
        let ns_args_str: Vec<&str> = ns_args.iter().map(|s| s.as_str()).collect();
        args.extend(&ns_args_str);

        let output = self.run_kubectl(&args).await?;
        let json: serde_json::Value = serde_json::from_str(&output)
            .map_err(|e| QlError::Backend(format!("Failed to parse JSON: {}", e)))?;

        let mut secrets = Vec::new();
        if let Some(items) = json["items"].as_array() {
            for item in items {
                let metadata = &item["metadata"];
                let type_ = item["type"].as_str().unwrap_or("Opaque");
                let data = &item["data"];

                let name = metadata["name"].as_str().unwrap_or("").to_string();
                let ns = metadata["namespace"].as_str().unwrap_or("").to_string();
                let data_count = data.as_object().map(|o| o.len()).unwrap_or(0).to_string();

                let created = metadata["creationTimestamp"].as_str().unwrap_or("");
                let age = calculate_age(created);

                secrets.push(SecretRow {
                    name,
                    namespace: ns,
                    type_: type_.to_string(),
                    data_count,
                    age,
                });
            }
        }

        Ok(secrets)
    }

    async fn query_namespaces(&self) -> Result<Vec<NamespaceRow>> {
        let args = vec!["get", "namespaces", "-o", "json"];

        let output = self.run_kubectl(&args).await?;
        let json: serde_json::Value = serde_json::from_str(&output)
            .map_err(|e| QlError::Backend(format!("Failed to parse JSON: {}", e)))?;

        let mut namespaces = Vec::new();
        if let Some(items) = json["items"].as_array() {
            for item in items {
                let metadata = &item["metadata"];
                let status = &item["status"];

                let name = metadata["name"].as_str().unwrap_or("").to_string();
                let phase = status["phase"].as_str().unwrap_or("").to_string();

                let created = metadata["creationTimestamp"].as_str().unwrap_or("");
                let age = calculate_age(created);

                namespaces.push(NamespaceRow {
                    name,
                    status: phase,
                    age,
                });
            }
        }

        Ok(namespaces)
    }

    async fn query_nodes(&self) -> Result<Vec<NodeRow>> {
        let args = vec!["get", "nodes", "-o", "json"];

        let output = self.run_kubectl(&args).await?;
        let json: serde_json::Value = serde_json::from_str(&output)
            .map_err(|e| QlError::Backend(format!("Failed to parse JSON: {}", e)))?;

        let mut nodes = Vec::new();
        if let Some(items) = json["items"].as_array() {
            for item in items {
                let metadata = &item["metadata"];
                let status = &item["status"];

                let name = metadata["name"].as_str().unwrap_or("").to_string();

                // Determine node status
                let conditions = status["conditions"].as_array();
                let node_status = if let Some(conds) = conditions {
                    if let Some(ready_cond) = conds.iter().find(|c| c["type"].as_str() == Some("Ready")) {
                        if ready_cond["status"].as_str() == Some("True") {
                            "Ready"
                        } else {
                            "NotReady"
                        }
                    } else {
                        "Unknown"
                    }
                } else {
                    "Unknown"
                }.to_string();

                // Get roles
                let labels = metadata["labels"].as_object();
                let roles = if let Some(lbls) = labels {
                    lbls.keys()
                        .filter(|k| k.starts_with("node-role.kubernetes.io/"))
                        .map(|k| k.strip_prefix("node-role.kubernetes.io/").unwrap_or(k))
                        .collect::<Vec<_>>()
                        .join(",")
                } else {
                    "<none>".to_string()
                };

                let version = status["nodeInfo"]["kubeletVersion"].as_str().unwrap_or("").to_string();

                let created = metadata["creationTimestamp"].as_str().unwrap_or("");
                let age = calculate_age(created);

                nodes.push(NodeRow {
                    name,
                    status: node_status,
                    roles: if roles.is_empty() { "<none>".to_string() } else { roles },
                    age,
                    version,
                });
            }
        }

        Ok(nodes)
    }

    async fn query_ingresses(&self, namespace: Option<&str>) -> Result<Vec<IngressRow>> {
        let mut args = vec!["get", "ingresses", "-o", "json"];
        let ns_args = self.build_namespace_args(namespace);
        let ns_args_str: Vec<&str> = ns_args.iter().map(|s| s.as_str()).collect();
        args.extend(&ns_args_str);

        let output = self.run_kubectl(&args).await?;
        let json: serde_json::Value = serde_json::from_str(&output)
            .map_err(|e| QlError::Backend(format!("Failed to parse JSON: {}", e)))?;

        let mut ingresses = Vec::new();
        if let Some(items) = json["items"].as_array() {
            for item in items {
                let metadata = &item["metadata"];
                let spec = &item["spec"];
                let status = &item["status"];

                let name = metadata["name"].as_str().unwrap_or("").to_string();
                let ns = metadata["namespace"].as_str().unwrap_or("").to_string();
                let class = spec["ingressClassName"].as_str().unwrap_or("<none>").to_string();

                // Get hosts
                let hosts = if let Some(rules) = spec["rules"].as_array() {
                    rules.iter()
                        .filter_map(|r| r["host"].as_str())
                        .collect::<Vec<_>>()
                        .join(",")
                } else {
                    "*".to_string()
                };

                // Get address
                let address = if let Some(lb_ingress) = status["loadBalancer"]["ingress"].as_array() {
                    lb_ingress.iter()
                        .filter_map(|ing| ing["ip"].as_str().or_else(|| ing["hostname"].as_str()))
                        .collect::<Vec<_>>()
                        .join(",")
                } else {
                    "".to_string()
                };

                let ports = "80,443".to_string(); // Standard ingress ports

                let created = metadata["creationTimestamp"].as_str().unwrap_or("");
                let age = calculate_age(created);

                ingresses.push(IngressRow {
                    name,
                    namespace: ns,
                    class,
                    hosts,
                    address,
                    ports,
                    age,
                });
            }
        }

        Ok(ingresses)
    }

    async fn query_jobs(&self, namespace: Option<&str>) -> Result<Vec<JobRow>> {
        let mut args = vec!["get", "jobs", "-o", "json"];
        let ns_args = self.build_namespace_args(namespace);
        let ns_args_str: Vec<&str> = ns_args.iter().map(|s| s.as_str()).collect();
        args.extend(&ns_args_str);

        let output = self.run_kubectl(&args).await?;
        let json: serde_json::Value = serde_json::from_str(&output)
            .map_err(|e| QlError::Backend(format!("Failed to parse JSON: {}", e)))?;

        let mut jobs = Vec::new();
        if let Some(items) = json["items"].as_array() {
            for item in items {
                let metadata = &item["metadata"];
                let spec = &item["spec"];
                let status = &item["status"];

                let name = metadata["name"].as_str().unwrap_or("").to_string();
                let ns = metadata["namespace"].as_str().unwrap_or("").to_string();

                let desired = spec["completions"].as_i64().unwrap_or(1);
                let succeeded = status["succeeded"].as_i64().unwrap_or(0);
                let completions = format!("{}/{}", succeeded, desired);

                // Calculate duration
                let start_time = status["startTime"].as_str();
                let completion_time = status["completionTime"].as_str();
                let duration = if let (Some(start), Some(end)) = (start_time, completion_time) {
                    calculate_duration(start, end)
                } else {
                    "<none>".to_string()
                };

                let created = metadata["creationTimestamp"].as_str().unwrap_or("");
                let age = calculate_age(created);

                jobs.push(JobRow {
                    name,
                    namespace: ns,
                    completions,
                    duration,
                    age,
                });
            }
        }

        Ok(jobs)
    }

    async fn query_cronjobs(&self, namespace: Option<&str>) -> Result<Vec<CronJobRow>> {
        let mut args = vec!["get", "cronjobs", "-o", "json"];
        let ns_args = self.build_namespace_args(namespace);
        let ns_args_str: Vec<&str> = ns_args.iter().map(|s| s.as_str()).collect();
        args.extend(&ns_args_str);

        let output = self.run_kubectl(&args).await?;
        let json: serde_json::Value = serde_json::from_str(&output)
            .map_err(|e| QlError::Backend(format!("Failed to parse JSON: {}", e)))?;

        let mut cronjobs = Vec::new();
        if let Some(items) = json["items"].as_array() {
            for item in items {
                let metadata = &item["metadata"];
                let spec = &item["spec"];
                let status = &item["status"];

                let name = metadata["name"].as_str().unwrap_or("").to_string();
                let ns = metadata["namespace"].as_str().unwrap_or("").to_string();
                let schedule = spec["schedule"].as_str().unwrap_or("").to_string();
                let suspend = spec["suspend"].as_bool().unwrap_or(false).to_string();
                let active = status["active"].as_array().map(|a| a.len()).unwrap_or(0).to_string();

                let last_schedule = if let Some(last) = status["lastScheduleTime"].as_str() {
                    calculate_age(last)
                } else {
                    "<none>".to_string()
                };

                let created = metadata["creationTimestamp"].as_str().unwrap_or("");
                let age = calculate_age(created);

                cronjobs.push(CronJobRow {
                    name,
                    namespace: ns,
                    schedule,
                    suspend,
                    active,
                    last_schedule,
                    age,
                });
            }
        }

        Ok(cronjobs)
    }

    async fn apply_resource(&self, file: &str) -> Result<String> {
        self.run_kubectl(&["apply", "-f", file]).await
    }

    async fn delete_resource(&self, name: &str, kind: &str, namespace: Option<&str>) -> Result<String> {
        let mut args = vec!["delete", kind, name];
        if let Some(ns) = namespace {
            args.extend(&["-n", ns]);
        }
        self.run_kubectl(&args).await
    }

    async fn scale_deployment(&self, name: &str, namespace: &str, replicas: u32) -> Result<String> {
        let replicas_str = replicas.to_string();
        self.run_kubectl(&["scale", "deployment", name, "-n", namespace, "--replicas", &replicas_str]).await
    }

    async fn restart_deployment(&self, name: &str, namespace: &str) -> Result<String> {
        self.run_kubectl(&["rollout", "restart", "deployment", name, "-n", namespace]).await
    }

    async fn get_pod_logs(&self, name: &str, namespace: &str, container: Option<&str>, tail_lines: Option<u32>) -> Result<String> {
        let mut args = vec!["logs".to_string(), name.to_string(), "-n".to_string(), namespace.to_string()];
        if let Some(c) = container {
            args.extend(vec!["-c".to_string(), c.to_string()]);
        }
        if let Some(tail) = tail_lines {
            args.extend(vec!["--tail".to_string(), tail.to_string()]);
        }
        let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        self.run_kubectl(&args_ref).await
    }

    async fn exec_pod(&self, name: &str, namespace: &str, container: Option<&str>, command: &str) -> Result<String> {
        let mut args = vec!["exec".to_string(), name.to_string(), "-n".to_string(), namespace.to_string()];
        if let Some(c) = container {
            args.extend(vec!["-c".to_string(), c.to_string()]);
        }
        args.push("--".to_string());

        // Split command into parts
        let cmd_parts: Vec<String> = command.split_whitespace().map(|s| s.to_string()).collect();
        args.extend(cmd_parts);

        let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        self.run_kubectl(&args_ref).await
    }
}

/// Calculate age from ISO 8601 timestamp
fn calculate_age(timestamp: &str) -> String {
    if timestamp.is_empty() {
        return "<unknown>".to_string();
    }

    // Simple age calculation (in real implementation, use chrono)
    // For now, just return a placeholder
    "1d".to_string()
}

/// Calculate duration between two timestamps
fn calculate_duration(start: &str, end: &str) -> String {
    if start.is_empty() || end.is_empty() {
        return "<unknown>".to_string();
    }

    // Simple duration calculation (in real implementation, use chrono)
    // For now, just return a placeholder
    "5m".to_string()
}
