# swe-codeguard

File change detection and import reference tracking for SWE Studio.

## Overview

CodeGuard provides two key capabilities:

1. **Pre-operation Analysis**: Before renaming, moving, or deleting files in the ProjectExplorer, CodeGuard analyzes which other files import or reference the target file, allowing users to see the impact and optionally auto-update imports.

2. **External Change Detection**: Watches the file system for changes made outside the application (terminal, git, other editors) and warns users about broken imports.

## Features

- **Multi-language Import Detection**: Supports TypeScript/JavaScript, Rust, Python, Go, and Java
- **Test File Mapping**: Automatically identifies associated test files
- **File System Watcher**: Real-time detection of external file changes
- **Import Path Updates**: Optional automatic updating of import paths after renames/moves

## Usage

### Analyzing File References

```rust
use swe_codeguard::{analyze_references, ImpactAnalysis};

let analysis: ImpactAnalysis = analyze_references(
    "/path/to/project",
    "/path/to/project/src/components/Button.tsx"
)?;

println!("Files importing this: {:?}", analysis.importing_files);
println!("Associated test files: {:?}", analysis.test_files);
```

### Starting the File Watcher

```rust
use swe_codeguard::watcher::{FileWatcher, FileChangeEvent};

let (watcher, mut rx) = FileWatcher::new("/path/to/project")?;
watcher.start()?;

while let Some(event) = rx.recv().await {
    match event {
        FileChangeEvent::Renamed { from, to } => {
            println!("File renamed: {} -> {}", from, to);
        }
        FileChangeEvent::Deleted { path } => {
            println!("File deleted: {}", path);
        }
        _ => {}
    }
}
```

### Updating Imports

```rust
use swe_codeguard::updater::update_imports;

let result = update_imports(
    "/path/to/project",
    "/old/path/Button.tsx",
    "/new/path/Button.tsx",
    &affected_files
)?;

println!("Updated {} files", result.files_updated);
```

## Supported Languages

| Language | Import Patterns |
|----------|-----------------|
| TypeScript/JavaScript | `import`, `export`, `require()`, dynamic `import()` |
| Rust | `use`, `mod` |
| Python | `import`, `from ... import` |
| Go | `import` |
| Java | `import` |

## Architecture

See [doc/architecture.md](doc/architecture.md) for detailed architecture documentation.

## Integration

See [doc/integration.md](doc/integration.md) for integration guide with SWE Studio backend and frontend.

## License

MIT
