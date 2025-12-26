# IVR Design Guide

> Building effective Interactive Voice Response systems

## What is IVR?

**IVR (Interactive Voice Response)** is an automated phone system that interacts with callers using:
- Pre-recorded voice prompts
- Text-to-speech (TTS)
- Touch-tone keypad input (DTMF)
- Speech recognition (ASR)

## IVR Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      IVR System                              │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐      │
│  │   Prompts   │    │    Menu     │    │   Input     │      │
│  │   Engine    │    │   Router    │    │  Collector  │      │
│  └──────┬──────┘    └──────┬──────┘    └──────┬──────┘      │
│         │                  │                  │              │
│         └──────────────────┼──────────────────┘              │
│                            │                                 │
│                     ┌──────▼──────┐                         │
│                     │    State    │                         │
│                     │   Machine   │                         │
│                     └──────┬──────┘                         │
│                            │                                 │
│         ┌──────────────────┼──────────────────┐              │
│         │                  │                  │              │
│  ┌──────▼──────┐    ┌──────▼──────┐    ┌──────▼──────┐      │
│  │  Transfer   │    │   Backend   │    │   Hangup    │      │
│  │   Action    │    │  Callback   │    │   Action    │      │
│  └─────────────┘    └─────────────┘    └─────────────┘      │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

## Menu Tree Design

### Structure Principles

1. **Flat over deep**: Prefer 2-3 levels max
2. **Most common first**: Put popular options at top
3. **Consistent numbering**: 0 for operator, * for back, # for confirm
4. **Escape hatches**: Always allow reaching a human

### Example Menu Tree

```
Main Menu (0)
├── 1: Sales
│   ├── 1: New customers
│   ├── 2: Existing customers
│   └── 0: Back to main
├── 2: Support
│   ├── 1: Technical support
│   ├── 2: Billing
│   ├── 3: Account status
│   └── 0: Back to main
├── 3: Hours & Location
└── 0: Operator

Standard Keys:
* = Repeat/Back
# = Confirm
0 = Operator/Help
```

### Menu Definition in swe-pbx

```rust
use swe_pbx::prelude::*;
use std::time::Duration;

fn create_main_menu() -> IvrMenu {
    IvrMenuBuilder::new()
        .id("main")
        .prompt("Welcome to Acme Corp. \
                Press 1 for Sales. \
                Press 2 for Support. \
                Press 3 for hours and location. \
                Press 0 to speak with an operator.")
        .option('1', "Sales", IvrAction::GoToMenu("sales".to_string()))
        .option('2', "Support", IvrAction::GoToMenu("support".to_string()))
        .option('3', "Hours", IvrAction::PlayMessage(
            AudioSource::Tts {
                text: "We are open Monday through Friday, 9 AM to 5 PM.".to_string(),
                voice: None,
            }
        ))
        .option('0', "Operator", IvrAction::Transfer("operator@queue".to_string()))
        .option('*', "Repeat", IvrAction::Repeat)
        .timeout(Duration::from_secs(10))
        .max_retries(3)
        .on_timeout(IvrAction::Transfer("operator@queue".to_string()))
        .build()
}

fn create_sales_menu() -> IvrMenu {
    IvrMenuBuilder::new()
        .id("sales")
        .prompt("Sales department. \
                Press 1 for new customers. \
                Press 2 for existing customers. \
                Press 0 to return to main menu.")
        .option('1', "New", IvrAction::Transfer("sales-new@queue".to_string()))
        .option('2', "Existing", IvrAction::Transfer("sales-existing@queue".to_string()))
        .option('0', "Back", IvrAction::GoToMenu("main".to_string()))
        .build()
}
```

## Prompt Scripting

### Best Practices

| Do | Don't |
|----|-------|
| Be concise | Ramble or repeat unnecessarily |
| Front-load key info | Bury options at the end |
| Use natural language | Sound robotic |
| Provide timeout warnings | Let caller sit in silence |
| Confirm critical input | Assume correct entry |

### Prompt Templates

```
// Welcome
"Thank you for calling [Company]. [Brief tagline]."

// Menu options (most important first)
"For [department], press [digit]."

// Input collection
"Please enter your [info type], followed by the pound sign."

// Confirmation
"You entered [value]. Press 1 to confirm, or 2 to try again."

// Error - invalid input
"I'm sorry, that wasn't a valid selection. Please try again."

// Error - timeout
"I didn't receive your input. Let me repeat the options."

// Transfer
"Please hold while I transfer you to [department]."

// Goodbye
"Thank you for calling. Goodbye."
```

### Audio vs TTS

| Aspect | Pre-recorded | Text-to-Speech |
|--------|--------------|----------------|
| Quality | Professional | Improving |
| Flexibility | Static | Dynamic |
| Cost | Higher upfront | Lower |
| Maintenance | Re-record changes | Update text |
| Languages | Each recorded | API support |

```rust
// Pre-recorded audio
AudioSource::Url("https://audio.example.com/prompts/welcome.wav".to_string())

// TTS
AudioSource::Tts {
    text: "Welcome to Acme Corp.".to_string(),
    voice: Some("en-US-Neural2-C".to_string()),
}

// File
AudioSource::File("/var/lib/asterisk/sounds/custom/welcome.wav".to_string())
```

## State Machine Patterns

### Linear Flow

```
Start → Prompt → Collect → Validate → Action → End
```

```rust
async fn linear_flow(service: &impl PbxService, call_id: &CallId) -> PbxResult<String> {
    // Play prompt
    service.play(call_id, AudioSource::Tts {
        text: "Please enter your account number.".to_string(),
        voice: None,
    }).await?;

    // Collect input
    let account = service.collect_digits(call_id, InputConfig {
        max_digits: 10,
        min_digits: 8,
        terminator: Some('#'),
        ..Default::default()
    }).await?;

    // Validate
    if !validate_account(&account) {
        return Err(PbxError::InvalidInput("Invalid account".to_string()));
    }

    Ok(account)
}
```

### Branching Flow

```
        ┌───► Option A ───► End A
        │
Start ──┼───► Option B ───► End B
        │
        └───► Option C ───► Submenu ──┬──► Sub A
                                      └──► Sub B
```

```rust
fn create_flow() -> IvrFlow {
    IvrFlow {
        id: "support-flow".to_string(),
        entry_menu: "main".to_string(),
        menus: vec![
            create_main_menu(),
            create_technical_menu(),
            create_billing_menu(),
        ],
    }
}
```

### Loop with Retry

```
                  ┌──────────────┐
                  │              │
                  ▼              │
Start ──► Prompt ──► Collect ──► Validate ──► Invalid
                                    │
                                    ▼
                                  Valid ──► Continue
```

```rust
let config = InputConfig {
    max_retries: 3,
    retry_prompt: Some(AudioPrompt::tts(
        "That wasn't valid. Please try again."
    )),
    ..Default::default()
};
```

## Error Handling

### Timeout Strategy

```rust
IvrMenuBuilder::new()
    .timeout(Duration::from_secs(10))
    .max_retries(3)
    .on_timeout(IvrAction::Transfer("operator".to_string()))
```

### Invalid Input Strategy

```rust
// Retry with guidance
.on_invalid(IvrAction::PlayMessage(AudioSource::Tts {
    text: "I didn't understand. Press 1 for yes, 2 for no.".to_string(),
    voice: None,
}))

// Or transfer after max retries
.on_invalid(IvrAction::Transfer("operator".to_string()))
```

### Graceful Degradation

```rust
async fn handle_ivr_error(
    service: &impl PbxService,
    call_id: &CallId,
    error: IvrError,
) -> PbxResult<()> {
    match error {
        IvrError::MaxRetriesExceeded => {
            service.play(call_id, AudioSource::Tts {
                text: "Let me connect you with an operator.".to_string(),
                voice: None,
            }).await?;
            service.transfer(call_id, "operator").await?;
        }
        IvrError::CallEnded => {
            // Caller hung up - log and exit
            tracing::info!("Caller hung up during IVR");
        }
        _ => {
            // Generic error - try operator
            service.transfer(call_id, "operator").await?;
        }
    }
    Ok(())
}
```

## Multi-language Support

### Language Detection

```rust
fn create_language_menu() -> IvrMenu {
    IvrMenuBuilder::new()
        .id("language")
        .prompt_audio(AudioSource::Url(
            "https://audio.example.com/prompts/language-select.wav".to_string()
        ))
        .option('1', "English", IvrAction::GoToMenu("main-en".to_string()))
        .option('2', "Spanish", IvrAction::GoToMenu("main-es".to_string()))
        .option('3', "French", IvrAction::GoToMenu("main-fr".to_string()))
        .build()
}
```

### Localized Prompts

```rust
struct LocalizedPrompts {
    welcome: HashMap<String, AudioSource>,
    invalid: HashMap<String, AudioSource>,
    timeout: HashMap<String, AudioSource>,
}

impl LocalizedPrompts {
    fn get(&self, key: &str, lang: &str) -> &AudioSource {
        match key {
            "welcome" => self.welcome.get(lang).unwrap_or(&self.welcome["en"]),
            "invalid" => self.invalid.get(lang).unwrap_or(&self.invalid["en"]),
            "timeout" => self.timeout.get(lang).unwrap_or(&self.timeout["en"]),
            _ => &self.welcome["en"],
        }
    }
}
```

## Barge-In

Allow callers to interrupt prompts:

```rust
// Check for barge-in during prompt
let digit = service.play_with_barge_in(call_id, &prompt).await?;

if let Some(d) = digit {
    // User pressed a key - process immediately
    handle_selection(d);
} else {
    // Prompt played fully - wait for input
    let input = service.collect_digits(call_id, config).await?;
}
```

## Testing IVR Flows

### Unit Tests

```rust
#[tokio::test]
async fn test_main_menu_options() {
    let provider = Arc::new(MockProvider::new());
    let ivr = Arc::new(IvrEngine::new(provider.clone()));

    // Simulate pressing '1' for sales
    provider.set_dtmf_response("call-1", "1").await;

    let menu = create_main_menu();
    let selection = ivr.start_menu(&CallId::new("call-1"), &menu).await.unwrap();

    assert_eq!(selection.digits, "1");
    assert_eq!(selection.label, "Sales");
}
```

### Integration Tests

```rust
#[tokio::test]
async fn test_full_support_flow() {
    let service = create_mock_service();
    service.connect_all().await.unwrap();

    // Simulate incoming call
    let call_id = CallId::new("test-call");

    // Run IVR flow
    let flow = create_support_flow();
    let result = service.run_ivr(&call_id, flow).await.unwrap();

    // Verify path taken
    assert_eq!(result.path, vec!["main", "support", "technical"]);
}
```

## Metrics & Analytics

Track IVR performance:

| Metric | Description |
|--------|-------------|
| Containment Rate | % resolved without agent |
| Abandon Rate | % hung up before completion |
| Average Handle Time | Time in IVR |
| Error Rate | Invalid inputs per session |
| Transfer Rate | % transferred to agent |

```rust
struct IvrMetrics {
    sessions_started: Counter,
    sessions_completed: Counter,
    sessions_abandoned: Counter,
    menu_selections: Counter,
    invalid_inputs: Counter,
    transfers: Counter,
    avg_duration: Histogram,
}
```

## Next Steps

- [DTMF Handling](./dtmf-handling.md) - Tone detection details
- [Asterisk Integration](./asterisk-integration.md) - On-premise IVR
- [Twilio Integration](./twilio-integration.md) - Cloud IVR with TwiML
