# Rustratify Builder Pattern Backlog

> Comprehensive analysis of builder pattern opportunities
> Generated: 2025-12-26

## Executive Summary

| Metric | Value |
|--------|-------|
| Existing Builders | 8 (all manual) |
| High-Impact Opportunities | 16 |
| Medium-Impact Opportunities | 15+ |
| Lower-Impact Opportunities | 15+ |
| Total Opportunities | 47+ structs |

---

## Existing Builders Inventory

| Builder | Location | Fields | Type |
|---------|----------|--------|------|
| `RegistryBuilder` | `src/core/registry.rs:250-279` | 1 | Manual fluent |
| `MockProviderBuilder` | `src/core/testing/mock_provider.rs:125-171` | 5 | Manual fluent |
| `TestRegistryBuilder` | `src/core/testing/test_registry.rs:8-41` | 1 | Manual |
| `SessionBuilder` | `swe-terminal/terminal-api/src/models.rs` | 2 | Manual + Default |
| `VaultProviderBuilder` | `swe-secrets/secrets-core/src/providers/vault.rs:80-189` | 6 | Manual (extensive) |
| `SecretServiceBuilder` | `swe-secrets/swe-secrets/src/lib.rs` | 2 | Manual |
| `LlmServiceBuilder` | `swe-llm/llm-provider/src/lib.rs` | 1 | Manual |
| `CompletionBuilder` | `swe-llm/llm-provider/src/api/builder.rs:20-180` | 7 | Manual fluent |

**Note:** All 8 builders are manual implementations. No `TypedBuilder` or derive macros used.

---

## Backlog Items

### CRITICAL PRIORITY

#### BLD-001: TerminalSettings Builder
- **Status:** Not Started
- **Impact:** Critical
- **Effort:** Medium
- **Location:** `swe-terminal/terminal-spi/src/settings.rs:7-28`

**Problem:** 16+ fields across 4 nested structs (TerminalAppearance, TerminalTheme, TerminalBehavior, ShellSettings). Extremely verbose to configure.

**Current Pattern:**
```rust
TerminalSettings {
    appearance: TerminalAppearance {
        font_family: "...",
        font_size: 14,
        line_height: 1.2,
        cursor_style: CursorStyle::Block,
        cursor_blink: true,
    },
    theme: TerminalTheme { /* 16+ color fields */ },
    behavior: TerminalBehavior { /* 4 fields */ },
    shell: ShellSettings { /* 2 fields */ },
}
```

**Recommended:** TypedBuilder derive on all nested structs + parent.

---

#### BLD-002: SwqConfig Builder
- **Status:** Not Started
- **Impact:** High
- **Effort:** Low
- **Location:** `swq-engine/src/api/config.rs:5-26`

**Problem:** 7 fields (languages, rules_path, exclude_patterns, include_patterns, severity_threshold, auto_fix, max_issues).

**Current Pattern:** Default impl + manual mutation.

**Recommended:** TypedBuilder derive.

---

#### BLD-003: LlmConfig & ProviderConfig Builders
- **Status:** Not Started
- **Impact:** High
- **Effort:** Low
- **Location:**
  - `swe-llm/llm-provider/src/spi/provider_config.rs:59-95`
  - `swe-llm/llm-provider/src/spi/config.rs`

**Problem:** Multiple config structs with 4-6 fields each, used extensively.

**Structs:**
- `LlmConfig` - 4 fields (provider, default_model, timeout_ms, max_retries)
- `ProviderSpec` - 4 fields (api_key_env, alt_api_key_env, base_url_env, default_base_url)
- `ProviderConfig` - 6 fields (name, api_key, base_url, timeout_ms, max_retries, extra)

**Recommended:** TypedBuilder derive on all three.

---

#### BLD-004: ServerConfig (LSP) Builder
- **Status:** Proto-builder exists
- **Impact:** High
- **Effort:** Low
- **Location:** `swe-lsp/lsp-spi/src/models.rs:213-248`

**Problem:** 6 fields with existing `.with_*()` methods but not a formal builder.

**Fields:** name, command, args, file_extensions, root_patterns, enabled

**Current Pattern:**
```rust
ServerConfig::new("rust-analyzer", "rust-analyzer")
    .with_file_extensions(vec!["rs"])
    .with_root_patterns(vec!["Cargo.toml"])
```

**Recommended:** Formalize into TypedBuilder or dedicated builder struct.

---

### HIGH PRIORITY

#### BLD-005: EmbeddingProviderConfig Builder
- **Status:** Not Started
- **Impact:** High
- **Effort:** Low
- **Location:** `swe-embedding/embedding-spi/src/config.rs:14-50`

**Problem:** 4 fields with Serde + Default pattern.

**Recommended:** TypedBuilder derive.

---

#### BLD-006: QueryOptions (FQL) Builder
- **Status:** Proto-builder exists
- **Impact:** High
- **Effort:** Low
- **Location:** `swe-fql/fql-api/src/engine.rs:6-56`

**Problem:** 4 fields (3 Optional) with `.with_*()` methods.

**Current Pattern:**
```rust
QueryOptions::default()
    .with_limit(10)
    .with_root_path("/project")
```

**Recommended:** Formalize with TypedBuilder or keep fluent pattern.

---

#### BLD-007: AnalyzerConfig Builder
- **Status:** Not Started
- **Impact:** High
- **Effort:** Low
- **Location:** `swq-engine/src/api/analyzer.rs`

**Problem:** 3 Option fields indicating uncertain initialization.

**Recommended:** TypedBuilder derive.

---

#### BLD-008: Message Builder (LLM)
- **Status:** Not Started
- **Impact:** High
- **Effort:** Medium
- **Location:** `swe-llm/llm-provider/src/spi/models.rs`

**Problem:** Complex multi-part message construction with optional fields.

**Fields:** role, content (can be text or parts), name, tool_call_id

**Current Pattern:** Manual struct initialization.

**Recommended:** Fluent builder for ergonomic message construction:
```rust
Message::user("Hello")
    .with_image(url, detail)
    .with_name("assistant")
```

---

#### BLD-009: DefaultLlmService Builder
- **Status:** Not Started
- **Impact:** High
- **Effort:** Medium
- **Location:** `swe-llm/llm-provider/src/core/service.rs`

**Problem:** Complex initialization with providers, model mapping, and retry config.

**Recommended:** Dedicated service builder with provider registration.

---

#### BLD-010: SecretsConfig Builder
- **Status:** Not Started
- **Impact:** High
- **Effort:** Low
- **Location:** `swe-secrets/secrets-spi/src/models.rs`

**Problem:** Multiple optional fields for caching and refresh behavior.

**Recommended:** TypedBuilder derive.

---

### MEDIUM PRIORITY

#### BLD-011: ShellConfig Builder
- **Status:** Proto-builder exists
- **Impact:** Medium
- **Effort:** Low
- **Location:** `swe-terminal/terminal-spi/src/config.rs:7-29`

**Problem:** 2 fields with `.with_*()` methods.

**Recommended:** Formalize or keep simple fluent pattern.

---

#### BLD-012: SshConfig Builder
- **Status:** Not Started
- **Impact:** Medium (future feature)
- **Effort:** Low
- **Location:** `swe-terminal/terminal-spi/src/config.rs:63-88`

**Problem:** 5 fields for SSH connection configuration.

**Recommended:** TypedBuilder derive when feature is developed.

---

#### BLD-013: ContainerConfig Builder
- **Status:** Not Started
- **Impact:** Medium (future feature)
- **Effort:** Low
- **Location:** `swe-terminal/terminal-spi/src/config.rs:90-99`

**Problem:** 3 fields for container runtime configuration.

**Recommended:** TypedBuilder derive when feature is developed.

---

#### BLD-014: Diagnostic Builder (LSP)
- **Status:** Not Started
- **Impact:** Medium
- **Effort:** Low
- **Location:** `swe-lsp/lsp-spi/src/models.rs`

**Problem:** 5 fields (4 optional) for error/warning construction.

**Recommended:** Fluent builder for diagnostic creation.

---

#### BLD-015: CompletionItem Builder (LSP)
- **Status:** Not Started
- **Impact:** Medium
- **Effort:** Low
- **Location:** `swe-lsp/lsp-spi/src/models.rs`

**Problem:** 6 fields (5 optional) for code completion items.

**Recommended:** TypedBuilder derive.

---

#### BLD-016: DocumentationConfig Builder
- **Status:** Not Started
- **Impact:** Medium
- **Effort:** Low
- **Location:** `swe-docscan/docscan-spi/src/config.rs`

**Problem:** Multiple optional fields for doc scanning configuration.

**Recommended:** TypedBuilder derive.

---

### LOWER PRIORITY

#### BLD-017 to BLD-025: Model/DTO Builders

| ID | Struct | Location | Fields | Notes |
|----|--------|----------|--------|-------|
| BLD-017 | `ImageUrl` | `swe-llm/.../models.rs` | 2 | Simple |
| BLD-018 | `ToolDefinition` | `swe-llm/.../models.rs` | 3 | API construction |
| BLD-019 | `ToolCall` | `swe-llm/.../models.rs` | 3 | Response parsing |
| BLD-020 | `VcsStatus` | `swe-vcs/vcs-spi/src/models.rs` | 5+ | Data transfer |
| BLD-021 | `Commit` | `swe-vcs/vcs-spi/src/models.rs` | 6+ | Data transfer |
| BLD-022 | `FileDiff` | `swe-vcs/vcs-spi/src/models.rs` | 4+ | Data transfer |
| BLD-023 | `TestCase` | `swe-llm/llm-eval/spi/src/models.rs` | 5 | Test fixtures |
| BLD-024 | `ExecutionConfig` | `taskman-spi/src/models.rs` | varies | Task execution |
| BLD-025 | `QueueConfig` | `taskman-spi/src/models.rs` | varies | Task queuing |

---

## Anti-Patterns Detected

### 1. Proto-Builder Methods
Structs with `.with_*()` methods but no formal builder:
- `ServerConfig` (LSP)
- `QueryOptions` (FQL)
- `ShellConfig` (Terminal)
- `LocalPtyConfig` (Terminal)

**Action:** Formalize into proper builders or use TypedBuilder.

### 2. Many Option<T> Fields
Indicates uncertain initialization:
- `AnalyzerConfig` - 3 Option fields
- `StreamDelta` - 2 Option fields
- `ToolCallDelta` - 3 Option fields
- `Diagnostic` - 4 Option fields
- `CompletionItem` - 5 Option fields

**Action:** Add builders with sensible defaults.

### 3. Deeply Nested Configuration
- `TerminalSettings` - 4 nested structs, 16+ total fields

**Action:** Builders for each nested struct + parent.

### 4. No Derive Macros
All 8 existing builders are manual implementations.

**Action:** Adopt `TypedBuilder` crate for simple cases.

---

## Implementation Roadmap

### Phase 1: Add TypedBuilder Dependency
```toml
[dependencies]
typed-builder = "0.18"
```

### Phase 2: Quick Wins (TypedBuilder Derive)
1. [ ] BLD-001: TerminalSettings + nested structs
2. [ ] BLD-002: SwqConfig
3. [ ] BLD-003: LlmConfig, ProviderSpec, ProviderConfig
4. [ ] BLD-005: EmbeddingProviderConfig
5. [ ] BLD-007: AnalyzerConfig
6. [ ] BLD-010: SecretsConfig

### Phase 3: Formalize Proto-Builders
7. [ ] BLD-004: ServerConfig (LSP)
8. [ ] BLD-006: QueryOptions (FQL)
9. [ ] BLD-011: ShellConfig

### Phase 4: Complex Builders
10. [ ] BLD-008: Message (LLM) - fluent builder
11. [ ] BLD-009: DefaultLlmService - service builder
12. [ ] BLD-014: Diagnostic (LSP) - fluent builder

### Phase 5: Future/Optional
13. [ ] BLD-012: SshConfig
14. [ ] BLD-013: ContainerConfig
15. [ ] BLD-015 to BLD-025: Model/DTO builders

---

## TypedBuilder Example

**Before:**
```rust
pub struct LlmConfig {
    pub provider: String,
    pub default_model: String,
    pub timeout_ms: u64,
    pub max_retries: u32,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            provider: "openai".to_string(),
            default_model: "gpt-4".to_string(),
            timeout_ms: 30000,
            max_retries: 3,
        }
    }
}
```

**After:**
```rust
use typed_builder::TypedBuilder;

#[derive(TypedBuilder)]
pub struct LlmConfig {
    #[builder(default = "openai".to_string())]
    pub provider: String,
    #[builder(default = "gpt-4".to_string())]
    pub default_model: String,
    #[builder(default = 30000)]
    pub timeout_ms: u64,
    #[builder(default = 3)]
    pub max_retries: u32,
}

// Usage:
let config = LlmConfig::builder()
    .provider("anthropic".to_string())
    .default_model("claude-3".to_string())
    .build();
```

---

## Metrics

### Current State
- **Manual Builders:** 8
- **Proto-Builders:** 4 (with_* methods)
- **Complex Structs Without Builders:** 35+

### Target State
- **TypedBuilder Derived:** 15+
- **Formal Fluent Builders:** 5+
- **Simplified Configuration:** All config structs have ergonomic construction

---

## Notes

- `TypedBuilder` provides compile-time checking for required fields
- Prefer TypedBuilder for simple config structs
- Use manual fluent builders for complex construction logic
- Consider `bon` crate as alternative to TypedBuilder
- Builders improve API discoverability and IDE autocomplete
