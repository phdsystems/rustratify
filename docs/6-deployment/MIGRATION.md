# Migration Guide: v0.1.0 → v2.0.0

This guide helps you migrate from Rustratify 0.1.0 to 2.0.0.

## Overview

Version 2.0.0 is a **major release** with breaking changes. The framework has been completely restructured from a simple provider registry into a comprehensive application framework.

## Breaking Changes

### 1. Module Reorganization

**v0.1.0 Structure:**
```
src/
├── common/
│   ├── config.rs
│   └── error.rs
├── provider.rs
└── registry.rs
```

**v2.0.0 Structure:**
```
src/
├── core/          # Core implementations
│   ├── config/
│   ├── error/
│   ├── validation/
│   ├── middleware/
│   └── ...
├── spi/           # Service Provider Interface
│   ├── provider.rs
│   ├── async_provider.rs
│   └── lifecycle.rs
└── api/           # Public APIs
```

### 2. Import Path Changes

**Before (v0.1.0):**
```rust
use rustratify::common::{Config, ProviderError};
use rustratify::{Provider, Registry};
```

**After (v2.0.0):**
```rust
use rustratify::{Config, ProviderError};  // Re-exported at root
use rustratify::{Provider, Registry};     // Unchanged
```

### 3. Removed `common` Module

The `common` module has been removed. All types are now re-exported from the root.

**Migration:**
```rust
// OLD - Will not compile
use rustratify::common::Config;
use rustratify::common::error::ProviderError;

// NEW - Use root imports
use rustratify::{Config, ProviderError};
```

---

## Step-by-Step Migration

### Step 1: Update Dependency

**Cargo.toml:**
```toml
[dependencies]
# OLD
rustratify = "0.1"

# NEW
rustratify = "2.0"
```

### Step 2: Fix Import Statements

**Find and replace:**
```bash
# Replace all common module imports
find . -name "*.rs" -exec sed -i 's/rustratify::common::/rustratify::/g' {} \;
```

**Or manually:**
```rust
// Before
use rustratify::common::Config;
use rustratify::common::error::{ProviderError, RegistryError};

// After
use rustratify::{Config, ProviderError, RegistryError};
```

### Step 3: Update Code (No API Changes)

The good news: **Provider and Registry APIs are unchanged**. Your existing code should work after fixing imports.

```rust
// This code works in BOTH versions
use rustratify::{Provider, Registry, Config};

struct MyProvider;

impl Provider for MyProvider {
    fn name(&self) -> &str { "my-provider" }
    fn supported_extensions(&self) -> &[&str] { &[".txt"] }
    fn process(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        Ok(input.to_uppercase())
    }
}

fn main() {
    let registry = Registry::new();
    registry.register(Box::new(MyProvider));
    // Works exactly the same!
}
```

### Step 4: Adopt New Features (Optional)

v2.0.0 adds 15 new features you can adopt incrementally:

```rust
use rustratify::{
    // New in v2.0
    Validator,           // Type-safe validation
    Middleware,          // Request/response pipeline
    Cache,              // Caching with TTL
    AsyncProvider,      // Async I/O support
    Container,          // Dependency injection
    // ... and more
};
```

---

## New Features in v2.0.0

### Validation Framework
```rust
use rustratify::StringValidationBuilder;

let validator = StringValidationBuilder::new("email")
    .not_empty()
    .email()
    .build();

validator.validate(&"user@example.com".to_string())?;
```

### Middleware Pattern
```rust
use rustratify::{Pipeline, LoggingMiddleware, TimingMiddleware};

let pipeline = Pipeline::new()
    .add(LoggingMiddleware::new("api"))
    .add(TimingMiddleware::new("api"));

pipeline.execute(request).await?;
```

### Async Providers
```rust
use rustratify::AsyncProvider;

#[async_trait]
impl AsyncProvider for MyAsyncProvider {
    async fn process(&self, input: &str) -> ProviderResult<String> {
        // Async I/O operations
        Ok(result)
    }
}
```

### Caching
```rust
use rustratify::{InMemoryCache, Cache};

let cache = InMemoryCache::new();
cache.set_with_ttl(key, value, Duration::from_secs(60))?;
```

### Dependency Injection
```rust
use rustratify::Container;

let container = Container::new();
container.register(MyService::new());
let service = container.resolve::<MyService>()?;
```

---

## Compatibility Matrix

| Feature | v0.1.0 | v2.0.0 |
|---------|--------|--------|
| Provider trait | ✅ | ✅ Same API |
| Registry | ✅ | ✅ Same API |
| Config | ✅ | ✅ Same API |
| EventStream | ✅ | ✅ Same API |
| AsyncProvider | ❌ | ✅ New |
| Validation | ❌ | ✅ New |
| Middleware | ❌ | ✅ New |
| Caching | ❌ | ✅ New |
| DI Container | ❌ | ✅ New |

---

## Common Migration Issues

### Issue 1: `common` module not found

**Error:**
```
error[E0432]: unresolved import `rustratify::common`
```

**Fix:**
```rust
// Change
use rustratify::common::Config;
// To
use rustratify::Config;
```

### Issue 2: Multiple import paths

**Error:**
```
error[E0432]: unresolved import `rustratify::common::error`
```

**Fix:**
```rust
// Change
use rustratify::common::error::ProviderError;
// To
use rustratify::ProviderError;
```

---

## Testing Your Migration

After migration, run:

```bash
# Check compilation
cargo check

# Run tests
cargo test

# Check examples
cargo check --examples
```

---

## Rollback Plan

If migration fails, you can roll back:

```toml
[dependencies]
rustratify = "0.1"  # Revert to old version
```

Then revert your import changes.

---

## Timeline

- **v0.1.0**: Basic provider registry
- **v2.0.0**: Full application framework (this release)
- **v2.1.0+**: New features (backward compatible with v2.0)

---

## Support

- **v0.1.0**: No longer supported (migrate to v2.0)
- **v2.0.0**: Full support + new features

---

## Summary

**Migration effort**: Low (mostly import changes)  
**Breaking changes**: Module reorganization only  
**API changes**: None  
**Recommended**: Migrate to v2.0.0 for new features

The core APIs (`Provider`, `Registry`) are **unchanged**. Migration is primarily about updating import paths.
