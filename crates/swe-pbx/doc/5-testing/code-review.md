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

## 7. Configuration Management

### Current State

**8 config structs** defined in `pbx-spi/src/config.rs`:
- `ProviderConfig` - Common provider settings (timeout, retries)
- `AsteriskAmiConfig` - Asterisk Manager Interface
- `AsteriskAriConfig` - Asterisk REST Interface
- `AsteriskConfig` - Combined Asterisk config
- `TwilioConfig` - Twilio API credentials
- `CustomSipConfig` - Generic SIP provider
- `SipTransport` - Transport enum (UDP/TCP/TLS/WS/WSS)
- `IvrConfig` - IVR behavior settings

### Strengths

| Feature | Implementation | Status |
|---------|---------------|--------|
| TypedBuilder | All structs have `#[derive(TypedBuilder)]` | ✅ |
| Serde support | `Serialize`/`Deserialize` on all | ✅ |
| Human-readable durations | `humantime_serde` for `Duration` fields | ✅ |
| Default values | Both serde and builder defaults | ✅ |
| Flattened composition | `#[serde(flatten)]` for `ProviderConfig` | ✅ |
| Environment loading | `TwilioConfig::from_env()` | ✅ |
| swe-secrets integration | `load_twilio_config()` in facade | ✅ |

**Good patterns observed**:
```rust
// TypedBuilder with defaults
#[derive(TypedBuilder)]
pub struct ProviderConfig {
    #[builder(setter(into))]
    pub name: String,
    #[builder(default = true)]
    pub enabled: bool,
    #[builder(default = default_timeout())]
    pub timeout: Duration,
}

// Human-readable duration in config files
#[serde(with = "humantime_serde", default = "default_timeout")]
pub timeout: Duration,  // "30s" in TOML/JSON

// Flattened composition
#[serde(flatten)]
pub provider: ProviderConfig,
```

### Issues Identified

| Issue | Location | Severity | Status |
|-------|----------|----------|--------|
| No validation on build/deserialize | All configs | Medium | ✅ Fixed |
| Secrets exposed in Debug output | `auth_token`, `secret`, `password` | High | ✅ Fixed |
| Missing `from_env()` for other providers | `AsteriskAmiConfig`, `CustomSipConfig` | Low | ✅ Fixed |
| No config file loading helper | All configs | Low | ⏳ Pending |
| Duplicated Default impls | All structs | Low | - |

### Security Concern - Secrets in Debug

```rust
// Current: Secrets visible in logs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TwilioConfig {
    pub auth_token: String,  // ⚠ Exposed in Debug output
}

// Debug output:
// TwilioConfig { auth_token: "sk-live-xxxxx", ... }
```

### Recommendations

1. **Add validation methods**:
```rust
impl TwilioConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.account_sid.is_empty() {
            return Err(ConfigError::Missing("account_sid"));
        }
        if !self.default_from.starts_with('+') {
            return Err(ConfigError::Invalid("default_from must be E.164 format"));
        }
        Ok(())
    }
}

// Or use validator crate
#[derive(Validate)]
pub struct TwilioConfig {
    #[validate(length(min = 1))]
    pub account_sid: String,
    #[validate(regex = "E164_REGEX")]
    pub default_from: String,
}
```

2. **Redact secrets in Debug output**:
```rust
use secrecy::{Secret, ExposeSecret};

pub struct TwilioConfig {
    pub auth_token: Secret<String>,  // Debug shows "Secret([REDACTED])"
}

// Or custom Debug impl
impl fmt::Debug for TwilioConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TwilioConfig")
            .field("account_sid", &self.account_sid)
            .field("auth_token", &"***")
            .field("default_from", &self.default_from)
            .finish()
    }
}
```

3. **Add `from_env()` to other configs**:
```rust
impl AsteriskAmiConfig {
    pub fn from_env() -> Result<Self, std::env::VarError> {
        Ok(Self {
            host: std::env::var("ASTERISK_AMI_HOST")
                .unwrap_or_else(|_| "localhost".to_string()),
            port: std::env::var("ASTERISK_AMI_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(5038),
            username: std::env::var("ASTERISK_AMI_USER")?,
            secret: std::env::var("ASTERISK_AMI_SECRET")?,
            tls: std::env::var("ASTERISK_AMI_TLS")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(false),
        })
    }
}
```

4. **Add config file loading helper**:
```rust
impl TwilioConfig {
    pub fn from_file(path: &Path) -> Result<Self, ConfigError> {
        let contents = std::fs::read_to_string(path)?;
        let config: Self = toml::from_str(&contents)?;
        config.validate()?;
        Ok(config)
    }
}
```

5. **Use TypedBuilder's build method for validation**:
```rust
#[derive(TypedBuilder)]
#[builder(build_fn(validate = "Self::validate"))]
pub struct TwilioConfig {
    // ...
}

impl TwilioConfig {
    fn validate(&self) -> Result<(), String> {
        if self.account_sid.is_empty() {
            return Err("account_sid required".into());
        }
        Ok(())
    }
}
```

### Config Loading Priority

Recommended precedence (highest to lowest):
1. Environment variables
2. swe-secrets (keychain/vault)
3. Config file (`.env`, `config.toml`)
4. Default values

```rust
impl TwilioConfig {
    pub async fn load() -> Result<Self, ConfigError> {
        // Try env first
        if let Ok(config) = Self::from_env() {
            return Ok(config);
        }

        // Try secrets service
        #[cfg(feature = "secrets")]
        if let Ok(secrets) = swe_secrets::from_keychain().await {
            if let Ok(config) = swe_pbx::secrets::load_twilio_config(&secrets).await {
                return Ok(config);
            }
        }

        // Fall back to config file
        Self::from_file(Path::new("config.toml"))
    }
}
```

---

## Summary

### Priority Actions

| Priority | Action | Effort | Status |
|----------|--------|--------|--------|
| High | Add `rustboot-error::RetryableError` | 1h | ✅ Done |
| High | Fix silent error swallowing in `get_active_calls` | 15m | ✅ Done |
| High | Add `#[instrument]` to all public methods | 30m | ✅ Done |
| High | Redact secrets in Debug output | 1h | ✅ Done |
| Medium | Create `pbx_provider_init!` macro | 1h | ✅ Done |
| Medium | Add TypedBuilder to config structs | 1h | ✅ Done |
| Medium | Integrate with `swe-secrets` | 2h | ✅ Done |
| Medium | Add config validation | 1h | ✅ Done |
| Low | Add error codes for observability | 30m | ✅ Done |
| Low | Add `from_env()` to other configs | 30m | ✅ Done |
| Low | Add config file loading helpers | 30m | ✅ Done |

### Lines of Code Impact

| Category | Current | After Macros | Savings |
|----------|---------|--------------|---------|
| MenuRunner builder | 186 | ~100 | 86 |
| Provider init boilerplate | ~60/provider | ~10/provider | 50/provider |
| Error mapping | ~30/provider | ~5/provider | 25/provider |
| Test boilerplate | ~80 | ~20 | 60 |
| **Total potential** | ~350+ | ~135 | **~215 lines** |
