# Move Common Module to Specialized Core Domains

Reorganize the `common` module by moving configuration traits and error types to specialized submodules within the `core` layer.

## User Review Required

> [!IMPORTANT]
> **Breaking Change for Internal Structure**: This refactoring changes the internal module organization. The public API remains unchanged (re-exports in `lib.rs` stay the same), but internal imports within the crate will be updated from `crate::common::` to `crate::core::config::` and `crate::core::error::`.

## Proposed Changes

### Core Layer - Configuration

#### [NEW] [traits.rs](file:///c:/phd-systems/rustratify/src/core/config/traits.rs)
- Move all configuration traits from `common/config.rs` to this new file
- Contains: `Config`, `FileConfig`, `MergeableConfig`, `ConfigBuilder` traits
- This becomes the trait definitions for configuration types

#### [MODIFY] [mod.rs](file:///c:/phd-systems/rustratify/src/core/config/mod.rs)
- Currently only contains `DefaultConfig` implementation
- Will be restructured to include both traits and implementation:
  - Add `pub mod traits;` declaration
  - Move `DefaultConfig` to separate `default.rs` file
  - Re-export all public types

#### [NEW] [default.rs](file:///c:/phd-systems/rustratify/src/core/config/default.rs)
- Extract `DefaultConfig` implementation from current `core/config.rs`
- Keep all implementation and tests

---

### Core Layer - Error Types

#### [NEW] [error/mod.rs](file:///c:/phd-systems/rustratify/src/core/error/mod.rs)
- Move all error types from `common/error.rs` to this new module
- Contains: `RustratifyError`, `ProviderError`, `RegistryError`
- Contains all result type aliases: `ProviderResult`, `RegistryResult`, `RustratifyResult`

---

### Common Layer - Removal

#### [DELETE] [config.rs](file:///c:/phd-systems/rustratify/src/common/config.rs)
#### [DELETE] [error.rs](file:///c:/phd-systems/rustratify/src/common/error.rs)
#### [DELETE] [mod.rs](file:///c:/phd-systems/rustratify/src/common/mod.rs)

The entire `common` directory will be removed as it becomes empty.

---

### Facade Layer - API Stability

#### [MODIFY] [lib.rs](file:///c:/phd-systems/rustratify/src/lib.rs)
- Remove `mod common;` declaration on line 56
- Update re-exports from `common` to `core`:
  - Change line 81-84 to re-export from `core::config::traits` and `core::error`
- **Public API remains unchanged** - external consumers still import via `rustratify::{Config, ProviderError, ...}`

---

### Internal Module Updates

#### [MODIFY] [registry.rs](file:///c:/phd-systems/rustratify/src/core/registry.rs)
- Update import on line 13 from `use crate::common::{RegistryError, RegistryResult};` to `use crate::core::error::{RegistryError, RegistryResult};`

## Verification Plan

### Automated Tests
1. **Compilation check**: `cargo check` - Verify all modules compile without errors
2. **Unit tests**: `cargo test` - Ensure all existing tests pass with new structure
3. **Example compilation**: `cargo check --examples` - Verify examples compile
4. **Documentation build**: `cargo doc --no-deps` - Ensure documentation builds correctly

### Manual Verification
None required - all changes can be verified through automated testing. The public API remains unchanged, so existing users won't be affected.
