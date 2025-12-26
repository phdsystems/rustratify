# swe-pbx

> **TLDR:** PBX/Telephony integration framework for SWE Lab Operations - IVR, DTMF, multi-provider support (Asterisk, Twilio, Custom)

A comprehensive telephony integration framework using the **Stratified Encapsulation Architecture (SEA)** pattern. Supports multiple PBX backends with unified IVR and call management APIs.

## Quick Start

```rust
use swe_pbx::{PbxService, TwilioProvider, IvrMenuBuilder};

// Create service with Twilio provider
let provider = TwilioProvider::from_env()?;
let service = PbxService::new(provider);

// Handle incoming call with IVR menu
let menu = IvrMenuBuilder::new()
    .prompt("Welcome to SWE Lab. Press 1 for Support, 2 for Sales.")
    .option('1', "support", Action::Transfer("support@lab"))
    .option('2', "sales", Action::Transfer("sales@lab"))
    .timeout(Duration::from_secs(10))
    .build();

let selection = service.run_menu(&call_id, menu).await?;
```

## Structure

```
swe-pbx/
├── pbx-spi/      # L1: Types, config, provider traits
├── pbx-api/      # L2: Service traits (PbxService, IvrService)
├── pbx-core/     # L3: Implementations, providers, IVR engine
└── swe-pbx/      # L4: Facade (public API)
```

## Supported Providers

| Provider | Status | Transport | Notes |
|----------|--------|-----------|-------|
| Asterisk | Planned | AMI/ARI | On-premise, FreePBX compatible |
| Twilio | Planned | REST/TwiML | Cloud-hosted, webhooks |
| Custom SIP | Planned | SIP/RTP | Build your own |

## Features

- **Multi-Provider Architecture**: Swap between Asterisk, Twilio, or custom SIP
- **IVR Engine**: State machine for interactive voice menus
- **DTMF Handling**: In-band and RFC 2833 support
- **Call Management**: Originate, answer, transfer, hangup
- **Event Streaming**: Real-time call events via async channels

## Build

```bash
# Build all
cargo build -p swe-pbx

# Test
cargo test -p pbx-core

# Check specific layer
cargo check -p pbx-spi
```

## Documentation

- [Overview](./doc/overview.md) - What, How, Why
- [Architecture](./doc/3-design/architecture.md) - SEA pattern design
- [Integration](./doc/3-design/integration.md) - Platform integration patterns

### Guides

- [PBX Fundamentals](./doc/4-development/guides/pbx-fundamentals.md) - Core concepts
- [IVR Design](./doc/4-development/guides/ivr-design.md) - Menu flows, prompts
- [DTMF Handling](./doc/4-development/guides/dtmf-handling.md) - Tone signaling
- [Asterisk Integration](./doc/4-development/guides/asterisk-integration.md) - AMI/ARI setup
- [Twilio Integration](./doc/4-development/guides/twilio-integration.md) - API/TwiML
- [Private PBX Build](./doc/4-development/guides/private-pbx-build.md) - Custom implementation

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                      swe-pbx (Facade)                       │
│                   Public API & Factory                      │
└─────────────────────────┬───────────────────────────────────┘
                          │
┌─────────────────────────▼───────────────────────────────────┐
│                       pbx-core                               │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐  │
│  │ IVR Engine  │  │   Service   │  │     Providers       │  │
│  │ - Menu FSM  │  │ - Routing   │  │ - Asterisk (AMI)    │  │
│  │ - Prompts   │  │ - Events    │  │ - Twilio (REST)     │  │
│  │ - DTMF      │  │ - Registry  │  │ - Custom (SIP)      │  │
│  └─────────────┘  └─────────────┘  └─────────────────────┘  │
└─────────────────────────┬───────────────────────────────────┘
                          │
┌─────────────────────────▼───────────────────────────────────┐
│                        pbx-api                               │
│            PbxService, IvrService traits                     │
└─────────────────────────┬───────────────────────────────────┘
                          │
┌─────────────────────────▼───────────────────────────────────┐
│                        pbx-spi                               │
│   Models, Errors, Config, Events, PbxProvider trait         │
└─────────────────────────────────────────────────────────────┘
```

## License

MIT
