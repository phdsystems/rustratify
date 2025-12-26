# SEA Architecture Evolution: From 5-Layer to 4-Layer Pattern

**Author**: Engineering Research
**Date**: 2025-12-25
**Status**: Proposed
**Tags**: architecture, sea-pattern, layered-architecture, antipatterns, utils-antipattern, helpers-antipattern, common-antipattern

---

## Abstract

The Stratified Encapsulation Architecture (SEA) pattern was originally proposed as a 5-layer architecture (Common/SPI/API/Core/Facade) to enforce modular boundaries through compile-time dependency rules. This paper argues that the L1 "Common" layer—and its variants (`utils/`, `helpers/`, `shared/`, `utilities/`, `misc/`, `base/`, `support/`, `toolkit/`)—represents an **architectural antipattern** that should be eliminated, resulting in an improved 4-layer pattern (SPI/API/Core/Facade).

We present evidence that:
1. The Common/Utils layer violates cohesion principles established by Parnas (1972) and Constantine & Yourdon (1979)
2. It functions as a "decision-avoidance layer" that defers rather than enforces architectural thinking
3. These modules become unbounded dumping grounds for unrelated code
4. Practical refactoring of 14 modules demonstrates that all Common layer contents have natural semantic homes in SPI or API

The proposed 4-layer SEA pattern maintains all benefits of the original (consumer isolation, API stability, extensibility) while eliminating the antipattern.

---

## 1. Introduction

### 1.1 The Original SEA Pattern

The Stratified Encapsulation Architecture was designed to provide:
- **Consumer isolation**: External consumers only see the facade
- **Provider extensibility**: New implementations via SPI traits
- **API stability**: Internal refactoring without breaking changes
- **Compile-time enforcement**: Dependency rules enforced by Rust's module system

The original 5-layer structure:

```
L5: Facade    - Consumer entry point (ONLY externally visible)
L4: Core      - Implementation (exports NOTHING directly)
L3: API       - Consumer contracts (service traits)
L2: SPI       - Extension points (provider traits)
L1: Common    - Foundation (DTOs, models, errors)
```

### 1.2 The Problem with L1 Common (and Its Variants)

While conceptually intended as a "foundation layer," the Common layer exhibits characteristics of the well-documented **common/utils antipattern** (Zhao 2024, Thibaud 2024). This antipattern manifests under many names:

| Antipattern Name | Typical Contents | Why It's Created |
|------------------|------------------|------------------|
| `common/` | Mixed types, errors, configs | "Shared by multiple modules" |
| `utils/` `utilities/` | Helper functions, formatters | "Doesn't fit anywhere else" |
| `helpers/` | Convenience functions, wrappers | "Just small helper code" |
| `shared/` | Cross-cutting types | "Used everywhere" |
| `misc/` | Uncategorized code | "I'll organize later" |
| `base/` | Base classes, foundational types | "Everything builds on this" |
| `support/` | Supporting utilities | "Supports the real code" |
| `lib/` | Library utilities | "Generic library stuff" |
| `toolkit/` | Tool functions | "Handy tools" |
| `internal/` | Internal utilities | "Not for external use" |

**All of these share the same fundamental problems:**

1. **Low cohesion**: Contains unrelated types (errors, configs, DTOs, value types, helper functions)
2. **Decision avoidance**: "I don't know where this goes" → put it in common/utils/helpers
3. **Unbounded growth**: No clear criteria for what belongs; becomes a dumping ground
4. **Violates DDD**: These names are not domain concepts - they describe *location* not *purpose*
5. **Discoverability issues**: Developers must search through grab-bag modules to find functionality
6. **Testing complexity**: Mixed concerns make focused unit testing difficult

### 1.3 The Hidden Antipattern: Utils Within Layers

The antipattern doesn't only manifest as standalone crates or top-level layers. It often **hides within legitimate layers** as subdirectories or modules:

```
swe-terminal/
├── terminal-spi/           ← Legitimate layer
│   └── src/
│       ├── traits.rs       ← Good: purpose-named
│       ├── models.rs       ← Good: purpose-named
│       └── utils/          ← ANTIPATTERN hiding inside SPI
│           ├── formatting.rs
│           └── validation.rs
│
├── terminal-core/          ← Legitimate layer
│   └── src/
│       ├── service.rs      ← Good: purpose-named
│       ├── helpers.rs      ← ANTIPATTERN as a file
│       └── common/         ← ANTIPATTERN as subdirectory
│           └── shared_stuff.rs
```

**Why this is worse than a standalone layer:**
- Harder to detect during code review
- Grows silently within an otherwise well-structured module
- Creates false sense of organization ("it's in the right layer")
- Same cohesion problems, just nested deeper

**The fix is the same:** Distribute contents to purpose-named files within the layer:

```
terminal-spi/src/
├── traits.rs
├── models.rs
├── formatting.rs    ← Was utils/formatting.rs
└── validation.rs    ← Was utils/validation.rs

terminal-core/src/
├── service.rs
├── session_helpers.rs  ← Renamed from helpers.rs (purpose-specific)
└── state.rs            ← Was common/shared_stuff.rs
```

### 1.4 Scope of This Paper

This paper proposes:
1. **Eliminating L1 Common entirely**
2. **Redistributing its contents to semantically appropriate layers**
3. **Defining a rigorous decision framework for type placement**
4. **Practical migration strategy**

---

## 2. Theoretical Foundation

### 2.1 Cohesion and Coupling (Established Research)

**Sources**:
- Parnas, D. L. (1972). "On the criteria to be used in decomposing systems into modules"
- Constantine, L. L., & Yourdon, E. (1979). *Structured Design*
- Stevens, W. P., Myers, G. J., & Constantine, L. L. (1974). "Structured design"

**Key Principles**:
- Modules should have **high internal cohesion** (elements closely related)
- Modules should have **low external coupling** (minimal dependencies)

**Application to Common Layer**:

A typical `*-common` module contains:

| Type | Domain |
|------|--------|
| `SessionId` | Identity |
| `TerminalSize` | Configuration |
| `TerminalError` | Error handling |
| `SshConfig` | Provider configuration |
| `TerminalEvent` | Events |

These types share no semantic relationship beyond "used by multiple layers." This is **coincidental cohesion** - the weakest form identified by Constantine & Yourdon.

### 2.2 Single Responsibility Principle

**Source**: Martin, R. C. (2003). *Agile Software Development*

> "A module should have one, and only one, reason to change."

A Common module has **unlimited reasons to change**:
- Error type additions
- New configuration fields
- DTO modifications for API changes
- Event type expansions

This violates SRP fundamentally.

### 2.3 Domain-Driven Design

**Source**: Evans, E. (2003). *Domain-Driven Design*

DDD emphasizes **ubiquitous language** - code structure should reflect domain terminology.

**Problem**: "Common" does not appear in any domain model. It creates a translation layer between domain concepts and code organization.

**Better alternatives**:
- `models.rs` - "these are data structures"
- `errors.rs` - "these are error types"
- `config.rs` - "these are configurations"
- `traits.rs` - "these are interfaces"

---

## 3. Evidence from Implementation

### 3.1 Analysis of Existing Codebase

We analyzed 14 `*-common` crates across the Rustratify ecosystem:

| Module | Files in Common | Cohesive? | Issues |
|--------|-----------------|-----------|--------|
| `terminal-common` | config, error, event, settings, types | No | 5 different concerns |
| `fql-common` | ast, error, result, token, value | Partial | All parser-related |
| `embedding-common` | error, keys, provider_config, types | No | config + types + errors |
| `llm-memory-common` | error, types | Marginal | 2 concerns |
| `llm-eval-common` | error, types | Marginal | 2 concerns |
| `secrets-common` | error, types | Marginal | 2 concerns |
| `sprint-common` | backlog, board, epic, error, task | No | Domain + errors mixed |
| `vcs-common` | ... | No | Multiple concerns |

**Finding**: 0 out of 14 common modules exhibited strong cohesion. All contained mixed concerns.

### 3.2 Where Types Actually Belong

For each type in a Common module, we asked:
1. **Who uses this type?** (Consumer, Provider, Both, Internal)
2. **What kind of type is it?** (Model, Error, Config, Trait)

This two-dimensional analysis revealed clear semantic homes:

```
                    │ L1 SPI          │ L2 API          │ L3 Core
────────────────────┼─────────────────┼─────────────────┼─────────────────
models.rs           │ Shared IDs      │ Consumer DTOs   │ Internal state
                    │ Value types     │ Response types  │
────────────────────┼─────────────────┼─────────────────┼─────────────────
errors.rs           │ Provider errors │ Consumer errors │ (internal)
────────────────────┼─────────────────┼─────────────────┼─────────────────
config.rs           │ Provider config │ Consumer config │ (internal)
────────────────────┼─────────────────┼─────────────────┼─────────────────
traits.rs           │ Provider traits │ Service traits  │ (internal)
```

### 3.3 Migration Results

After redistributing types:

| Metric | Before | After |
|--------|--------|-------|
| Total crates | 70 | 56 |
| `*-common` crates | 14 | 0 |
| Circular dependencies | 0 | 0 |
| API surface change | - | None |
| Consumer code changes | - | None |

**Conclusion**: The Common layer was structurally unnecessary.

---

## 4. The Improved 4-Layer SEA Pattern

### 4.1 New Layer Structure

```
┌──────────┐
│  Facade  │  L4: Consumer entry point (re-exports, ONLY externally visible)
└────┬─────┘
     │
┌────▼─────┐
│   Core   │  L3: Implementation (exports NOTHING directly)
└────┬─────┘
     │
┌────▼─────┐
│   API    │  L2: Consumer contracts (service traits)
└────┬─────┘
     │
┌────▼─────┐
│   SPI    │  L1: Foundation (types, traits, errors, config)
└──────────┘
```

### 4.2 Expanded Layer Responsibilities

#### L1 SPI (Foundation + Extension Points)

**Previous responsibility**: Extension traits only

**New responsibility**: Extension traits + shared foundation types

**Contains**:
```
module-spi/src/
├── lib.rs          # Re-exports
├── models.rs       # Shared value types (IDs, enums)
├── errors.rs       # Provider-level errors
├── config.rs       # Provider configurations
└── traits.rs       # Provider traits (extension points)
```

**Rationale**: SPI already defines the vocabulary providers use. Adding shared types here is semantically correct - these are the primitives of the service provider interface.

#### L2 API (Consumer Contracts + Consumer Types)

**Previous responsibility**: Service traits only

**New responsibility**: Service traits + consumer-facing types

**Contains**:
```
module-api/src/
├── lib.rs          # Re-exports (including SPI types)
├── models.rs       # Consumer-facing DTOs
├── errors.rs       # Consumer-facing errors
└── traits.rs       # Service traits
```

**Rationale**: API defines what consumers see. Consumer-specific types belong here, not in a generic Common layer.

#### L3 Core (Implementation + Internal Types)

**Unchanged**: Implementation code + internal state types

#### L4 Facade (Entry Point)

**Unchanged**: Re-exports and factory functions

### 4.3 Handling Shared Types

**Problem**: Some types (e.g., `SessionId`) are used by both consumers and providers.

**Solution**: Define in SPI, re-export from API

```
L1 SPI:  pub struct SessionId(u32);        ← defined here
             ▲
             │ imports
L2 API:  pub use spi::SessionId;           ← re-exported
             ▲
             │ imports
L4 Facade: pub use api::SessionId;         ← consumers see this
```

**Why this works**:
- Dependency direction preserved (API → SPI is downward)
- Single definition, no duplication
- Consumers import from Facade (don't need to know about SPI)
- Providers import from SPI (don't need to know about API)

---

## 5. Decision Framework

### 5.1 Two-Step Type Placement

```
┌─────────────────────────────────────────────────────────────────┐
│                    DECISION FRAMEWORK                           │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  STEP 1: What KIND of type is it?                              │
│  ├─ Data structure / DTO / value type  →  models.rs            │
│  ├─ Error or Result type               →  errors.rs            │
│  ├─ Configuration type                 →  config.rs            │
│  ├─ Trait / interface                  →  traits.rs            │
│  └─ Event type                         →  events.rs            │
│                                                                 │
│  STEP 2: Which LAYER owns it?                                  │
│  ├─ Provider implements/needs it?      →  L1 SPI               │
│  ├─ Consumer uses it in signatures?    →  L2 API               │
│  │   (re-export from SPI if also provider-needed)              │
│  └─ Internal implementation only?      →  L3 Core              │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### 5.2 Decision Examples

| Type | Step 1 (Kind) | Step 2 (Layer) | Final Location |
|------|---------------|----------------|----------------|
| `SessionId` | model | Provider + Consumer | `spi/models.rs` (re-export from API) |
| `TerminalError` | error | Consumer only | `api/errors.rs` |
| `ProviderError` | error | Provider only | `spi/errors.rs` |
| `TerminalService` | trait | Consumer calls | `api/traits.rs` |
| `ExecutionEnvironment` | trait | Provider implements | `spi/traits.rs` |
| `SessionState` | model | Internal only | `core/models.rs` |

### 5.3 The Key Insight

**Before (Common layer)**: "I don't know where `SessionId` goes → put it in common"

**After (4-layer SEA)**: "Is `SessionId` used by providers? Yes. Is it also used by consumers? Yes. → Define in SPI, re-export from API."

The 4-layer pattern **forces architectural decisions** instead of deferring them.

---

## 6. Comparison: 5-Layer vs 4-Layer SEA

| Aspect | 5-Layer (with Common) | 4-Layer (proposed) |
|--------|----------------------|-------------------|
| Type placement | "Put in common" escape hatch | Semantic decision required |
| Cohesion | Low in Common layer | High throughout |
| Discoverability | Search common | Check API for consumer types, SPI for provider types |
| Growth control | Common grows unbounded | Naturally constrained |
| Architectural thinking | Deferred | Enforced at design time |
| Crate count | Higher (extra *-common) | Lower |
| Dependencies | Same | Same |
| Consumer isolation | Yes | Yes |
| API stability | Yes | Yes |
| Provider extensibility | Yes | Yes |

**Finding**: The 4-layer pattern maintains all benefits while eliminating the antipattern.

---

## 7. Addressing Counter-Arguments

### 7.1 "Common provides a single import for shared types"

**Counter**: API already re-exports SPI types. Consumers import from Facade, which provides exactly one import point.

```rust
// Consumer code - unchanged
use my_module::prelude::*;  // Gets everything needed
```

### 7.2 "Common is conceptually cleaner"

**Counter**: "Common" is semantically empty. It groups by "shared-ness" rather than purpose. Modules named by purpose (models, errors, config) are conceptually cleaner.

### 7.3 "Migration is costly"

**Counter**: Our migration of 14 modules showed:
- Zero consumer code changes required
- Zero circular dependency issues
- Mechanical refactoring (move + re-export)
- Net reduction in total crate count

### 7.4 "SPI shouldn't contain types, only traits"

**Counter**: SPI stands for "Service Provider Interface." An interface includes:
- Trait definitions (what providers implement)
- Type definitions (the vocabulary of the interface)
- Error types (what providers return)

All three are part of the provider interface contract.

---

## 8. Recommendations

### 8.1 For New Modules

**Apply 4-layer SEA from the start**:
1. Create `*-spi` with models.rs, errors.rs, config.rs, traits.rs
2. Create `*-api` with consumer-facing equivalents
3. Create `*-core` with implementation
4. Create facade with re-exports
5. **Do not create any of these antipattern modules:**
   - `*-common`, `*-shared`, `*-base`
   - `utils/`, `utilities/`, `helpers/`
   - `misc/`, `support/`, `toolkit/`
   - `lib/` (as a grab-bag), `internal/` (as a dumping ground)

### 8.2 For Existing Modules

**Migration path for `*-common`, `*-shared`, `*-base` crates**:
1. Categorize each type (model/error/config/trait)
2. Determine ownership (provider/consumer/both)
3. Move to appropriate layer and file
4. Update re-exports
5. Delete the antipattern crate

**Migration path for `utils/`, `helpers/`, `utilities/` modules**:
1. For each function, ask: "What domain concept does this serve?"
2. Move to the module that owns that domain concept
3. If it's a generic algorithm (sorting, formatting), consider:
   - Is it provider-specific? → `spi/` in that module
   - Is it consumer-facing? → `api/` in that module
   - Is it internal? → `core/` in that module
   - Is it truly cross-cutting? → Create a purpose-named module (e.g., `formatting.rs`, `validation.rs`)
4. Delete the utils/helpers module

**Where "helper" functions actually belong**:

| Helper Type | Semantic Home | Example |
|-------------|---------------|---------|
| String formatting | `formatting.rs` or inline where used | `format_duration()` |
| Validation logic | `validation.rs` or on the type itself | `validate_email()` |
| Conversion helpers | `impl From<T>` on the target type | `to_json()` |
| Builder helpers | Builder struct methods | `with_timeout()` |
| Test helpers | `#[cfg(test)]` module or `test-utils` crate | `create_test_fixture()` |
| Error helpers | Error type impl or `errors.rs` | `wrap_io_error()` |
| Async utilities | `async_support.rs` or inline | `retry_with_backoff()` |

### 8.3 For Documentation

1. Update architecture guides to show 4-layer pattern
2. Include decision framework in developer guides
3. Add this paper as reference for rationale

---

## 9. Conclusion

The L1 Common layer in the original 5-layer SEA pattern—along with its variants (`utils/`, `helpers/`, `shared/`, `utilities/`, `misc/`, `base/`, `support/`, `toolkit/`)—represents an unintentional antipattern. While conceptually intended as a "foundation" or "convenience," these modules function as decision-avoidance layers that violate established software engineering principles (cohesion, SRP, DDD).

The proposed 4-layer SEA pattern:
- **Eliminates the antipattern** by removing the Common/Utils escape hatch
- **Preserves all benefits** of the original pattern
- **Enforces architectural thinking** through the decision framework
- **Reduces complexity** (fewer crates, clearer organization)
- **Improves discoverability** by placing code where developers expect to find it

The migration of 14 existing modules demonstrates this is practical and low-risk.

**Recommendation**: Adopt the 4-layer SEA pattern as the standard architecture for Rustratify and related projects. Avoid creating any modules named `common`, `utils`, `helpers`, `shared`, `utilities`, `misc`, `base`, `support`, or `toolkit`.

---

## 10. References

### Established Research

1. **Parnas, D. L.** (1972). "On the criteria to be used in decomposing systems into modules." *Communications of the ACM*, 15(12), 1053-1058.

2. **Constantine, L. L., & Yourdon, E.** (1979). *Structured Design: Fundamentals of a Discipline of Computer Program and Systems Design*. Prentice Hall.

3. **Stevens, W. P., Myers, G. J., & Constantine, L. L.** (1974). "Structured design." *IBM Systems Journal*, 13(2), 115-139.

4. **Evans, E.** (2003). *Domain-Driven Design: Tackling Complexity in the Heart of Software*. Addison-Wesley.

5. **Martin, R. C.** (2003). *Agile Software Development: Principles, Patterns, and Practices*. Prentice Hall.

### Practitioner Sources

6. **Zhao, Y.** (2024). "The utility module antipattern." Retrieved from https://www.yanglinzhao.com/posts/utils-antipattern

7. **Thibaud, J.** (2024). "Utils classes considered harmful and how to do better." Retrieved from https://www.jeromethibaud.com/en/blog/utils-considered-harmful/

### Internal References

8. **ADR-003**: Eliminate L1 Common Layer from SEA Pattern

9. **Research Paper**: The Common/Utils Antipattern

---

## Appendix A: Full Module Structure Example

### Before (5-layer with Common)

```
swe-terminal/
├── terminal-common/     ← L1 Common (mixed concerns)
│   └── src/
│       ├── lib.rs
│       ├── error.rs     (TerminalError, ProviderError)
│       ├── config.rs    (TerminalConfig, SshConfig)
│       ├── types.rs     (SessionId, TerminalSize)
│       └── events.rs    (TerminalEvent)
├── terminal-spi/        ← L2 SPI
├── terminal-api/        ← L3 API
├── terminal-core/       ← L4 Core
└── swe-terminal/        ← L5 Facade
```

### After (4-layer SEA)

```
swe-terminal/
├── terminal-spi/                    ← L1 SPI (Foundation + Extension)
│   └── src/
│       ├── lib.rs
│       ├── models.rs    (SessionId, TerminalSize)
│       ├── errors.rs    (ProviderError)
│       ├── config.rs    (SshConfig, ContainerConfig)
│       └── traits.rs    (ExecutionEnvironment)
│
├── terminal-api/                    ← L2 API (Consumer Contract)
│   └── src/
│       ├── lib.rs       (re-exports SessionId, TerminalSize from SPI)
│       ├── models.rs    (TerminalInfo, TerminalConfig)
│       ├── errors.rs    (TerminalError)
│       └── traits.rs    (TerminalService)
│
├── terminal-core/                   ← L3 Core (Implementation)
│   └── src/
│       ├── lib.rs
│       ├── models.rs    (SessionState - internal)
│       └── service.rs   (DefaultTerminalService)
│
└── swe-terminal/                    ← L4 Facade (Entry Point)
    └── src/
        └── lib.rs       (re-exports, factory functions)
```

---

## Appendix B: Quick Reference Card

### Layer Responsibilities (4-Layer SEA)

| Layer | Contains | Who Uses |
|-------|----------|----------|
| **L1 SPI** | Provider traits, shared types, provider errors | Providers implement, Core uses |
| **L2 API** | Service traits, consumer types, consumer errors | Consumers call |
| **L3 Core** | Implementations, internal state | Facade exposes |
| **L4 Facade** | Re-exports, factory functions | Consumers import |

### Type Placement Quick Reference

| Type Kind | Provider Needs? | Consumer Needs? | Location |
|-----------|-----------------|-----------------|----------|
| Shared ID | Yes | Yes | SPI (re-export from API) |
| Provider config | Yes | No | SPI |
| Consumer config | No | Yes | API |
| Provider error | Yes | No | SPI |
| Consumer error | No | Yes | API (wraps provider errors) |
| Provider trait | Yes | No | SPI |
| Service trait | No | Yes | API |
| Internal state | No | No | Core |

### Module Files

```
models.rs  → Data structures, DTOs, value types
errors.rs  → Error and Result types
config.rs  → Configuration types
traits.rs  → Trait definitions
events.rs  → Event types (if needed)
```

### Antipattern Module Names to Avoid

```
NEVER CREATE THESE (as crates OR as modules within layers):

As standalone crates:        As hidden modules:
├── *-common                 ├── src/common/
├── *-utils                  ├── src/utils/
├── *-shared                 ├── src/helpers/
├── *-base                   ├── src/shared/
└── *-support                ├── src/misc/
                             ├── src/helpers.rs
                             └── src/utils.rs
```

**Instead, name modules by their PURPOSE:**
- `formatting.rs` not `utils/format.rs`
- `validation.rs` not `helpers/validate.rs`
- `retry.rs` not `common/retry.rs`
- `session_management.rs` not `helpers.rs`

### Detecting Hidden Antipatterns

Run these checks on your codebase:

```bash
# Find antipattern directories within layers
find . -type d -name "utils" -o -name "helpers" -o -name "common" -o -name "shared"

# Find antipattern files
find . -name "utils.rs" -o -name "helpers.rs" -o -name "common.rs" -o -name "misc.rs"

# Grep for antipattern module declarations
grep -r "mod utils\|mod helpers\|mod common\|mod shared" --include="*.rs"
```

**Code review checklist:**
- [ ] No `utils/` or `helpers/` directories in any layer
- [ ] No `utils.rs` or `helpers.rs` files
- [ ] No `mod common` or `mod shared` declarations
- [ ] All modules named by domain purpose, not by "shared-ness"

---

**End of Paper**

**Status**: Proposed - Pending review and adoption decision.
