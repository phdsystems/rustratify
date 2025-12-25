//! Task executor with process management
//!
//! This module handles the actual execution of tasks, including:
//! - Process spawning with stdout/stderr streaming
//! - Timeout and retry handling
//! - Cancellation support

use async_trait::async_trait;
use chrono::Utc;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use taskman_api::TaskEventStream;
use taskman_common::*;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;

/// Running task state
struct RunningTask {
    task_id: String,
    run_id: u32,
    cancelled: Arc<AtomicBool>,
    child_pid: Option<u32>,
    started_at: chrono::DateTime<chrono::Utc>,
}

/// Default task executor
pub struct DefaultTaskExecutor {
    /// Running tasks
    running: Arc<RwLock<HashMap<String, RunningTask>>>,
    /// Next run ID
    next_run_id: Arc<AtomicU32>,
}

impl DefaultTaskExecutor {
    pub fn new() -> Self {
        Self {
            running: Arc::new(RwLock::new(HashMap::new())),
            next_run_id: Arc::new(AtomicU32::new(1)),
        }
    }

    /// Generate a new run ID
    fn generate_run_id(&self) -> u32 {
        self.next_run_id.fetch_add(1, Ordering::SeqCst)
    }

    /// Execute a task and return an event stream
    pub async fn execute(&self, task: &Task) -> TaskResult<(u32, TaskEventStream)> {
        let execution = task
            .execution
            .as_ref()
            .ok_or_else(|| TaskError::InvalidConfig("No execution config".to_string()))?;

        let run_id = self.generate_run_id();
        let (tx, rx) = mpsc::channel::<TaskEvent>(100);
        let cancelled = Arc::new(AtomicBool::new(false));

        // Build command
        let mut cmd = Command::new(&execution.command);

        if let Some(args) = &execution.args {
            cmd.args(args);
        }

        if let Some(cwd) = &execution.cwd {
            cmd.current_dir(cwd);
        }

        if let Some(env) = &execution.env {
            cmd.envs(env);
        }

        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        // Spawn the process
        let mut child = cmd
            .spawn()
            .map_err(|e| TaskError::ProcessSpawnFailed(e.to_string()))?;

        let child_pid = child.id();

        // Store running task state
        let running_task = RunningTask {
            task_id: task.id.clone(),
            run_id,
            cancelled: Arc::clone(&cancelled),
            child_pid,
            started_at: Utc::now(),
        };

        {
            let mut running = self.running.write();
            running.insert(task.id.clone(), running_task);
        }

        // Get stdout and stderr
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let task_id = task.id.clone();
        let task_id_clone = task.id.clone();
        let cancelled_clone = Arc::clone(&cancelled);
        let running_clone = Arc::clone(&self.running);
        let timeout = execution.timeout;

        // Spawn task to handle output streaming
        tokio::spawn(async move {
            let started_at = Utc::now();

            // Stream stdout
            if let Some(stdout) = stdout {
                let tx_stdout = tx.clone();
                let task_id_stdout = task_id.clone();
                tokio::spawn(async move {
                    let reader = BufReader::new(stdout);
                    let mut lines = reader.lines();

                    while let Ok(Some(line)) = lines.next_line().await {
                        let output = TaskOutput {
                            timestamp: Utc::now().timestamp_millis() as u64,
                            stream: "stdout".to_string(),
                            line,
                        };

                        if tx_stdout.send(TaskEvent::Output(output)).await.is_err() {
                            break;
                        }
                    }
                });
            }

            // Stream stderr
            if let Some(stderr) = stderr {
                let tx_stderr = tx.clone();
                let task_id_stderr = task_id.clone();
                tokio::spawn(async move {
                    let reader = BufReader::new(stderr);
                    let mut lines = reader.lines();

                    while let Ok(Some(line)) = lines.next_line().await {
                        let output = TaskOutput {
                            timestamp: Utc::now().timestamp_millis() as u64,
                            stream: "stderr".to_string(),
                            line,
                        };

                        if tx_stderr.send(TaskEvent::Output(output)).await.is_err() {
                            break;
                        }
                    }
                });
            }

            // Wait for completion with optional timeout
            let wait_result = if let Some(timeout_ms) = timeout {
                let timeout_duration = tokio::time::Duration::from_millis(timeout_ms);
                tokio::select! {
                    result = child.wait() => result,
                    _ = tokio::time::sleep(timeout_duration) => {
                        // Timeout - kill the process
                        let _ = child.kill().await;
                        let _ = tx.send(TaskEvent::Error {
                            task_id: task_id.clone(),
                            error: "Task timed out".to_string(),
                        }).await;
                        return;
                    }
                    _ = async {
                        while !cancelled_clone.load(Ordering::SeqCst) {
                            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                        }
                    } => {
                        // Cancelled
                        let _ = child.kill().await;
                        let _ = tx.send(TaskEvent::Complete(TaskRunStatus {
                            task_id: task_id.clone(),
                            run_id,
                            status: TaskStatus::Cancelled,
                            progress: None,
                            started_at,
                            duration_ms: Some((Utc::now() - started_at).num_milliseconds() as u64),
                        })).await;
                        return;
                    }
                }
            } else {
                tokio::select! {
                    result = child.wait() => result,
                    _ = async {
                        while !cancelled_clone.load(Ordering::SeqCst) {
                            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                        }
                    } => {
                        // Cancelled
                        let _ = child.kill().await;
                        let _ = tx.send(TaskEvent::Complete(TaskRunStatus {
                            task_id: task_id.clone(),
                            run_id,
                            status: TaskStatus::Cancelled,
                            progress: None,
                            started_at,
                            duration_ms: Some((Utc::now() - started_at).num_milliseconds() as u64),
                        })).await;
                        return;
                    }
                }
            };

            // Process completed
            let duration_ms = (Utc::now() - started_at).num_milliseconds() as u64;

            let status = match wait_result {
                Ok(exit_status) => {
                    if exit_status.success() {
                        TaskStatus::Completed
                    } else {
                        TaskStatus::Failed
                    }
                }
                Err(e) => {
                    let _ = tx
                        .send(TaskEvent::Error {
                            task_id: task_id.clone(),
                            error: e.to_string(),
                        })
                        .await;
                    TaskStatus::Failed
                }
            };

            // Send completion event
            let _ = tx
                .send(TaskEvent::Complete(TaskRunStatus {
                    task_id: task_id.clone(),
                    run_id,
                    status,
                    progress: Some(100),
                    started_at,
                    duration_ms: Some(duration_ms),
                }))
                .await;

            // Clean up running state
            let mut running = running_clone.write();
            running.remove(&task_id);
        });

        // Return the event stream
        let stream: TaskEventStream = Box::pin(ReceiverStream::new(rx));
        Ok((run_id, stream))
    }

    /// Cancel a running task
    pub async fn cancel(&self, task_id: &str) -> TaskResult<()> {
        let running = self.running.read();

        if let Some(running_task) = running.get(task_id) {
            running_task.cancelled.store(true, Ordering::SeqCst);

            // Try to kill the process directly
            if let Some(pid) = running_task.child_pid {
                #[cfg(unix)]
                {
                    unsafe {
                        libc::kill(pid as i32, libc::SIGTERM);
                    }
                }
                #[cfg(windows)]
                {
                    // On Windows, we rely on the tokio task to handle cancellation
                }
            }

            Ok(())
        } else {
            Err(TaskError::NotFound(task_id.to_string()))
        }
    }

    /// Check if a task is running
    pub fn is_running(&self, task_id: &str) -> bool {
        let running = self.running.read();
        running.contains_key(task_id)
    }

    /// Get the run ID for a running task
    pub fn get_run_id(&self, task_id: &str) -> Option<u32> {
        let running = self.running.read();
        running.get(task_id).map(|t| t.run_id)
    }
}

impl Default for DefaultTaskExecutor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::StreamExt;

    #[tokio::test]
    async fn test_execute_simple_command() {
        let executor = DefaultTaskExecutor::new();

        let execution = ExecutionConfig {
            command: "echo".to_string(),
            args: Some(vec!["hello".to_string()]),
            cwd: None,
            env: None,
            timeout: Some(5000),
            retries: None,
            retry_delay: None,
        };

        let task = Task::new_execution("task-1".to_string(), "Echo Test".to_string(), execution);

        let (run_id, mut stream) = executor.execute(&task).await.unwrap();
        assert!(run_id > 0);

        // Collect events
        let mut saw_output = false;
        let mut saw_complete = false;

        while let Some(event) = stream.next().await {
            match event {
                TaskEvent::Output(output) => {
                    if output.line.contains("hello") {
                        saw_output = true;
                    }
                }
                TaskEvent::Complete(status) => {
                    saw_complete = true;
                    assert_eq!(status.status, TaskStatus::Completed);
                }
                _ => {}
            }
        }

        assert!(saw_output, "Should have seen output");
        assert!(saw_complete, "Should have seen completion");
    }

    #[tokio::test]
    async fn test_execute_failing_command() {
        let executor = DefaultTaskExecutor::new();

        let execution = ExecutionConfig {
            command: "false".to_string(), // Command that always fails
            args: None,
            cwd: None,
            env: None,
            timeout: Some(5000),
            retries: None,
            retry_delay: None,
        };

        let task = Task::new_execution("task-1".to_string(), "Fail Test".to_string(), execution);

        let (_run_id, mut stream) = executor.execute(&task).await.unwrap();

        // Wait for completion
        while let Some(event) = stream.next().await {
            if let TaskEvent::Complete(status) = event {
                assert_eq!(status.status, TaskStatus::Failed);
                break;
            }
        }
    }

    #[tokio::test]
    async fn test_cancel_task() {
        let executor = DefaultTaskExecutor::new();

        let execution = ExecutionConfig {
            command: "sleep".to_string(),
            args: Some(vec!["10".to_string()]),
            cwd: None,
            env: None,
            timeout: None,
            retries: None,
            retry_delay: None,
        };

        let task = Task::new_execution("task-1".to_string(), "Sleep Test".to_string(), execution);

        let (_run_id, mut stream) = executor.execute(&task).await.unwrap();

        // Wait a bit then cancel
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        executor.cancel("task-1").await.unwrap();

        // Should receive cancelled status
        while let Some(event) = stream.next().await {
            if let TaskEvent::Complete(status) = event {
                assert_eq!(status.status, TaskStatus::Cancelled);
                break;
            }
        }
    }
}
