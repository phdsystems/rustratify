# LSP (Language Server Protocol) Implementation

## Overview

The SWE Studio now includes a complete LSP implementation that provides:
- **Auto-completion** - Intelligent code completion
- **Diagnostics** - Real-time error and warning detection
- **Go-to-definition** - Jump to symbol definitions
- **Hover information** - Documentation on hover
- **Multiple language servers** - Support for Rust, Python, TypeScript, C/C++, Go, and more

## Architecture

### Module Structure

```
src/lsp/
├── mod.rs          - Main module exports and language server info
├── types.rs        - LSP type definitions and conversions
├── client.rs       - LSP client for communicating with servers
└── manager.rs      - Manager for multiple LSP clients
```

### Key Components

#### 1. LSP Types (`types.rs`)
Defines all LSP data structures with conversions to/from the official LSP types:

- **Position** - Line and character position in a document
- **Range** - Start and end positions
- **Location** - File URI and range
- **Diagnostic** - Error/warning messages with severity
- **CompletionItem** - Auto-completion suggestions
- **Hover** - Documentation and type information
- **TextEdit** - Document modifications
- **DocumentSymbol** - Code structure symbols
- **SymbolKind** - Types of symbols (function, class, etc.)
- **DiagnosticSeverity** - Error, Warning, Info, Hint

#### 2. LSP Client (`client.rs`)
Handles communication with a single language server:

**Features:**
- JSON-RPC 2.0 protocol implementation
- Async request/response handling
- Notification support
- Diagnostic collection
- Server lifecycle management (start, initialize, shutdown)

**Key Methods:**
- `start()` - Launch the language server process
- `initialize()` - Initialize server with capabilities
- `did_open()` - Notify server of opened document
- `did_change()` - Notify server of document changes
- `completion()` - Request auto-completion
- `hover()` - Request hover information
- `goto_definition()` - Request definition locations
- `get_diagnostics()` - Get diagnostics for a document
- `shutdown()` - Gracefully shutdown server

**Technical Details:**
- Uses tokio for async I/O
- Implements proper LSP message framing (Content-Length headers)
- Handles both requests (with responses) and notifications
- Manages pending requests with timeouts
- Automatically processes diagnostic notifications

#### 3. LSP Manager (`manager.rs`)
Manages multiple language servers simultaneously:

**Features:**
- Automatic language detection by file extension
- Workspace root detection
- Server lifecycle management
- Lazy server initialization
- Centralized configuration

**Key Methods:**
- `configure()` - Configure a language server
- `configure_defaults()` - Set up default servers
- `get_client_for_file()` - Get or start appropriate client
- `did_open()` - Open document in appropriate server
- `did_change()` - Send document changes
- `completion()` - Get completions for a file
- `hover()` - Get hover info for a file
- `goto_definition()` - Go to definition
- `get_diagnostics()` - Get diagnostics
- `shutdown_all()` - Shutdown all servers

#### 4. Language Server Info (`mod.rs`)
Provides configuration for supported language servers:

**Supported Languages:**
1. **Rust** - rust-analyzer
2. **Python** - pyright
3. **TypeScript/JavaScript** - typescript-language-server
4. **C/C++** - clangd
5. **Go** - gopls

Each language server info includes:
- Server name
- Command to execute
- Command-line arguments
- File extensions
- Root detection patterns (Cargo.toml, package.json, etc.)

## Usage

### Basic Setup

```rust
use swe_studio::lsp::{LspManager, ServerConfig};
use std::path::PathBuf;

// Create manager with workspace root
let mut manager = LspManager::new(PathBuf::from("/path/to/project"));

// Configure default language servers
manager.configure_defaults();

// Or configure specific server
manager.configure("rust", ServerConfig {
    enabled: true,
    command: "rust-analyzer".to_string(),
    args: vec![],
});
```

### Opening a File

```rust
use std::path::Path;

let file_path = Path::new("src/main.rs");

// Open document (automatically starts appropriate server)
manager.did_open(
    file_path,
    "rust",
    1,  // version
    "fn main() {}\n"  // content
).await?;
```

### Getting Completions

```rust
use swe_studio::lsp::Position;

let position = Position::new(10, 20);
let completions = manager.completion(file_path, position).await?;

for item in completions {
    println!("{} - {:?}", item.label, item.kind);
    if let Some(detail) = &item.detail {
        println!("  {}", detail);
    }
}
```

### Getting Hover Information

```rust
let hover = manager.hover(file_path, position).await?;

if let Some(hover_info) = hover {
    println!("Hover: {}", hover_info.contents);
}
```

### Go to Definition

```rust
let locations = manager.goto_definition(file_path, position).await?;

for location in locations {
    println!("Defined at: {} {:?}", location.uri, location.range);
}
```

### Getting Diagnostics

```rust
let diagnostics = manager.get_diagnostics(file_path).await;

for diag in diagnostics {
    let severity = diag.severity.unwrap_or(DiagnosticSeverity::Information);
    println!("{}: {}", severity, diag.message);
    println!("  at line {}", diag.range.start.line);
}
```

### Document Changes

```rust
// Notify server of changes
manager.did_change(
    file_path,
    2,  // new version
    "fn main() {\n    println!(\"Hello\");\n}\n"
).await?;
```

### Cleanup

```rust
// Shutdown all servers when done
manager.shutdown_all().await?;
```

## Configuration

### Server Configuration Structure

```rust
pub struct ServerConfig {
    pub enabled: bool,
    pub command: String,
    pub args: Vec<String>,
}
```

### Example Configurations

**Rust Analyzer:**
```rust
ServerConfig {
    enabled: true,
    command: "rust-analyzer".to_string(),
    args: vec![],
}
```

**Pyright (Python):**
```rust
ServerConfig {
    enabled: true,
    command: "pyright-langserver".to_string(),
    args: vec!["--stdio".to_string()],
}
```

**TypeScript:**
```rust
ServerConfig {
    enabled: true,
    command: "typescript-language-server".to_string(),
    args: vec!["--stdio".to_string()],
}
```

**Clangd (C/C++):**
```rust
ServerConfig {
    enabled: true,
    command: "clangd".to_string(),
    args: vec![],
}
```

**gopls (Go):**
```rust
ServerConfig {
    enabled: true,
    command: "gopls".to_string(),
    args: vec![],
}
```

## Integration with Editor

### In App State

```rust
use swe_studio::lsp::LspManager;

pub struct App {
    // ... other fields
    lsp_manager: LspManager,
}

impl App {
    pub fn new(config_path: Option<PathBuf>) -> Result<Self> {
        let config = AppConfig::load(config_path)?;

        let mut lsp_manager = LspManager::new(
            std::env::current_dir()?
        );

        if config.lsp.enabled {
            lsp_manager.configure_defaults();
        }

        Ok(Self {
            // ... other fields
            lsp_manager,
        })
    }
}
```

### On File Open

```rust
impl App {
    pub fn open_file(&mut self, path: &Path) -> Result<()> {
        let content = std::fs::read_to_string(path)?;

        // Notify LSP
        let language_id = self.detect_language(path);
        tokio::spawn({
            let lsp = self.lsp_manager.clone();
            let path = path.to_path_buf();
            let content = content.clone();
            async move {
                let _ = lsp.did_open(&path, &language_id, 1, &content).await;
            }
        });

        // ... open file in editor
        Ok(())
    }
}
```

### On Text Change

```rust
impl App {
    pub fn on_text_change(&mut self, path: &Path, version: i32, text: &str) {
        tokio::spawn({
            let lsp = self.lsp_manager.clone();
            let path = path.to_path_buf();
            let text = text.to_string();
            async move {
                let _ = lsp.did_change(&path, version, &text).await;
            }
        });
    }
}
```

### Triggering Completion

```rust
impl App {
    pub async fn request_completion(&self) -> Result<Vec<CompletionItem>> {
        let file_path = self.editor.current_file()?;
        let position = self.editor.cursor_position();

        let completions = self.lsp_manager
            .completion(&file_path, position)
            .await?;

        Ok(completions)
    }
}
```

## Error Handling

The LSP implementation uses the `LspClientError` type for error handling:

```rust
#[derive(Error, Debug)]
pub enum LspClientError {
    #[error("Failed to start LSP server: {0}")]
    ServerStartError(String),

    #[error("Server not initialized")]
    NotInitialized,

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Protocol error: {0}")]
    ProtocolError(String),

    #[error("Request timeout")]
    Timeout,

    #[error("Request error: {0}")]
    RequestError(String),
}
```

### Graceful Degradation

The implementation is designed to degrade gracefully:
- If a server fails to start, operations return empty results
- Server startup errors are logged but don't crash the IDE
- Timeouts are handled with configurable duration
- Failed requests return empty results rather than errors

## Performance Considerations

### Async Communication
- All LSP communication is async and non-blocking
- Uses tokio for efficient I/O
- Requests have configurable timeouts (default: 10 seconds)

### Lazy Initialization
- Servers are started only when needed
- First file open for a language triggers server start
- Subsequent files reuse the existing server

### Message Framing
- Proper LSP message framing with Content-Length headers
- Efficient buffered reading and writing
- Handles large responses gracefully

### Resource Management
- Servers are automatically shutdown on manager drop
- Graceful shutdown sequence (shutdown → exit → kill)
- Process cleanup on errors

## Testing

### Unit Tests

Run unit tests:
```bash
cargo test --lib lsp
```

Tests cover:
- Type conversions
- Position and range operations
- Language server info
- Manager configuration

### Integration Testing

Test with actual language server:
```bash
# Ensure rust-analyzer is installed
rustup component add rust-analyzer

# Test LSP features
cargo test --test lsp_integration
```

### Manual Testing

Test LSP features manually:
```rust
#[tokio::test]
async fn test_rust_analyzer() {
    let mut manager = LspManager::new(PathBuf::from("."));
    manager.configure_defaults();

    let file = Path::new("src/main.rs");
    let content = "fn main() {}\n";

    // Open file
    manager.did_open(file, "rust", 1, content).await.unwrap();

    // Get completions
    let comps = manager.completion(file, Position::new(0, 8)).await.unwrap();
    assert!(!comps.is_empty());

    // Cleanup
    manager.shutdown_all().await.unwrap();
}
```

## Troubleshooting

### Server Not Starting

**Problem:** Language server fails to start

**Solutions:**
1. Verify server is installed and in PATH
2. Check server command and args are correct
3. Enable debug logging: `RUST_LOG=swe_studio=debug`
4. Try running server command manually

### No Completions

**Problem:** Completion requests return empty results

**Possible Causes:**
1. Server not initialized yet
2. Document not opened with LSP
3. Server doesn't support completion
4. Position is invalid

**Solutions:**
1. Ensure `did_open()` was called
2. Wait for server initialization
3. Check server capabilities
4. Verify position is within document bounds

### Slow Response Times

**Problem:** LSP requests are slow

**Solutions:**
1. Check server performance
2. Increase timeout if needed
3. Monitor server resource usage
4. Consider using lighter-weight server

### Diagnostic Issues

**Problem:** Diagnostics not appearing

**Solutions:**
1. Verify server supports diagnostics
2. Check document was opened
3. Look for `textDocument/publishDiagnostics` notifications
4. Enable debug logging

## Future Enhancements

### Planned Features

1. **Signature Help** - Function parameter hints
2. **Document Symbols** - Outline view
3. **Find References** - Find all symbol usages
4. **Rename** - Symbol renaming
5. **Code Actions** - Quick fixes and refactorings
6. **Formatting** - Document formatting
7. **Document Highlights** - Symbol occurrence highlighting
8. **Workspace Symbols** - Project-wide symbol search

### Performance Improvements

1. **Incremental Updates** - Send only changed ranges
2. **Response Caching** - Cache completion and hover results
3. **Parallel Requests** - Multiple simultaneous requests
4. **Server Pooling** - Reuse servers across projects

### Advanced Features

1. **Custom Servers** - User-defined language servers
2. **Server Debugging** - LSP message logging
3. **Server Health Checks** - Monitor server status
4. **Automatic Restart** - Recover from server crashes
5. **Multi-root Workspaces** - Support multiple workspace folders

## Dependencies

The LSP implementation requires:

```toml
[dependencies]
tower-lsp = "0.20"
lsp-types = "0.95"
tokio = { version = "1.41", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
anyhow = "1.0"
thiserror = "2.0"
tracing = "0.1"
```

## External Resources

- **LSP Specification**: https://microsoft.github.io/language-server-protocol/
- **Tower-LSP**: https://github.com/ebkalderon/tower-lsp
- **rust-analyzer**: https://rust-analyzer.github.io/
- **Pyright**: https://github.com/microsoft/pyright
- **TypeScript Language Server**: https://github.com/typescript-language-server/typescript-language-server
- **clangd**: https://clangd.llvm.org/
- **gopls**: https://pkg.go.dev/golang.org/x/tools/gopls

## Contributing

To add support for a new language server:

1. Add server info to `LanguageServerInfo`:
```rust
pub fn my_language_server() -> Self {
    Self {
        name: "my-server".to_string(),
        command: "my-language-server".to_string(),
        args: vec!["--stdio".to_string()],
        file_extensions: vec!["mylang".to_string()],
        root_patterns: vec!["mylang.toml".to_string()],
    }
}
```

2. Add to `for_extension()` method:
```rust
"mylang" => Some(Self::my_language_server()),
```

3. Add default configuration in `LspManager::configure_defaults()`:
```rust
self.configure("mylang", ServerConfig {
    enabled: true,
    command: "my-language-server".to_string(),
    args: vec!["--stdio".to_string()],
});
```

4. Test with real server
5. Document in this file
6. Submit pull request

## License

MIT License - Part of the SWE Studio project

---

**Status**: ✅ Complete LSP Implementation
**Version**: 0.1.0
**Last Updated**: 2025-11-21
