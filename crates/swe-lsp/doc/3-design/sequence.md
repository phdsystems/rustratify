# LSP Call Sequences

> **TLDR:** Documents the actual call sequences through the swe-lsp layers - from Tauri backend commands to LSP providers. Shows how language server operations flow through the SEA architecture: Backend → lsp-api::LspService → lsp-core::LspServiceImpl → lsp-spi::LspProvider → Language Server process.

## Table of Contents
- [Overview](#overview)
- [Current State](#current-state)
- [Planned Sequences](#planned-sequences)
  - [get_completions Sequence](#get_completions-sequence)
  - [goto_definition Sequence](#goto_definition-sequence)
  - [get_diagnostics Sequence](#get_diagnostics-sequence)
  - [get_hover Sequence](#get_hover-sequence)
- [Document Lifecycle](#document-lifecycle)
  - [open_document Sequence](#open_document-sequence)
  - [update_document Sequence](#update_document-sequence)
  - [close_document Sequence](#close_document-sequence)
- [Architecture Layers](#architecture-layers)

## Overview

The swe-lsp module follows the SEA (Separation of Extension from API) pattern with these layers:

- **L1 (Common)**: lsp-common - Types (Position, Diagnostic, CompletionItem, etc.)
- **L2 (SPI)**: lsp-spi - LspProvider trait for language server implementors
- **L3 (API)**: lsp-api - LspService trait for consumers
- **L4 (Core)**: lsp-core - LspServiceImpl, GenericProvider, JsonRpcClient
- **L5 (Facade)**: swe-lsp - Public re-exports and convenience functions

The backend commands in `gui/backend/src/commands/editor/` currently return stub data. Full implementation will use LspServiceImpl which manages multiple language server providers.

## Current State

**Status:** Backend commands are stubs (TODO: Wire to actual LspManager)

The commands in `/home/adentic/swe-studio/gui/backend/src/commands/editor/lsp.rs` currently:
- Define response types (Diagnostic, Completion, Location, HoverInfo)
- Return empty/None responses
- Are marked with `// TODO: Wire to actual LspManager when ready`

The core implementation exists but is not yet connected to the backend.

## Planned Sequences

### get_completions Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-lsp/
                            commands/editor/lsp.rs          lsp-core/src/manager.rs

                            get_completions(path, line, col)
                                │
                                │ LspServiceImpl::new(workspace)
                                │   (or use global instance)
                                │
                                │ service.completions(path, pos)
                                ├──────────────────────────> impl LspService::completions()
                                │                              │
                                │                              │ ensure_provider(path)
                                │                              │   │
                                │                              │   │ Check file extension
                                │                              │   │ registry.get_provider(path)
                                │                              │   │   Returns GenericProvider
                                │                              │   │
                                │                              │   │ provider.start()
                                │                              │   │   Spawns language server process
                                │                              │   │
                                │                              │   │ provider.initialize(workspace)
                                │                              │   │   Sends LSP initialize request
                                │                              │   │
                                │                              │   │ Store in providers HashMap
                                │                              │   └─> ext (e.g., "rs")
                                │                              │
                                │                              │ Get provider by extension
                                │                              │ provider.completion(uri, pos)
                                │                              │   │
                                │                              │   │ lsp-spi/
                                │                              │   │ lsp_provider.rs
                                │                              │   │
                                │                              │   │ GenericProvider::completion()
                                │                              │   │   │
                                │                              │   │   │ client.text_document_completion()
                                │                              │   │   │   JSON-RPC over stdio
                                │                              │   │   │   to language server
                                │                              │   │   │   (rust-analyzer, tsserver, etc.)
                                │                              │   │   │
                                │                              │   │   └─> Vec<CompletionItem>
                                │                              │   │
                                │<─────────────────────────── Vec<CompletionItem> {
                                │                               label, kind, detail, insert_text
                                │                             }
                                │
                                │ Map to backend types
                                │
                                │ Return
                                ├──────────────────────────> Vec<Completion>
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/editor/lsp.rs:42-50` - `get_completions()` command (stub)
- `/home/adentic/swe-studio/crates/swe-lsp/lsp-core/src/manager.rs:177-195` - `LspServiceImpl::completions()`
- `/home/adentic/swe-studio/crates/swe-lsp/lsp-core/src/manager.rs:61-102` - `ensure_provider()` auto-starts servers
- `/home/adentic/swe-studio/crates/swe-lsp/lsp-spi/src/lib.rs` - LspProvider trait

**Flow:**
1. Backend receives path and position
2. Service checks if provider exists for file extension
3. If not, auto-starts appropriate language server
4. Sends LSP initialize request
5. Sends textDocument/completion request via JSON-RPC
6. Language server processes and returns completions
7. GenericProvider returns Vec<CompletionItem>
8. Service returns to backend
9. Backend maps to command-specific types

### goto_definition Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-lsp/
                            commands/editor/lsp.rs          lsp-core/src/manager.rs

                            goto_definition(path, line, col)
                                │
                                │ service.goto_definition(path, pos)
                                ├──────────────────────────> impl LspService::goto_definition()
                                │                              │
                                │                              │ ensure_provider(path)
                                │                              │ Get provider by extension
                                │                              │
                                │                              │ provider.goto_definition(uri, pos)
                                │                              │   │
                                │                              │   │ client.text_document_definition()
                                │                              │   │   JSON-RPC to language server
                                │                              │   │
                                │                              │   └─> Vec<Location>
                                │                              │
                                │<─────────────────────────── Vec<Location> {
                                │                               uri, range
                                │                             }
                                │
                                │ Map to backend types
                                │ Take first location
                                │
                                │ Return
                                ├──────────────────────────> Option<Location>
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/editor/lsp.rs:53-60` - `goto_definition()` command (stub)
- `/home/adentic/swe-studio/crates/swe-lsp/lsp-core/src/manager.rs:213-231` - `LspServiceImpl::goto_definition()`

### get_diagnostics Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-lsp/
                            commands/editor/lsp.rs          lsp-core/src/manager.rs

                            get_diagnostics(path)
                                │
                                │ service.diagnostics(path)
                                ├──────────────────────────> impl LspService::diagnostics()
                                │                              │
                                │                              │ Get file extension
                                │                              │ Get provider (if started)
                                │                              │
                                │                              │ provider.get_diagnostics(uri)
                                │                              │   │
                                │                              │   │ Returns cached diagnostics
                                │                              │   │ (updated via textDocument/publishDiagnostics)
                                │                              │   │
                                │                              │   └─> Vec<Diagnostic>
                                │                              │
                                │<─────────────────────────── Vec<Diagnostic> {
                                │                               range, severity, message
                                │                             }
                                │
                                │ Map to backend types
                                │
                                │ Return
                                ├──────────────────────────> Vec<Diagnostic>
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/editor/lsp.rs:37-40` - `get_diagnostics()` command (stub)
- `/home/adentic/swe-studio/crates/swe-lsp/lsp-core/src/manager.rs:285-299` - `LspServiceImpl::diagnostics()`

**Note:** Diagnostics are pushed from server via `textDocument/publishDiagnostics` notification and cached by provider.

### get_hover Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-lsp/
                            commands/editor/lsp.rs          lsp-core/src/manager.rs

                            get_hover(path, line, col)
                                │
                                │ service.hover(path, pos)
                                ├──────────────────────────> impl LspService::hover()
                                │                              │
                                │                              │ ensure_provider(path)
                                │                              │ Get provider by extension
                                │                              │
                                │                              │ provider.hover(uri, pos)
                                │                              │   │
                                │                              │   │ client.text_document_hover()
                                │                              │   │   JSON-RPC to language server
                                │                              │   │
                                │                              │   └─> Option<Hover>
                                │                              │
                                │<─────────────────────────── Option<Hover> {
                                │                               contents, range
                                │                             }
                                │
                                │ Map to backend types
                                │
                                │ Return
                                ├──────────────────────────> Option<HoverInfo>
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/editor/lsp.rs:63-70` - `get_hover()` command (stub)
- `/home/adentic/swe-studio/crates/swe-lsp/lsp-core/src/manager.rs:197-211` - `LspServiceImpl::hover()`

## Document Lifecycle

### open_document Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            (When file is opened in editor)
                                │
                                │ service.open_document(path, lang, text)
                                ├──────────────────────────> impl LspService::open_document()
                                │                              │
                                │                              │ ensure_provider(path)
                                │                              │   Auto-starts server if needed
                                │                              │
                                │                              │ file_to_uri(path)
                                │                              │   "file:///path/to/file.rs"
                                │                              │
                                │                              │ Store language mapping
                                │                              │   document_languages.insert(uri, lang)
                                │                              │
                                │                              │ provider.did_open(uri, lang, version, text)
                                │                              │   │
                                │                              │   │ client.text_document_did_open()
                                │                              │   │   Notifies server of new document
                                │                              │   │
                                │                              │   └─> Ok(())
                                │                              │
                                │<─────────────────────────── Ok(())
                                │
                                │ Return
                                ├──────────────────────────> Ok(())
```

**Key Files:**
- `/home/adentic/swe-studio/crates/swe-lsp/lsp-core/src/manager.rs:112-137` - `LspServiceImpl::open_document()`
- `/home/adentic/swe-studio/crates/swe-lsp/lsp-core/src/manager.rs:42-44` - `file_to_uri()` helper

**Flow:**
1. When user opens file in editor, backend calls open_document
2. Service ensures language server is running for file type
3. Converts file path to URI (file://)
4. Sends textDocument/didOpen notification to server
5. Server begins tracking document and may send diagnostics

### update_document Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            (When file content changes)
                                │
                                │ service.update_document(path, text)
                                ├──────────────────────────> impl LspService::update_document()
                                │                              │
                                │                              │ Get file extension
                                │                              │ Get provider (must exist)
                                │                              │
                                │                              │ provider.did_change(uri, version, text)
                                │                              │   │
                                │                              │   │ client.text_document_did_change()
                                │                              │   │   Sends full document sync
                                │                              │   │
                                │                              │   └─> Ok(())
                                │                              │
                                │<─────────────────────────── Ok(())
                                │
                                │ Return
                                ├──────────────────────────> Ok(())
```

**Key Files:**
- `/home/adentic/swe-studio/crates/swe-lsp/lsp-core/src/manager.rs:139-153` - `LspServiceImpl::update_document()`

**Note:** Version increments with each change. Server re-analyzes and may push updated diagnostics.

### close_document Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            (When file is closed in editor)
                                │
                                │ service.close_document(path)
                                ├──────────────────────────> impl LspService::close_document()
                                │                              │
                                │                              │ Get file extension
                                │                              │ Remove language mapping
                                │                              │
                                │                              │ provider.did_close(uri)
                                │                              │   │
                                │                              │   │ client.text_document_did_close()
                                │                              │   │   Notifies server to stop tracking
                                │                              │   │
                                │                              │   └─> Ok(())
                                │                              │
                                │<─────────────────────────── Ok(())
                                │
                                │ Return
                                ├──────────────────────────> Ok(())
```

**Key Files:**
- `/home/adentic/swe-studio/crates/swe-lsp/lsp-core/src/manager.rs:155-175` - `LspServiceImpl::close_document()`

## Architecture Layers

### Layer Responsibilities

**lsp-common (L1):**
- `Position`: { line: u32, character: u32 }
- `Range`: { start: Position, end: Position }
- `Diagnostic`: { range, severity, message }
- `CompletionItem`: { label, kind, detail, insert_text }
- `Location`: { uri, range }
- `Hover`: { contents, range }
- `ServerConfig`: Language server configuration (command, args, extensions)
- `LspError`: error types

**lsp-spi (L2):**
- `LspProvider` trait: Defines interface for language server implementations
  - `start()` - Start server process
  - `initialize(workspace)` - LSP initialize
  - `did_open(uri, lang, version, text)` - Document opened
  - `did_change(uri, version, text)` - Document changed
  - `did_close(uri)` - Document closed
  - `completion(uri, pos)` - Request completions
  - `hover(uri, pos)` - Request hover info
  - `goto_definition(uri, pos)` - Jump to definition
  - `find_references(uri, pos)` - Find all references
  - `format(uri)` - Format document
  - `get_diagnostics(uri)` - Get cached diagnostics
  - `shutdown()` - Stop server

**lsp-core (L4):**
- `LspServiceImpl`: Manages multiple providers
  - Auto-starts servers based on file extension
  - Routes requests to correct provider
  - Caches provider instances
  - Tracks document-to-language mappings
- `GenericProvider`: Implements LspProvider using JsonRpcClient
- `JsonRpcClient`: Handles JSON-RPC communication over stdio
- `ProviderRegistry`: Maps file extensions to server configs

**Built-in Server Configs:**
- Rust: rust-analyzer
- Python: pyright
- TypeScript/JavaScript: typescript-language-server
- C/C++: clangd
- Go: gopls

### Data Flow Pattern

All LSP operations follow this pattern:

1. **Backend**: Call LspService method with file path and params
2. **Service**: Ensure provider exists for file type (auto-start if needed)
3. **Service**: Route to appropriate provider by extension
4. **Provider**: Send JSON-RPC request to language server process
5. **Language Server**: Process request, return LSP response
6. **Provider**: Parse response into lsp-common types
7. **Service**: Return to backend
8. **Backend**: Map to command-specific types, return to frontend

This ensures:
- Core is UI-agnostic (can be used by CLI, TUI, GUI)
- Multiple language servers run concurrently
- Automatic lifecycle management
- Type-safe LSP protocol handling

### Extension to Language Mapping

**File Extension → Language ID:**
- `.rs` → rust
- `.py`, `.pyi` → python
- `.ts` → typescript
- `.tsx` → typescriptreact
- `.js` → javascript
- `.jsx` → javascriptreact
- `.c`, `.h` → c
- `.cpp`, `.cc`, `.cxx`, `.hpp` → cpp
- `.go` → go

Implemented in `/home/adentic/swe-studio/crates/swe-lsp/lsp-core/src/manager.rs:46-59`
