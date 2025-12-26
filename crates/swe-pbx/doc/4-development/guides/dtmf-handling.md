# DTMF Handling Guide

> Dual-Tone Multi-Frequency signaling for telephony input

## What is DTMF?

**DTMF (Dual-Tone Multi-Frequency)** is the signaling system used by touch-tone telephones. Each button press generates two simultaneous tones:

```
              1209 Hz   1336 Hz   1477 Hz   1633 Hz
           ┌─────────┬─────────┬─────────┬─────────┐
  697 Hz   │    1    │    2    │    3    │    A    │
           ├─────────┼─────────┼─────────┼─────────┤
  770 Hz   │    4    │    5    │    6    │    B    │
           ├─────────┼─────────┼─────────┼─────────┤
  852 Hz   │    7    │    8    │    9    │    C    │
           ├─────────┼─────────┼─────────┼─────────┤
  941 Hz   │    *    │    0    │    #    │    D    │
           └─────────┴─────────┴─────────┴─────────┘

Note: A, B, C, D are extended tones (rarely used)
```

## DTMF Transmission Methods

### In-Band DTMF

Tones transmitted within the audio stream:

```
┌────────────────────────────────────────────────────┐
│                  RTP Audio Stream                   │
├────────────────────────────────────────────────────┤
│  [voice][voice][DTMF][DTMF][DTMF][voice][voice]   │
│                   ▲     ▲     ▲                    │
│                   │     │     │                    │
│                   └─────┴─────┘                    │
│                   Digit "5" tones                  │
└────────────────────────────────────────────────────┘
```

**Pros:**
- Works with any audio path
- No special support needed

**Cons:**
- Can be corrupted by compression
- May not work with low-bitrate codecs
- Harder to detect reliably

### Out-of-Band DTMF (RFC 2833)

Tones sent as special RTP events:

```
┌────────────────────────────────────────────────────┐
│                  RTP Audio Stream                   │
├────────────────────────────────────────────────────┤
│  [voice][voice][voice][voice][voice][voice]       │
└────────────────────────────────────────────────────┘

┌────────────────────────────────────────────────────┐
│               RTP Event Stream (RFC 2833)           │
├────────────────────────────────────────────────────┤
│              [Event: digit=5, duration=160ms]      │
└────────────────────────────────────────────────────┘
```

**Pros:**
- Reliable regardless of codec
- Precise timing information
- Industry standard

**Cons:**
- Requires endpoint support
- Slightly more complex setup

### SIP INFO Method

DTMF sent via SIP signaling:

```
SIP/2.0 INFO
Content-Type: application/dtmf-relay

Signal=5
Duration=160
```

**Pros:**
- Works when RTP is not directly accessible
- Useful for some WebRTC scenarios

**Cons:**
- Higher latency
- Less common

## DTMF in swe-pbx

### Tone Enumeration

```rust
use swe_pbx::DtmfTone;

// Standard digits
let digit = DtmfTone::D5;  // Digit 5
let star = DtmfTone::Star; // *
let hash = DtmfTone::Pound; // #

// Extended (A-D)
let extended = DtmfTone::A;

// Convert from char
let tone = DtmfTone::from_char('5'); // Some(DtmfTone::D5)
let invalid = DtmfTone::from_char('X'); // None

// Convert to char
let c = DtmfTone::D5.to_char(); // '5'
```

### Tone Sequences

```rust
use swe_pbx::DtmfSequence;

// From string
let pin = DtmfSequence::from("1234#");
assert_eq!(pin.len(), 5);
assert_eq!(pin.as_string(), "1234#");

// Build programmatically
let mut seq = DtmfSequence::new();
seq.push(DtmfTone::D1);
seq.push(DtmfTone::D2);
seq.push(DtmfTone::D3);
seq.push(DtmfTone::D4);
seq.push(DtmfTone::Pound);
```

### Collecting DTMF Input

```rust
use swe_pbx::{InputConfig, DtmfTone};
use std::time::Duration;

// Basic collection
let config = InputConfig {
    max_digits: 4,
    min_digits: 4,
    terminator: Some('#'),
    first_digit_timeout: Duration::from_secs(10),
    inter_digit_timeout: Duration::from_secs(5),
    ..Default::default()
};

let pin = service.collect_digits(&call_id, config).await?;
println!("PIN entered: {}", pin);
```

### Sending DTMF

```rust
// Send digits on active call
service.send_dtmf(&call_id, "1234#").await?;

// Use case: Navigating external IVR
service.send_dtmf(&call_id, "1").await?;  // Select option 1
tokio::time::sleep(Duration::from_secs(2)).await;
service.send_dtmf(&call_id, "5551234#").await?;  // Enter extension
```

## Timing Parameters

### Standard Timing

| Parameter | Value | Description |
|-----------|-------|-------------|
| Tone Duration | 50-100ms | Minimum tone length |
| Inter-Digit Gap | 50ms | Pause between tones |
| First Digit Timeout | 5-10s | Time to wait for first input |
| Inter-Digit Timeout | 3-5s | Time between digits |

### Configuration

```rust
use swe_pbx::DtmfInputConfig;

let config = DtmfInputConfig {
    max_digits: 16,  // Max PIN length
    terminator: Some(DtmfTone::Pound),  // # to finish
    first_digit_timeout: Duration::from_secs(10),
    inter_digit_timeout: Duration::from_secs(5),
};
```

## Common Patterns

### PIN Entry

```rust
async fn collect_pin(service: &impl PbxService, call_id: &CallId) -> PbxResult<String> {
    let prompt = AudioPrompt::tts("Please enter your 4-digit PIN, followed by pound.");

    let config = InputConfig {
        max_digits: 4,
        min_digits: 4,
        terminator: Some('#'),
        first_digit_timeout: Duration::from_secs(15),
        inter_digit_timeout: Duration::from_secs(10),
        pattern: Some(r"^\d{4}$".to_string()),  // Exactly 4 digits
        max_retries: 3,
        retry_prompt: Some(AudioPrompt::tts("Invalid PIN. Please try again.")),
        ..Default::default()
    };

    service.play(&call_id, prompt.source).await?;
    service.collect_digits(&call_id, config).await
}
```

### Account Number

```rust
async fn collect_account(service: &impl PbxService, call_id: &CallId) -> PbxResult<String> {
    let config = InputConfig {
        max_digits: 12,
        min_digits: 8,
        terminator: Some('#'),
        pattern: Some(r"^\d{8,12}$".to_string()),
        prompt: Some(AudioPrompt::tts(
            "Please enter your account number, followed by pound."
        )),
        ..Default::default()
    };

    service.collect_digits(&call_id, config).await
}
```

### Yes/No Confirmation

```rust
async fn confirm(service: &impl PbxService, call_id: &CallId, message: &str) -> PbxResult<bool> {
    let prompt = AudioPrompt::tts(format!(
        "{}. Press 1 to confirm, or 2 to cancel.",
        message
    ));

    let config = InputConfig {
        max_digits: 1,
        min_digits: 1,
        terminator: None,  // Single digit, no terminator
        pattern: Some(r"^[12]$".to_string()),
        ..Default::default()
    };

    service.play(&call_id, prompt.source).await?;
    let input = service.collect_digits(&call_id, config).await?;

    Ok(input == "1")
}
```

### Phone Number Entry

```rust
async fn collect_phone(service: &impl PbxService, call_id: &CallId) -> PbxResult<String> {
    let config = InputConfig {
        max_digits: 11,  // 1 + 10 digit US number
        min_digits: 10,
        terminator: Some('#'),
        pattern: Some(r"^1?\d{10}$".to_string()),
        prompt: Some(AudioPrompt::tts(
            "Please enter the phone number you wish to call, followed by pound."
        )),
        ..Default::default()
    };

    let mut number = service.collect_digits(&call_id, config).await?;

    // Normalize to 10 digits
    if number.len() == 11 && number.starts_with('1') {
        number = number[1..].to_string();
    }

    Ok(number)
}
```

## Error Handling

### Timeout Handling

```rust
match service.collect_digits(&call_id, config).await {
    Ok(digits) => {
        // Process input
    }
    Err(PbxError::Timeout) => {
        // No input received
        service.play(&call_id, AudioSource::Tts {
            text: "We didn't receive your input. Goodbye.".to_string(),
            voice: None,
        }).await?;
        service.hangup(&call_id).await?;
    }
    Err(e) => {
        // Other error
        return Err(e);
    }
}
```

### Invalid Input Handling

```rust
async fn collect_with_retry(
    service: &impl PbxService,
    call_id: &CallId,
    config: InputConfig,
) -> PbxResult<String> {
    let mut attempts = 0;

    loop {
        match service.collect_digits(&call_id, config.clone()).await {
            Ok(input) => return Ok(input),
            Err(PbxError::InvalidInput(_)) if attempts < config.max_retries => {
                attempts += 1;
                if let Some(ref retry_prompt) = config.retry_prompt {
                    service.play(&call_id, retry_prompt.source.clone()).await?;
                }
            }
            Err(e) => return Err(e),
        }
    }
}
```

## Events

### DTMF Event Handling

```rust
let mut events = service.subscribe();

while let Ok(event) = events.recv().await {
    match event {
        PbxEvent::DtmfReceived { call_id, channel_id, tone } => {
            println!("Call {}: DTMF {} received", call_id, tone.to_char());

            // Handle real-time DTMF (barge-in, etc.)
            if tone == DtmfTone::Star {
                // * pressed - maybe cancel current action
            }
        }
        _ => {}
    }
}
```

## Provider-Specific Notes

### Asterisk

```ini
; Asterisk DTMF configuration (sip.conf)
[general]
dtmfmode=rfc2833  ; Recommended
; dtmfmode=inband  ; Fallback
; dtmfmode=info    ; SIP INFO method

relaxdtmf=yes     ; Accept slightly off-spec tones
```

### Twilio

Twilio handles DTMF via TwiML:

```xml
<Response>
    <Gather numDigits="4" action="/handle-pin" timeout="10">
        <Say>Please enter your PIN.</Say>
    </Gather>
    <Say>We didn't receive any input. Goodbye.</Say>
</Response>
```

### FreeSWITCH

```xml
<action application="read" data="4 4 /sounds/enter_pin.wav pin 10000 #"/>
```

## Testing

### Mock DTMF Responses

```rust
#[tokio::test]
async fn test_pin_collection() {
    let provider = Arc::new(MockProvider::new());

    // Set expected DTMF response
    provider.set_dtmf_response("test-call", "1234").await;

    let service = create_test_service(provider);
    let call_id = CallId::new("test-call");

    let config = InputConfig {
        max_digits: 4,
        ..Default::default()
    };

    let pin = service.collect_digits(&call_id, config).await.unwrap();
    assert_eq!(pin, "1234");
}
```

### Timing Tests

```rust
#[tokio::test]
async fn test_timeout() {
    let provider = Arc::new(MockProvider::new());
    // Don't set any DTMF response - will timeout

    let config = InputConfig {
        first_digit_timeout: Duration::from_millis(100),
        ..Default::default()
    };

    let result = service.collect_digits(&call_id, config).await;
    assert!(matches!(result, Err(PbxError::Timeout)));
}
```

## Security Considerations

### Sensitive Data

- Never log DTMF sequences containing PINs/passwords
- Clear sensitive data from memory after use
- Use masking in any user-facing display

```rust
// DON'T
tracing::info!("User entered PIN: {}", pin);

// DO
tracing::info!("User entered PIN: ****");
```

### Brute Force Protection

```rust
struct AttemptTracker {
    attempts: HashMap<CallId, u32>,
    max_attempts: u32,
}

impl AttemptTracker {
    fn check(&mut self, call_id: &CallId) -> bool {
        let count = self.attempts.entry(call_id.clone()).or_insert(0);
        *count += 1;
        *count <= self.max_attempts
    }
}
```

## Next Steps

- [IVR Design](./ivr-design.md) - Using DTMF in IVR menus
- [Asterisk Integration](./asterisk-integration.md) - Asterisk DTMF setup
- [Twilio Integration](./twilio-integration.md) - Twilio DTMF handling
