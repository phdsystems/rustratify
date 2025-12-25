# SWE TestRunner

> "Unified test execution across frameworks"

Test execution framework using the **Stratified Encapsulation Architecture (SEA)** pattern.

## Quick Start

```rust
use swe_testrunner::*;

#[tokio::main]
async fn main() -> Result<(), TestRunnerError> {
    let executor = create_executor();

    // Detect test framework
    let detection = executor.detect("./my-project").await?;
    if !detection.is_configured {
        return Err(TestRunnerError::NotDetected);
    }

    // Run tests
    let config = TestConfig::default();
    let (run_id, mut stream) = executor
        .run("./my-project", config, None)
        .await?;

    while let Some(event) = stream.next().await {
        match event {
            TestEvent::Output(output) => println!("{}", output.line),
            TestEvent::Complete(status) => {
                println!("Passed: {}, Failed: {}", status.passed, status.failed);
                break;
            }
            _ => {}
        }
    }

    Ok(())
}
```

## Structure

```
swe-testrunner/
├── testrunner-common/   # L1: Types, config, errors
├── testrunner-spi/      # L2: TestRunnerProvider trait
├── testrunner-api/      # L3: TestExecutor trait
├── testrunner-core/     # L4: Implementation
└── testrunner/          # L5: Facade (public API)
```

## Supported Frameworks

| Framework | Status |
|-----------|--------|
| Playwright | Supported |
| Cypress | Planned |
| Jest | Planned |
| Vitest | Planned |

## Build

```bash
cargo build -p swe-testrunner
cargo test -p testrunner-core
```

## Documentation

- [Overview](./doc/overview.md) - What, How, Why
- [Architecture](./doc/3-design/architecture.md) - Full SEA design, diagrams, data flow
- [Toolchain](./doc/3-design/toolchain.md) - Dependencies, build commands
- [Testing Workflow](./doc/5-testing/workflow.md) - Test pipeline, coverage
- [Quality Centre](./doc/3-design/quality-centre/) - Review process, tools
