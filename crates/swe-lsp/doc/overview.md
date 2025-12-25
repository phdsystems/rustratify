# LSP Module Overview

> **TLDR:** Provides code intelligence (autocomplete, go-to-definition, diagnostics) by communicating with language servers via JSON-RPC over stdio. Supports Rust, Python, TypeScript, C/C++, and Go.

## Table of Contents
- [What](#what)
- [How](#how)
- [Why](#why)
- [File Structure](#file-structure)

## What

The LSP module provides code intelligence features by communicating with language servers using the Language Server Protocol.

**Features:**
- **Autocomplete** - Suggest code as you type
- **Go to Definition** - Jump to symbol definition
- **Find References** - Find all usages of a symbol
- **Hover** - Show documentation/type info
- **Diagnostics** - Real-time errors without compiling
- **Formatting** - Auto-format code

## How

### Architecture

```
┌─────────────────────────────────────────────────────────┐
│                      SWE Studio                          │
│                          │                               │
│                    ┌─────▼─────┐                        │
│                    │ LspService │  ◄── lsp-api          │
│                    └─────┬─────┘                        │
│                          │                               │
│              ┌───────────┼───────────┐                  │
│              ▼           ▼           ▼                  │
│        ┌─────────┐ ┌─────────┐ ┌─────────┐             │
│        │Provider │ │Provider │ │Provider │ ◄── lsp-spi │
│        │  (Rust) │ │(Python) │ │  (TS)   │             │
│        └────┬────┘ └────┬────┘ └────┬────┘             │
└─────────────┼───────────┼───────────┼───────────────────┘
              │           │           │
        ┌─────▼────┐ ┌────▼─────┐ ┌───▼──────────────┐
        │rust-     │ │pyright   │ │typescript-       │
        │analyzer  │ │langserver│ │language-server   │
        └──────────┘ └──────────┘ └──────────────────┘
           (local processes via stdio)
```

### Communication

1. Language servers run as local subprocesses
2. Communication via stdin/stdout using JSON-RPC
3. No network, no cloud - all local

### Layer Responsibilities

| Layer | Purpose |
|-------|---------|
| `lsp-common` | Shared types (Position, Range, Diagnostic, etc.) |
| `lsp-spi` | `LspProvider` trait - implement to add new servers |
| `lsp-api` | `LspService` trait - consumer interface |
| `lsp-core` | JSON-RPC client, built-in providers, registry |
| `lsp` | Facade - re-exports and convenience functions |

### Adding a New Language Server

1. Create a `ServerConfig`:
```rust
let config = ServerConfig::new("my-server", "my-server-cmd")
    .with_args(vec!["--stdio".to_string()])
    .with_extensions(vec!["myext"])
    .with_root_patterns(vec!["project.json"]);
```

2. Register with the service:
```rust
let mut registry = ProviderRegistry::new();
registry.register_config(config);
let service = LspServiceImpl::with_registry(workspace, registry);
```

Or implement `LspProvider` directly for custom behavior.

## Why

### Why LSP?

Before LSP, every editor implemented language support separately:
- VS Code had its own Rust support
- Vim had its own Rust support
- Emacs had its own Rust support

Now, one language server (rust-analyzer) works with all editors.

### Why SEA Architecture?

1. **Extensibility** - Add new language servers via `LspProvider` trait
2. **Testability** - Mock providers for unit tests
3. **Separation** - Types (common), contracts (spi/api), implementation (core) are separate
4. **Reusability** - Use `lsp-common` types without pulling in the full client

### Why Local Servers?

- **Privacy** - Code never leaves your machine
- **Speed** - No network latency
- **Offline** - Works without internet
- **Security** - No external dependencies

## File Structure

```
crates/swe-lsp/
├── lsp-common/
│   └── src/lib.rs        # Types, errors
├── lsp-spi/
│   └── src/lib.rs        # LspProvider trait
├── lsp-api/
│   └── src/lib.rs        # LspService trait
├── lsp-core/
│   └── src/
│       ├── lib.rs
│       ├── client.rs     # JSON-RPC client
│       ├── providers.rs  # GenericProvider, built-in configs
│       ├── registry.rs   # Provider registry
│       └── manager.rs    # LspServiceImpl
├── lsp/
│   └── src/lib.rs        # Facade
├── doc/
│   └── overview.md       # This file
└── README.md
```
