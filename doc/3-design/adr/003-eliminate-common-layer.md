# ADR-003: Eliminate L1 Common Layer from SEA Pattern

## Status

Proposed

## Context

The current SEA (Stratified Encapsulation Architecture) pattern defines 5 layers:

```
L5: Facade    - Consumer entry point
L4: Core      - Implementation
L3: API       - Consumer contracts
L2: SPI       - Extension points
L1: Common    - Foundation (DTOs, models, errors)
```

While L1 Common was intended for "shared foundation types," in practice it has become a **decision-avoidance layer** - a place developers put code when they don't want to think about where it semantically belongs.

### The Problem

L1 Common exhibits the same antipattern characteristics as `utils/` and `helpers/`:

1. **Violates cohesion**: Contains unrelated types (errors, configs, DTOs, value types)
2. **Encourages dumping**: "I don't know where this goes → put it in common"
3. **Shifts responsibility**: Defers architectural decisions instead of making them
4. **Grows unbounded**: No clear criteria for what belongs or doesn't belong

### Evidence from Current Codebase

We have 14 `*-common` crates containing mixed concerns:

| Crate | Contains | Cohesive? |
|-------|----------|-----------|
| `terminal-common` | config, error, event, settings, types | No - 5 different concerns |
| `fql-common` | ast, error, result, token, value | Somewhat - all parser-related |
| `embedding-common` | error, keys, provider_config, types | No - config + types + errors |

### The Core Question

Can we eliminate L1 Common entirely by placing types where they semantically belong, based on who uses them?

## Decision

**Eliminate L1 Common.** Adopt a 4-layer SEA pattern where types live in their semantic home.

### New 4-Layer SEA Pattern

```
L4: Facade    - Consumer entry point (unchanged)
L3: Core      - Implementation + internal types
L2: API       - Consumer contracts + consumer-facing types
L1: SPI       - Extension points + shared foundation types
```

### Explicit Module Structure Within Layers

Instead of dumping all types into a single file, each layer uses **explicit type-kind modules**:

```
swe-terminal/
├── terminal-spi/           (L1)
│   └── src/
│       ├── lib.rs          ← Re-exports from submodules
│       ├── models.rs       ← Shared value types (SessionId, TerminalSize)
│       ├── errors.rs       ← Provider errors (EnvironmentError)
│       ├── config.rs       ← Provider configs (SshConfig, ContainerConfig)
│       └── traits.rs       ← Provider traits (ExecutionEnvironment)
│
├── terminal-api/           (L2)
│   └── src/
│       ├── lib.rs          ← Re-exports + SPI re-exports
│       ├── models.rs       ← Consumer types (TerminalInfo, TerminalConfig)
│       ├── errors.rs       ← Consumer errors (TerminalError)
│       └── traits.rs       ← Service traits (TerminalService)
│
├── terminal-core/          (L3)
│   └── src/
│       ├── lib.rs
│       ├── models.rs       ← Internal types (SessionState)
│       └── service.rs      ← Service implementation
│
└── swe-terminal/           (L4 Facade)
    └── src/
        └── lib.rs          ← Factory functions + re-exports
```

**Why explicit modules?**

| Module | Purpose | Clear? |
|--------|---------|--------|
| `models.rs` | Data structures, DTOs, value types | Yes - "these are data" |
| `errors.rs` | Error and result types | Yes - "these are errors" |
| `config.rs` | Configuration types | Yes - "these are configs" |
| `traits.rs` | Trait definitions | Yes - "these are interfaces" |
| `common.rs` | ??? | No - dumping ground |

### Decision Framework (Two-Dimensional)

Type placement is now a **two-step decision**:

```
┌─────────────────────────────────────────────────────────────────┐
│                    DECISION FRAMEWORK                           │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  STEP 1: What KIND of type is it?                              │
│  ─────────────────────────────────                              │
│  ├─ Data structure / DTO / value type  →  models.rs            │
│  ├─ Error or Result type               →  errors.rs            │
│  ├─ Configuration type                 →  config.rs            │
│  ├─ Trait / interface                  →  traits.rs            │
│  └─ Event type                         →  events.rs            │
│                                                                 │
│  STEP 2: Which LAYER owns it?                                  │
│  ────────────────────────────                                   │
│  ├─ Consumer uses it in API signatures?                        │
│  │   ├─ YES + Provider also needs it?                          │
│  │   │   └─ YES → L1 SPI (re-export from L2 API)              │
│  │   └─ YES + Provider doesn't need it?                        │
│  │       └─ L2 API                                             │
│  │                                                              │
│  ├─ Provider implements against it?                            │
│  │   └─ YES → L1 SPI                                           │
│  │                                                              │
│  └─ Internal implementation only?                              │
│      └─ YES → L3 Core                                          │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### Decision Matrix

| Type | Kind → Module | Who Uses It? → Layer | Final Location |
|------|---------------|---------------------|----------------|
| `SessionId` | model → `models.rs` | Consumer + Provider | `spi/models.rs` (re-export from API) |
| `TerminalSize` | model → `models.rs` | Consumer + Provider | `spi/models.rs` (re-export from API) |
| `TerminalInfo` | model → `models.rs` | Consumer only | `api/models.rs` |
| `TerminalConfig` | config → `config.rs` | Consumer only | `api/config.rs` |
| `TerminalError` | error → `errors.rs` | Consumer only | `api/errors.rs` |
| `EnvironmentError` | error → `errors.rs` | Provider only | `spi/errors.rs` |
| `SshConfig` | config → `config.rs` | Provider only | `spi/config.rs` |
| `ExecutionEnvironment` | trait → `traits.rs` | Provider implements | `spi/traits.rs` |
| `TerminalService` | trait → `traits.rs` | Consumer calls | `api/traits.rs` |
| `SessionState` | model → `models.rs` | Internal only | `core/models.rs` |

### Visual: Two-Dimensional Organization

```
                    │ L1 SPI          │ L2 API          │ L3 Core
────────────────────┼─────────────────┼─────────────────┼─────────────────
models.rs           │ SessionId       │ TerminalInfo    │ SessionState
                    │ TerminalSize    │                 │
────────────────────┼─────────────────┼─────────────────┼─────────────────
errors.rs           │ EnvironmentError│ TerminalError   │ (none)
                    │ ProviderError   │                 │
────────────────────┼─────────────────┼─────────────────┼─────────────────
config.rs           │ SshConfig       │ TerminalConfig  │ (none)
                    │ ContainerConfig │                 │
────────────────────┼─────────────────┼─────────────────┼─────────────────
traits.rs           │ ExecutionEnv    │ TerminalService │ (none)
                    │ SessionHandle   │                 │
────────────────────┼─────────────────┼─────────────────┼─────────────────
events.rs           │ (none)          │ TerminalEvent   │ (none)
```

### Handling Shared Types (The Key Insight)

**Problem**: Some types like `SessionId` are used by both API (consumer calls) and SPI (provider implementations).

**Solution**: Define in SPI, re-export from API.

```
Dependency direction (unchanged):
L4 Facade → L3 Core → L2 API → L1 SPI

Shared type flow:
┌─────────────────────────────────────────────────────┐
│ L1 SPI                                              │
│   pub struct SessionId(u32);        ← defined here  │
│   pub enum ProviderError { ... }                    │
└─────────────────────────────────────────────────────┘
                    ▲
                    │ imports
┌─────────────────────────────────────────────────────┐
│ L2 API                                              │
│   pub use spi::SessionId;           ← re-exported   │
│   pub trait TerminalService {                       │
│       fn create(&self) -> SessionId;               │
│   }                                                 │
└─────────────────────────────────────────────────────┘
                    ▲
                    │ imports
┌─────────────────────────────────────────────────────┐
│ L4 Facade                                           │
│   pub use api::SessionId;           ← consumers see │
│   pub use api::TerminalService;                     │
└─────────────────────────────────────────────────────┘
```

**Why this works**:
- Dependency direction preserved (API → SPI is downward, allowed)
- Types defined once, no duplication
- Consumers import from Facade/API (don't need to know about SPI)
- Providers import from SPI (don't need to know about API)

### Layer Responsibilities (Revised)

#### L1 SPI (Foundation + Extension Points)

**Contains**:
- `models.rs` - Shared value types (IDs, enums, simple structs used everywhere)
- `errors.rs` - Low-level error types that providers create
- `config.rs` - Provider-specific configuration types
- `traits.rs` - Provider traits (what implementations must satisfy)

**Examples**:
```rust
// ─── terminal-spi/src/models.rs ───
use serde::{Deserialize, Serialize};

/// Shared value type - used by both consumers and providers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalSize {
    pub rows: u16,
    pub cols: u16,
}

// ─── terminal-spi/src/errors.rs ───
use thiserror::Error;

/// Provider-level errors - created by implementations
#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("PTY error: {0}")]
    Pty(String),
    #[error("SSH error: {0}")]
    Ssh(String),
    #[error("container error: {0}")]
    Container(String),
}

// ─── terminal-spi/src/config.rs ───
use std::path::PathBuf;

/// SSH provider configuration
pub struct SshConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub key_path: Option<PathBuf>,
}

/// Container provider configuration
pub struct ContainerConfig {
    pub runtime: ContainerRuntime,
    pub container: String,
}

// ─── terminal-spi/src/traits.rs ───
use crate::{models::SessionId, errors::ProviderError};
use async_trait::async_trait;

/// Provider trait - what implementations must satisfy
#[async_trait]
pub trait ExecutionEnvironment: Send + Sync {
    async fn spawn(&self, config: &SpawnConfig) -> Result<SessionId, ProviderError>;
    async fn write(&self, id: SessionId, data: &[u8]) -> Result<(), ProviderError>;
    async fn close(&self, id: SessionId) -> Result<(), ProviderError>;
}

// ─── terminal-spi/src/lib.rs ───
pub mod models;
pub mod errors;
pub mod config;
pub mod traits;

// Flat re-exports for convenience
pub use models::*;
pub use errors::*;
pub use config::*;
pub use traits::*;
```

#### L2 API (Consumer Contract + Consumer Types)

**Contains**:
- `models.rs` - Consumer-specific types (builders, request/response wrappers)
- `errors.rs` - High-level error types (wrapping provider errors for consumers)
- `traits.rs` - Service traits (what consumers call)
- Re-exports of SPI types consumers need

**Examples**:
```rust
// ─── terminal-api/src/models.rs ───
use terminal_spi::SessionId;
use serde::{Deserialize, Serialize};

/// Consumer-facing session info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalInfo {
    pub id: SessionId,
    pub title: String,
    pub active: bool,
}

/// Consumer-facing configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalConfig {
    pub shell: ShellConfig,
    pub environment: EnvironmentType,
}

/// Builder for creating sessions (consumer-specific)
pub struct SessionBuilder {
    config: TerminalConfig,
    size: terminal_spi::TerminalSize,
}

// ─── terminal-api/src/errors.rs ───
use terminal_spi::{SessionId, ProviderError};
use thiserror::Error;

/// Consumer-facing error type - wraps provider errors
#[derive(Debug, Error)]
pub enum TerminalError {
    #[error("session not found: {0}")]
    SessionNotFound(SessionId),

    #[error("session closed: {0}")]
    SessionClosed(SessionId),

    #[error("provider error: {0}")]
    Provider(#[from] ProviderError),  // Wraps SPI error

    #[error("configuration error: {0}")]
    Config(String),
}

pub type TerminalResult<T> = Result<T, TerminalError>;

// ─── terminal-api/src/traits.rs ───
use crate::{models::*, errors::*};
use terminal_spi::{SessionId, TerminalSize};
use async_trait::async_trait;

/// Service trait - what consumers call
#[async_trait]
pub trait TerminalService: Send + Sync {
    async fn create_session(
        &self,
        config: TerminalConfig,
        size: TerminalSize,
    ) -> TerminalResult<SessionId>;

    async fn write(&self, id: SessionId, data: &[u8]) -> TerminalResult<()>;
    async fn close(&self, id: SessionId) -> TerminalResult<()>;
    fn list(&self) -> Vec<TerminalInfo>;
}

// ─── terminal-api/src/lib.rs ───
pub mod models;
pub mod errors;
pub mod traits;

// Re-export SPI types that consumers need
pub use terminal_spi::{SessionId, TerminalSize};

// Re-export API types
pub use models::*;
pub use errors::*;
pub use traits::*;
```

#### L3 Core (Implementation + Internal Types)

**Contains**:
- `models.rs` - Internal state types (not exposed)
- `service.rs` - Service implementations

**Examples**:
```rust
// ─── terminal-core/src/models.rs ───
use terminal_spi::SessionHandle;
use std::time::Instant;

/// Internal session state - NOT exposed to consumers
pub(crate) struct SessionState {
    pub handle: Box<dyn SessionHandle>,
    pub created_at: Instant,
    pub last_activity: Instant,
}

// ─── terminal-core/src/service.rs ───
use terminal_api::{TerminalService, TerminalError, TerminalResult, TerminalInfo, TerminalConfig};
use terminal_spi::{SessionId, TerminalSize, ExecutionEnvironment};
use crate::models::SessionState;
use std::collections::HashMap;

pub struct DefaultTerminalService {
    sessions: HashMap<SessionId, SessionState>,  // Internal
    environments: EnvironmentRegistry,
}

impl DefaultTerminalService {
    pub fn new() -> Self { /* ... */ }
}

#[async_trait]
impl TerminalService for DefaultTerminalService {
    async fn create_session(
        &self,
        config: TerminalConfig,
        size: TerminalSize,
    ) -> TerminalResult<SessionId> {
        // Implementation uses internal SessionState
    }

    // ... other methods
}

// ─── terminal-core/src/lib.rs ───
mod models;  // Private - internal only
pub mod service;

pub use service::DefaultTerminalService;
```

#### L4 Facade (Entry Point)

**Contains**:
- Factory functions (`create_service()`)
- Re-exports of API types for consumers
- Module-level documentation

**Examples**:
```rust
// ─── swe-terminal/src/lib.rs ───
//! # swe-terminal
//!
//! Terminal session management service.
//!
//! ## Quick Start
//! ```rust
//! use swe_terminal::{create_service, TerminalService, TerminalConfig};
//!
//! let service = create_service();
//! let session = service.create_session(TerminalConfig::default()).await?;
//! ```

// Re-export everything consumers need from API
pub use terminal_api::{
    // Traits
    TerminalService,
    // Models
    TerminalInfo, TerminalConfig, SessionBuilder,
    // Errors
    TerminalError, TerminalResult,
    // Shared types (originally from SPI, re-exported via API)
    SessionId, TerminalSize,
};

// Re-export SPI traits for users who want to implement custom providers
pub use terminal_spi::{ExecutionEnvironment, SessionHandle};

use terminal_core::DefaultTerminalService;

/// Create a new terminal service with default configuration
pub fn create_service() -> impl TerminalService {
    DefaultTerminalService::new()
}

/// Create a terminal service with custom environment registry
pub fn create_service_with_registry(registry: EnvironmentRegistry) -> impl TerminalService {
    DefaultTerminalService::with_registry(registry)
}
```

## Rationale

### Why This Is Better Than L1 Common

| Aspect | L1 Common | 4-Layer SEA |
|--------|-----------|-------------|
| Type placement | "Put it in common" | Semantic decision required |
| Cohesion | Low (mixed concerns) | High (grouped by usage) |
| Discoverability | Search common | Check API for consumer types, SPI for provider types |
| Growth control | Unbounded | Naturally constrained by semantic rules |
| Architectural thinking | Deferred | Enforced at design time |

### Why SPI Holds Shared Types

1. **SPI is the true foundation**: It defines what providers must implement AND the vocabulary they use
2. **Dependency direction works**: API can depend on SPI (downward), not vice versa
3. **Single source of truth**: Types defined once, re-exported where needed
4. **Semantic correctness**: SPI = "Service Provider Interface" = the interface between layers

### The Decision Framework Forces Thinking

Instead of:
> "Where does `SessionId` go? I don't know... put it in common."

It becomes:
> "Is `SessionId` used by consumers? Yes. Is it also used by providers? Yes. → Define in SPI, re-export from API."

This **forces architectural decisions** instead of deferring them.

## Consequences

### Positive

1. **No dumping ground**: Eliminates the "I don't know → common" escape hatch
2. **Better cohesion**: Each layer contains semantically related types
3. **Clearer ownership**: Types belong where they're semantically used
4. **Enforced thinking**: Developers must consider who uses each type
5. **Simpler structure**: 4 layers instead of 5

### Negative

1. **Migration effort**: 14 existing `*-common` crates need refactoring
2. **Learning curve**: Team must understand new type placement rules
3. **Re-export complexity**: API must re-export SPI types for consumers

### Neutral

1. **Same dependency direction**: L4 → L3 → L2 → L1 unchanged
2. **Same consumer isolation**: Consumers still only see Facade
3. **Same provider extensibility**: SPI still defines extension points

## Migration Path

### Phase 1: Categorize Existing Types

For each `*-common` crate, categorize every type:

```
terminal-common/
├── SessionId        → SPI (shared value type)
├── TerminalSize     → SPI (shared value type)
├── TerminalInfo     → API (consumer return type)
├── TerminalConfig   → API (consumer input type)
├── TerminalError    → API (consumer error handling)
├── EnvironmentError → SPI (provider error type)
├── SshConfig        → SPI (provider-specific config)
├── ContainerConfig  → SPI (provider-specific config)
└── TerminalEvent    → API (consumer receives these)
```

### Phase 2: Move Types

1. Move SPI-categorized types to `*-spi` crate
2. Move API-categorized types to `*-api` crate
3. Add re-exports in API for shared types from SPI
4. Update Facade re-exports

### Phase 3: Delete Common Crates

1. Remove `*-common` from workspace
2. Update all internal dependencies
3. Run tests to verify nothing broke

### Phase 4: Update Documentation

1. Update `architecture.md` with 4-layer pattern
2. Add type placement decision tree
3. Update this ADR to "Accepted" status

## Alternatives Considered

### Alternative 1: Keep Common But Rename

**Approach**: Rename `*-common` to `*-types` or `*-primitives`

**Decision**: Rejected

**Reason**: Renaming doesn't solve the core problem. A `*-types` crate is still a dumping ground with a different name.

### Alternative 2: Split Common Into Multiple Focused Crates

**Approach**: `*-errors`, `*-config`, `*-types` per module

**Decision**: Rejected

**Reason**: Creates crate explosion. A terminal module would have 6+ crates instead of 4. Overhead exceeds benefit.

### Alternative 3: Keep 5 Layers With Strict Common Governance

**Approach**: Keep L1 Common but with strict rules about what can go there

**Decision**: Rejected

**Reason**: Governance requires constant vigilance. The 4-layer pattern makes the antipattern structurally impossible.

### Alternative 4: Types in API Only, SPI Uses Generics

**Approach**: Define all types in API, make SPI traits generic

**Decision**: Rejected

**Reason**: Makes SPI implementations verbose. Providers would need to specify type parameters everywhere.

## Open Questions

1. **What about cross-cutting primitives?** (e.g., `Result` type aliases)
   - Proposed: Define in SPI if truly foundational, or in each layer locally

2. **Should errors be split between layers?**
   - Proposed: Provider errors in SPI, consumer-facing errors in API that wrap them

3. **How to handle feature-gated types?**
   - Proposed: Feature gates follow the type to its new home

## References

- [ADR-002: SEA vs Rustboot Separation](./002-sea-vs-rustboot-separation.md)
- [Common/Utils Antipattern Research](../../0-ideation/research/papers/common-utils-antipattern.md)
- [SEA Architecture Evolution Paper](../../0-ideation/research/papers/sea-architecture-evolution.md)
- [Architecture Guide](../architecture.md)

## Revision History

- 2025-12-25: Added explicit module structure (models.rs, errors.rs, config.rs, traits.rs) and two-dimensional decision framework
- 2025-12-25: Initial proposal (ADR-003)
