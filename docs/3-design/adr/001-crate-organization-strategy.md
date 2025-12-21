# ADR-001: Crate Organization Strategy Based on Coupling Levels

## Status

Proposed

## Context

Rustratify v2.0.0 introduced 15 new features across multiple domains (validation, caching, DI, state machines, database, HTTP, messaging, middleware, observability). Currently, all features are bundled in a single monolithic crate.

We need to decide how to organize these features into separate crates to:
- Enable standalone usage of independent features
- Reduce compilation times for users who only need specific features
- Allow independent versioning and releases
- Maintain clear architectural boundaries

## Decision

We will organize features into separate crates based on **coupling level** - how dependent they are on core framework types and abstractions.

### Categorization Framework

Features are grouped into three tiers:

#### Tier 1: Highly Portable (Zero Core Dependencies)
**Criteria**: 
- No dependencies on core framework types (`Provider`, `Registry`, etc.)
- Can be used in any Rust project
- Self-contained domain logic

**Crates**:
1. **`rustratify-validation`** - Validation framework
   - Pure validation logic with fluent builders
   - No framework dependencies
   - Reusable in any context

2. **`rustratify-cache`** - Caching abstractions
   - Generic `Cache<K, V>` trait
   - TTL support, in-memory implementation
   - Framework-agnostic

3. **`rustratify-di`** - Dependency injection
   - Service locator pattern
   - Type-safe container
   - Standalone DI system

4. **`rustratify-state-machine`** - State machines
   - Generic state/event types
   - Transitions with guards
   - Zero external dependencies

5. **`rustratify-http`** - HTTP client abstractions
   - `HttpClient` trait
   - Request/Response types
   - No framework coupling

6. **`rustratify-messaging`** - Pub/sub messaging
   - `Publisher`/`Subscriber` traits
   - In-memory bus implementation
   - Generic message passing

7. **`rustratify-database`** - Database abstractions
   - CRUD traits (`Database`, `Repository`)
   - Transaction support
   - ORM-agnostic

#### Tier 2: Somewhat Coupled (Light Core Dependencies)
**Criteria**:
- Depends on core error types or minimal abstractions
- Could be extracted with minor adaptation
- Provides value independently but designed for framework integration

**Crates**:
8. **`rustratify-middleware`** - Middleware pipeline
   - Depends on: Error types
   - Generic `Middleware<Ctx>` trait
   - Could be standalone with adapter

9. **`rustratify-observability`** - Metrics, logging, tracing
   - Depends on: Minimal (tracing crate mostly)
   - `Logger`, `Metrics`, `Span` traits
   - Useful independently

#### Tier 3: Core Framework (Tight Coupling)
**Criteria**:
- Fundamental to framework identity
- Heavy integration with `Provider`/`Registry`
- Not useful outside framework context

**Crates**:
10. **`rustratify-core`** (main crate)
    - Provider trait and registry
    - Configuration system
    - Event streaming
    - Core error types

11. **`rustratify-testing`** - Test utilities
    - Depends on: Provider, Registry
    - `MockProvider`, `TestRegistryBuilder`
    - Framework-specific helpers

### Workspace Structure

```
rustratify/
├── Cargo.toml                    # Workspace root
├── rustratify/                   # Main crate (re-exports)
├── rustratify-validation/        # Tier 1
├── rustratify-cache/             # Tier 1
├── rustratify-di/                # Tier 1
├── rustratify-state-machine/     # Tier 1
├── rustratify-http/              # Tier 1
├── rustratify-messaging/         # Tier 1
├── rustratify-database/          # Tier 1
├── rustratify-middleware/        # Tier 2
├── rustratify-observability/     # Tier 2
└── rustratify-testing/           # Tier 3
```

### Main Crate Re-exports

The `rustratify` crate becomes a facade that re-exports all features:

```rust
// rustratify/src/lib.rs
pub use rustratify_validation as validation;
pub use rustratify_cache as cache;
pub use rustratify_di as di;
// etc.

// Also provide flat re-exports for convenience
pub use rustratify_validation::{Validator, ValidationBuilder};
pub use rustratify_cache::{Cache, InMemoryCache};
```

## Rationale

### Why Coupling-Based Organization?

1. **Clear architectural boundaries**: Coupling level indicates abstraction layer
2. **User guidance**: Users know which crates have minimal dependencies
3. **Maintenance strategy**: Tier 1 crates rarely change, Tier 3 evolves with framework
4. **Reuse potential**: Tier 1 crates can be used in non-Rustratify projects

### Why Not Domain-Based Organization?

Alternative: Group by domain (validation, persistence, networking)
- **Rejected**: Domain boundaries don't reflect dependency relationships
- Cross-domain features would still need careful dependency management
- Coupling-based approach makes dependency graph explicit

### Why Not Feature-Flag Approach?

Alternative: Keep monolithic crate with feature flags
- **Pros**: Simpler maintenance, single version
- **Cons**: All features compiled together, harder to use standalone
- **Decision**: Use workspaces for better separation, but keep feature flags for optional Tier 1 crates

## Consequences

### Positive

- **Standalone usability**: Tier 1 crates can be used without the framework
- **Faster compile times**: Users only compile what they need
- **Clear dependencies**: Dependency graph matches conceptual tiers
- **Independent versioning**: Tier 1 crates can have different release cycles
- **Smaller footprint**: Minimal applications don't pull entire framework

### Negative

- **More maintenance**: Multiple CHANGELOGs, versions, releases
- **Coordination overhead**: Need to ensure version compatibility
- **Discovery complexity**: Users must know which crate to use
- **Breaking changes**: Changes to shared types affect multiple crates

### Mitigation Strategies

1. **Shared types crate**: Create `rustratify-common` for shared error types
2. **Version locking**: Use workspace inheritance for common dependencies
3. **Main crate facade**: `rustratify` re-exports everything for simple usage
4. **Documentation**: Clear guide on when to use individual crates vs. main crate

## Implementation Plan

1. Create workspace structure
2. Extract Tier 1 crates (starting with validation, cache, DI)
3. Extract Tier 2 crates
4. Update main crate to re-export
5. Update documentation and examples
6. Release strategy: Coordinate v2.1.0 across all crates

## Alternatives Considered

### Alternative 1: Keep Monolithic
**Decision**: Rejected - no standalone usage possible

### Alternative 2: One Crate Per Feature
**Decision**: Rejected - too granular, maintenance overhead

### Alternative 3: Core + Extensions
**Decision**: Partially adopted - Tier 3 is "core", Tier 1 is "extensions"

## References

- [Cargo Workspaces](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html)
- [Tokio Workspace Structure](https://github.com/tokio-rs/tokio) - Similar pattern
- [SEA Architecture](../architecture.md) - Our 5-layer design

## Revision History

- 2025-12-21: Initial version (ADR-001)
