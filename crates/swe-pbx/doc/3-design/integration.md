# Platform Integration Architecture

> Integration patterns for Asterisk, Twilio, and custom PBX systems

## Integration Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                      swe-pbx Service                             │
└─────────────────────────┬───────────────────────────────────────┘
                          │
         ┌────────────────┼────────────────┐
         │                │                │
         ▼                ▼                ▼
┌─────────────────┐ ┌─────────────────┐ ┌─────────────────┐
│    Asterisk     │ │     Twilio      │ │    Custom       │
│    Provider     │ │    Provider     │ │   SIP Stack     │
├─────────────────┤ ├─────────────────┤ ├─────────────────┤
│ • AMI (Control) │ │ • REST API      │ │ • SIP/RTP       │
│ • ARI (Media)   │ │ • TwiML         │ │ • WebSocket     │
│ • WebSocket     │ │ • Webhooks      │ │ • Direct        │
└────────┬────────┘ └────────┬────────┘ └────────┬────────┘
         │                   │                   │
         ▼                   ▼                   ▼
┌─────────────────┐ ┌─────────────────┐ ┌─────────────────┐
│  Asterisk PBX   │ │  Twilio Cloud   │ │  Custom PBX     │
│  (On-Premise)   │ │  (SaaS)         │ │  (Self-hosted)  │
└─────────────────┘ └─────────────────┘ └─────────────────┘
```

## Asterisk Integration

### Architecture

```
                    ┌─────────────────────────────────────┐
                    │           Asterisk PBX              │
                    ├─────────────────────────────────────┤
                    │                                     │
   AMI (5038/TCP)   │   ┌─────────┐    ┌─────────────┐   │
   ◄────────────────┼───│   AMI   │    │  Dial Plan  │   │
                    │   │ Manager │    │  (contexts) │   │
   ARI (8088/HTTP)  │   └────┬────┘    └──────┬──────┘   │
   ◄────────────────┼───┐    │                │          │
                    │   │    ▼                ▼          │
   ARI WebSocket    │   │ ┌─────────────────────────┐    │
   ◄────────────────┼───┼─│      Asterisk Core     │    │
                    │   │ └───────────┬─────────────┘    │
                    │   │             │                  │
                    │   │             ▼                  │
                    │   │ ┌─────────────────────────┐    │
                    │   └─│         ARI             │    │
                    │     │   (Stasis Apps)         │    │
                    │     └─────────────────────────┘    │
                    │                                     │
                    │   SIP Trunks ◄──► PSTN/Carriers    │
                    └─────────────────────────────────────┘
```

### AMI (Asterisk Manager Interface)

Control interface for call management:

```rust
// Connection
let ami = AsteriskAmiConfig {
    host: "pbx.local".to_string(),
    port: 5038,
    username: "admin".to_string(),
    secret: env::var("AMI_SECRET")?,
    tls: true,
};

// AMI Actions (examples)
// Originate: Create outbound call
Action: Originate
Channel: SIP/trunk/+15551234567
Context: from-internal
Exten: 100
Priority: 1
CallerID: "SWE Lab" <+15559876543>

// Hangup: End a call
Action: Hangup
Channel: SIP/trunk-00000001

// Redirect: Transfer call
Action: Redirect
Channel: SIP/trunk-00000001
Context: from-internal
Exten: 200
Priority: 1
```

### ARI (Asterisk REST Interface)

Rich control for IVR and media:

```
HTTP Endpoints:

GET  /channels                    # List channels
POST /channels                    # Create channel
GET  /channels/{channelId}        # Get channel info
POST /channels/{channelId}/answer # Answer channel
POST /channels/{channelId}/play   # Play media
POST /channels/{channelId}/record # Start recording
DELETE /channels/{channelId}      # Hangup

WebSocket: /events?app=swe-pbx    # Real-time events
```

```rust
// ARI configuration
let ari = AsteriskAriConfig {
    base_url: "http://pbx.local:8088/ari".to_string(),
    username: "asterisk".to_string(),
    password: env::var("ARI_PASSWORD")?,
    app_name: "swe-pbx".to_string(),
};

// Events received via WebSocket
{
    "type": "StasisStart",
    "channel": {
        "id": "1234567890.123",
        "state": "Ring",
        "caller": { "number": "+15551234567" }
    }
}
```

### Dial Plan Integration

```ini
; /etc/asterisk/extensions.conf

[swe-pbx-inbound]
; Route incoming calls to ARI Stasis app
exten => _X.,1,Stasis(swe-pbx,incoming)
exten => _X.,n,Hangup()

[swe-pbx-outbound]
; Outbound through SIP trunk
exten => _+1NXXNXXXXXX,1,Dial(PJSIP/${EXTEN}@trunk)
exten => _+1NXXNXXXXXX,n,Hangup()

[ivr-main]
; Traditional dial plan IVR (alternative to ARI)
exten => s,1,Answer()
exten => s,n,Playback(welcome)
exten => s,n,WaitExten(5)
exten => 1,1,Goto(sales,s,1)
exten => 2,1,Goto(support,s,1)
exten => i,1,Playback(invalid)
exten => i,n,Goto(ivr-main,s,1)
exten => t,1,Goto(operator,s,1)
```

## Twilio Integration

### Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        Your Application                          │
│  ┌─────────────────────────────────────────────────────────────┐│
│  │                    swe-pbx Service                          ││
│  │                                                              ││
│  │  ┌────────────────────────────────────────────────────────┐ ││
│  │  │                 TwilioProvider                         │ ││
│  │  │                                                         │ ││
│  │  │   REST Client ────────► Twilio REST API                │ ││
│  │  │                         (api.twilio.com)               │ ││
│  │  │                                                         │ ││
│  │  │   Webhook Server ◄────── Twilio Webhooks               │ ││
│  │  │   (your-app.com)        (TwiML responses)              │ ││
│  │  └────────────────────────────────────────────────────────┘ ││
│  └─────────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                      Twilio Cloud                                │
│  ┌─────────────────────┐    ┌─────────────────────┐             │
│  │     Voice API       │    │    Phone Numbers     │            │
│  │  • Originate calls  │    │  • +1 555 123 4567   │            │
│  │  • Gather digits    │    │  • Incoming routing  │            │
│  │  • Play audio       │    └─────────────────────┘             │
│  └─────────────────────┘                                        │
│                              │                                   │
│                              ▼                                   │
│                    ┌─────────────────────┐                      │
│                    │   PSTN / Carriers   │                      │
│                    └─────────────────────┘                      │
└─────────────────────────────────────────────────────────────────┘
```

### REST API Usage

```rust
// Configuration
let twilio = TwilioConfig {
    account_sid: env::var("TWILIO_ACCOUNT_SID")?,
    auth_token: env::var("TWILIO_AUTH_TOKEN")?,
    default_from: "+15559876543".to_string(),
    webhook_base_url: Some("https://your-app.com/twilio".to_string()),
    ..Default::default()
};

// Make a call
POST https://api.twilio.com/2010-04-01/Accounts/{sid}/Calls.json
{
    "To": "+15551234567",
    "From": "+15559876543",
    "Url": "https://your-app.com/twilio/voice-handler"
}

// Response
{
    "sid": "CAxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
    "status": "queued",
    "direction": "outbound-api"
}
```

### TwiML (Twilio Markup Language)

```xml
<!-- Simple IVR -->
<Response>
    <Say>Welcome to SWE Lab.</Say>
    <Gather numDigits="1" action="/handle-menu" timeout="10">
        <Say>Press 1 for sales. Press 2 for support.</Say>
    </Gather>
    <Say>We didn't receive any input. Goodbye.</Say>
</Response>

<!-- Transfer -->
<Response>
    <Say>Connecting you to an operator.</Say>
    <Dial>+15559999999</Dial>
</Response>

<!-- Record -->
<Response>
    <Say>Please leave a message after the beep.</Say>
    <Record maxLength="120" action="/handle-recording"/>
</Response>
```

### Webhook Handler

```rust
// Your webhook endpoint
#[post("/twilio/voice-handler")]
async fn voice_handler(Form(params): Form<TwilioWebhookParams>) -> impl IntoResponse {
    let call_sid = params.call_sid;
    let digits = params.digits;

    // Emit event to swe-pbx
    event_tx.send(PbxEvent::DtmfReceived {
        call_id: CallId::new(call_sid),
        channel_id: ChannelId::new(call_sid.clone()),
        tone: DtmfTone::from_char(digits.chars().next().unwrap()).unwrap(),
    }).ok();

    // Return TwiML response
    let twiml = match digits.as_str() {
        "1" => "<Response><Dial>+15551111111</Dial></Response>",
        "2" => "<Response><Dial>+15552222222</Dial></Response>",
        _ => "<Response><Say>Invalid selection.</Say></Response>",
    };

    (
        [("Content-Type", "application/xml")],
        twiml
    )
}
```

## Custom SIP Stack

### Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                      Custom SIP Provider                         │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌────────────────┐  ┌────────────────┐  ┌────────────────┐    │
│  │   SIP Stack    │  │  RTP Handler   │  │  SRTP/DTLS     │    │
│  │   (pjsip)      │  │  (media)       │  │  (security)    │    │
│  └───────┬────────┘  └───────┬────────┘  └───────┬────────┘    │
│          │                   │                   │              │
│          └───────────────────┼───────────────────┘              │
│                              │                                   │
│                    ┌─────────▼─────────┐                        │
│                    │  Session Manager  │                        │
│                    │  (call tracking)  │                        │
│                    └─────────┬─────────┘                        │
│                              │                                   │
│         ┌────────────────────┼────────────────────┐              │
│         ▼                    ▼                    ▼              │
│  ┌─────────────┐      ┌─────────────┐      ┌─────────────┐     │
│  │   REGISTER  │      │    INVITE   │      │    BYE      │     │
│  │  (auth)     │      │  (calls)    │      │  (hangup)   │     │
│  └─────────────┘      └─────────────┘      └─────────────┘     │
│                                                                  │
└──────────────────────────────┬──────────────────────────────────┘
                               │
                               ▼
                    ┌─────────────────────┐
                    │   SIP Server/Proxy  │
                    │   or Direct Peer    │
                    └─────────────────────┘
```

### Configuration

```rust
let custom_sip = CustomSipConfig {
    sip_host: "sip.provider.com".to_string(),
    sip_port: 5061,
    transport: SipTransport::Tls,
    username: Some("user".to_string()),
    password: Some(env::var("SIP_PASSWORD")?),
    realm: Some("sip.provider.com".to_string()),
    srtp: true,
    ..Default::default()
};
```

### SIP Stack Options

| Library | Language | License | Notes |
|---------|----------|---------|-------|
| pjsip | C | GPL/Commercial | Most mature |
| sofia-sip | C | LGPL | Nokia/Ooma |
| oSIP | C | LGPL | Lightweight |
| webrtc-rs | Rust | MIT | WebRTC focus |
| rsip | Rust | MIT | Pure Rust SIP |

## Provider Selection Guide

| Criteria | Asterisk | Twilio | Custom SIP |
|----------|----------|--------|------------|
| Control | Full | Limited | Full |
| Complexity | Medium | Low | High |
| Cost (calls) | Trunk cost | Per-minute | Trunk cost |
| Cost (infra) | Your servers | None | Your servers |
| Scalability | Manual | Automatic | Manual |
| Features | Complete | Most common | Custom |
| Dev Speed | Medium | Fast | Slow |
| Best For | On-prem, full control | Quick start, cloud | Special requirements |

## Migration Strategy

### Asterisk to Twilio

```rust
// Abstract the provider
trait CallService {
    async fn make_call(&self, to: &str, from: &str) -> Result<CallId>;
}

// Asterisk implementation
impl CallService for AsteriskProvider {
    async fn make_call(&self, to: &str, from: &str) -> Result<CallId> {
        // AMI Originate
    }
}

// Twilio implementation
impl CallService for TwilioProvider {
    async fn make_call(&self, to: &str, from: &str) -> Result<CallId> {
        // REST API call
    }
}

// Swap providers without changing app code
let provider: Box<dyn CallService> = if use_cloud {
    Box::new(TwilioProvider::new(config))
} else {
    Box::new(AsteriskProvider::new(config))
};
```

### Multi-Provider Setup

```rust
// Register multiple providers
service.register_provider(Arc::new(asterisk)).await;
service.register_provider(Arc::new(twilio)).await;

// Route by criteria
let provider = if call_request.to.starts_with("+1") {
    "twilio"  // US calls via cloud
} else {
    "asterisk"  // International via on-prem
};

service.set_default_provider(provider).await?;
```

## Security Considerations

### Authentication

| Platform | Method |
|----------|--------|
| Asterisk AMI | Username/Secret |
| Asterisk ARI | HTTP Basic Auth |
| Twilio | Account SID + Auth Token |
| SIP | Digest Auth (RFC 2617) |

### Encryption

| Layer | Asterisk | Twilio | Custom |
|-------|----------|--------|--------|
| Signaling | TLS | HTTPS | TLS |
| Media | SRTP | Built-in | SRTP/DTLS |
| Config | Secrets in env | Secrets in env | Secrets in env |

### Firewall Rules

```
Asterisk:
  - 5060/UDP,TCP (SIP)
  - 5061/TCP (SIP-TLS)
  - 5038/TCP (AMI)
  - 8088/TCP (ARI HTTP)
  - 8089/TCP (ARI HTTPS)
  - 10000-20000/UDP (RTP)

Twilio:
  - Outbound HTTPS only (443)
  - Inbound webhooks (your web server)

Custom SIP:
  - Depends on configuration
```
