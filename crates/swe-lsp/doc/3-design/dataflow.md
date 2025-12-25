# swe-lsp Data Flow Architecture

> **TLDR:** LSP operations flow from Frontend through Tauri Backend to SEA-layered core managing multiple language server processes. Data transforms from React events to Tauri commands to async service to provider to JSON-RPC protocol over stdio pipes, with LSP responses deserialized back through the layers.

## Table of Contents
- [Overview](#overview)
- [Data Flow Diagram](#data-flow-diagram)
- [Layer-by-Layer Flow](#layer-by-layer-flow)
- [completions Example](#completions-example)
- [Data Transformations](#data-transformations)
- [File References](#file-references)

## Overview

The `swe-lsp` module implements Language Server Protocol (LSP) client functionality using the SEA pattern. It manages multiple language server processes (rust-analyzer, pyright, typescript-language-server, etc.) and communicates via JSON-RPC 2.0 over stdio. Data flows through 5 layers, with the core managing server lifecycle, document synchronization, and request/response routing.

## Data Flow Diagram

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              FRONTEND                                        │
│                         gui/frontend/src/                                    │
│  ┌──────────────────┐  ┌──────────────────┐  ┌──────────────────┐           │
│  │   CodeEditor.tsx │  │  useCompletions()│  │  lspStore (?)    │           │
│  │  - Monaco Editor │  │  - React Hook    │  │  - Diagnostics   │           │
│  │  - Syntax Highlight│  - Calls invoke  │  │  - State Mgmt    │           │
│  └────────┬─────────┘  └────────┬─────────┘  └────────┬─────────┘           │
│           │                     │                      │                     │
│           └─────────────────────┼──────────────────────┘                     │
│                                 │                                            │
│                                 │ invoke("get_completions",                  │
│                                 │   {path, line, column})                    │
│                                 │ JSON over Tauri IPC                        │
└─────────────────────────────────┼────────────────────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────┼────────────────────────────────────────────┐
│                              BACKEND                                         │
│                      gui/backend/src/commands/                               │
│                                 │                                            │
│  ┌──────────────────────────────▼────────────────────────────────┐          │
│  │              editor/lsp.rs                                     │          │
│  │                                                                │          │
│  │  #[tauri::command]                                             │          │
│  │  pub async fn get_completions(                                │          │
│  │      path: String, line: u32, column: u32)                    │          │
│  │    -> Result<Vec<Completion>, String> {                       │          │
│  │                                                                │          │
│  │    // TODO: Wire to actual LspManager when ready              │          │
│  │    // Will use swe_lsp::LspService                            │          │
│  │    Ok(vec![])                                                 │          │
│  │  }                                                             │          │
│  └────────────────────────────────┬───────────────────────────────┘          │
│                                   │                                          │
└───────────────────────────────────┼──────────────────────────────────────────┘
                                    │ use swe_lsp::*
                                    ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                        CORE - SEA LAYERS                                     │
│                      crates/swe-lsp/                                         │
│                                                                              │
│  ┌──────────────────────────────────────────────────────────────────┐       │
│  │  L5: FACADE (swe-lsp/src/lib.rs)                                 │       │
│  │                                                                   │       │
│  │  pub fn create_service(workspace_root: PathBuf)                  │       │
│  │      -> LspServiceImpl {                                         │       │
│  │      LspServiceImpl::new(workspace_root)                         │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  Re-exports: LspService, CompletionItem, Diagnostic,            │       │
│  │              Position, Range, Location, etc.                     │       │
│  └───────────────────────────────┬───────────────────────────────────┘       │
│                                  │                                           │
│  ┌───────────────────────────────▼───────────────────────────────────┐       │
│  │  L4: CORE (lsp-core/src/manager.rs)                              │       │
│  │                                                                   │       │
│  │  pub struct LspServiceImpl {                                     │       │
│  │      workspace_root: PathBuf,                                    │       │
│  │      registry: ProviderRegistry,                                 │       │
│  │      providers: RwLock<HashMap<String, Box<dyn LspProvider>>>,  │       │
│  │      document_languages: RwLock<HashMap<String, String>>,       │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  #[async_trait]                                                  │       │
│  │  impl LspService for LspServiceImpl {                            │       │
│  │      async fn completions(&self, path: &Path, position: Position)│       │
│  │          -> Result<Vec<CompletionItem>, LspError> {              │       │
│  │          // 1. Determine file extension (e.g., "rs")             │       │
│  │          let ext = self.ensure_provider(path).await?;            │       │
│  │                                                                   │       │
│  │          // 2. Get provider for extension                        │       │
│  │          let mut providers = self.providers.write().await;       │       │
│  │          let provider = providers.get_mut(&ext)?;                │       │
│  │                                                                   │       │
│  │          // 3. Convert path to URI                               │       │
│  │          let uri = Self::file_to_uri(path);                      │       │
│  │                                                                   │       │
│  │          // 4. Call provider's completion method                 │       │
│  │          provider.completion(&uri, position).await               │       │
│  │      }                                                            │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  // Manages multiple language servers                            │       │
│  │  // Routes requests to appropriate provider                      │       │
│  │  // Lazy-starts servers on first file open                       │       │
│  └───────────────────────────────┬───────────────────────────────────┘       │
│                                  │                                           │
│  ┌───────────────────────────────▼───────────────────────────────────┐       │
│  │  L3: API (lsp-api/src/lib.rs)                                    │       │
│  │                                                                   │       │
│  │  #[async_trait]                                                  │       │
│  │  pub trait LspService: Send + Sync {                             │       │
│  │      async fn open_document(&self, path: &Path,                  │       │
│  │          language_id: &str, text: &str) -> Result<(), LspError>;│       │
│  │      async fn update_document(&self, path: &Path, text: &str)   │       │
│  │          -> Result<(), LspError>;                                │       │
│  │      async fn completions(&self, path: &Path,                    │       │
│  │          position: Position) -> Result<Vec<CompletionItem>, LspError>;│  │
│  │      async fn hover(&self, path: &Path, position: Position)     │       │
│  │          -> Result<Option<Hover>, LspError>;                     │       │
│  │      async fn goto_definition(&self, path: &Path,               │       │
│  │          position: Position) -> Result<Vec<Location>, LspError>; │       │
│  │      async fn diagnostics(&self, path: &Path) -> Vec<Diagnostic>;│       │
│  │      async fn shutdown(&self) -> Result<(), LspError>;           │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  // Consumer-facing async API                                    │       │
│  └───────────────────────────────┬───────────────────────────────────┘       │
│                                  │                                           │
│  ┌───────────────────────────────▼───────────────────────────────────┐       │
│  │  L2: SPI (lsp-spi/src/lib.rs)                                    │       │
│  │                                                                   │       │
│  │  #[async_trait]                                                  │       │
│  │  pub trait LspProvider: Send + Sync {                            │       │
│  │      fn name(&self) -> &str;                                     │       │
│  │      fn extensions(&self) -> &[String];                          │       │
│  │      async fn start(&mut self) -> Result<(), LspError>;          │       │
│  │      async fn initialize(&mut self, workspace_root: &Path)       │       │
│  │          -> Result<ServerCapabilities, LspError>;                │       │
│  │      async fn completion(&mut self, uri: &str,                   │       │
│  │          position: Position) -> Result<Vec<CompletionItem>, LspError>;│  │
│  │      async fn hover(&mut self, uri: &str, position: Position)   │       │
│  │          -> Result<Option<Hover>, LspError>;                     │       │
│  │      async fn goto_definition(&mut self, uri: &str,             │       │
│  │          position: Position) -> Result<Vec<Location>, LspError>; │       │
│  │      async fn did_open(&mut self, uri: &str, language_id: &str, │       │
│  │          version: i32, text: &str) -> Result<(), LspError>;      │       │
│  │      async fn did_change(&mut self, uri: &str, version: i32,    │       │
│  │          text: &str) -> Result<(), LspError>;                    │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  // Provider trait for language server implementations           │       │
│  └───────────────────────────────┬───────────────────────────────────┘       │
│                                  │                                           │
│  ┌───────────────────────────────▼───────────────────────────────────┐       │
│  │  L4: CORE IMPL (lsp-core/src/client.rs)                          │       │
│  │                                                                   │       │
│  │  pub struct JsonRpcClient {                                      │       │
│  │      process: Option<Child>,                                     │       │
│  │      stdin: Option<ChildStdin>,                                  │       │
│  │      pending_requests: HashMap<RequestId, mpsc::Sender<Value>>,│       │
│  │      notification_handler: Option<Box<dyn Fn(...)>>,            │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  impl JsonRpcClient {                                            │       │
│  │      pub async fn start(&mut self, command: &str, args: &[String])│      │
│  │          -> Result<(), LspError> {                               │       │
│  │          // Spawn language server process                        │       │
│  │          let mut child = Command::new(command)                   │       │
│  │              .args(args)                                         │       │
│  │              .stdin(Stdio::piped())                              │       │
│  │              .stdout(Stdio::piped())                             │       │
│  │              .spawn()?;                                           │       │
│  │                                                                   │       │
│  │          self.stdin = Some(child.stdin.take().unwrap());        │       │
│  │          self.start_reading(child.stdout.take().unwrap()).await;│       │
│  │          self.process = Some(child);                             │       │
│  │      }                                                            │       │
│  │                                                                   │       │
│  │      pub async fn request(&mut self, method: &str,              │       │
│  │          params: Value) -> Result<Value, LspError> {            │       │
│  │          let id = self.next_id();                                │       │
│  │          let request = JsonRpcRequest { jsonrpc: "2.0", id, method, params };│
│  │                                                                   │       │
│  │          // Register response channel                            │       │
│  │          let (tx, rx) = mpsc::channel(1);                        │       │
│  │          self.pending_requests.insert(id, tx);                   │       │
│  │                                                                   │       │
│  │          // Send request                                         │       │
│  │          self.send(&request).await?;                             │       │
│  │                                                                   │       │
│  │          // Wait for response (with timeout)                     │       │
│  │          tokio::time::timeout(Duration::from_secs(30), rx.recv()).await│  │
│  │      }                                                            │       │
│  │                                                                   │       │
│  │      async fn send<T: Serialize>(&mut self, message: &T)        │       │
│  │          -> Result<(), LspError> {                               │       │
│  │          let content = serde_json::to_string(message)?;          │       │
│  │          let header = format!("Content-Length: {}\\r\\n\\r\\n", content.len());│
│  │          self.stdin.write_all(header.as_bytes()).await?;         │       │
│  │          self.stdin.write_all(content.as_bytes()).await?;        │       │
│  │      }                                                            │       │
│  │                                                                   │       │
│  │      async fn start_reading(&self, stdout: ChildStdout) {       │       │
│  │          tokio::spawn(async move {                               │       │
│  │              // Read Content-Length headers                      │       │
│  │              // Read JSON-RPC messages                           │       │
│  │              // Route to pending_requests or notification_handler│       │
│  │          });                                                      │       │
│  │      }                                                            │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  // JSON-RPC 2.0 client over stdio                               │       │
│  └───────────────────────────────┬───────────────────────────────────┘       │
│                                  │                                           │
│  ┌───────────────────────────────▼───────────────────────────────────┐       │
│  │  L1: COMMON (lsp-common/src/lib.rs)                              │       │
│  │                                                                   │       │
│  │  #[derive(Debug, Clone, Serialize, Deserialize)]                │       │
│  │  pub struct Position {                                           │       │
│  │      pub line: u32,                                              │       │
│  │      pub character: u32,                                         │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  #[derive(Debug, Clone, Serialize, Deserialize)]                │       │
│  │  pub struct Range {                                              │       │
│  │      pub start: Position,                                        │       │
│  │      pub end: Position,                                          │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  #[derive(Debug, Clone, Serialize, Deserialize)]                │       │
│  │  pub struct CompletionItem {                                     │       │
│  │      pub label: String,                                          │       │
│  │      pub kind: Option<CompletionItemKind>,                       │       │
│  │      pub detail: Option<String>,                                 │       │
│  │      pub documentation: Option<String>,                          │       │
│  │      pub insert_text: Option<String>,                            │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  #[derive(Debug, Clone, Serialize, Deserialize)]                │       │
│  │  pub struct Diagnostic {                                         │       │
│  │      pub range: Range,                                           │       │
│  │      pub severity: Option<DiagnosticSeverity>,                   │       │
│  │      pub message: String,                                        │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  // Shared LSP types, errors                                     │       │
│  └───────────────────────────────────────────────────────────────────┘       │
│                                                                              │
└──────────────────────────────────┬───────────────────────────────────────────┘
                                   │ JSON-RPC 2.0 over stdio
                                   ▼
                     ┌──────────────────────────────┐
                     │   Language Server Process    │
                     │  (rust-analyzer, pyright,    │
                     │   typescript-language-server,│
                     │   clangd, gopls, etc.)       │
                     └──────────────────────────────┘
```

## Layer-by-Layer Flow

### Frontend → Backend (Tauri IPC)

**Data In:** JavaScript/TypeScript objects
```typescript
invoke("get_completions", {
  path: "/workspace/src/main.rs",
  line: 10,
  column: 5
})
```

**Data Out:** JSON serialized via Serde
```typescript
[
  {
    label: "println!",
    kind: "Function",
    detail: "macro",
    insertText: "println!(\"$1\");",
  },
  // ... more items
]
```

### Backend → Core (Function Call)

**Location:** `gui/backend/src/commands/editor/lsp.rs` (TODO: Not yet wired)

**Expected Implementation:**
```rust
#[tauri::command]
pub async fn get_completions(
    path: String,
    line: u32,
    column: u32,
) -> Result<Vec<Completion>, String> {
    // Get global LSP service
    let service = LSP_SERVICE.lock().await;

    // Convert to Path and Position
    let path = Path::new(&path);
    let position = Position::new(line, column);

    // Call service
    let items = service.completions(path, position)
        .await
        .map_err(|e| e.to_string())?;

    // Transform CompletionItem -> Completion (frontend format)
    Ok(items.into_iter().map(|item| Completion {
        label: item.label,
        kind: format!("{:?}", item.kind),
        detail: item.detail,
        insert_text: item.insert_text,
    }).collect())
}
```

### L5 Facade → L4 Core (Factory Function)

**Location:** `crates/swe-lsp/swe-lsp/src/lib.rs`

```rust
pub fn create_service(workspace_root: PathBuf) -> LspServiceImpl {
    LspServiceImpl::new(workspace_root)
}

// Re-exports
pub use lsp_api::LspService;
pub use lsp_core::LspServiceImpl;
pub use lsp_common::{Position, Range, CompletionItem, Diagnostic};
```

### L3 API → L4 Core (Implementation)

**Location:** `crates/swe-lsp/lsp-core/src/manager.rs`

```rust
#[async_trait]
impl LspService for LspServiceImpl {
    async fn completions(
        &self,
        path: &Path,
        position: Position,
    ) -> Result<Vec<CompletionItem>, LspError> {
        // 1. Ensure provider is started for this file type
        let ext = match self.ensure_provider(path).await? {
            Some(e) => e,
            None => return Ok(Vec::new()),
        };

        // 2. Get mutable provider from registry
        let mut providers = self.providers.write().await;
        let provider = match providers.get_mut(&ext) {
            Some(p) => p,
            None => return Ok(Vec::new()),
        };

        // 3. Convert path to URI (file:// protocol)
        let uri = Self::file_to_uri(path);

        // 4. Call provider's completion method
        provider.completion(&uri, position).await
    }
}

async fn ensure_provider(&self, path: &Path) -> Result<Option<String>, LspError> {
    let ext = path.extension()?.to_str()?;

    // Check if already started
    if self.providers.read().await.contains_key(ext) {
        return Ok(Some(ext.to_string()));
    }

    // Get provider from registry
    let mut provider = self.registry.get_provider(path)?;

    // Start and initialize
    provider.start().await?;
    provider.initialize(&self.workspace_root).await?;

    // Store provider
    self.providers.write().await.insert(ext.to_string(), provider);

    Ok(Some(ext.to_string()))
}
```

**Key responsibilities:**
- Lazy-start language servers on first file access
- Route requests to correct provider based on file extension
- Manage provider lifecycle (start, initialize, shutdown)
- Convert file paths to URIs

### L2 SPI → L4 Implementation (JSON-RPC)

**Location:** `crates/swe-lsp/lsp-core/src/providers.rs` (GenericProvider)

```rust
#[async_trait]
impl LspProvider for GenericProvider {
    async fn completion(
        &mut self,
        uri: &str,
        position: Position,
    ) -> Result<Vec<CompletionItem>, LspError> {
        // Build JSON-RPC request
        let params = json!({
            "textDocument": {
                "uri": uri
            },
            "position": {
                "line": position.line,
                "character": position.character
            }
        });

        // Send request to language server
        let response = self.client
            .request("textDocument/completion", params)
            .await?;

        // Parse response
        let result = match response {
            Value::Object(obj) => {
                if let Some(Value::Array(items)) = obj.get("items") {
                    self.parse_completion_items(items)?
                } else {
                    Vec::new()
                }
            }
            Value::Array(items) => self.parse_completion_items(&items)?,
            _ => Vec::new(),
        };

        Ok(result)
    }
}
```

### JSON-RPC Client (stdio Communication)

**Location:** `crates/swe-lsp/lsp-core/src/client.rs`

```rust
impl JsonRpcClient {
    pub async fn request(
        &mut self,
        method: &str,
        params: Value,
    ) -> Result<Value, LspError> {
        let id = self.next_id();

        // Create JSON-RPC request
        let request = JsonRpcRequest {
            jsonrpc: "2.0",
            id,
            method: method.to_string(),
            params,
        };

        // Register response channel
        let (tx, mut rx) = mpsc::channel(1);
        self.pending_requests.insert(id, tx);

        // Serialize and send
        let content = serde_json::to_string(&request)?;
        let header = format!("Content-Length: {}\\r\\n\\r\\n", content.len());

        self.stdin.write_all(header.as_bytes()).await?;
        self.stdin.write_all(content.as_bytes()).await?;
        self.stdin.flush().await?;

        // Wait for response (30 second timeout)
        match tokio::time::timeout(Duration::from_secs(30), rx.recv()).await {
            Ok(Some(response)) => Ok(response),
            Ok(None) => Err(LspError::Protocol("Channel closed".into())),
            Err(_) => Err(LspError::Timeout),
        }
    }
}
```

**Response reading loop:**
```rust
async fn start_reading(&self, stdout: ChildStdout) {
    tokio::spawn(async move {
        let mut reader = BufReader::new(stdout);
        loop {
            // Read "Content-Length: 123\\r\\n"
            let mut header = String::new();
            reader.read_line(&mut header).await?;

            if header.starts_with("Content-Length:") {
                let len: usize = header
                    .trim_start_matches("Content-Length:")
                    .trim()
                    .parse()?;

                // Read empty line
                reader.read_line(&mut String::new()).await?;

                // Read JSON content
                let mut buffer = vec![0u8; len];
                reader.read_exact(&mut buffer).await?;

                let text = String::from_utf8(buffer)?;

                // Try parsing as response or notification
                if let Ok(response) = serde_json::from_str::<JsonRpcResponse>(&text) {
                    // Send to waiting request
                    if let Some(tx) = pending_requests.remove(&response.id) {
                        tx.send(response.result).await;
                    }
                } else if let Ok(notif) = serde_json::from_str::<JsonRpcNotification>(&text) {
                    // Call notification handler
                    if let Some(handler) = notification_handler.as_ref() {
                        handler(&notif.method, notif.params);
                    }
                }
            }
        }
    });
}
```

## completions Example

Complete request/response cycle:

```
1. USER ACTION
   └─> User types in Monaco editor, triggers autocomplete

2. FRONTEND (React)
   └─> CodeEditor.tsx calls useCompletions hook
       └─> Hook invokes: invoke("get_completions", {
             path: "/workspace/src/main.rs",
             line: 10,
             column: 5
           })

3. TAURI IPC LAYER
   └─> Serializes to JSON, sends over IPC channel

4. BACKEND (Tauri Command)
   └─> gui/backend/src/commands/editor/lsp.rs::get_completions()
       ├─> Receives: String (path), u32 (line, column)
       ├─> Gets: LSP_SERVICE (global singleton)
       ├─> Converts: String -> Path, u32 -> Position
       └─> Calls: service.completions(path, position)

5. CORE LAYER (SEA Pattern)
   └─> crates/swe-lsp/lsp-core/src/manager.rs
       ├─> LspServiceImpl::completions()
       ├─> Determines file extension: "rs"
       ├─> Gets provider from HashMap<String, Box<dyn LspProvider>>
       ├─> Converts path to URI: "file:///workspace/src/main.rs"
       └─> Calls: provider.completion(uri, position)

6. PROVIDER LAYER
   └─> crates/swe-lsp/lsp-core/src/providers.rs
       ├─> GenericProvider::completion()
       ├─> Builds JSON-RPC params
       └─> Calls: client.request("textDocument/completion", params)

7. JSON-RPC LAYER
   └─> crates/swe-lsp/lsp-core/src/client.rs
       ├─> Creates request with ID
       ├─> Serializes to JSON
       ├─> Writes to stdin: "Content-Length: 123\\r\\n\\r\\n{...}"
       └─> Waits for response on channel

8. LANGUAGE SERVER PROCESS
   └─> rust-analyzer (or other LSP server)
       ├─> Reads request from stdin
       ├─> Processes completion request
       ├─> Writes response to stdout: "Content-Length: 456\\r\\n\\r\\n{...}"

9. RETURN PATH
   └─> Reading loop in JsonRpcClient
       └─> Parses response, sends to waiting channel
           └─> GenericProvider parses completion items
               └─> Returns Vec<CompletionItem>
                   └─> LspServiceImpl returns to backend
                       └─> Backend transforms to frontend format
                           └─> Serde serializes to JSON
                               └─> Tauri IPC sends to frontend
                                   └─> Monaco displays completions

DATA FLOW:
   User keystroke → Position(line, col) → JSON-RPC → Language Server
   → LSP CompletionList → CompletionItem[] → JSON → React State → Monaco UI
```

## Data Transformations

### 1. Frontend Position → LSP Position

```typescript
// Monaco Editor position (1-indexed)
monaco.Position {
  lineNumber: 11,  // Line 11 in UI
  column: 6        // Column 6 in UI
}

// Convert to 0-indexed for LSP
const position = {
  line: 10,      // 0-indexed
  character: 5   // 0-indexed
};
```

### 2. Backend → LSP Types

```rust
// Backend receives
path: String = "/workspace/src/main.rs"
line: u32 = 10
column: u32 = 5

// Convert to LSP types
use std::path::Path;
use lsp_common::Position;

let path = Path::new(&path);
let position = Position::new(line, column);
```

### 3. Path → URI (Core Layer)

```rust
fn file_to_uri(path: &Path) -> String {
    format!("file://{}", path.display())
}

// Example:
// Input:  Path("/workspace/src/main.rs")
// Output: "file:///workspace/src/main.rs"
```

### 4. LSP Request Format (JSON-RPC)

```json
{
  "jsonrpc": "2.0",
  "id": 42,
  "method": "textDocument/completion",
  "params": {
    "textDocument": {
      "uri": "file:///workspace/src/main.rs"
    },
    "position": {
      "line": 10,
      "character": 5
    }
  }
}
```

### 5. LSP Response Format (JSON-RPC)

```json
{
  "jsonrpc": "2.0",
  "id": 42,
  "result": {
    "isIncomplete": false,
    "items": [
      {
        "label": "println!",
        "kind": 3,
        "detail": "macro_rules! println",
        "documentation": "Prints to stdout with newline",
        "insertText": "println!(\"${1}\")",
        "insertTextFormat": 2
      },
      {
        "label": "String",
        "kind": 7,
        "detail": "struct String",
        "insertText": "String"
      }
    ]
  }
}
```

### 6. LSP → Internal Types (Provider)

```rust
// Parse JSON response
let items: Vec<Value> = response["items"].as_array()?;

let completions: Vec<CompletionItem> = items
    .iter()
    .map(|item| CompletionItem {
        label: item["label"].as_str()?.to_string(),
        kind: parse_completion_kind(item["kind"].as_u64()?),
        detail: item["detail"].as_str().map(String::from),
        documentation: item["documentation"].as_str().map(String::from),
        insert_text: item["insertText"].as_str().map(String::from),
        sort_text: item["sortText"].as_str().map(String::from),
    })
    .collect();
```

### 7. Internal → Frontend Format (Backend)

```rust
// Internal type (serde-compatible)
CompletionItem {
    label: "println!",
    kind: Some(CompletionItemKind::Function),
    detail: Some("macro_rules! println"),
    documentation: Some("Prints to stdout"),
    insert_text: Some("println!(\"${1}\")"),
    sort_text: None,
}

// Frontend type (simplified)
Completion {
    label: "println!",
    kind: "Function",
    detail: Some("macro_rules! println"),
    insert_text: Some("println!(\"${1}\")"),
}
```

### 8. JSON → TypeScript (Frontend)

```typescript
interface Completion {
  label: string;
  kind: string;
  detail?: string;
  insertText?: string;
}

// Monaco uses this to show completions
monaco.languages.CompletionItem {
  label: "println!",
  kind: monaco.languages.CompletionItemKind.Function,
  detail: "macro_rules! println",
  insertText: "println!(\"${1}\")",
  insertTextRules: monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet,
}
```

## File References

### Frontend (GUI)
- **Components:** `gui/frontend/src/components/CodeEditor.tsx` (expected)
- **Hooks:** `gui/frontend/src/hooks/useCompletions.ts` (expected)
- **Monaco Integration:** Monaco Editor instance with LSP features

### Backend (Tauri)
- **Commands:** `gui/backend/src/commands/editor/lsp.rs`
- **Command Entry:** `gui/backend/src/commands/editor/mod.rs`

### Core (SEA Pattern)
- **L5 Facade:** `crates/swe-lsp/swe-lsp/src/lib.rs`
- **L4 Core Manager:** `crates/swe-lsp/lsp-core/src/manager.rs`
- **L4 Core Client:** `crates/swe-lsp/lsp-core/src/client.rs`
- **L4 Core Providers:** `crates/swe-lsp/lsp-core/src/providers.rs`
- **L4 Core Registry:** `crates/swe-lsp/lsp-core/src/registry.rs`
- **L3 API Trait:** `crates/swe-lsp/lsp-api/src/lib.rs`
- **L2 SPI Trait:** `crates/swe-lsp/lsp-spi/src/lib.rs`
- **L1 Common Types:** `crates/swe-lsp/lsp-common/src/lib.rs`

### External Dependencies
- **tokio:** Async runtime for I/O
- **serde_json:** JSON serialization for JSON-RPC
- **Language Servers:** rust-analyzer, pyright, typescript-language-server, clangd, gopls
