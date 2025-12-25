# CodeGuard Architecture

## Component Diagram

```
┌─────────────────────────────────────────────────────────────────────────┐
│                              SWE Studio                                  │
├─────────────────────────────────────────────────────────────────────────┤
│  Frontend (React/TypeScript)                                            │
│  ┌────────────────────┐  ┌──────────────────┐  ┌────────────────────┐  │
│  │  ProjectExplorer   │  │  CodeGuardStore  │  │  ImportImpactDialog│  │
│  │  - handleRename()  │──│  - analyzeImpact │──│  - affected files  │  │
│  │  - handleDelete()  │  │  - confirmOp     │  │  - auto-update opt │  │
│  │  - handleMove()    │  │  - pendingOp     │  │  - confirm/cancel  │  │
│  └────────────────────┘  └────────┬─────────┘  └────────────────────┘  │
│                                   │                                     │
│  ┌────────────────────┐  ┌────────┴─────────┐  ┌────────────────────┐  │
│  │  BrokenImportToast │  │  Tauri Events    │  │  ProblemsPanel     │  │
│  │  - external change │◄─│  - file-changed  │──│  - broken imports  │  │
│  │  - fix action      │  │  - event stream  │  │  - click to fix    │  │
│  └────────────────────┘  └────────┬─────────┘  └────────────────────┘  │
├───────────────────────────────────┼─────────────────────────────────────┤
│  Backend (Rust/Tauri)             │                                     │
│  ┌────────────────────────────────┴─────────────────────────────────┐  │
│  │  commands/codeguard/mod.rs                                        │  │
│  │  - analyze_file_references()  → ImpactAnalysis                   │  │
│  │  - update_imports()           → UpdateResult                     │  │
│  │  - start_file_watcher()       → Event stream                     │  │
│  │  - stop_file_watcher()                                           │  │
│  └────────────────────────────────┬─────────────────────────────────┘  │
├───────────────────────────────────┼─────────────────────────────────────┤
│  swe-codeguard crate              │                                     │
│  ┌────────────────┐  ┌────────────┴───┐  ┌─────────────┐  ┌──────────┐ │
│  │  analyzer.rs   │  │  watcher.rs    │  │ patterns.rs │  │updater.rs│ │
│  │  - scan_refs   │  │  - FileWatcher │  │ - JS/TS     │  │- update  │ │
│  │  - find_tests  │  │  - notify crate│  │ - Rust      │  │- path    │ │
│  │  - aggregate   │  │  - debounce    │  │ - Python    │  │  transform│ │
│  └────────────────┘  └────────────────┘  │ - Go        │  └──────────┘ │
│                                          │ - Java      │               │
│                                          └─────────────┘               │
└─────────────────────────────────────────────────────────────────────────┘
```

## Data Flow

### 1. ProjectExplorer Operation Flow

```
User right-clicks file → "Rename"
         │
         ▼
ProjectExplorer.handleRename()
         │
         ▼
codeGuardStore.analyzeImpact(path, 'rename')
         │
         ▼
invoke('analyze_file_references', { root, targetPath })
         │
         ▼
swe_codeguard::analyzer::analyze_references()
         │
         ├──▶ patterns::find_imports() → scan all files for imports
         │
         └──▶ analyzer::find_test_files() → map to test files
         │
         ▼
ImpactAnalysis { importing_files, test_files, total_affected }
         │
         ▼
         ┌─────────────────────────────────────┐
         │ total_affected == 0?                 │
         ├─────────────────────────────────────┤
         │ YES → Show inline rename input      │
         │ NO  → Show ImportImpactDialog       │
         └─────────────────────────────────────┘
                      │
                      ▼ (if dialog shown)
         ┌─────────────────────────────────────┐
         │ User decision:                       │
         ├─────────────────────────────────────┤
         │ Cancel → abort operation            │
         │ Proceed → execute operation         │
         │ Proceed + Auto-update → update too  │
         └─────────────────────────────────────┘
```

### 2. File Watcher Event Flow

```
External file change (terminal, git, etc.)
         │
         ▼
notify crate detects change
         │
         ▼
watcher.rs debounces (100ms)
         │
         ▼
FileChangeEvent { type, path, new_path }
         │
         ▼
Tauri app.emit('codeguard-file-changed', event)
         │
         ▼
Frontend: listen('codeguard-file-changed')
         │
         ▼
codeGuardStore.handleExternalChange(event)
         │
         ▼
         ┌─────────────────────────────────────┐
         │ event.type?                          │
         ├─────────────────────────────────────┤
         │ Renamed → analyze old path imports  │
         │ Deleted → analyze deleted path      │
         │ Created → ignore (no broken refs)   │
         └─────────────────────────────────────┘
                      │
                      ▼
invoke('analyze_file_references', { root, oldPath })
                      │
                      ▼
         ┌─────────────────────────────────────┐
         │ Has broken imports?                  │
         ├─────────────────────────────────────┤
         │ YES → Show toast + Problems entry   │
         │ NO  → Silent (no action needed)     │
         └─────────────────────────────────────┘
```

## Module Responsibilities

### `analyzer.rs`
- `analyze_references(root, target)` - Main entry point
- `scan_imports(root, target)` - Find files importing target
- `find_test_files(target)` - Map source to test files
- `resolve_import_path(from, import)` - Resolve relative/absolute imports

### `patterns.rs`
- `TYPESCRIPT_PATTERNS` - ES6 import/export, require, dynamic import
- `RUST_PATTERNS` - use, mod declarations
- `PYTHON_PATTERNS` - import, from...import
- `GO_PATTERNS` - import statements
- `JAVA_PATTERNS` - import statements
- `get_patterns_for_extension(ext)` - Pattern selector

### `watcher.rs`
- `FileWatcher::new(root)` - Create watcher instance
- `FileWatcher::start()` - Start watching
- `FileWatcher::stop()` - Stop watching
- Debouncing logic to handle rapid changes
- Gitignore filtering

### `updater.rs`
- `update_imports(root, old, new, files)` - Update import paths
- `transform_import_path(old, new, from)` - Calculate new relative path
- `apply_replacements(file, replacements)` - Apply changes to file

## Dependencies

```
swe-codeguard
├── notify (6.1) ─────────────── File system watching
├── notify-debouncer-mini ────── Event debouncing
├── regex (1.10) ─────────────── Pattern matching
├── ignore (0.4) ─────────────── Gitignore support
├── walkdir (2.4) ────────────── Directory traversal
├── serde (1.0) ──────────────── Serialization
├── tokio (1.41) ─────────────── Async runtime
├── thiserror (1.0) ──────────── Error types
└── tracing (0.1) ────────────── Logging
```

## Error Handling

All public functions return `Result<T, CodeGuardError>`:

```rust
#[derive(Debug, thiserror::Error)]
pub enum CodeGuardError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Path not found: {0}")]
    PathNotFound(String),

    #[error("Invalid path: {0}")]
    InvalidPath(String),

    #[error("Watcher error: {0}")]
    Watcher(String),

    #[error("Pattern error: {0}")]
    Pattern(#[from] regex::Error),
}
```

## Performance Considerations

1. **Parallel scanning**: Use `ignore::WalkBuilder::build_parallel()` for large projects
2. **Early termination**: Stop scanning once enough context is gathered
3. **Caching**: Cache file hashes to skip unchanged files on repeat scans
4. **Gitignore**: Respect `.gitignore` to skip `node_modules`, `target`, etc.
5. **Debouncing**: 100ms debounce for file watcher events
