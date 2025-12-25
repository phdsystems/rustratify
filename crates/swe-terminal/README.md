# SWE Terminal

> "From local PTY to remote execution environments"

Terminal execution framework using the **Stratified Encapsulation Architecture (SEA)** pattern.

## Quick Start

```rust
use swe_terminal::*;

#[tokio::main]
async fn main() -> Result<(), TerminalError> {
    let service = create_service();

    let config = TerminalConfig {
        shell: ShellConfig::default(),
        environment: EnvironmentConfig::LocalPty { rows: 24, cols: 80 },
    };

    let (session_id, mut stream) = service
        .create_session(config, None)
        .await?;

    service.write(session_id, b"echo hello\n").await?;

    while let Some(event) = stream.next().await {
        match event {
            TerminalEvent::Output { data } => print!("{}", String::from_utf8_lossy(&data)),
            TerminalEvent::Exit { .. } => break,
            _ => {}
        }
    }

    Ok(())
}
```

## Structure

```
swe-terminal/
├── terminal-common/   # L1: Types, config, errors
├── terminal-spi/      # L2: ExecutionEnvironment trait
├── terminal-api/      # L3: TerminalService trait
├── terminal-core/     # L4: Implementation
└── terminal/          # L5: Facade (public API)
```

## Build

```bash
cargo build -p swe-terminal
cargo test -p terminal-core
```

## Documentation

- [Overview](./doc/overview.md) - What, How, Why
- [Architecture](./doc/3-design/architecture.md) - Full SEA design, diagrams, data flow
- [Toolchain](./doc/3-design/toolchain.md) - Dependencies, build commands
- [Testing Workflow](./doc/5-testing/workflow.md) - Test pipeline, coverage
- [Quality Centre](./doc/3-design/quality-centre/) - Review process, tools
