//! JSON-RPC client for LSP communication

use lsp_common::LspError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::{mpsc, Mutex};

type RequestId = u64;
type NotificationHandler = Box<dyn Fn(&str, serde_json::Value) + Send + Sync>;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    id: RequestId,
    method: String,
    params: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JsonRpcNotification {
    jsonrpc: String,
    method: String,
    params: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: RequestId,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JsonRpcError {
    code: i32,
    message: String,
}

/// JSON-RPC client for communicating with language servers
pub struct JsonRpcClient {
    process: Option<Child>,
    stdin: Option<ChildStdin>,
    next_id: Arc<Mutex<RequestId>>,
    pending_requests: Arc<Mutex<HashMap<RequestId, mpsc::Sender<serde_json::Value>>>>,
    notification_handler: Arc<Mutex<Option<NotificationHandler>>>,
}

impl JsonRpcClient {
    pub fn new() -> Self {
        Self {
            process: None,
            stdin: None,
            next_id: Arc::new(Mutex::new(0)),
            pending_requests: Arc::new(Mutex::new(HashMap::new())),
            notification_handler: Arc::new(Mutex::new(None)),
        }
    }

    /// Set notification handler
    pub async fn set_notification_handler<F>(&self, handler: F)
    where
        F: Fn(&str, serde_json::Value) + Send + Sync + 'static,
    {
        *self.notification_handler.lock().await = Some(Box::new(handler));
    }

    /// Start the server process
    pub async fn start(&mut self, command: &str, args: &[String]) -> Result<(), LspError> {
        let mut child = Command::new(command)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| LspError::ServerNotStarted(e.to_string()))?;

        let stdin = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();

        self.stdin = Some(stdin);
        self.process = Some(child);

        self.start_reading(stdout).await;

        Ok(())
    }

    /// Send request and wait for response
    pub async fn request(
        &mut self,
        method: &str,
        params: serde_json::Value,
    ) -> Result<serde_json::Value, LspError> {
        let id = {
            let mut next_id = self.next_id.lock().await;
            let id = *next_id;
            *next_id += 1;
            id
        };

        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id,
            method: method.to_string(),
            params,
        };

        let (tx, mut rx) = mpsc::channel(1);
        self.pending_requests.lock().await.insert(id, tx);

        self.send(&request).await?;

        match tokio::time::timeout(std::time::Duration::from_secs(30), rx.recv()).await {
            Ok(Some(response)) => Ok(response),
            Ok(None) => Err(LspError::Protocol("Channel closed".to_string())),
            Err(_) => Err(LspError::Timeout),
        }
    }

    /// Send notification (no response expected)
    pub async fn notify(&mut self, method: &str, params: serde_json::Value) -> Result<(), LspError> {
        let notification = JsonRpcNotification {
            jsonrpc: "2.0".to_string(),
            method: method.to_string(),
            params,
        };

        self.send(&notification).await
    }

    /// Send a message
    async fn send<T: Serialize>(&mut self, message: &T) -> Result<(), LspError> {
        let content = serde_json::to_string(message).map_err(|e| LspError::Json(e.to_string()))?;
        let header = format!("Content-Length: {}\r\n\r\n", content.len());

        if let Some(stdin) = &mut self.stdin {
            stdin
                .write_all(header.as_bytes())
                .await
                .map_err(|e| LspError::Io(e.to_string()))?;
            stdin
                .write_all(content.as_bytes())
                .await
                .map_err(|e| LspError::Io(e.to_string()))?;
            stdin.flush().await.map_err(|e| LspError::Io(e.to_string()))?;
        }

        Ok(())
    }

    /// Start reading responses
    async fn start_reading(&self, stdout: ChildStdout) {
        let pending = self.pending_requests.clone();
        let handler = self.notification_handler.clone();

        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout);
            let mut content_length = 0;

            loop {
                let mut header = String::new();
                match reader.read_line(&mut header).await {
                    Ok(0) => break,
                    Ok(_) => {}
                    Err(_) => break,
                }

                if header.starts_with("Content-Length:") {
                    content_length = header
                        .trim_start_matches("Content-Length:")
                        .trim()
                        .parse()
                        .unwrap_or(0);
                } else if header == "\r\n" && content_length > 0 {
                    let mut buffer = vec![0u8; content_length];
                    if reader.read_exact(&mut buffer).await.is_ok() {
                        if let Ok(text) = String::from_utf8(buffer) {
                            Self::handle_message(&text, &pending, &handler).await;
                        }
                    }
                    content_length = 0;
                }
            }
        });
    }

    async fn handle_message(
        text: &str,
        pending: &Arc<Mutex<HashMap<RequestId, mpsc::Sender<serde_json::Value>>>>,
        handler: &Arc<Mutex<Option<NotificationHandler>>>,
    ) {
        // Try response first
        if let Ok(response) = serde_json::from_str::<JsonRpcResponse>(text) {
            let mut pending = pending.lock().await;
            if let Some(tx) = pending.remove(&response.id) {
                if let Some(result) = response.result {
                    let _ = tx.send(result).await;
                }
            }
            return;
        }

        // Try notification
        if let Ok(notification) = serde_json::from_str::<JsonRpcNotification>(text) {
            if let Some(h) = handler.lock().await.as_ref() {
                h(&notification.method, notification.params);
            }
        }
    }

    /// Shutdown the server
    pub async fn shutdown(&mut self) -> Result<(), LspError> {
        let _ = self.request("shutdown", serde_json::Value::Null).await;
        let _ = self.notify("exit", serde_json::Value::Null).await;

        if let Some(mut process) = self.process.take() {
            let _ = process.kill().await;
        }

        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.process.is_some()
    }
}

impl Default for JsonRpcClient {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for JsonRpcClient {
    fn drop(&mut self) {
        if let Some(mut process) = self.process.take() {
            let _ = process.start_kill();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_rpc_client_new() {
        let client = JsonRpcClient::new();
        assert!(!client.is_running());
    }

    #[test]
    fn test_json_rpc_client_default() {
        let client = JsonRpcClient::default();
        assert!(!client.is_running());
    }

    #[test]
    fn test_json_rpc_request_serialization() {
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: 1,
            method: "initialize".to_string(),
            params: serde_json::json!({"test": true}),
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("\"jsonrpc\":\"2.0\""));
        assert!(json.contains("\"id\":1"));
        assert!(json.contains("\"method\":\"initialize\""));
    }

    #[test]
    fn test_json_rpc_notification_serialization() {
        let notification = JsonRpcNotification {
            jsonrpc: "2.0".to_string(),
            method: "textDocument/didOpen".to_string(),
            params: serde_json::json!({"uri": "file:///test.rs"}),
        };

        let json = serde_json::to_string(&notification).unwrap();
        assert!(json.contains("\"jsonrpc\":\"2.0\""));
        assert!(json.contains("\"method\":\"textDocument/didOpen\""));
        assert!(!json.contains("\"id\"")); // No id for notifications
    }

    #[test]
    fn test_json_rpc_response_deserialization() {
        let json = r#"{"jsonrpc":"2.0","id":1,"result":{"capabilities":{}}}"#;
        let response: JsonRpcResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, 1);
        assert!(response.result.is_some());
        assert!(response.error.is_none());
    }

    #[test]
    fn test_json_rpc_response_error() {
        let json = r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32600,"message":"Invalid Request"}}"#;
        let response: JsonRpcResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.id, 1);
        assert!(response.result.is_none());
        assert!(response.error.is_some());
        let error = response.error.unwrap();
        assert_eq!(error.code, -32600);
        assert_eq!(error.message, "Invalid Request");
    }

    #[test]
    fn test_json_rpc_error_codes() {
        let error = JsonRpcError {
            code: -32700,
            message: "Parse error".to_string(),
        };
        let json = serde_json::to_string(&error).unwrap();
        assert!(json.contains("-32700"));
        assert!(json.contains("Parse error"));
    }

    #[tokio::test]
    async fn test_start_nonexistent_command() {
        let mut client = JsonRpcClient::new();
        let result = client.start("nonexistent-lsp-server-xyz", &[]).await;
        assert!(result.is_err());
        match result {
            Err(LspError::ServerNotStarted(msg)) => {
                assert!(!msg.is_empty());
            }
            _ => panic!("Expected ServerNotStarted error"),
        }
    }

    #[tokio::test]
    async fn test_notification_handler() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;

        let client = JsonRpcClient::new();
        let called = Arc::new(AtomicBool::new(false));
        let called_clone = called.clone();

        client
            .set_notification_handler(move |method, _params| {
                if method == "test" {
                    called_clone.store(true, Ordering::SeqCst);
                }
            })
            .await;

        // The handler is set but won't be called unless there's a running process
        assert!(!called.load(Ordering::SeqCst));
    }
}
