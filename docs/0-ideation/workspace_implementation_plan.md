# Workspace Restructuring - Implementation Plan

## Overview

Restructure Rustratify from a monolithic crate into a Cargo workspace with 11 separate crates, organized by coupling level as defined in ADR-001.

## Goals

1. Enable standalone usage of Tier 1 crates
2. Faster compilation for users needing specific features
3. Independent versioning of decoupled features
4. Maintain backward compatibility via main crate re-exports

---

## Workspace Structure

```
rustratify/
├── Cargo.toml                           # Workspace root
├── rustratify/                          # Main crate (facade)
│   ├── Cargo.toml
│   └── src/lib.rs
├── crates/
│   ├── rustratify-validation/          # Tier 1
│   ├── rustratify-cache/               # Tier 1
│   ├── rustratify-di/                  # Tier 1
│   ├── rustratify-state-machine/       # Tier 1
│   ├── rustratify-http/                # Tier 1
│   ├── rustratify-messaging/           # Tier 1
│   ├── rustratify-database/            # Tier 1
│   ├── rustratify-middleware/          # Tier 2
│   ├── rustratify-observability/       # Tier 2
│   └── rustratify-testing/             # Tier 3
└── docs/
```

---

## Crate Details

### Tier 1: Highly Portable (No Core Dependencies)

#### 1. rustratify-validation
**Files**: `src/core/validation/*`  
**Dependencies**: None (std only)  
**Public API**:
- `Validator`, `Validate` traits
- `ValidationBuilder`, `StringValidationBuilder`, `NumericValidationBuilder`
- `EmailValidator`, `LengthValidator`, `RangeValidator`, etc.

#### 2. rustratify-cache
**Files**: `src/core/caching/*`  
**Dependencies**: None (std only)  
**Public API**:
- `Cache<K, V>` trait
- `InMemoryCache`

#### 3. rustratify-di
**Files**: `src/core/di/*`  
**Dependencies**: None (std only)  
**Public API**:
- `Container`
- `Injectable` trait

#### 4. rustratify-state-machine
**Files**: `src/core/state_machine/*`  
**Dependencies**: None (std only)  
**Public API**:
- `StateMachine<S, E>`

#### 5. rustratify-http
**Files**: `src/core/http/*`  
**Dependencies**: `async-trait`, `serde`  
**Public API**:
- `HttpClient` trait
- `Request`, `Response`, `Method`

#### 6. rustratify-messaging
**Files**: `src/core/messaging/*`  
**Dependencies**: `async-trait`, `serde`, `tokio`, `uuid`  
**Public API**:
- `Publisher`, `Subscriber` traits
- `InMemoryBus`, `Message`

#### 7. rustratify-database
**Files**: `src/core/database/*`  
**Dependencies**: `async-trait`, `serde`  
**Public API**:
- `Database`, `Transaction`, `Repository` traits
- `Row`, `Value`

### Tier 2: Somewhat Coupled

#### 8. rustratify-middleware
**Files**: `src/core/middleware/*`  
**Dependencies**: `async-trait`, `tracing`  
**Public API**:
- `Middleware<Ctx>` trait
- `Pipeline`
- `LoggingMiddleware`, `TimingMiddleware`, `MetricsMiddleware`

#### 9. rustratify-observability
**Files**: `src/core/observability/*`  
**Dependencies**: `tracing`, `uuid`  
**Public API**:
- `Logger`, `Metrics` traits
- `Span`, `TraceContext`
- `InMemoryMetrics`, `TracingLogger`

### Tier 3: Core Framework

#### 10. rustratify (main crate)
**Files**: `src/core/config/`, `src/core/error/`, `src/core/registry/`, `src/core/stream/`, `src/spi/`  
**Dependencies**: All other crates (re-exports)  
**Public API**:
- `Provider` trait
- `Registry`, `Config`
- `EventStream`
- Re-exports all Tier 1 & 2 crates

#### 11. rustratify-testing
**Files**: `src/core/testing/*`  
**Dependencies**: `rustratify` (main crate)  
**Public API**:
- `MockProvider`
- `TestRegistryBuilder`

---

## Dependency Graph

```
Tier 1 (No dependencies)
  rustratify-validation
  rustratify-cache
  rustratify-di
  rustratify-state-machine
  rustratify-http
  rustratify-messaging
  rustratify-database

Tier 2 (Minimal dependencies)
  rustratify-middleware
  rustratify-observability

Tier 3 (Framework)
  rustratify (depends on all)
    └── rustratify-testing (depends on rustratify)
```

---

## Implementation Steps

### Step 1: Create Workspace Root

**File**: `Cargo.toml` (root)
```toml
[workspace]
members = [
    "rustratify",
    "crates/rustratify-validation",
    "crates/rustratify-cache",
    "crates/rustratify-di",
    "crates/rustratify-state-machine",
    "crates/rustratify-http",
    "crates/rustratify-messaging",
    "crates/rustratify-database",
    "crates/rustratify-middleware",
    "crates/rustratify-observability",
    "crates/rustratify-testing",
]

[workspace.dependencies]
async-trait = "0.1"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.0", features = ["full"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
uuid = { version = "1.0", features = ["v4"] }
thiserror = "1.0"
```

### Step 2: Move Current Code to `rustratify/`

```bash
mkdir rustratify
mv src rustratify/
mv Cargo.toml rustratify/
```

### Step 3: Extract Each Crate

For each crate, create:
1. `Cargo.toml` with metadata
2. `src/lib.rs` with module re-exports
3. Move relevant files from main crate
4. Update imports

### Step 4: Update Main Crate

**File**: `rustratify/src/lib.rs`
```rust
// Re-export all crates
pub use rustratify_validation as validation;
pub use rustratify_cache as cache;
pub use rustratify_di as di;
pub use rustratify_state_machine as state_machine;
pub use rustratify_http as http;
pub use rustratify_messaging as messaging;
pub use rustratify_database as database;
pub use rustratify_middleware as middleware;
pub use rustratify_observability as observability;
pub use rustratify_testing as testing;

// Flat re-exports for convenience
pub use rustratify_validation::{Validator, ValidationBuilder, /*...*/};
pub use rustratify_cache::{Cache, InMemoryCache};
// ... etc
```

---

## Migration Path for Users

### Before (v2.0.0)
```rust
use rustratify::{Validator, Cache, Container};
```

### After (v2.1.0)

**Option 1: Use main crate (no changes needed)**
```rust
use rustratify::{Validator, Cache, Container}; // Still works!
```

**Option 2: Use individual crates**
```toml
[dependencies]
rustratify-validation = "2.1"
rustratify-cache = "2.1"
```

```rust
use rustratify_validation::Validator;
use rustratify_cache::Cache;
```

---

## Verification Plan

### Build Tests
```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace
```

### Example Tests
```bash
cargo check --examples
cargo run --example basic_usage
```

### Documentation
```bash
cargo doc --workspace --no-deps --open
```

---

## Rollout Strategy

1. **v2.1.0-alpha.1**: Workspace structure, internal testing
2. **v2.1.0-beta.1**: Public beta, gather feedback
3. **v2.1.0**: Stable release

---

## Risks & Mitigation

| Risk | Mitigation |
|------|------------|
| Breaking changes | Main crate maintains full API compatibility |
| Circular dependencies | Strict tier separation prevents cycles |
| Version skew | Workspace version inheritance |
| Discovery issues | Clear documentation on when to use which crate |

---

## Success Criteria

- ✅ All crates build independently
- ✅ Tier 1 crates have zero framework dependencies
- ✅ Main crate re-exports maintain v2.0.0 API
- ✅ All tests pass
- ✅ Documentation updated

---

## References

- [ADR-001](../docs/3-design/adr/001-crate-organization-strategy.md)
- [Cargo Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
