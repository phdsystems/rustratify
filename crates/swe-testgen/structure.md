# SWE TestGen - SEA Pattern Structure

This document describes the complete structure of the swe-testgen crate following the Stratified Encapsulation Architecture (SEA) pattern.

## Created Structure

```
/home/adentic/swe-studio/crates/swe-testgen/
├── Cargo.toml                              # Workspace root configuration
├── README.md                               # Main documentation
├── STRUCTURE.md                            # This file
│
├── swe-testgen-common/                     # Layer 1: Common
│   ├── Cargo.toml                          # [internal = true]
│   └── src/
│       └── lib.rs                          # Shared types, models, errors
│
├── swe-testgen-spi/                        # Layer 2: SPI (Service Provider Interface)
│   ├── Cargo.toml                          # [internal = true]
│   └── src/
│       └── lib.rs                          # Traits: LanguageParser, TestGenerator, FrameworkTemplate
│
├── swe-testgen-api/                        # Layer 3: API (Internal Contracts)
│   ├── Cargo.toml                          # [internal = true]
│   └── src/
│       └── lib.rs                          # Service interfaces and registries
│
├── swe-testgen-core/                       # Layer 4: Core (Implementation)
│   ├── Cargo.toml                          # [internal = true]
│   └── src/
│       ├── lib.rs                          # Main service implementation
│       ├── parsers/
│       │   └── mod.rs                      # Language parser implementations
│       ├── generators/
│       │   └── mod.rs                      # Test generator implementations
│       ├── templates/
│       │   └── mod.rs                      # Framework template implementations
│       └── registry/
│           └── mod.rs                      # Registry implementations
│
└── swe-testgen/                            # Layer 5: Facade (PUBLIC API)
    ├── Cargo.toml                          # [public = true] - ONLY public crate
    ├── src/
    │   └── lib.rs                          # TestGen facade + builder pattern
    └── examples/
        └── basic_usage.rs                  # Usage example

```

## Layer Responsibilities

### Layer 1: Common (`swe-testgen-common`)
- **Purpose**: Foundation layer with shared types
- **Contains**:
  - `GenerateTestsRequest` - Request configuration
  - `GeneratedTest` - Test result
  - `TestType` enum - Unit, Integration, E2E, Performance
  - `TestGenError` - Error types
- **Dependencies**: None (only external: serde, thiserror)
- **Visibility**: Internal

### Layer 2: SPI (`swe-testgen-spi`)
- **Purpose**: Extension points and plugin contracts
- **Contains**:
  - `LanguageParser` trait - Add language support
  - `TestGenerator` trait - Custom generation strategies
  - `FrameworkTemplate` trait - Test framework templates
  - Supporting types: `SyntaxTree`, `FunctionInfo`, `ClassInfo`, etc.
- **Dependencies**: `swe-testgen-common`
- **Visibility**: Internal

### Layer 3: API (`swe-testgen-api`)
- **Purpose**: Internal service contracts
- **Contains**:
  - `TestGenerationService` trait - Main service interface
  - `ParserRegistry` trait - Language parser registry
  - `GeneratorRegistry` trait - Test generator registry
  - `TemplateRegistry` trait - Framework template registry
  - Response types: `GenerateTestsResponse`, `AnalysisResult`
- **Dependencies**: `swe-testgen-common`, `swe-testgen-spi`
- **Visibility**: Internal

### Layer 4: Core (`swe-testgen-core`)
- **Purpose**: Implementation of all interfaces
- **Contains**:
  - `TestGenerationServiceImpl` - Service implementation
  - `DefaultParserRegistry` - Parser registry
  - `DefaultGeneratorRegistry` - Generator registry
  - `DefaultTemplateRegistry` - Template registry
  - Parser implementations (tree-sitter based)
  - Generator implementations
  - Template implementations
- **Dependencies**: `swe-testgen-common`, `swe-testgen-spi`, `swe-testgen-api`
- **Features**: `typescript`, `python`, `rust`, `all-languages`
- **Visibility**: Internal (exports only to facade)

### Layer 5: Facade (`swe-testgen`)
- **Purpose**: Simplified public API
- **Contains**:
  - `TestGen` - Main entry point with static methods
  - `TestGenBuilder` - Fluent configuration builder
  - Re-exports of commonly needed types
- **Dependencies**: All layers
- **Visibility**: **PUBLIC** - Only crate consumers should use
- **Features**: Pass-through to core features

## Dependency Flow

```
        swe-testgen (Facade)
              │
        ┌─────┴─────┐
        │           │
   swe-testgen-api  swe-testgen-core ──▶ swe-testgen-spi
        │                   │                    │
        └─────────┬─────────┘                    │
                  │                              │
            swe-testgen-common ◀─────────────────┘
```

This follows the SEA pattern's prescribed dependency structure where:
- Common is the foundation (no dependencies)
- SPI depends on Common
- API depends on Common and SPI
- Core depends on Common, SPI, and API
- Facade depends on all layers but presents a simplified interface

## Key Features

### 1. Consumer Isolation
Only the `swe-testgen` crate is meant for external consumption. All other crates are marked as `internal = true` in their metadata.

### 2. Feature Flags
Language support is controlled via features:
```toml
[dependencies]
swe-testgen = { path = "...", features = ["all-languages"] }
```

Available features:
- `typescript` (default)
- `python` (default)
- `rust`
- `all-languages`

### 3. Builder Pattern
Fluent API for configuration:
```rust
TestGen::builder("src/lib.rs")
    .test_type(TestType::Unit)
    .coverage_target(90)
    .include_edge_cases(true)
    .generate()
    .await?
```

### 4. Simple Default Usage
```rust
TestGen::generate("src/lib.rs").await?
```

## Build Verification

```bash
# Build entire workspace
cargo build --workspace

# Build only public facade
cargo build -p swe-testgen

# Build with all features
cargo build -p swe-testgen --features all-languages

# Run example
cargo run --example basic_usage -p swe-testgen
```

## Implementation Status

### ✅ Completed
- [x] Workspace structure
- [x] All 5 layers created
- [x] Common types and errors
- [x] SPI trait definitions
- [x] API service interfaces
- [x] Core service implementation skeleton
- [x] Registry implementations
- [x] Facade with builder pattern
- [x] Example code
- [x] Documentation
- [x] Builds successfully

### 🚧 To Be Implemented
- [ ] Actual tree-sitter parser implementations
- [ ] AI-powered test generation logic
- [ ] Framework template rendering
- [ ] Coverage calculation
- [ ] File analysis implementation
- [ ] Unit tests
- [ ] Integration tests
- [ ] Additional examples

## Files Created

Total: 17 files

### Configuration Files (6)
- `/home/adentic/swe-studio/crates/swe-testgen/Cargo.toml`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-common/Cargo.toml`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-spi/Cargo.toml`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-api/Cargo.toml`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-core/Cargo.toml`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen/Cargo.toml`

### Source Files (8)
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-common/src/lib.rs`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-spi/src/lib.rs`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-api/src/lib.rs`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-core/src/lib.rs`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-core/src/parsers/mod.rs`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-core/src/generators/mod.rs`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-core/src/templates/mod.rs`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-core/src/registry/mod.rs`
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen/src/lib.rs`

### Examples (1)
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen/examples/basic_usage.rs`

### Documentation (3)
- `/home/adentic/swe-studio/crates/swe-testgen/README.md`
- `/home/adentic/swe-studio/crates/swe-testgen/STRUCTURE.md` (this file)

## SEA Pattern Compliance

| SEA Principle | Implementation | Status |
|---------------|----------------|--------|
| P1. Enforced hiding | `pub(crate)` + internal metadata + publish control | ✅ |
| P2. Layered responsibility | 5 distinct crates with clear roles | ✅ |
| P3. Extension without modification | Trait-based SPI with registries | ✅ |
| P4. Flexible scaling | Workspace structure supports nesting | ✅ |
| P5. Consumer simplicity | Single facade crate with builder pattern | ✅ |

## Reference Documentation

- [SEA Pattern for Rust](../../doc/3-design/sea-pattern-rust.md)
- [SWE TestGen Branding](../../doc/3-design/testing/branding.md)
- [SEA Pattern Research Paper](../../swe-framework/adentic-se/llm/llm-provider/doc/papers/sea-pattern-research-paper.md)

---

**Created**: 2025-12-16
**Pattern**: Stratified Encapsulation Architecture (SEA)
**Tagline**: "From code to coverage, automatically"
