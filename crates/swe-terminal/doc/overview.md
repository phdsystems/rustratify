# SWE Terminal Overview

> **TLDR:** Terminal execution framework using SEA pattern. Provides async PTY management with pluggable execution environments (local, SSH, container). Event-streaming architecture for real-time output.

## Table of Contents
- [What](#what)
- [How](#how)
- [Why](#why)

## What

SWE Terminal is a terminal execution framework that provides async PTY management with support for multiple execution environments.

**Features:**
- **Session Management** - Create, write, resize, and close terminal sessions
- **Event Streaming** - Real-time output via async event streams (no polling)
- **Multiple Environments** - Local PTY, SSH, containers, pipes
- **Shell Agnostic** - Works with any shell (Nushell default)

**Capabilities:**
- Spawn interactive shells in local PTY
- Stream terminal output in real-time
- Handle resize events for responsive terminals
- Manage multiple concurrent sessions

## How

### Architecture

SWE Terminal follows the 5-layer SEA (Stratified Encapsulation Architecture) pattern:

```
swe-terminal/
├── terminal-common/   # L1: Types, config, errors, events
├── terminal-spi/      # L2: ExecutionEnvironment trait
├── terminal-api/      # L3: TerminalService trait (consumer API)
├── terminal-core/     # L4: DefaultService, LocalPtyEnvironment
└── terminal/          # L5: Facade (re-exports, factory functions)
```

### Layer Responsibilities

| Layer | Purpose |
|-------|---------|
| `terminal-common` | Shared types: `TerminalConfig`, `TerminalEvent`, `TerminalError` |
| `terminal-spi` | `ExecutionEnvironment` trait - implement to add new environments |
| `terminal-api` | `TerminalService` trait - consumer interface |
| `terminal-core` | `DefaultTerminalService`, `LocalPtyEnvironment`, registry |
| `terminal` | Factory functions, re-exports |

### Usage

```rust
use swe_terminal::*;

let service = create_service();

let config = TerminalConfig {
    shell: ShellConfig::default(),
    environment: EnvironmentConfig::LocalPty { rows: 24, cols: 80 },
};

let (session_id, mut stream) = service.create_session(config, None).await?;

service.write(session_id, b"echo hello\n").await?;

while let Some(event) = stream.next().await {
    match event {
        TerminalEvent::Output { data } => print!("{}", String::from_utf8_lossy(&data)),
        TerminalEvent::Exit { .. } => break,
        _ => {}
    }
}
```

### Adding a New Environment

1. Implement `ExecutionEnvironment` trait in `terminal-core`:
```rust
#[async_trait]
impl ExecutionEnvironment for SshEnvironment {
    fn name(&self) -> &str { "ssh" }
    async fn spawn(&self, config: &ShellConfig, cwd: Option<&Path>) -> Result<SessionId, TerminalError> { ... }
    async fn write(&self, session_id: SessionId, data: &[u8]) -> Result<(), TerminalError> { ... }
    async fn read_stream(&self, session_id: SessionId) -> Result<EventStream<TerminalEvent>, TerminalError> { ... }
    async fn resize(&self, session_id: SessionId, rows: u16, cols: u16) -> Result<(), TerminalError> { ... }
    async fn close(&self, session_id: SessionId) -> Result<(), TerminalError> { ... }
}
```

2. Register in `EnvironmentRegistry`

## Why

### Why SEA Architecture?

1. **Extensibility** - Add new execution environments (SSH, containers) without touching core code
2. **Testability** - Mock `ExecutionEnvironment` at SPI layer for unit tests
3. **Separation** - Types, contracts, and implementation are cleanly separated
4. **Reusability** - Use `terminal-common` types without the full implementation

### Why Async Event Streaming?

The legacy `terminal-core` used synchronous polling:
```rust
// Old: Polling (inefficient)
loop {
    if let Some(output) = manager.read(id)? {
        print!("{}", output);
    }
    thread::sleep(Duration::from_millis(10));
}
```

SWE Terminal uses push-based event streaming:
```rust
// New: Event streaming (efficient)
while let Some(event) = stream.next().await {
    match event {
        TerminalEvent::Output { data } => print!("{}", String::from_utf8_lossy(&data)),
        _ => {}
    }
}
```

Benefits:
- No wasted CPU cycles polling
- Immediate output delivery
- Backpressure handling via channels
- Clean shutdown semantics

### Why Multiple Environments?

Different use cases require different execution contexts:
- **Local PTY** - Interactive development shells
- **SSH** - Remote server access
- **Container** - Isolated build environments
- **Pipe** - Non-interactive command execution

One `TerminalService` API works with all of them.

## See Also

- [Architecture](3-design/architecture.md) - Detailed diagrams and data flow
- [Testing Strategy](5-testing/strategy.md) - Test organization
