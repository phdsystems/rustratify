# LSP Module Architecture

> **TLDR:** SEA-compliant 5-layer architecture providing LSP client functionality. JSON-RPC over stdio communicates with language servers (rust-analyzer, pyright, etc.). Generic provider pattern enables easy language server integration.

## Table of Contents
- [Overview](#overview)
- [SEA 5-Layer Structure](#sea-5-layer-structure)
- [Layer Responsibilities](#layer-responsibilities)
- [Data Flow](#data-flow)
- [Key Components](#key-components)
- [Provider Architecture](#provider-architecture)
- [Communication Protocol](#communication-protocol)
- [Language Server Lifecycle](#language-server-lifecycle)
- [Error Handling](#error-handling)

## Overview

The LSP module implements a Language Server Protocol client following the SEA (Structured Extension Architecture) 5-layer pattern. It provides code intelligence features (autocomplete, diagnostics, go-to-definition, hover) by communicating with language servers via JSON-RPC over stdio.

**Key Design Principles:**
- **Extensibility** - Add new language servers via configuration or trait implementation
- **Testability** - Mock providers enable unit testing without real servers
- **Separation of Concerns** - Types, contracts, and implementation are cleanly separated
- **Local-First** - All processing happens locally; no cloud dependencies

## SEA 5-Layer Structure

```
swe-lsp/
├── lsp-common/      # Layer 1: Common Types
│   └── src/lib.rs   # Position, Range, Diagnostic, CompletionItem, etc.
│
├── lsp-spi/         # Layer 2: Service Provider Interface
│   └── src/lib.rs   # LspProvider trait, LspProviderFactory trait
│
├── lsp-api/         # Layer 3: Public API
│   └── src/lib.rs   # LspService trait, LspRegistry trait
│
├── lsp-core/        # Layer 4: Implementation
│   └── src/
│       ├── lib.rs
│       ├── client.rs      # JsonRpcClient - JSON-RPC protocol
│       ├── providers.rs   # GenericProvider - server abstraction
│       ├── registry.rs    # ProviderRegistry - server management
│       └── manager.rs     # LspServiceImpl - service facade
│
└── lsp/             # Layer 5: Facade
    └── src/lib.rs   # Re-exports for consumers
```

## Layer Responsibilities

| Layer | Crate | Purpose | Key Types |
|-------|-------|---------|-----------|
| **1. Common** | `lsp-common` | Shared data types and errors | `Position`, `Range`, `Diagnostic`, `CompletionItem`, `Hover`, `Location`, `TextEdit`, `ServerConfig`, `LspError` |
| **2. SPI** | `lsp-spi` | Provider contract for language servers | `LspProvider` trait, `LspProviderFactory` trait |
| **3. API** | `lsp-api` | Consumer interface | `LspService` trait, `LspRegistry` trait |
| **4. Core** | `lsp-core` | Implementation of all layers | `JsonRpcClient`, `GenericProvider`, `ProviderRegistry`, `LspServiceImpl` |
| **5. Facade** | `lsp` | Convenience re-exports | All public types and traits |

**Dependency Flow:**
```
lsp (facade)
    └── lsp-core
        ├── lsp-api
        ├── lsp-spi
        └── lsp-common

lsp-api → lsp-spi → lsp-common
```

## Data Flow

### Request Flow

```
User Code
    ↓
LspService::completions(path, position)
    ↓
LspServiceImpl::ensure_provider(path)
    ├── Check if provider exists for file extension
    ├── If not: create provider via ProviderRegistry
    ├── Start language server subprocess
    ├── Initialize with workspace root
    └── Store in active providers map
    ↓
GenericProvider::completion(uri, position)
    ↓
JsonRpcClient::request("textDocument/completion", params)
    ├── Serialize to JSON-RPC format
    ├── Write to server's stdin with Content-Length header
    ├── Register pending request with ID
    └── Wait for response with timeout
    ↓
[Language Server processes request]
    ↓
JsonRpcClient reads from server's stdout
    ├── Parse Content-Length header
    ├── Read exact bytes
    ├── Parse JSON-RPC response
    └── Send to pending request channel
    ↓
GenericProvider converts response
    ├── Parse lsp_types::CompletionItem[]
    └── Convert to lsp_common::CompletionItem[]
    ↓
LspServiceImpl returns Vec<CompletionItem>
    ↓
User Code receives results
```

### Notification Flow (Server → Client)

```
Language Server
    ↓
Sends notification (e.g., "textDocument/publishDiagnostics")
    ↓
JsonRpcClient background task receives message
    ↓
Parses as JsonRpcNotification
    ↓
Calls registered notification handler
    ↓
GenericProvider processes notification
    ├── Converts lsp_types::Diagnostic to lsp_common::Diagnostic
    └── Stores in diagnostics HashMap
    ↓
Available via LspService::diagnostics(path)
```

## Key Components

### 1. JsonRpcClient

**Purpose:** Low-level JSON-RPC protocol handler for stdio communication.

**Responsibilities:**
- Spawn and manage language server subprocesses
- Serialize/deserialize JSON-RPC messages
- Handle request/response matching via ID
- Process server-to-client notifications
- Implement message framing (Content-Length headers)

**Key Methods:**
```rust
pub async fn start(&mut self, command: &str, args: &[String]) -> Result<(), LspError>
pub async fn request(&mut self, method: &str, params: Value) -> Result<Value, LspError>
pub async fn notify(&mut self, method: &str, params: Value) -> Result<(), LspError>
pub async fn shutdown(&mut self) -> Result<(), LspError>
```

**Message Format:**
```
Content-Length: 123\r\n
\r\n
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{...}}
```

### 2. GenericProvider

**Purpose:** Implements `LspProvider` trait using JSON-RPC client.

**Responsibilities:**
- Manage language server lifecycle (start, initialize, shutdown)
- Translate between lsp_common and lsp_types formats
- Handle document notifications (open, change, close)
- Process LSP requests (completion, hover, goto definition, etc.)
- Store diagnostics from server notifications

**Key Features:**
- Configurable via `ServerConfig` (command, args, extensions)
- Async trait implementation for all LSP operations
- Diagnostic collection via notification handler
- Document version tracking

### 3. ProviderRegistry

**Purpose:** Manages provider factories and creation.

**Responsibilities:**
- Register language server configurations
- Match file extensions to providers
- Create provider instances on demand
- Track available providers

**Built-in Servers:**
```rust
BUILTIN_SERVERS = [
    ("rust-analyzer", "rust-analyzer", [], ["rs"], ["Cargo.toml"]),
    ("pyright", "pyright-langserver", ["--stdio"], ["py", "pyi"], ["pyproject.toml"]),
    ("typescript-language-server", "typescript-language-server", ["--stdio"],
        ["ts", "tsx", "js", "jsx"], ["package.json"]),
    ("clangd", "clangd", [], ["c", "cpp", "h", "hpp"], ["compile_commands.json"]),
    ("gopls", "gopls", [], ["go"], ["go.mod"]),
]
```

### 4. LspServiceImpl

**Purpose:** High-level service facade implementing `LspService` trait.

**Responsibilities:**
- Coordinate provider lifecycle
- Manage workspace roots
- Route requests to appropriate providers
- Cache active providers by file extension
- Handle documents without available providers gracefully

**Provider Management:**
```rust
providers: Arc<RwLock<HashMap<String, Box<dyn LspProvider>>>>
```

**Lazy Provider Initialization:**
- Providers are created on first file access
- One provider instance per file extension
- Shared across all files of the same type

## Provider Architecture

### LspProvider Trait

```rust
#[async_trait]
pub trait LspProvider: Send + Sync {
    // Metadata
    fn name(&self) -> &str;
    fn extensions(&self) -> &[String];
    fn supports_file(&self, path: &Path) -> bool;

    // Lifecycle
    async fn start(&mut self) -> Result<(), LspError>;
    async fn initialize(&mut self, workspace_root: &Path) -> Result<ServerCapabilities, LspError>;
    async fn shutdown(&mut self) -> Result<(), LspError>;
    fn is_running(&self) -> bool;

    // Document sync
    async fn did_open(&mut self, uri: &str, language_id: &str, version: i32, text: &str) -> Result<(), LspError>;
    async fn did_change(&mut self, uri: &str, version: i32, text: &str) -> Result<(), LspError>;
    async fn did_close(&mut self, uri: &str) -> Result<(), LspError>;

    // Language features
    async fn completion(&mut self, uri: &str, position: Position) -> Result<Vec<CompletionItem>, LspError>;
    async fn hover(&mut self, uri: &str, position: Position) -> Result<Option<Hover>, LspError>;
    async fn goto_definition(&mut self, uri: &str, position: Position) -> Result<Vec<Location>, LspError>;
    async fn find_references(&mut self, uri: &str, position: Position) -> Result<Vec<Location>, LspError>;
    async fn document_symbols(&mut self, uri: &str) -> Result<Vec<DocumentSymbol>, LspError>;
    async fn format(&mut self, uri: &str) -> Result<Vec<TextEdit>, LspError>;
    async fn get_diagnostics(&self, uri: &str) -> Vec<Diagnostic>;
}
```

### Adding a New Language Server

**Option 1: Using ServerConfig (recommended)**
```rust
let config = ServerConfig::new("ruby-lsp", "ruby-lsp")
    .with_extensions(vec!["rb"])
    .with_root_patterns(vec!["Gemfile"]);

let mut registry = ProviderRegistry::new();
registry.register_config(config);

let service = LspServiceImpl::with_registry(workspace_root, registry);
```

**Option 2: Custom LspProvider Implementation**
```rust
struct RubyProvider {
    client: JsonRpcClient,
}

#[async_trait]
impl LspProvider for RubyProvider {
    fn name(&self) -> &str { "ruby-lsp" }
    fn extensions(&self) -> &[String] { &["rb".to_string()] }
    // ... implement remaining methods
}
```

## Communication Protocol

### Message Types

**1. Request (Client → Server)**
```json
{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "textDocument/completion",
    "params": {
        "textDocument": {"uri": "file:///path/to/file.rs"},
        "position": {"line": 10, "character": 5}
    }
}
```

**2. Response (Server → Client)**
```json
{
    "jsonrpc": "2.0",
    "id": 1,
    "result": {
        "items": [
            {"label": "println!", "kind": 15},
            {"label": "print!", "kind": 15}
        ]
    }
}
```

**3. Notification (Bidirectional)**
```json
{
    "jsonrpc": "2.0",
    "method": "textDocument/publishDiagnostics",
    "params": {
        "uri": "file:///path/to/file.rs",
        "diagnostics": [
            {
                "range": {"start": {"line": 5, "character": 0}, "end": {"line": 5, "character": 10}},
                "severity": 1,
                "message": "unused variable"
            }
        ]
    }
}
```

### LSP Methods Used

| Category | Methods |
|----------|---------|
| **Lifecycle** | `initialize`, `initialized`, `shutdown`, `exit` |
| **Document Sync** | `textDocument/didOpen`, `textDocument/didChange`, `textDocument/didClose` |
| **Language Features** | `textDocument/completion`, `textDocument/hover`, `textDocument/definition`, `textDocument/references`, `textDocument/documentSymbol`, `textDocument/formatting` |
| **Diagnostics** | `textDocument/publishDiagnostics` (notification from server) |

## Language Server Lifecycle

```
┌─────────────────┐
│  Not Started    │
└────────┬────────┘
         │ start()
         ↓
┌─────────────────┐
│    Spawned      │ (subprocess running, not initialized)
└────────┬────────┘
         │ initialize(workspace_root)
         ↓
┌─────────────────┐
│  Initialized    │ (ready to handle requests)
└────────┬────────┘
         │
         │ [Document operations: open, change, close]
         │ [Language features: completion, hover, etc.]
         │
         ↓
┌─────────────────┐
│    Running      │ (actively processing requests)
└────────┬────────┘
         │ shutdown() + exit notification
         ↓
┌─────────────────┐
│   Terminated    │
└─────────────────┘
```

**Lifecycle Methods:**

1. **start()** - Spawn server subprocess with stdin/stdout pipes
2. **initialize()** - Send `initialize` request with client capabilities and workspace root
3. **initialized** - Send `initialized` notification after receiving `InitializeResult`
4. **[normal operations]** - Handle document sync and language features
5. **shutdown()** - Send `shutdown` request
6. **exit** - Send `exit` notification
7. **kill()** - Terminate process (in Drop implementation as fallback)

## Error Handling

### Error Types

```rust
pub enum LspError {
    ServerNotStarted(String),      // Failed to spawn server process
    NotInitialized,                // Request sent before initialization
    Io(String),                    // I/O error reading/writing
    Json(String),                  // JSON serialization/deserialization
    Protocol(String),              // LSP protocol violation
    Timeout,                       // Request timeout (30s default)
    ServerNotFound(String),        // No provider for language
}
```

### Error Handling Strategy

| Error | Context | Strategy |
|-------|---------|----------|
| `ServerNotStarted` | Provider initialization | Log warning, return empty results |
| `NotInitialized` | Request before init | Should not occur (provider lifecycle ensures init) |
| `Timeout` | Long-running request | Return error to caller |
| `ServerNotFound` | Unsupported file type | Return empty results gracefully |
| `Protocol` | Invalid server response | Log error, return empty results |
| `Json` | Serialization error | Log error, return error to caller |
| `Io` | Process communication | Log error, mark provider as failed |

### Graceful Degradation

The service is designed to degrade gracefully:

1. **No provider available** → Return empty results (no crash)
2. **Server fails to start** → Log warning, return empty results
3. **Server crashes** → Next request detects failure, attempts restart
4. **Network issues** → Not applicable (all local stdio)
5. **Invalid responses** → Return empty results with logged error

### Concurrency Safety

- `JsonRpcClient`: Internal state protected by `Arc<Mutex<...>>`
- `LspServiceImpl`: Providers map protected by `Arc<RwLock<HashMap<...>>>`
- Read-heavy workload optimized with `RwLock` (multiple concurrent reads)
- Write operations (provider initialization) are rare and serialized

---

## References

- [LSP Specification](https://microsoft.github.io/language-server-protocol/)
- [Overview](../overview.md) - What, How, Why
- [Testing](../5-testing/testing.md) - Test organization and coverage
