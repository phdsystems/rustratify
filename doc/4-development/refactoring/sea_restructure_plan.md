# Rustratify SEA Layer Restructuring Plan

## Goal
Reorganize Rustratify into proper SEA 5-layer module structure within a single crate.

## Current Structure
```
src/
├── config.rs
├── error.rs
├── lib.rs
├── prelude.rs
├── provider.rs
├── registry.rs
└── stream.rs
```

## Target Structure
```
src/
├── common/
│   ├── mod.rs
│   ├── error.rs      (from src/error.rs)
│   └── config.rs     (trait definitions only)
├── spi/
│   ├── mod.rs
│   └── provider.rs   (from src/provider.rs)
├── api/
│   ├── mod.rs
│   └── stream.rs     (from src/stream.rs)
├── core/
│   ├── mod.rs
│   ├── registry.rs   (from src/registry.rs)
│   └── config.rs     (DefaultConfig impl)
├── lib.rs            (L5 facade)
└── prelude.rs
```

## Layer Mapping

### L1: Common (Foundation)
**Files**: `common/error.rs`, `common/config.rs`
- Error types (`RustratifyError`, `ProviderError`, `RegistryError`)
- Config traits (`Config`, `FileConfig`, `MergeableConfig`, `ConfigBuilder`)
- **No dependencies** on other layers

### L2: SPI (Service Provider Interface)
**Files**: `spi/provider.rs`
- `Provider` trait
- `CloneableProvider` trait
- `ProviderExt` trait
- **Depends on**: L1 (common)

### L3: API (Consumer Contracts)
**Files**: `api/stream.rs`
- `EventStream<T>` type
- `EventSender<T>`
- `StreamBuilder<T>`
- `create_stream()` function
- **Depends on**: L1 (common)

### L4: Core (Implementation)
**Files**: `core/registry.rs`, `core/config.rs`
- `Registry<P>` implementation
- `RegistryBuilder<P>`
- `DefaultConfig` implementation
- **Depends on**: L1, L2, L3

### L5: Facade (Public API)
**File**: `lib.rs`
- Re-exports from all layers
- Public API surface
- **Depends on**: L4 (which transitively depends on all)

## Dependency Rules

| Layer | Can depend on |
|-------|---------------|
| L1 Common | External crates only |
| L2 SPI | L1 |
| L3 API | L1 |
| L4 Core | L1, L2, L3 |
| L5 Facade | L4 (re-exports all) |

**Critical**: L4 is `pub(crate)` - NOT directly accessible to consumers

## Implementation Steps

### Step 1: Create Module Structure
- [x] Create `src/common/mod.rs`
- [x] Create `src/spi/mod.rs`
- [x] Create `src/api/mod.rs`
- [x] Create `src/core/mod.rs`

### Step 2: Move L1 (Common)
- [ ] Move `error.rs` → `common/error.rs`
- [ ] Extract config traits from `config.rs` → `common/config.rs`
- [ ] Create `common/mod.rs` with re-exports

### Step 3: Move L2 (SPI)
- [ ] Move `provider.rs` → `spi/provider.rs`
- [ ] Update imports to use `crate::common`
- [ ] Create `spi/mod.rs` with re-exports

### Step 4: Move L3 (API)
- [ ] Move `stream.rs` → `api/stream.rs`
- [ ] Update imports
- [ ] Create `api/mod.rs` with re-exports

### Step 5: Move L4 (Core)
- [ ] Move `registry.rs` → `core/registry.rs`
- [ ] Move `DefaultConfig` impl → `core/config.rs`
- [ ] Update imports to use L1, L2, L3
- [ ] Create `core/mod.rs` with `pub(crate)` items

### Step 6: Update L5 (Facade)
- [ ] Update `lib.rs` to re-export from `core`
- [ ] Update `prelude.rs` imports
- [ ] Ensure only facade is public

### Step 7: Testing & Verification
- [ ] Run `cargo test`
- [ ] Run `cargo clippy`
- [ ] Run `cargo doc`
- [ ] Verify examples still work

## Breaking Changes
**None** - Public API remains identical, only internal organization changes.

## Benefits
- ✅ Clear separation of concerns
- ✅ Enforced dependency rules via module visibility
- ✅ Matches SEA documentation
- ✅ Easier to understand for new contributors
- ✅ Better compile-time enforcement
