# Rustratify Framework Expansion - Implementation Plan

Transform Rustratify from a basic provider registry framework into a comprehensive application framework with 15 major feature additions.

## User Review Required

> [!IMPORTANT]
> **Massive Scope**: This plan adds ~15 major features across 6 parallel workstreams. Full implementation could take significant time. Recommend starting with Phase 1 (high-value features) and iterating.

> [!WARNING]
> **Breaking Changes**: Some features (async providers, lifecycle hooks) may require updates to existing provider implementations.

## Overview

### Implementation Strategy
- **6 Parallel Phases** organized by feature category
- **Incremental delivery** - each phase independently valuable
- **SEA compliance** - all features follow 5-layer architecture
- **Backward compatible** - existing code continues working

### Estimated Scope
- **~50 new files** across all layers
- **2 new crates** (macros, CLI)
- **15+ new examples**
- **Comprehensive tests** for each feature

---

## Phase 1: Core Infrastructure (HIGH PRIORITY)

**Value**: Foundation features that users need immediately

### Validation Framework
**Location**: `core/validation/`

```rust
// Trait-based validation
pub trait Validator<T> {
    fn validate(&self, value: &T) -> ValidationResult;
}

// Fluent builder
ValidationBuilder::new()
    .require(|x| x.age >= 18, "Must be adult")
    .email_format("email")
    .build()
```

**Files**:
- `traits.rs` - Core validation traits
- `rules.rs` - Common validators (email, range, regex, etc.)
- `builder.rs` - Fluent validation builder
- `mod.rs` - Module organization

---

### Middleware/Pipeline Pattern
**Location**: `core/middleware/`

```rust
// Composable middleware chain
pub trait Middleware<Ctx>: Send + Sync {
    async fn handle(&self, ctx: Ctx, next: Next<Ctx>) -> Result<Ctx>;
}

// Usage
Pipeline::new()
    .add(LoggingMiddleware::new())
    .add(MetricsMiddleware::new())
    .add(ValidationMiddleware::new())
    .execute(context)
```

**Files**:
- `traits.rs` - Middleware trait definition
- `chain.rs` - Pipeline executor
- `built_in.rs` - Logging, metrics, timing middleware
- `mod.rs` - Module organization

---

### Observability
**Location**: `core/observability/`

```rust
// Metrics abstraction
pub trait Metrics {
    fn counter(&self, name: &str) -> Counter;
    fn gauge(&self, name: &str) -> Gauge;
    fn histogram(&self, name: &str) -> Histogram;
}

// Structured logging
pub trait Logger {
    fn log(&self, level: Level, msg: &str, fields: &[(&str, Value)]);
}
```

**Files**:
- `metrics.rs` - Metrics traits and implementations
- `logging.rs` - Structured logging abstractions
- `tracing.rs` - Distributed tracing support
- `mod.rs` - Module organization

---

## Phase 2: Provider Extensions

**Value**: Enhanced provider capabilities for complex scenarios

### Async Provider Trait
**Location**: `spi/async_provider.rs`

```rust
#[async_trait]
pub trait AsyncProvider: Send + Sync {
    async fn process(&self, input: &str) -> ProviderResult<String>;
    fn name(&self) -> &str;
    fn supports(&self, key: &str) -> bool;
}
```

### Provider Lifecycle
**Location**: `spi/lifecycle.rs`

```rust
#[async_trait]
pub trait ProviderLifecycle {
    async fn on_init(&mut self) -> Result<()>;
    async fn on_shutdown(&mut self) -> Result<()>;
    async fn health_check(&self) -> HealthStatus;
}
```

### Provider Chain
**Location**: `core/provider_chain/`

```rust
// Chain providers with fallback
ProviderChain::new()
    .add(PrimaryProvider::new())
    .add(FallbackProvider::new())
    .build()
```

---

## Phase 3: Developer Experience

**Value**: Reduce boilerplate, improve testing

### Derive Macros
**Location**: New `rustratify-macros` crate

```rust
#[derive(Provider)]
#[provider(extensions = [".txt", ".md"])]
struct MyProvider {
    #[provider(name)]
    id: String,
}

#[derive(Config)]
#[config(validate)]
struct MyConfig {
    #[config(required)]
    api_key: String,
}
```

**Workspace Structure**:
```
rustratify/
├── rustratify/          (main crate)
├── rustratify-macros/   (proc macros)
└── rustratify-cli/      (CLI tool)
```

### Testing Utilities
**Location**: `core/testing/`

```rust
// Mock provider for tests
let mock = MockProvider::new()
    .with_name("test")
    .with_extensions(&[".test"])
    .build();

// Test registry
let registry = TestRegistry::new()
    .with_provider(mock)
    .build();
```

---

## Phase 4: Infrastructure Abstractions

### Caching
**Location**: `core/cache/`

```rust
pub trait Cache: Send + Sync {
    async fn get<T>(&self, key: &str) -> Option<T>;
    async fn set<T>(&self, key: &str, value: T, ttl: Duration);
    async fn invalidate(&self, key: &str);
}

// Implementations: InMemory, Redis (via feature flag)
```

### Dependency Injection
**Location**: `core/di/`

```rust
let container = Container::new()
    .register_singleton::<Database>(|| Database::new())
    .register_transient::<RequestHandler>(|db| RequestHandler::new(db))
    .build();

let handler = container.resolve::<RequestHandler>()?;
```

### State Machine
**Location**: `core/state_machine/`

```rust
StateMachine::new(OrderState::Pending)
    .transition(OrderEvent::Paid, OrderState::Processing)
    .transition(OrderEvent::Shipped, OrderState::Shipped)
    .build()
```

---

## Phase 5: Advanced Infrastructure

### Database Abstraction
**Location**: `core/database/`

```rust
pub trait Database {
    async fn query(&self, sql: &str) -> Result<Rows>;
    async fn execute(&self, sql: &str) -> Result<u64>;
    async fn transaction(&self) -> Transaction;
}
```

### HTTP Client
**Location**: `spi/http/`

```rust
pub trait HttpClient {
    async fn get(&self, url: &str) -> Result<Response>;
    async fn post(&self, url: &str, body: &[u8]) -> Result<Response>;
}

// With retry policy
let client = HttpClient::with_retry(
    RetryPolicy::exponential(3, Duration::from_secs(1))
);
```

### Message Queue
**Location**: `api/messaging/`

```rust
// Publish-subscribe pattern
let bus = EventBus::new();
bus.subscribe::<UserCreated>(handler);
bus.publish(UserCreated { id: 123 }).await?;
```

---

## Phase 6: CLI & Tooling

### CLI Tool
**Location**: New `rustratify-cli` crate

```bash
# Create new project
rustratify new my-app --template web

# Add provider
rustratify add provider --name FileProcessor --extensions .txt,.md

# Add config
rustratify add config --name DatabaseConfig
```

---

## Verification Strategy

### Per-Phase Testing
Each phase includes:
1. Unit tests for all new code
2. Integration tests
3. Example application
4. Documentation

### Final Verification
- All existing tests pass
- All new tests pass
- Examples compile and run
- Documentation builds
- Performance benchmarks

---

## Dependencies to Add

```toml
[dependencies]
# Existing
async-trait = "0.1"
thiserror = "1.0"
tracing = "0.1"

# New for expansion
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"

[dev-dependencies]
criterion = "0.5"  # Benchmarking

[workspace]
members = ["rustratify", "rustratify-macros", "rustratify-cli"]
```

---

## Rollout Plan

### Recommended Approach
1. **Start Phase 1** - Core infrastructure (validation, middleware, observability)
2. **Review & Iterate** - Get feedback before proceeding
3. **Phase 2** - Provider extensions (enhance existing providers)
4. **Phase 3** - Developer experience (macros, testing)
5. **Phases 4-6** - Advanced features as needed

### Alternative: Minimal Viable Product
Focus on highest-value features only:
- Validation Framework
- Middleware Pattern
- Async Provider Trait
- Derive Macros

Would give 80% of value with 30% of effort.

---

## Migration Impact

### Existing Code
✅ **No breaking changes** - all new features are additive

### Opt-in Adoption
Users can adopt new features incrementally:
- Keep using simple `Provider` trait, or
- Upgrade to `AsyncProvider` + lifecycle when needed
