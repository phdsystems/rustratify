# Nushell Integration

> **TLDR:** Nushell v0.99.1 is the default shell. Bundled via Tauri, auto-discovered at runtime via `NUSHELL_BUNDLED_PATH` env var.

## Table of Contents
- [Overview](#overview)
- [Binary Discovery](#binary-discovery)
- [Configuration](#configuration)
- [Testing](#testing)

## Overview

Nushell is bundled as the default shell for the terminal, providing:
- Structured data processing (tables, JSON, CSV)
- Cross-platform consistent commands
- Type-safe data pipelines

## Binary Discovery

Priority order:
1. Custom path in config (`nushell_config.binary_path`)
2. Bundled path (`NUSHELL_BUNDLED_PATH` env var)
3. System-installed Nushell

```rust
fn get_nushell_path(&self) -> Result<String, String> {
    // 1. Custom path
    if let Some(ref path) = self.nushell_config.binary_path {
        if Path::new(path).exists() { return Ok(path.clone()); }
    }
    // 2. Bundled path
    if let Ok(bundled) = std::env::var("NUSHELL_BUNDLED_PATH") {
        if Path::new(&bundled).exists() { return Ok(bundled); }
    }
    // 3. System path
    // ...
}
```

## Configuration

```rust
pub struct NushellConfig {
    pub binary_path: Option<String>,
    pub args: Vec<String>,
}
```

API:
```typescript
await invoke('get_nushell_config');
await invoke('set_nushell_config', { config: { binary_path: '/path/to/nu' } });
```

## Testing

Tests require Nushell binary:

```bash
export NUSHELL_BUNDLED_PATH=/path/to/nu
cargo test -p terminal-core
```

Tests skip gracefully if Nushell unavailable.

### Test Coverage

| Category | Tests |
|----------|-------|
| Binary discovery | 15 |
| Backend commands | 12 |
| Nushell features | 25 |
| **Total** | **52** |

## Platform Notes

| Platform | Binary |
|----------|--------|
| Windows | `nu.exe` |
| Linux | `nu` |
| macOS | `nu` |
