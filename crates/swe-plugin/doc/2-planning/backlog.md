# Plugin System

> **TLDR:** Dynamic plugin architecture using `libloading`. Plugins implement `Plugin` trait, deploy to `~/.config/swe-studio/plugins/`. Supports commands, key bindings, file/buffer events.

## Table of Contents
- [Quick Start](#quick-start)
- [Architecture](#architecture)
- [Plugin Trait](#plugin-trait)
- [Plugin Manifest](#plugin-manifest)
- [PluginManager API](#pluginmanager-api)
- [Event System](#event-system)
- [CLI Commands](#cli-commands)

## Quick Start

### Directory Structure

```
~/.config/swe-studio/plugins/
└── my-plugin/
    ├── plugin.toml        # Required: manifest
    └── libmy_plugin.so    # Required: library
```

### Minimal plugin.toml

```toml
name = "my-plugin"
version = "1.0.0"
description = "My plugin"
entry_point = "libmy_plugin.so"
```

### Minimal Implementation

```rust
use anyhow::Result;

pub struct MyPlugin;

impl Plugin for MyPlugin {
    fn name(&self) -> &str { "my-plugin" }
    fn version(&self) -> &str { "1.0.0" }
    fn description(&self) -> &str { "My plugin" }
    fn on_load(&mut self) -> Result<()> { Ok(()) }
    fn on_unload(&mut self) -> Result<()> { Ok(()) }
}

#[no_mangle]
pub extern "C" fn create_plugin() -> Box<dyn Plugin> {
    Box::new(MyPlugin)
}
```

### Cargo.toml

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
anyhow = "1.0"
```

### Build & Install

```bash
cargo build --release
mkdir -p ~/.config/swe-studio/plugins/my-plugin
cp target/release/libmy_plugin.so ~/.config/swe-studio/plugins/my-plugin/
cp plugin.toml ~/.config/swe-studio/plugins/my-plugin/
```

## Architecture

### Core Components

| Component | File | Purpose |
|-----------|------|---------|
| Plugin trait | `src/plugins/plugin.rs` | Interface all plugins implement |
| PluginManager | `src/plugins/manager.rs` | Lifecycle, discovery, events |
| PluginManifest | `src/plugins/manifest.rs` | Parse plugin.toml |

### Lifecycle

```
Discovery → Loading → on_load() → Active → on_unload() → Unloaded
```

## Plugin Trait

```rust
pub trait Plugin: Send + Sync {
    // Required
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    fn description(&self) -> &str;
    fn on_load(&mut self) -> Result<()>;
    fn on_unload(&mut self) -> Result<()>;

    // Optional event handlers
    fn on_file_open(&mut self, path: &Path) -> Result<()>;
    fn on_file_save(&mut self, path: &Path) -> Result<()>;
    fn on_file_close(&mut self, path: &Path) -> Result<()>;
    fn on_key(&mut self, key: &str) -> Result<bool>;
    fn on_buffer_change(&mut self, path: &Path, content: &str) -> Result<()>;

    // Optional registrations
    fn commands(&self) -> Vec<PluginCommand>;
    fn key_bindings(&self) -> Vec<(String, String)>;
    fn config_schema(&self) -> Option<serde_json::Value>;
}
```

## Plugin Manifest

```toml
name = "plugin-name"
version = "1.0.0"
description = "Plugin description"
author = "Author <email@example.com>"
entry_point = "libplugin.so"

min_ide_version = "0.1.0"
max_ide_version = "2.0.0"

[[dependencies]]
name = "dep-plugin"
version = "^1.0"

[[platforms]]
os = "windows"
entry_point = "plugin.dll"
```

## PluginManager API

```rust
impl PluginManager {
    pub fn new(plugins_dir: PathBuf) -> Result<Self>;
    pub fn initialize(&mut self) -> Result<()>;
    pub fn load_plugin(&mut self, name: &str) -> Result<()>;
    pub fn unload_plugin(&mut self, name: &str) -> Result<()>;
    pub fn enable_plugin(&mut self, name: &str) -> Result<()>;
    pub fn disable_plugin(&mut self, name: &str) -> Result<()>;
    pub fn list_available_plugins(&self) -> Vec<PluginMetadata>;
    pub fn dispatch_event(&self, event: PluginEvent) -> Result<()>;
}
```

## Event System

```rust
pub enum PluginEvent {
    FileOpen(String),
    FileSave(String),
    FileClose(String),
    KeyPress(String),
    BufferChange(String),
    CommandExecute(String),
}
```

Events dispatch to all enabled plugins. Key events stop propagation if handler returns `true`.

## CLI Commands

```bash
swe-studio plugin --list           # List plugins
swe-studio plugin --remove NAME    # Remove plugin
```

## Platform Notes

| Platform | Library Extension |
|----------|-------------------|
| Linux | `.so` |
| macOS | `.dylib` |
| Windows | `.dll` |

## See Also

- `examples/example-plugin/` - Working example
