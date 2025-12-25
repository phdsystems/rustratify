# Rustratify Macro Backlog

> Comprehensive analysis of macro-based boilerplate reduction opportunities
> Generated: 2025-12-26

## Executive Summary

| Metric | Value |
|--------|-------|
| Existing Macros | 16 |
| Current Macro Usages | 74 |
| Identified Opportunities | 155+ patterns |
| Potential Lines Saved | 2,590 - 3,405 |

---

## Backlog Items

### CRITICAL PRIORITY

#### MAC-001: Provider Struct Generation Macro
- **Status:** Not Started
- **Impact:** High
- **Effort:** Medium
- **Lines Saved:** 160-240
- **Files Affected:** 20+ provider implementations

**Problem:** All HTTP-based providers repeat identical struct patterns:
```rust
pub struct FooProvider {
    client: Client,
    api_key: String,
    base_url: String,
    model: String,
}
```

**Proposed Macro:** `provider_struct!`
```rust
provider_struct!(OpenAiProvider {
    api_key: String,
    model: String = "gpt-4",
    base_url: String = "https://api.openai.com",
});
```

**Example Locations:**
- `swe-llm/llm-provider/src/core/providers/openai.rs:19-24`
- `swe-llm/llm-provider/src/core/providers/anthropic.rs:20-25`
- `swe-embedding/embedding-core/src/providers/openai.rs:23-29`
- `swe-embedding/embedding-core/src/providers/cohere.rs:24-37`

---

#### MAC-002: Secrets Provider Initialization Macro
- **Status:** Not Started
- **Impact:** High
- **Effort:** Medium
- **Lines Saved:** 80-120
- **Files Affected:** 4+ secrets providers

**Problem:** Secrets providers lack initialization macros (unlike LLM/Embedding which have `llm_provider_init!` and `embedding_from_env!`).

**Proposed Macro:** `secrets_provider_init!`

**Example Locations:**
- `swe-secrets/secrets-core/src/providers/vault.rs:70-95`
- `swe-secrets/secrets-core/src/providers/env.rs:30-45`
- `swe-secrets/secrets-core/src/providers/dotenv.rs`
- `swe-secrets/secrets-core/src/providers/keychain.rs`

---

#### MAC-003: Generic Trait Implementation Macro
- **Status:** Partially Implemented
- **Impact:** High
- **Effort:** Medium
- **Lines Saved:** 450-600
- **Files Affected:** 30+ providers

**Problem:** `impl_embedding_provider_trait!` and `impl_llm_provider_trait!` exist but:
- Not used in all embedding/LLM providers
- No equivalent for Secrets, VCS, LSP providers
- 30+ manual trait implementations remain

**Current Coverage:**
| Provider Type | Macro Exists | Usage Rate |
|--------------|--------------|------------|
| LLM | Yes | ~60% |
| Embedding | Yes | ~70% |
| Secrets | No | 0% |
| VCS | No | 0% |
| LSP | No | 0% |

**Proposed:** Create `impl_provider_trait!` variants for each provider type.

**Example Locations (manual impls to replace):**
- `swe-secrets/secrets-core/src/providers/env.rs:74-81`
- `swe-secrets/secrets-core/src/providers/vault.rs:180-195`
- `swe-vcs/vcs-core/src/providers/*.rs`

---

### HIGH PRIORITY

#### MAC-004: Provider Constructor Macro Family
- **Status:** Partially Implemented
- **Impact:** High
- **Effort:** Medium
- **Lines Saved:** 500-750
- **Files Affected:** 25+ providers

**Problem:** Constructor patterns (`new()`, `from_env()`, `builder()`) repeated across providers. Only LLM/Embedding have macros.

**Current Coverage:**
- `llm_provider_init!` - LLM providers (3 usages)
- `embedding_from_env!` - Embedding providers (2 usages)
- Secrets/VCS/LSP - No macros (25+ manual implementations)

**Proposed:** Extend existing macros or create unified `provider_init!` family.

---

#### MAC-005: Test Generation Macro Expansion
- **Status:** Underutilized
- **Impact:** High
- **Effort:** Low
- **Lines Saved:** 1,000-1,200
- **Files Affected:** 20+ test suites

**Problem:** `test_provider!` macro exists but only 2-3 usages found. 20+ provider test suites use manual boilerplate.

**Current Macro:** `test-utils/src/provider_testing.rs:234-295`

**Action Required:**
1. Document `test_provider!` usage
2. Apply to all provider test files
3. Extend macro to cover more test cases

**Example Locations (manual tests to replace):**
- `swe-secrets/secrets-core/tests/integration/provider_test.rs:12-72`
- `swe-llm/llm-provider/tests/integration/provider_test.rs:12-46`
- `swe-embedding/embedding-core/tests/`

---

#### MAC-006: Builder Pattern Macro Adoption
- **Status:** Underutilized
- **Impact:** Medium-High
- **Effort:** Low
- **Lines Saved:** 100-150
- **Files Affected:** 10+ builders

**Problem:** `builder_setters!` and `builder_setters_typed!` exist but only 2-3 usages. 10+ builder structs have manual setters.

**Current Macros:** `test-utils/src/provider_testing.rs:72-158`

**Example Locations (manual builders):**
- `swe-secrets/secrets-core/src/providers/vault.rs:100-160` (VaultProviderBuilder)
- `swe-llm/llm-provider/src/lib.rs:115-165` (with_* methods)

---

### MEDIUM PRIORITY

#### MAC-007: Generic Lock Acquisition Macros
- **Status:** Partially Implemented
- **Impact:** Medium
- **Effort:** Low
- **Lines Saved:** 45-75
- **Files Affected:** 15+ files

**Problem:** `acquire_read_lock!` and `acquire_write_lock!` exist in secrets-spi but not exported for use in LSP, Terminal, and other crates.

**Current Location:** `swe-secrets/secrets-spi/src/macros.rs:94-151`

**Manual Patterns Found:**
- `swe-lsp/lsp-core/src/providers.rs` (3 instances)
- `swe-terminal/terminal-core/src/service.rs` (8+ instances)

**Action Required:** Move to shared utility crate or re-export.

---

#### MAC-008: Unified HTTP Request Macros
- **Status:** Partially Implemented
- **Impact:** Medium
- **Effort:** Medium
- **Lines Saved:** 40-60
- **Files Affected:** 5+ providers

**Problem:** Only `embedding_post_json!` exists. No macros for:
- GET requests
- PUT/DELETE requests
- Custom header patterns
- File uploads

**Current Coverage:**
- `embedding_post_json!` - POST with Bearer auth (5+ usages)
- Manual implementations for other HTTP methods

**Proposed:** Create `http_request!` macro family.

---

#### MAC-009: Environment Variable Reading Macro
- **Status:** Partially Implemented
- **Impact:** Medium
- **Effort:** Low
- **Lines Saved:** 75-105
- **Files Affected:** 15+ files

**Problem:** LLM/Embedding have env var handling in init macros. Secrets/VCS/LSP do manual env var reading.

**Found:** 43 instances of `std::env::var()` across codebase.

**Proposed Macro:** `env_var!`
```rust
let api_key = env_var!("OPENAI_API_KEY")?;
let base_url = env_var!("OPENAI_BASE_URL", default: "https://api.openai.com");
```

---

#### MAC-010: HTTP Error Mapping Standardization
- **Status:** Partially Implemented
- **Impact:** Medium
- **Effort:** Low
- **Lines Saved:** 180-225
- **Files Affected:** 15+ providers

**Problem:** `map_llm_error!` and `map_embedding_error!` exist but:
- Not all providers using them
- No generic version for other provider types
- 15+ manual error mapping patterns remain

**Action Required:**
1. Create generic `map_http_error!` macro
2. Apply to all HTTP-based providers
3. Support custom status code handling

---

### LOW PRIORITY

#### MAC-011: Response Type Mapping Macro
- **Status:** Not Started
- **Impact:** Low-Medium
- **Effort:** Medium
- **Lines Saved:** 100-150
- **Files Affected:** 10+ providers

**Problem:** Provider-specific response to standard format conversion repeated.

**Example Pattern:**
```rust
Ok(EmbeddingResponse {
    embeddings: vec![Embedding { index, vector }],
    model: self.model.clone(),
    usage: EmbeddingUsage { prompt_tokens, total_tokens },
})
```

---

#### MAC-012: Derive Macro for Provider Traits
- **Status:** Not Started
- **Impact:** Medium
- **Effort:** High
- **Lines Saved:** 300-400
- **Files Affected:** 60+ providers

**Problem:** Procedural derive macro could eliminate most trait boilerplate.

**Proposed:**
```rust
#[derive(Provider)]
#[provider(name = "openai", model_field = "model")]
pub struct OpenAiProvider { ... }
```

**Note:** Higher effort due to proc-macro complexity.

---

## Existing Macros Inventory

### VCS SPI (`swe-vcs/vcs-spi/src/macros.rs`)
| Macro | Purpose | Usages | Lines/Use |
|-------|---------|--------|-----------|
| `wrap_sync_method!` | Bridge sync VCS methods to async | 15 | 8-12 |

### Secrets SPI (`swe-secrets/secrets-spi/src/macros.rs`)
| Macro | Purpose | Usages | Lines/Use |
|-------|---------|--------|-----------|
| `block_on_async!` | Bridge async to sync | 8 | 6-8 |
| `acquire_read_lock!` | RwLock read acquisition | 9 | 5-7 |
| `acquire_write_lock!` | RwLock write acquisition | 10 | 5-7 |
| `impl_key_tracking!` | Generate track/untrack methods | 1 | 20-25 |

### Embedding SPI (`swe-embedding/embedding-spi/src/lib.rs`)
| Macro | Purpose | Usages | Lines/Use |
|-------|---------|--------|-----------|
| `map_embedding_error!` | HTTP error mapping | 5+ | 12-15 |
| `embedding_from_env!` | Constructor from env | 2+ | 8-10 |
| `embedding_json_response!` | JSON response parsing | 5+ | 10-12 |
| `embedding_post_json!` | POST with Bearer auth | 5+ | 8-10 |
| `embedding_provider_error!` | Error creation | 3+ | 3-4 |
| `impl_embedding_provider_trait!` | Trait impl generation | 5+ | 15-20 |

### LLM SPI (`swe-llm/llm-provider/src/spi/mod.rs`)
| Macro | Purpose | Usages | Lines/Use |
|-------|---------|--------|-----------|
| `map_llm_error!` | HTTP error mapping | 3+ | 15-20 |
| `llm_provider_init!` | Constructor generation | 3+ | 40-50 |
| `llm_json_response!` | JSON response parsing | 5+ | 10-12 |
| `register_provider_arm!` | Provider registration | 10+ | 25-30 |
| `impl_llm_provider_trait!` | Trait impl generation | 5+ | 15-20 |

### Provider Config (`swe-llm/llm-provider/src/spi/provider_config.rs`)
| Macro | Purpose | Usages | Lines/Use |
|-------|---------|--------|-----------|
| `provider_registry!` | Declarative provider config | 1+ | 50-70 |

### Test Utils (`test-utils/src/provider_testing.rs`)
| Macro | Purpose | Usages | Lines/Use |
|-------|---------|--------|-----------|
| `builder_setters!` | Builder setter generation | 2+ | 10-15 |
| `builder_setters_typed!` | Typed builder setters | 1+ | 8-12 |
| `test_provider!` | Provider test generation | 2+ | 50-60 |

---

## Implementation Roadmap

### Phase 1: Quick Wins (Adoption)
1. [ ] MAC-005: Expand `test_provider!` usage across all providers
2. [ ] MAC-006: Apply `builder_setters!` to existing builders
3. [ ] MAC-007: Export lock macros to shared utility

### Phase 2: New Macros (Development)
4. [ ] MAC-002: Create `secrets_provider_init!`
5. [ ] MAC-009: Create generic `env_var!` macro
6. [ ] MAC-010: Create generic `map_http_error!`

### Phase 3: Major Refactoring
7. [ ] MAC-001: Create `provider_struct!` macro
8. [ ] MAC-003: Extend trait impl macros to all provider types
9. [ ] MAC-004: Unify constructor macro family

### Phase 4: Advanced (Optional)
10. [ ] MAC-008: Create HTTP request macro family
11. [ ] MAC-011: Response type mapping macro
12. [ ] MAC-012: Derive macro for providers

---

## Metrics

### Current State
- **Total Rust Files:** 551
- **Total Crates:** 28
- **Provider Implementations:** 225+
- **Macro Usages:** 74

### Target State
- **Macro Usages:** 200+ (2.7x increase)
- **Lines Eliminated:** 2,590-3,405
- **Boilerplate Reduction:** ~40-50% in provider code

---

## Notes

- Macros should be documented with examples
- Consider publishing macro utilities as separate crate
- Prioritize adoption of existing macros before creating new ones
- Test macro expansions with `cargo expand`
