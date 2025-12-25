# Rustratify Architecture

This document describes the Stratified Encapsulation Architecture (SEA) as implemented in Rustratify.

## Overview

Rustratify is a **framework** that provides SEA primitives for building modular Rust applications. It demonstrates the 5-layer SEA pattern and provides reusable components (Registry, Provider trait, stream utilities) for building SEA-compliant modules.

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
Domain-specific services that implement the full 5-layer SEA pattern:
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
├── common/           # L1: Foundation
│   ├── mod.rs        
│   ├── error.rs      # Error types
│   └── config.rs     # Config trait definitions
├── spi/              # L2: Service Provider Interface
│   ├── mod.rs
│   └── provider.rs   # Provider trait (extension point)
├── api/              # L3: API Contracts
│   └── mod.rs        # Trait contracts (currently has Example trait)
├── core/             # L4: Implementation
│   ├── mod.rs
│   ├── config.rs     # DefaultConfig implementation
│   ├── registry.rs   # Registry implementation
│   └── stream.rs     # Stream utilities
└── lib.rs            # L5: Facade (re-exports)
```

## Layer Semantics

### L1: Common (Foundation)
**Purpose**: Shared foundation types  
**Contains**: Error types, config trait definitions  
**Dependencies**: External crates only  
**Visibility**: `pub` via facade  

**Key Types**:
- `RustratifyError`, `ProviderError`, `RegistryError`
- `Config`, `FileConfig`, `MergeableConfig` traits

### L2: SPI (Service Provider Interface)
**Purpose**: Extension points for external implementations
**Key Principle**: **Extensibility through SPI**
**Contains**: Provider trait
**Dependencies**: L1 (common)
**Visibility**: `pub` via facade
**Optional**: Not all modules need SPI

**What is Extensibility through SPI?**
SPI allows **multiple implementations** of the same interface, enabling:
- Third parties to add new backends (EnvProvider, AwsProvider, VaultProvider)
- Runtime swapping of implementations (Git vs Mercurial)
- Plugin systems without modifying core code

**Who implements**: System extenders, third parties
**Who uses**: Core layer (L4)

**Key Types**:
- `Provider` trait - Allows external code to extend framework
- `ProviderExt` - Extension methods for providers

**Example**: `trait SecretProvider` with implementations for Env, AWS, Vault, etc.

### L3: API (Consumer Contracts)
**Purpose**: Trait contracts that Core implements
**Key Principle**: **Abstraction through API**
**Contains**: ONLY trait definitions
**Dependencies**: L1 (common)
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
Concrete types, structs, and functions belong in Core (L4).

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

### L4: Core (Implementation)
**Purpose**: ALL concrete implementations  
**Contains**: Registry, DefaultConfig, stream utilities  
**Dependencies**: L1, L2, L3  
**Visibility**: `pub` (for facade re-export) but NOT directly exposed  

**Key Types**:
- `Registry<P>` - Provider registry with type safety
- `DefaultConfig` - Default configuration implementation
- `EventStream<T>`, `EventSender<T>`, `create_stream()`

**Critical**: Consumers NEVER import from `core` directly.
All access is through the facade (lib.rs).

### L5: Facade (Public API)
**Purpose**: Single entry point for consumers  
**Implementation**: lib.rs  
**Contains**: Re-exports from core  
**Dependencies**: L4 (transitively all)  

## Dependency Rules

| Layer | Depends On | Exports To |
|-------|------------|------------|
| L1 Common | External only | All |
| L2 SPI | L1 | All |
| L3 API | L1 | L4, L5 |
| L4 Core | L1, L2, L3 | L5 only |
| L5 Facade | L4 | **Consumers** |

**Enforcement**: Rust's module system enforces these rules.
Core is `pub` but not included in facade's module tree directly.

## SPI vs API: Key Differences

Understanding the distinction between SPI and API is critical to SEA architecture:

| Aspect | SPI (L2) | API (L3) |
|--------|----------|----------|
| **Purpose** | Extensibility | Abstraction |
| **Implementations** | Many (Env, AWS, Vault) | One (Service impl) |
| **Who implements** | System extenders, third parties | Core developers |
| **Who uses** | Core layer (L4) | Application code |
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
