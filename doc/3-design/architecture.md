# Rustratify Architecture

This document describes the Stratified Encapsulation Architecture (SEA) as implemented in Rustratify.

## Overview

Rustratify is a **framework** that provides SEA primitives for building modular Rust applications. It demonstrates the 4-layer SEA pattern and provides reusable components (Registry, Provider trait, stream utilities) for building SEA-compliant modules.

---

## The Infrastructure Rule

> **Rustratify defines STRUCTURE, not infrastructure.**

This is the most important architectural principle. Rustratify provides architectural patterns only. All cross-cutting infrastructure concerns MUST be delegated to Rustboot.

### Rustratify Contains (Architecture Only)

| Component | Purpose | Layer |
|-----------|---------|-------|
| `Provider` trait | Extension point pattern | SPI |
| `AsyncProvider` trait | Async extension pattern | SPI |
| `Registry<P>` | Provider management | Core |
| Error enums | Domain error modeling | Core |
| Stream re-exports | From rustboot-streams | Core |

### Rustratify MUST NOT Contain

| Violation | Correct Location | Reason |
|-----------|------------------|--------|
| `#[instrument]`, `tracing::*` | rustboot-observability | Observability is infrastructure |
| `tokio::time::timeout()` | rustboot-resilience | Resilience is infrastructure |
| Retry/circuit breaker logic | rustboot-resilience | Resilience is infrastructure |
| `From<io::Error>` impls | Application code | Error conversion is infrastructure |
| Cache implementations | rustboot-cache | Caching is infrastructure |
| Validation decorators | rustboot-validation | Validation is infrastructure |
| File I/O helpers | rustboot-fileio | I/O is infrastructure |
| HTTP utilities | rustboot-http | Networking is infrastructure |

### How to Check Compliance

Ask: "Is this code about *how to structure* a module, or *how to do something*?"

- **Structure** (Rustratify): Provider trait, Registry, layer patterns
- **Doing** (Rustboot): Logging, retrying, caching, validating, file handling

---

## SEA Specializations vs Rustboot Utilities

**Critical Architectural Principle**: Not all code belongs in a SEA specialization.

### Quick Decision Guide

```
Is it a domain-specific service?
├─ YES → SEA Specialization (swe-*)
│         Examples: LLM service, doc scanner, test generator
│         Structure: Full 5-layer SEA pattern
│
└─ NO → Is it foundational utility code?
         ├─ YES → Rustboot (rustboot-*)
         │         Examples: JSON parsing, file I/O, caching
         │         Structure: Simple library crate
         │
         └─ NO → ⚠️ Common/Utils Antipattern
                   AVOID: Don't create catch-all utility crates
```

### SEA Specializations (swe-*)
Domain-specific services that implement the full 4-layer SEA pattern:
- `swe-llm/` - LLM operations and memory management
- `swe-docscan/` - Document scanning and compliance checking
- `swe-terminal/` - Terminal emulation and interaction
- `swe-testgen/` - Test generation from code analysis

### Rustboot Utilities (rustboot-*)
Foundational utilities usable across any Rust project:
- `rustboot-serialization/` - JSON, MessagePack, CSV, YAML serialization
- `rustboot-parsing/` - Document parsing and analysis (Markdown, etc.)
- `rustboot-validation/` - Data validation utilities
- `rustboot-cache/` - Caching abstractions

**For complete details**, see **[ADR-002: SEA vs Rustboot Separation](./3-design/adr/002-sea-vs-rustboot-separation.md)**

## Current Structure

```
rustratify/src/
├── spi/              # L1: Service Provider Interface (Foundation)
│   ├── mod.rs
│   ├── provider.rs   # Provider trait (extension point)
│   └── async_provider.rs  # AsyncProvider trait
├── api/              # L2: API Contracts
│   └── mod.rs        # Service trait contracts
├── core/             # L3: Implementation
│   ├── mod.rs
│   ├── error/        # Error type definitions
│   ├── registry.rs   # Registry implementation
│   └── stream.rs     # Stream re-exports from rustboot
└── lib.rs            # L4: Facade (re-exports)
```

## Layer Semantics

### L1: SPI (Service Provider Interface + Foundation)
**Purpose**: Extension points AND shared foundation types
**Key Principle**: **Extensibility through SPI**
**Contains**: Provider traits, shared types, error definitions
**Dependencies**: External crates only
**Visibility**: `pub` via facade

**What is Extensibility through SPI?**
SPI allows **multiple implementations** of the same interface, enabling:
- Third parties to add new backends (EnvProvider, AwsProvider, VaultProvider)
- Runtime swapping of implementations (Git vs Mercurial)
- Plugin systems without modifying core code

**Who implements**: System extenders, third parties
**Who uses**: Core layer (L3)

**Key Types**:
- `Provider` trait - Sync extension point
- `AsyncProvider` trait - Async extension point
- `ProviderError`, `RegistryError` - Domain errors (types only, no conversion logic)

**Example**: `trait SecretProvider` with implementations for Env, AWS, Vault, etc.

### L2: API (Consumer Contracts)
**Purpose**: Trait contracts that Core implements
**Key Principle**: **Abstraction through API**
**Contains**: ONLY trait definitions
**Dependencies**: L1 (SPI)
**Visibility**: `pub` via facade

**What is Abstraction through API?**
API provides a **clean, stable interface** for consumers, enabling:
- High-level operations that hide implementation complexity
- Async wrappers over sync provider implementations
- Convenience methods (get_many, validate, refresh)
- Internal refactoring without breaking consumer code

**Who implements**: Core developers (usually **one** implementation)
**Who uses**: Application code, end users

**Important**: This layer contains contracts, NOT implementations.
Concrete types, structs, and functions belong in Core (L3).

**Example**: `trait SecretService` providing async operations that delegate to multiple `SecretProvider` implementations

**Example Pattern**:
```rust
// In api/mod.rs
pub trait Executor {
    fn execute(&self) -> Result<Output>;
}

// In core/executor.rs
pub struct DefaultExecutor { ... }
impl Executor for DefaultExecutor { ... }

// In lib.rs (facade)
pub use core::DefaultExecutor;
```

### L3: Core (Implementation)
**Purpose**: ALL concrete implementations
**Contains**: Registry, stream re-exports (from rustboot-streams)
**Dependencies**: L1, L2
**Visibility**: `pub` (for facade re-export) but NOT directly exposed

**Key Types**:
- `Registry<P>` - Provider registry with type safety
- `EventStream<T>`, `EventSender<T>`, `create_stream()` - Re-exported from rustboot-streams

**Critical**: Consumers NEVER import from `core` directly.
All access is through the facade (lib.rs).

**Infrastructure Note**: Core contains NO infrastructure code. No tracing, no timeouts, no caching. Only architectural patterns.

### L4: Facade (Public API)
**Purpose**: Single entry point for consumers
**Implementation**: lib.rs
**Contains**: Re-exports from core
**Dependencies**: L3 (transitively all)  

## Dependency Rules

| Layer | Depends On | Exports To |
|-------|------------|------------|
| L1 SPI | External only | All |
| L2 API | L1 | L3, L4 |
| L3 Core | L1, L2 | L4 only |
| L4 Facade | L3 | **Consumers** |

**Enforcement**: Rust's module system enforces these rules.
Core is `pub` but not included in facade's module tree directly.

## SPI vs API: Key Differences

Understanding the distinction between SPI and API is critical to SEA architecture:

| Aspect | SPI (L1) | API (L2) |
|--------|----------|----------|
| **Purpose** | Extensibility | Abstraction |
| **Implementations** | Many (Env, AWS, Vault) | One (Service impl) |
| **Who implements** | System extenders, third parties | Core developers |
| **Who uses** | Core layer (L3) | Application code |
| **Goal** | Add new backends | Clean consumer interface |
| **Pattern** | Many-to-one (many providers → one core) | One-to-many (one service → many consumers) |
| **Typical style** | Synchronous, low-level | Asynchronous, high-level |
| **Example** | `trait SecretProvider` | `trait SecretService` |

### Example Flow

```
Application Code
    ↓ uses
API (SecretService)           ← Abstraction: Clean async interface
    ↓ delegates to
CORE (Business Logic)         ← Aggregation, priority, caching
    ↓ uses
SPI (SecretProvider)          ← Extensibility: Plugin points
    ↓ implemented by
Providers (Env, AWS, Vault)   ← Multiple implementations
```

### When to Use SPI

✅ **Use SPI** when you need:
- Multiple ways to do the same thing (Git vs Mercurial)
- Users to add their own implementations
- Runtime swapping of implementations
- A plugin system

❌ **Don't use SPI** when:
- Only one implementation will ever exist
- Simple utility functions (JSON parsing, file I/O)
- No need for extensibility

### When to Use API

✅ **Use API** when you need:
- Clean interface for consumers
- High-level convenience operations
- Async wrapper over sync implementations
- Hiding implementation complexity

❌ **Don't use API** when:
- SPI alone is sufficient
- No need for abstraction layer
- Direct provider access is desired

## Benefits

1. **Consumer Isolation**: Consumers only see facade
2. **API Stability**: Internal refactoring doesn't break consumers
3. **Extensibility through SPI**: Allows external providers and plugin systems
4. **Abstraction through API**: Clean, high-level interface for consumers
5. **Clear Contracts**: API layer defines what Core must deliver
6. **Compile-time Enforcement**: Dependencies verified by compiler

## Usage Example

```rust
// Consumer code - imports from facade only
use rustratify::prelude::*;

// Use framework-provided concrete types (from Core)
let mut registry = Registry::new();
let config = DefaultConfig::new();

// Implement extension point (from SPI)
#[derive(Debug)]
struct MyProvider;

impl Provider for MyProvider {
    fn name(&self) -> &str { "my-provider" }
    fn as_any(&self) -> &dyn Any { self }
}

registry.register(Box::new(MyProvider));
```

## Rustratify as a Framework

Rustratify provides:
- **SPI**: `Provider` trait for extensibility
- **API**: Pattern for defining contracts (Example trait)
- **Core**: Registry, streams, DefaultConfig implementations
- **Facade**: Clean public API surface

Users can:
1. Use framework components (Registry, streams) 
2. Implement `Provider` to extend functionality
3. Define their own API traits following the pattern
4. Build SEA-compliant modules using these primitives
