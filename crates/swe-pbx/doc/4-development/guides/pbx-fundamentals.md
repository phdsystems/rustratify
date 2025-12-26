# PBX Fundamentals

> Understanding Private Branch Exchange systems for telephony integration

## What is a PBX?

A **PBX (Private Branch Exchange)** is a private telephone network used within an organization. It allows:

- Internal calls between extensions without using the public network
- Shared external lines for inbound/outbound calls
- Advanced features: voicemail, call queues, conferencing, IVR

## PBX Evolution

```
┌─────────────────────────────────────────────────────────────────┐
│                        PBX Evolution                             │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Traditional PBX        IP-PBX              Cloud PBX            │
│  (1960s-2000s)         (2000s-2010s)       (2010s-present)       │
│                                                                  │
│  ┌─────────────┐       ┌─────────────┐     ┌─────────────┐      │
│  │  Hardware   │       │   Server    │     │    Cloud    │      │
│  │  Switch     │       │   + VoIP    │     │   Service   │      │
│  └──────┬──────┘       └──────┬──────┘     └──────┬──────┘      │
│         │                     │                   │              │
│  ┌──────▼──────┐       ┌──────▼──────┐     ┌──────▼──────┐      │
│  │  Analog     │       │    SIP      │     │    API      │      │
│  │  Lines      │       │  Trunks     │     │  + WebRTC   │      │
│  └─────────────┘       └─────────────┘     └─────────────┘      │
│                                                                  │
│  Cost: $$$$$           Cost: $$$           Cost: $/user/mo      │
│  Flex: Low             Flex: Medium        Flex: High            │
└─────────────────────────────────────────────────────────────────┘
```

## Key Components

### 1. Trunks

External connections to the telephone network:

| Trunk Type | Description | Use Case |
|------------|-------------|----------|
| PSTN/POTS | Traditional analog lines | Legacy systems |
| PRI (T1/E1) | Digital trunk, 23-30 channels | Medium businesses |
| SIP Trunk | VoIP connection | Modern systems |

### 2. Extensions

Internal endpoints (phones, softphones):

```
Extension Numbering Example:
├── 100-199: Executive
├── 200-299: Sales
├── 300-399: Support
├── 400-499: Engineering
└── 9xx: System (voicemail, conference)
```

### 3. Dial Plan

Rules for routing calls:

```
// Asterisk dial plan example
[internal]
exten => _2XX,1,Dial(SIP/${EXTEN})

[outbound]
exten => _9NXXNXXXXXX,1,Dial(SIP/trunk/${EXTEN:1})

[ivr-main]
exten => s,1,Answer()
exten => s,n,Playback(welcome)
exten => s,n,WaitExten(5)
exten => 1,1,Goto(sales,s,1)
exten => 2,1,Goto(support,s,1)
```

## SIP Protocol Basics

**SIP (Session Initiation Protocol)** is the standard for VoIP signaling:

### SIP Message Flow

```
      UAC (Caller)                 UAS (Callee)
           │                            │
           │         INVITE             │
           │ ────────────────────────►  │
           │                            │
           │       100 Trying           │
           │ ◄────────────────────────  │
           │                            │
           │       180 Ringing          │
           │ ◄────────────────────────  │
           │                            │
           │         200 OK             │
           │ ◄────────────────────────  │
           │                            │
           │           ACK              │
           │ ────────────────────────►  │
           │                            │
           │ ═══════ RTP Media ═══════  │
           │                            │
           │           BYE              │
           │ ────────────────────────►  │
           │                            │
           │         200 OK             │
           │ ◄────────────────────────  │
           │                            │
```

### Key SIP Methods

| Method | Purpose |
|--------|---------|
| INVITE | Initiate call |
| ACK | Confirm call setup |
| BYE | End call |
| CANCEL | Cancel pending INVITE |
| REGISTER | Register with server |
| OPTIONS | Query capabilities |

### SIP URI Format

```
sip:user@host:port;parameters
sip:+15551234567@sip.example.com:5060;transport=tcp
```

## Call Flow Anatomy

### Outbound Call

```
┌──────────┐    ┌──────────┐    ┌──────────┐    ┌──────────┐
│   App    │    │   PBX    │    │   Trunk  │    │  PSTN    │
└────┬─────┘    └────┬─────┘    └────┬─────┘    └────┬─────┘
     │               │               │               │
     │  Originate    │               │               │
     │──────────────►│               │               │
     │               │    INVITE     │               │
     │               │──────────────►│               │
     │               │               │    INVITE     │
     │               │               │──────────────►│
     │               │               │               │
     │               │               │   180 Ring    │
     │               │               │◄──────────────│
     │   Ringing     │               │               │
     │◄──────────────│               │               │
     │               │               │    200 OK     │
     │               │               │◄──────────────│
     │   Answered    │               │               │
     │◄──────────────│               │               │
     │               │               │               │
     │ ════════════ RTP Audio Stream ═══════════════│
     │               │               │               │
```

### Inbound Call with IVR

```
┌──────────┐    ┌──────────┐    ┌──────────┐
│  Caller  │    │   PBX    │    │   App    │
└────┬─────┘    └────┬─────┘    └────┬─────┘
     │               │               │
     │    INVITE     │               │
     │──────────────►│               │
     │               │  IncomingCall │
     │               │──────────────►│
     │    200 OK     │               │
     │◄──────────────│    Answer     │
     │               │◄──────────────│
     │               │               │
     │   (Audio)     │  PlayPrompt   │
     │◄══════════════│◄──────────────│
     │               │               │
     │   DTMF "1"    │               │
     │──────────────►│  DtmfReceived │
     │               │──────────────►│
     │               │               │
     │               │   Transfer    │
     │               │◄──────────────│
     │    REFER      │               │
     │◄──────────────│               │
```

## Audio Codecs

| Codec | Bandwidth | Quality | Use Case |
|-------|-----------|---------|----------|
| G.711 μ-law | 64 kbps | Excellent | LAN |
| G.711 A-law | 64 kbps | Excellent | LAN (Europe) |
| G.729 | 8 kbps | Good | WAN, limited bandwidth |
| Opus | 6-510 kbps | Excellent | WebRTC, adaptive |
| G.722 | 64 kbps | HD voice | Modern systems |

## Common PBX Software

### Open Source

| Software | Description | Best For |
|----------|-------------|----------|
| **Asterisk** | Most popular open-source PBX | Full control, customization |
| **FreePBX** | Web GUI for Asterisk | Easier management |
| **FreeSwitch** | High-performance softswitch | Carriers, high volume |
| **Kamailio** | SIP proxy/router | Scaling, routing |

### Commercial

| Service | Type | Best For |
|---------|------|----------|
| **Twilio** | Cloud API | Developers, quick start |
| **Vonage** | Cloud API | Enterprise features |
| **3CX** | On-prem/cloud | SMB |
| **Cisco UCM** | Enterprise | Large enterprise |

## Security Considerations

### Common Threats

1. **Toll Fraud**: Unauthorized outbound calls
2. **Eavesdropping**: Unencrypted media interception
3. **DoS Attacks**: Flooding SIP servers
4. **Vishing**: Voice phishing attacks

### Mitigations

```
Security Checklist:
├── [ ] TLS for SIP signaling
├── [ ] SRTP for media encryption
├── [ ] Strong passwords on extensions
├── [ ] IP-based access control
├── [ ] Rate limiting on registrations
├── [ ] Fail2ban for brute force protection
├── [ ] Outbound call restrictions
└── [ ] Regular security audits
```

## Integration with swe-pbx

### Provider Configuration

```rust
use swe_pbx::{AsteriskConfig, TwilioConfig};

// Asterisk (on-premise)
let asterisk = AsteriskConfig {
    ami: Some(AsteriskAmiConfig {
        host: "pbx.local".to_string(),
        port: 5038,
        username: "admin".to_string(),
        secret: std::env::var("AMI_SECRET")?,
        tls: true,
    }),
    ari: Some(AsteriskAriConfig {
        base_url: "https://pbx.local:8089/ari".to_string(),
        username: "asterisk".to_string(),
        password: std::env::var("ARI_PASSWORD")?,
        app_name: "swe-pbx".to_string(),
    }),
    ..Default::default()
};

// Twilio (cloud)
let twilio = TwilioConfig::from_env()?;
```

### Making Calls

```rust
use swe_pbx::prelude::*;

// Originate call
let request = CallRequest::new("+15551234567")
    .from("+15559876543")
    .timeout(Duration::from_secs(30));

let handle = service.make_call(request).await?;

// Handle call events
let mut events = service.subscribe();
while let Ok(event) = events.recv().await {
    match event {
        PbxEvent::Answered { call_id, .. } => {
            println!("Call {} answered", call_id);
        }
        PbxEvent::Hangup { call_id, reason, .. } => {
            println!("Call {} ended: {:?}", call_id, reason);
            break;
        }
        _ => {}
    }
}
```

## Next Steps

- [IVR Design Guide](./ivr-design.md) - Building interactive menus
- [DTMF Handling](./dtmf-handling.md) - Tone signaling details
- [Asterisk Integration](./asterisk-integration.md) - On-premise setup
- [Twilio Integration](./twilio-integration.md) - Cloud API setup
