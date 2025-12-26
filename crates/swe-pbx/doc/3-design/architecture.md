# swe-pbx Architecture

> Stratified Encapsulation Architecture for telephony integration

## Layer Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                    L4: swe-pbx (Facade)                          │
│                                                                  │
│  • Public API surface                                           │
│  • Re-exports from lower layers                                 │
│  • Factory functions (create_mock_service)                      │
│  • Prelude module                                               │
├─────────────────────────────────────────────────────────────────┤
│                    L3: pbx-core                                  │
│                                                                  │
│  • DefaultPbxService implementation                             │
│  • Provider implementations (Asterisk, Twilio, Mock)            │
│  • IVR engine and menu runner                                   │
│  • Call routing and provider orchestration                      │
├─────────────────────────────────────────────────────────────────┤
│                    L2: pbx-api                                   │
│                                                                  │
│  • PbxService trait (call management)                           │
│  • IvrService trait (menu navigation)                           │
│  • Consumer-facing models (CallRequest, IvrMenu, etc.)          │
│  • Consumer error types (PbxError, IvrError)                    │
├─────────────────────────────────────────────────────────────────┤
│                    L1: pbx-spi                                   │
│                                                                  │
│  • PbxProvider trait (provider interface)                       │
│  • Core models (CallId, DtmfTone, CallState, etc.)             │
│  • Provider errors (ProviderError)                              │
│  • Configuration types (AsteriskConfig, TwilioConfig)           │
│  • Event types (PbxEvent)                                       │
└─────────────────────────────────────────────────────────────────┘
```

## Dependency Flow

```
swe-pbx ──────► pbx-core ──────► pbx-api ──────► pbx-spi
   │               │                │                │
   │               │                │                │
   ▼               ▼                ▼                ▼
 Consumers     Providers       Service Impl    Foundation
 (external)    (Asterisk,       (traits)       (types,
               Twilio, etc.)                   errors)
```

## Component Details

### L1: pbx-spi (Service Provider Interface)

Foundation layer defining the vocabulary for telephony operations.

```
pbx-spi/src/
├── lib.rs          # Re-exports
├── models.rs       # CallId, DtmfTone, CallState, AudioSource
├── errors.rs       # ProviderError, ProviderResult
├── config.rs       # AsteriskConfig, TwilioConfig, CustomSipConfig
├── events.rs       # PbxEvent (IncomingCall, DtmfReceived, etc.)
└── traits.rs       # PbxProvider, PbxProviderExt, ProviderHealth
```

**Key Types:**

| Type | Purpose |
|------|---------|
| `CallId` | Unique call identifier |
| `DtmfTone` | DTMF digit enumeration |
| `PbxEvent` | Real-time telephony events |
| `PbxProvider` | Provider implementation trait |
| `ProviderConfig` | Common provider settings |

### L2: pbx-api (Application Programming Interface)

Consumer-facing traits and models.

```
pbx-api/src/
├── lib.rs          # Re-exports (including SPI types)
├── models.rs       # CallRequest, IvrMenu, IvrFlow
├── errors.rs       # PbxError, IvrError
└── traits.rs       # PbxService, IvrService, IvrMenuBuilder
```

**Key Traits:**

```rust
#[async_trait]
pub trait PbxService: Send + Sync {
    async fn make_call(&self, request: CallRequest) -> PbxResult<CallHandle>;
    async fn answer_call(&self, call_id: &CallId) -> PbxResult<()>;
    async fn hangup(&self, call_id: &CallId) -> PbxResult<()>;
    async fn transfer(&self, call_id: &CallId, to: &str) -> PbxResult<()>;
    async fn play(&self, call_id: &CallId, audio: AudioSource) -> PbxResult<String>;
    async fn collect_digits(&self, call_id: &CallId, config: InputConfig) -> PbxResult<String>;
    async fn run_ivr(&self, call_id: &CallId, flow: IvrFlow) -> PbxResult<IvrFlowResult>;
    fn subscribe(&self) -> broadcast::Receiver<PbxEvent>;
    // ... more methods
}

#[async_trait]
pub trait IvrService: Send + Sync {
    async fn start_menu(&self, call_id: &CallId, menu: &IvrMenu) -> IvrResult<IvrSelection>;
    async fn prompt_input(&self, call_id: &CallId, prompt: &AudioPrompt, config: InputConfig) -> IvrResult<String>;
    async fn run_flow(&self, call_id: &CallId, flow: &IvrFlow) -> IvrResult<IvrFlowResult>;
}
```

### L3: pbx-core (Implementation)

Concrete implementations of traits.

```
pbx-core/src/
├── lib.rs
├── service.rs          # DefaultPbxService
├── providers/
│   ├── mod.rs
│   ├── mock.rs         # MockProvider (testing)
│   ├── asterisk.rs     # AsteriskProvider (AMI/ARI)
│   └── twilio.rs       # TwilioProvider (REST/TwiML)
└── ivr/
    ├── mod.rs
    ├── engine.rs       # IvrEngine
    └── menu.rs         # MenuRunner helper
```

**Provider Architecture:**

```
                         ┌──────────────────┐
                         │ DefaultPbxService│
                         └────────┬─────────┘
                                  │
            ┌─────────────────────┼─────────────────────┐
            │                     │                     │
     ┌──────▼──────┐       ┌──────▼──────┐      ┌──────▼──────┐
     │MockProvider │       │  Asterisk   │      │   Twilio    │
     │             │       │  Provider   │      │  Provider   │
     └──────┬──────┘       └──────┬──────┘      └──────┬──────┘
            │                     │                     │
     ┌──────▼──────┐       ┌──────▼──────┐      ┌──────▼──────┐
     │  In-Memory  │       │  AMI/ARI    │      │  REST API   │
     │  HashMap    │       │  WebSocket  │      │  + Webhooks │
     └─────────────┘       └─────────────┘      └─────────────┘
```

### L4: swe-pbx (Facade)

Public entry point for consumers.

```
swe-pbx/src/
└── lib.rs          # Re-exports, factory functions, prelude
```

**What it exports:**

```rust
// From SPI
pub use pbx_spi::{CallId, DtmfTone, PbxEvent, PbxProvider, ...};

// From API
pub use pbx_api::{PbxService, IvrService, CallRequest, IvrMenu, ...};

// From Core
pub use pbx_core::{DefaultPbxService, MockProvider, IvrEngine, ...};

// Factory functions
pub fn create_mock_service() -> DefaultPbxService;

// Prelude for common imports
pub mod prelude { ... }
```

## Event Flow

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│   Provider  │     │   Service   │     │  Consumer   │
│  (Asterisk) │     │  (Default)  │     │    (App)    │
└──────┬──────┘     └──────┬──────┘     └──────┬──────┘
       │                   │                   │
       │  PbxEvent         │                   │
       │  IncomingCall     │                   │
       │──────────────────►│                   │
       │                   │  broadcast        │
       │                   │──────────────────►│
       │                   │                   │
       │                   │  answer_call()    │
       │                   │◄──────────────────│
       │  answer()         │                   │
       │◄──────────────────│                   │
       │                   │                   │
       │  PbxEvent         │                   │
       │  Answered         │                   │
       │──────────────────►│                   │
       │                   │  broadcast        │
       │                   │──────────────────►│
```

## Feature Flags

```toml
[features]
default = []
asterisk = ["pbx-core/asterisk"]      # Enable Asterisk provider
twilio = ["pbx-core/twilio"]          # Enable Twilio provider
all-providers = ["pbx-core/all-providers"]
```

## Error Handling Strategy

```
Provider Layer (L1):           Service Layer (L2):
┌────────────────────┐        ┌────────────────────┐
│   ProviderError    │        │     PbxError       │
├────────────────────┤        ├────────────────────┤
│ • NotConnected     │   ──►  │ • NotConnected     │
│ • CallNotFound     │   ──►  │ • CallNotFound     │
│ • Timeout          │   ──►  │ • Timeout          │
│ • Network          │   ──►  │ • Provider(e)      │
│ • ProviderSpecific │        │ • NoProvider       │
└────────────────────┘        │ • IvrError(e)      │
                              └────────────────────┘
```

## Thread Safety

All public types are `Send + Sync`:

```rust
// PbxProvider requires Send + Sync
#[async_trait]
pub trait PbxProvider: Send + Sync { ... }

// Services are thread-safe
let service = Arc::new(DefaultPbxService::new(ivr));

// Can be shared across tasks
let s1 = service.clone();
tokio::spawn(async move {
    s1.make_call(request).await
});

let s2 = service.clone();
tokio::spawn(async move {
    let mut events = s2.subscribe();
    // ...
});
```

## Configuration Loading

```rust
// Environment variables
let twilio = TwilioConfig::from_env()?;

// Explicit configuration
let asterisk = AsteriskConfig {
    ami: Some(AsteriskAmiConfig {
        host: "pbx.example.com".to_string(),
        port: 5038,
        username: "admin".to_string(),
        secret: std::env::var("AMI_SECRET")?,
        tls: true,
    }),
    ..Default::default()
};

// TOML/JSON deserialization
let config: TwilioConfig = toml::from_str(&config_str)?;
```

## Testing Strategy

| Layer | Test Type | Approach |
|-------|-----------|----------|
| L1 SPI | Unit | Test models, conversions |
| L2 API | Unit | Test builders, error handling |
| L3 Core | Integration | MockProvider for service tests |
| L4 Facade | Integration | Full flow with MockProvider |

```rust
// Example: Testing IVR flow
#[tokio::test]
async fn test_ivr_flow() {
    let provider = Arc::new(MockProvider::new());
    provider.set_dtmf_response("call-1", "1").await;

    let ivr = Arc::new(IvrEngine::new(provider.clone()));
    let service = DefaultPbxService::new(ivr);
    service.register_provider(provider).await;
    service.connect_all().await.unwrap();

    let flow = IvrFlow { ... };
    let result = service.run_ivr(&CallId::new("call-1"), flow).await.unwrap();

    assert_eq!(result.selection.unwrap().digits, "1");
}
```
