# swe-lsp

> **TLDR:** LSP client providing autocomplete, diagnostics, go-to-definition, and hover for Rust, Python, TypeScript, C/C++, and Go.

## Table of Contents
- [Overview](#overview)
- [Architecture](#architecture)
- [Supported Languages](#supported-languages)
- [Usage](#usage)
- [Documentation](#documentation)

## Overview

Provides IDE-like code intelligence through language servers:
- Autocomplete
- Go to definition
- Find references
- Hover information
- Diagnostics
- Code formatting

## Architecture

SEA-compliant module with 5 layers:

```
swe-lsp/
├── lsp-common/   # Types: Position, Diagnostic, CompletionItem
├── lsp-spi/      # LspProvider trait for server implementations
├── lsp-api/      # LspService trait (public interface)
├── lsp-core/     # JSON-RPC client, GenericProvider, registry
└── lsp/          # Facade (re-exports)
```

## Supported Languages

| Language | Server | Extensions |
|----------|--------|------------|
| Rust | rust-analyzer | `.rs` |
| Python | pyright | `.py`, `.pyi` |
| TypeScript | typescript-language-server | `.ts`, `.tsx`, `.js`, `.jsx` |
| C/C++ | clangd | `.c`, `.cpp`, `.h`, `.hpp` |
| Go | gopls | `.go` |

## Usage

```rust
use lsp::{LspService, LspServiceImpl, Position};

let service = LspServiceImpl::new("/workspace".into());

// Open document
service.open_document(path, "rust", &text).await?;

// Get completions
let items = service.completions(path, Position::new(10, 5)).await?;

// Cleanup
service.shutdown().await?;
```

## Documentation

- [Overview](doc/overview.md) - What, How, Why
