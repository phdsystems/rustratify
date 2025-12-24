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

**For complete details**, see **[ADR-002: SEA vs Rustboot Separation](../docs/3-design/adr/002-sea-vs-rustboot-separation.md)**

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
**Contains**: Provider trait  
**Dependencies**: L1 (common)  
**Visibility**: `pub` via facade  
**Optional**: Not all modules need SPI

**Key Types**:
- `Provider` trait - Allows external code to extend framework
- `ProviderExt` - Extension methods for providers

### L3: API (Consumer Contracts)
**Purpose**: Trait contracts that Core implements  
**Contains**: ONLY trait definitions  
**Dependencies**: L1 (common)  
**Visibility**: `pub` via facade  

**Important**: This layer contains contracts, NOT implementations.
Concrete types, structs, and functions belong in Core (L4).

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

## Benefits

1. **Consumer Isolation**: Consumers only see facade
2. **API Stability**: Internal refactoring doesn't break consumers
3. **Extensibility**: SPI allows external providers
4. **Clear Contracts**: API layer defines what Core must deliver
5. **Compile-time Enforcement**: Dependencies verified by compiler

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
