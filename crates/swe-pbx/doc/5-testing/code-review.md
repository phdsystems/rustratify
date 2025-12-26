# swe-pbx Code Review

> Review of builder pattern, macros, infrastructure, error handling, and logging

## 1. Builder Pattern

### Current State

**MenuRunner (pbx-core/src/ivr/menu.rs)** - Fluent builder for IVR menus:
```rust
MenuRunner::new("main")
    .prompt_tts("Welcome...")
    .transfer_option('1', "Sales", "sales@queue")
    .submenu_option('2', "Support", "support-menu")
    .timeout(Duration::from_secs(10))
    .max_retries(3)
    .build()
```

**CallRequest (pbx-api/src/models.rs)** - Method chaining pattern:
```rust
CallRequest::new("+15551234567")
    .from("+15559876543")
    .timeout(Duration::from_secs(30))
```

**AudioPrompt (pbx-api/src/models.rs)** - Factory methods:
```rust
AudioPrompt::tts("Enter your PIN")
AudioPrompt::url("https://audio.example.com/welcome.wav")
```

### Issues Identified

| Issue | Location | Severity |
|-------|----------|----------|
| No builder for config types | `config.rs` | Medium |
| Manual builder impl (70+ lines) | `MenuRunner` | Low |
| Missing validation on build() | `MenuRunner::build()` | Medium |
| No TypedBuilder derive | All config structs | Low |

### Recommendations

1. **Add TypedBuilder for config structs**:
```rust
// Add to pbx-spi/Cargo.toml
typed-builder = "0.20"

// In config.rs
#[derive(TypedBuilder)]
pub struct TwilioConfig {
    #[builder(setter(into))]
    pub account_sid: String,
    #[builder(setter(into))]
    pub auth_token: String,
    #[builder(default = "https://api.twilio.com".to_string())]
    pub api_base_url: String,
    ...
}
```

2. **Add validation to MenuRunner::build()**:
```rust
pub fn build(self) -> Result<IvrMenu, IvrError> {
    if self.menu.options.is_empty() {
        return Err(IvrError::InvalidMenu("Menu has no options".into()));
    }
    Ok(self.menu)
}
```

---

## 2. Macros

### Current State

**No macros defined in swe-pbx** - all implementations are manual.

### Opportunities Identified

| Macro | Lines Saved | Priority |
|-------|-------------|----------|
| `pbx_provider_init!` | ~30 per provider | High |
| `wrap_async_to_sync!` | ~15 per method | Medium |
| `builder_setters!` (from test-utils) | ~40 in MenuRunner | Medium |
| `map_pbx_error!` | ~10 per provider | Low |
| `impl_provider_tracking!` | ~20 per trait | Low |

### Recommended Macros

1. **pbx_provider_init!** - Like `embedding_from_env!`:
```rust
// pbx-spi/src/macros.rs
#[macro_export]
macro_rules! pbx_provider_init {
    ($name:literal, $env_key:expr) => {
        fn name(&self) -> &str { $name }

        pub fn from_env() -> $crate::ProviderResult<Self> {
            let token = std::env::var($env_key).map_err(|_| {
                $crate::ProviderError::Configuration(
                    concat!($env_key, " not set").to_string()
                )
            })?;
            Ok(Self::new(token))
        }
    };
}
```

2. **Use existing builder_setters!** from test-utils:
```rust
// In MenuRunner
impl MenuRunner {
    builder_setters! {
        /// Set menu timeout
        timeout => timeout,
        /// Set max retries
        max_retries => max_retries,
    }
}
```

3. **map_pbx_error!** - Like `map_embedding_error!`:
```rust
#[macro_export]
macro_rules! map_pbx_error {
    ($provider:expr) => {
        fn map_error(status: reqwest::StatusCode, body: &str) -> ProviderError {
            match status.as_u16() {
                401 => ProviderError::AuthenticationFailed(body.to_string()),
                404 => ProviderError::CallNotFound(body.to_string()),
                429 => ProviderError::ResourceExhausted("Rate limited".to_string()),
                _ => ProviderError::provider_specific($provider, None, body),
            }
        }
    };
}
```

---

## 3. Infrastructure (Rustboot) Integration

### Current State

**Not integrated with rustboot** - swe-pbx is standalone.

### Missing Integrations

| Component | Status | Impact |
|-----------|--------|--------|
| `rustboot-error::RetryableError` | Missing | No retry classification |
| `swe-secrets` for API keys | Missing | No secure credential storage |
| `test-utils` macros | Not used | Manual test boilerplate |
| Retry infrastructure | Missing | No automatic retries |

### Recommendations

1. **Add RetryableError impl to ProviderError**:
```rust
// pbx-spi/Cargo.toml
rustboot-error = { path = "../../rustboot-error" }

// errors.rs
use rustboot_error::RetryableError;

impl RetryableError for ProviderError {
    fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::Timeout(_) | Self::Network(_) |
            Self::ConnectionFailed(_) | Self::ResourceExhausted(_)
        )
    }

    fn suggested_delay(&self) -> Option<Duration> {
        match self {
            Self::ResourceExhausted(_) => Some(Duration::from_secs(5)),
            Self::Timeout(_) => Some(Duration::from_millis(500)),
            _ => None,
        }
    }
}
```

2. **Add secrets integration for TwilioConfig**:
```rust
#[cfg(feature = "secrets")]
impl TwilioConfig {
    pub async fn from_secrets<S: swe_secrets::SecretService>(
        secrets: &S
    ) -> Result<Self, ConfigError> {
        let account_sid = secrets.get("TWILIO_ACCOUNT_SID").await?;
        let auth_token = secrets.get("TWILIO_AUTH_TOKEN").await?;
        // ...
    }
}
```

3. **Use test-utils macros**:
```rust
// pbx-core/Cargo.toml
[dev-dependencies]
test-utils = { path = "../../test-utils" }

// In mock.rs tests
use test_utils::test_provider;

test_provider!(
    MockProvider,
    name: "mock",
    env_key: "MOCK_PBX_ENABLED",
    constructor: |_| MockProvider::new()
);
```

---

## 4. Error Handling

### Current State

**Two error layers** (good SEA pattern):
- `ProviderError` (SPI) - Provider-specific errors
- `PbxError` (API) - Consumer-facing errors
- `IvrError` (API) - IVR-specific errors

**Strengths**:
- Uses `thiserror` consistently
- Good error variant coverage
- Proper `#[from]` for error conversion
- `is_retryable()` and `is_client_error()` helpers

### Issues

| Issue | Location | Severity |
|-------|----------|----------|
| No `source()` chain for wrapped errors | `PbxError::IvrError` | Low |
| Missing context in some variants | `PbxError::Timeout` | Low |
| No structured error codes | Both layers | Medium |

### Recommendations

1. **Add error codes for observability**:
```rust
impl ProviderError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotConnected(_) => "PBX_NOT_CONNECTED",
            Self::CallNotFound(_) => "PBX_CALL_NOT_FOUND",
            Self::Timeout(_) => "PBX_TIMEOUT",
            // ...
        }
    }
}
```

2. **Preserve source in IvrError conversion**:
```rust
#[derive(Error, Debug)]
pub enum PbxError {
    #[error("IVR error: {0}")]
    Ivr(#[source] IvrError),  // Use #[source] instead of String
    // ...
}
```

---

## 5. Error Propagation

### Current State

**Proper `?` operator usage** throughout:
```rust
// service.rs - Good pattern
async fn make_call(&self, request: CallRequest) -> PbxResult<CallHandle> {
    let provider = self.get_default_provider().await?;  // ✓ Propagates
    let call_id = provider.originate_call(&request.to, from).await?;  // ✓ Auto-converts
    let info = provider.get_call_info(&call_id).await?;  // ✓ Propagates
    Ok(CallHandle { ... })
}
```

**Good From implementations**:
```rust
impl From<ProviderError> for PbxError { ... }  // ✓
impl From<IvrError> for PbxError { ... }       // ✓
```

### Issues

| Issue | Location | Severity |
|-------|----------|----------|
| Silent error swallowing | `get_active_calls()` | Medium |
| Missing context on propagation | Several methods | Low |

### Specific Issue - Silent Error Swallowing

```rust
// service.rs:206-210 - Errors silently ignored
for provider in providers.iter() {
    if provider.is_connected() {
        if let Ok(calls) = provider.get_active_calls().await {  // ⚠ Errors lost
            all_calls.extend(calls);
        }
    }
}
```

**Fix**:
```rust
for provider in providers.iter() {
    if provider.is_connected() {
        match provider.get_active_calls().await {
            Ok(calls) => all_calls.extend(calls),
            Err(e) => warn!(provider = %provider.name(), error = %e, "Failed to get calls"),
        }
    }
}
```

---

## 6. Logging

### Current State

**Uses tracing** correctly:
```rust
use tracing::{debug, error, info, instrument, warn};
```

**Good patterns observed**:
```rust
// service.rs - Structured logging
info!(provider = %name, "Registering PBX provider");
error!(provider = %provider.name(), error = %e, "Failed to connect provider");
debug!(to = %request.to, from = %from, provider = %provider.name(), "Making call");
```

**Instrumentation**:
```rust
#[instrument(skip(self))]
async fn make_call(&self, request: CallRequest) -> PbxResult<CallHandle> { ... }
```

### Issues

| Issue | Location | Severity |
|-------|----------|----------|
| Inconsistent instrumentation | Most methods missing `#[instrument]` | Medium |
| No span for IVR sessions | `IvrEngine` | Medium |
| Missing log levels in some paths | `MockProvider` | Low |

### Recommendations

1. **Add `#[instrument]` to all public async methods**:
```rust
#[instrument(skip(self), fields(call_id = %call_id))]
async fn answer_call(&self, call_id: &CallId) -> PbxResult<()> { ... }

#[instrument(skip(self), fields(call_id = %call_id, to = %to))]
async fn transfer(&self, call_id: &CallId, to: &str) -> PbxResult<()> { ... }
```

2. **Add IVR session span**:
```rust
// ivr/engine.rs
#[instrument(skip(self, menu), fields(call_id = %call_id, menu_id = %menu.id))]
async fn start_menu(&self, call_id: &CallId, menu: &IvrMenu) -> IvrResult<IvrSelection> {
    let span = tracing::info_span!("ivr_session", call_id = %call_id);
    async move {
        // ... implementation
    }.instrument(span).await
}
```

3. **Add logging macros for consistent format**:
```rust
// pbx-spi/src/macros.rs
#[macro_export]
macro_rules! log_call_event {
    ($level:ident, $call_id:expr, $event:literal $(, $($k:ident = $v:expr),*)?) => {
        tracing::$level!(call_id = %$call_id, event = $event $(, $($k = $v),)*);
    };
}

// Usage
log_call_event!(info, call_id, "answered");
log_call_event!(debug, call_id, "dtmf_received", tone = %tone);
```

---

## Summary

### Priority Actions

| Priority | Action | Effort |
|----------|--------|--------|
| High | Add `rustboot-error::RetryableError` | 1h |
| High | Fix silent error swallowing in `get_active_calls` | 15m |
| High | Add `#[instrument]` to all public methods | 30m |
| Medium | Create `pbx_provider_init!` macro | 1h |
| Medium | Add TypedBuilder to config structs | 1h |
| Medium | Integrate with `swe-secrets` | 2h |
| Low | Add error codes for observability | 30m |
| Low | Use `builder_setters!` from test-utils | 30m |

### Lines of Code Impact

| Category | Current | After Macros | Savings |
|----------|---------|--------------|---------|
| MenuRunner builder | 186 | ~100 | 86 |
| Provider init boilerplate | ~60/provider | ~10/provider | 50/provider |
| Error mapping | ~30/provider | ~5/provider | 25/provider |
| Test boilerplate | ~80 | ~20 | 60 |
| **Total potential** | ~350+ | ~135 | **~215 lines** |
