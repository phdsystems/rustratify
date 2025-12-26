# swe-pbx Overview

## What

**swe-pbx** is a telephony integration framework for SWE Lab Operations. It provides:

- **Unified Call Management**: Originate, answer, transfer, and hangup calls across multiple providers
- **IVR Engine**: State machine-based Interactive Voice Response with menu navigation
- **DTMF Handling**: Tone detection and generation for user input
- **Multi-Provider Support**: Asterisk (AMI/ARI), Twilio (REST/TwiML), Custom SIP

## How

The framework uses the **Stratified Encapsulation Architecture (SEA)** pattern:

```
┌─────────────────────────────────────────────────────┐
│              swe-pbx (Facade - L4)                  │
│           Public API, re-exports, factory           │
└─────────────────────────┬───────────────────────────┘
                          │
┌─────────────────────────▼───────────────────────────┐
│                pbx-core (L3)                        │
│   DefaultPbxService, Providers, IVR Engine          │
└─────────────────────────┬───────────────────────────┘
                          │
┌─────────────────────────▼───────────────────────────┐
│                 pbx-api (L2)                        │
│        PbxService, IvrService traits                │
└─────────────────────────┬───────────────────────────┘
                          │
┌─────────────────────────▼───────────────────────────┐
│                 pbx-spi (L1)                        │
│    Models, Errors, Config, Events, PbxProvider      │
└─────────────────────────────────────────────────────┘
```

### Provider Architecture

```
                    ┌─────────────┐
                    │ PbxService  │
                    └──────┬──────┘
                           │
           ┌───────────────┼───────────────┐
           │               │               │
    ┌──────▼──────┐ ┌──────▼──────┐ ┌──────▼──────┐
    │  Asterisk   │ │   Twilio    │ │   Custom    │
    │  Provider   │ │  Provider   │ │    SIP      │
    └──────┬──────┘ └──────┬──────┘ └──────┬──────┘
           │               │               │
    ┌──────▼──────┐ ┌──────▼──────┐ ┌──────▼──────┐
    │  AMI / ARI  │ │  REST API   │ │  SIP Stack  │
    │  WebSocket  │ │  TwiML      │ │  RTP/SRTP   │
    └─────────────┘ └─────────────┘ └─────────────┘
```

### IVR Flow

```
  ┌─────────────┐
  │  Incoming   │
  │    Call     │
  └──────┬──────┘
         │
  ┌──────▼──────┐
  │   Answer    │
  └──────┬──────┘
         │
  ┌──────▼──────┐     ┌─────────────┐
  │ Play Prompt │────►│  Wait DTMF  │
  └─────────────┘     └──────┬──────┘
                             │
         ┌───────────────────┼───────────────────┐
         │                   │                   │
  ┌──────▼──────┐     ┌──────▼──────┐     ┌──────▼──────┐
  │  Option 1   │     │  Option 2   │     │  Timeout    │
  │  Transfer   │     │  Submenu    │     │  Retry/End  │
  └─────────────┘     └─────────────┘     └─────────────┘
```

## Why

### Problem

SWE Lab operations require telephony integration for:
- Support hotlines
- Automated callbacks
- System alerts via phone
- IVR-based self-service

### Solution

swe-pbx provides:

1. **Abstraction**: Single API regardless of telephony backend
2. **Flexibility**: Easy provider switching (cloud ↔ on-premise)
3. **Testability**: Mock provider for development and testing
4. **Extensibility**: Custom provider implementation support
5. **Type Safety**: Rust's type system catches errors at compile time

### Use Cases

| Use Case | Description |
|----------|-------------|
| Support Hotline | IVR menu routing to departments |
| Callback Service | Originate calls for notifications |
| Alert System | Phone alerts for critical events |
| Self-Service | Account lookup, status checks via phone |
| Conference Bridge | Multi-party calls for standups |

## Quick Start

```rust
use swe_pbx::prelude::*;
use std::sync::Arc;

#[tokio::main]
async fn main() -> PbxResult<()> {
    // Create mock provider for testing
    let provider = Arc::new(MockProvider::new());
    let ivr = Arc::new(IvrEngine::new(provider.clone()));
    let service = DefaultPbxService::new(ivr);

    // Register and connect
    service.register_provider(provider).await;
    service.connect_all().await?;

    // Subscribe to events
    let mut events = service.subscribe();
    tokio::spawn(async move {
        while let Ok(event) = events.recv().await {
            println!("Event: {:?}", event);
        }
    });

    // Make a call
    let request = CallRequest::new("+15551234567")
        .from("+15559876543");
    let handle = service.make_call(request).await?;

    println!("Call started: {}", handle.call_id);

    Ok(())
}
```

## Related Documentation

- [Architecture](./3-design/architecture.md) - Full SEA pattern design
- [Integration](./3-design/integration.md) - Platform integration patterns
- [PBX Fundamentals](./4-development/guides/pbx-fundamentals.md) - Core concepts
- [IVR Design](./4-development/guides/ivr-design.md) - Menu flow patterns
- [DTMF Handling](./4-development/guides/dtmf-handling.md) - Tone signaling
