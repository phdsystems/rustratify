use async_trait::async_trait;
use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{mpsc, RwLock};
use tokio_stream::wrappers::ReceiverStream;
use testrunner_api::{TestDetector, TestEventStream, TestExecutor};
use testrunner_common::{
    DetectionResult, TestConfig, TestEvent, TestFile, TestOutput, TestRunStatus, TestRunnerError,
};
use crate::registry::{ProviderRegistry, ProviderRegistryExt};

/// Status of a running test
struct RunningTest {
    #[allow(dead_code)]
    run_id: u32,
    status: TestRunStatus,
    cancelled: Arc<AtomicBool>,
    child: Option<Child>,
}

/// Default implementation of TestExecutor
pub struct DefaultTestExecutor {
    registry: Arc<ProviderRegistry>,
    running_tests: Arc<RwLock<HashMap<u32, RunningTest>>>,
    next_run_id: Arc<RwLock<u32>>,
}

impl DefaultTestExecutor {
    pub fn new(registry: ProviderRegistry) -> Self {
        Self {
            registry: Arc::new(registry),
            running_tests: Arc::new(RwLock::new(HashMap::new())),
            next_run_id: Arc::new(RwLock::new(1)),
        }
    }

    async fn generate_run_id(&self) -> u32 {
        let mut next_id = self.next_run_id.write().await;
        let run_id = *next_id;
        *next_id += 1;
        run_id
    }

    fn build_playwright_args(config: &TestConfig, test_files: Option<Vec<String>>) -> Vec<String> {
        let mut args = vec!["playwright".to_string(), "test".to_string()];

        // Add reporter
        if let Some(reporter) = &config.reporter {
            args.push(format!("--reporter={}", reporter));
        }

        // Add workers
        if let Some(workers) = config.workers {
            args.push(format!("--workers={}", workers));
        }

        // Add browser
        if let Some(browser) = &config.browser {
            args.push(format!("--browser={}", browser));
        }

        // Add timeout
        if let Some(timeout) = config.timeout {
            args.push(format!("--timeout={}", timeout));
        }

        // Add retries
        if let Some(retries) = config.retries {
            if retries > 0 {
                args.push(format!("--retries={}", retries));
            }
        }

        // Headed mode
        if config.headed.unwrap_or(false) {
            args.push("--headed".to_string());
        }

        // UI mode
        if config.ui.unwrap_or(false) {
            args.push("--ui".to_string());
        }

        // Debug mode
        if config.debug.unwrap_or(false) {
            args.push("--debug".to_string());
        }

        // Grep filter
        if let Some(grep) = &config.grep {
            if !grep.is_empty() {
                args.push(format!("--grep={}", grep));
            }
        }

        // Project filter
        if let Some(project) = &config.project {
            if !project.is_empty() {
                args.push(format!("--project={}", project));
            }
        }

        // Update snapshots
        if config.update_snapshots.unwrap_or(false) {
            args.push("--update-snapshots".to_string());
        }

        // Add specific test files if provided
        if let Some(files) = test_files {
            for file in files {
                args.push(file);
            }
        }

        args
    }
}

#[async_trait]
impl TestExecutor for DefaultTestExecutor {
    async fn run(
        &self,
        project_path: &Path,
        config: TestConfig,
        test_files: Option<Vec<String>>,
    ) -> Result<(u32, TestEventStream), TestRunnerError> {
        let run_id = self.generate_run_id().await;
        let run_id_str = run_id.to_string();

        // Build command args
        let args = Self::build_playwright_args(&config, test_files);

        // Spawn the process
        let mut child = Command::new("npx")
            .args(&args)
            .current_dir(project_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| TestRunnerError::ProcessSpawnFailed(e.to_string()))?;

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        // Create initial status
        let status = TestRunStatus {
            run_id: run_id_str.clone(),
            status: "running".to_string(),
            total_tests: 0,
            passed: 0,
            failed: 0,
            skipped: 0,
            duration_ms: 0,
        };

        let cancelled = Arc::new(AtomicBool::new(false));

        // Store running test
        let running_test = RunningTest {
            run_id,
            status: status.clone(),
            cancelled: Arc::clone(&cancelled),
            child: Some(child),
        };
        self.running_tests.write().await.insert(run_id, running_test);

        // Create channel for events
        let (tx, rx) = mpsc::channel::<TestEvent>(100);

        // Emit initial progress
        let _ = tx.send(TestEvent::Progress(status.clone())).await;

        // Spawn task to read stdout
        if let Some(stdout) = stdout {
            let tx_stdout = tx.clone();
            let cancelled_stdout = Arc::clone(&cancelled);
            let run_id_stdout = run_id_str.clone();
            tokio::spawn(async move {
                let reader = BufReader::new(stdout);
                let mut lines = reader.lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    if cancelled_stdout.load(Ordering::SeqCst) {
                        break;
                    }
                    let output = TestOutput {
                        run_id: run_id_stdout.clone(),
                        line,
                        stream: "stdout".to_string(),
                        timestamp: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_millis() as u64,
                    };
                    if tx_stdout.send(TestEvent::Output(output)).await.is_err() {
                        break;
                    }
                }
            });
        }

        // Spawn task to read stderr
        if let Some(stderr) = stderr {
            let tx_stderr = tx.clone();
            let cancelled_stderr = Arc::clone(&cancelled);
            let run_id_stderr = run_id_str.clone();
            tokio::spawn(async move {
                let reader = BufReader::new(stderr);
                let mut lines = reader.lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    if cancelled_stderr.load(Ordering::SeqCst) {
                        break;
                    }
                    let output = TestOutput {
                        run_id: run_id_stderr.clone(),
                        line,
                        stream: "stderr".to_string(),
                        timestamp: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_millis() as u64,
                    };
                    if tx_stderr.send(TestEvent::Output(output)).await.is_err() {
                        break;
                    }
                }
            });
        }

        // Spawn task to wait for completion
        let running_tests = Arc::clone(&self.running_tests);
        let cancelled_complete = Arc::clone(&cancelled);
        let run_id_complete = run_id_str.clone();
        tokio::spawn(async move {
            // Get the child process from running_tests
            let mut tests = running_tests.write().await;
            if let Some(running) = tests.get_mut(&run_id) {
                if let Some(mut child) = running.child.take() {
                    drop(tests); // Release lock before waiting

                    let exit_status = child.wait().await;
                    let final_status = if cancelled_complete.load(Ordering::SeqCst) {
                        "cancelled"
                    } else {
                        match exit_status {
                            Ok(status) if status.success() => "completed",
                            _ => "failed",
                        }
                    };

                    let complete_status = TestRunStatus {
                        run_id: run_id_complete,
                        status: final_status.to_string(),
                        total_tests: 0,
                        passed: 0,
                        failed: 0,
                        skipped: 0,
                        duration_ms: 0,
                    };

                    // Update running test status
                    let mut tests = running_tests.write().await;
                    if let Some(running) = tests.get_mut(&run_id) {
                        running.status = complete_status.clone();
                    }

                    // Send completion event
                    let _ = tx.send(TestEvent::Complete(complete_status)).await;
                }
            }
        });

        // Convert receiver to stream
        let event_stream: TestEventStream = Box::pin(ReceiverStream::new(rx));

        Ok((run_id, event_stream))
    }

    async fn cancel(&self, run_id: u32) -> Result<(), TestRunnerError> {
        let mut tests = self.running_tests.write().await;
        if let Some(running) = tests.get_mut(&run_id) {
            running.cancelled.store(true, Ordering::SeqCst);
            if let Some(ref mut child) = running.child {
                let _ = child.kill().await;
            }
            running.status.status = "cancelled".to_string();
        }
        Ok(())
    }

    async fn status(&self, run_id: u32) -> Result<Option<TestRunStatus>, TestRunnerError> {
        let tests = self.running_tests.read().await;
        Ok(tests.get(&run_id).map(|t| t.status.clone()))
    }
}

#[async_trait]
impl TestDetector for DefaultTestExecutor {
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError> {
        let result = self.registry.detect(project_path).await?;

        // Convert SPI DetectionResult to Common DetectionResult
        Ok(DetectionResult {
            detected: result.is_configured,
            config_path: result.config_path.map(|p| p.to_string_lossy().to_string()),
            package_json_has_dep: result.is_configured,
            version: result.version,
        })
    }

    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError> {
        let spi_files = self.registry.list_tests(project_path).await?;

        // Convert SPI TestFile to Common TestFile
        Ok(spi_files
            .into_iter()
            .map(|f| TestFile {
                path: f.path.to_string_lossy().to_string(),
                name: f
                    .relative_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string(),
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_executor_creation() {
        let registry = ProviderRegistry::new();
        let _executor = DefaultTestExecutor::new(registry);
    }

    #[tokio::test]
    async fn test_run_id_generation() {
        let registry = ProviderRegistry::new();
        let executor = DefaultTestExecutor::new(registry);

        let id1 = executor.generate_run_id().await;
        let id2 = executor.generate_run_id().await;

        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
    }
}
