# SWE TestRunner Overview

> **TLDR:** Test execution framework using SEA pattern. Unified API for detecting, listing, and running tests across frameworks (Playwright, Cypress, Jest). Real-time event streaming for test output.

## Table of Contents
- [What](#what)
- [How](#how)
- [Why](#why)

## What

SWE TestRunner is a test execution framework that provides a unified interface for running tests across different frameworks.

**Features:**
- **Framework Detection** - Auto-detect Playwright, Cypress, Jest, Vitest
- **Test Discovery** - List test files in a project
- **Test Execution** - Run tests with real-time output streaming
- **Cancellation** - Cancel running tests by run ID

**Supported Frameworks:**
| Framework | Status |
|-----------|--------|
| Playwright | Supported |
| Cypress | Planned |
| Jest | Planned |
| Vitest | Planned |

## How

### Architecture

SWE TestRunner follows the 5-layer SEA (Stratified Encapsulation Architecture) pattern:

```
swe-testrunner/
├── testrunner-common/   # L1: Types, config, errors, events
├── testrunner-spi/      # L2: TestRunnerProvider trait
├── testrunner-api/      # L3: TestExecutor, TestDetector traits
├── testrunner-core/     # L4: DefaultExecutor, PlaywrightProvider
└── testrunner/          # L5: Facade (re-exports, factory functions)
```

### Layer Responsibilities

| Layer | Purpose |
|-------|---------|
| `testrunner-common` | Shared types: `TestConfig`, `TestEvent`, `TestRunnerError` |
| `testrunner-spi` | `TestRunnerProvider` trait - implement to add new frameworks |
| `testrunner-api` | `TestExecutor`, `TestDetector` traits - consumer interface |
| `testrunner-core` | `DefaultTestExecutor`, `PlaywrightProvider`, registry |
| `testrunner` | Factory functions, re-exports |

### Usage

```rust
use swe_testrunner::*;

let executor = create_executor();

// Detect framework
let detection = executor.detect("./my-project").await?;
if !detection.is_configured {
    return Err(TestRunnerError::NotDetected);
}

// Run tests
let config = TestConfig::default();
let (run_id, mut stream) = executor.run("./my-project", config, None).await?;

while let Some(event) = stream.next().await {
    match event {
        TestEvent::Output(output) => println!("{}", output.line),
        TestEvent::Progress(status) => println!("Running: {}/{}", status.passed, status.total_tests),
        TestEvent::Complete(status) => {
            println!("Passed: {}, Failed: {}", status.passed, status.failed);
            break;
        }
    }
}
```

### Adding a New Framework Provider

1. Implement `TestRunnerProvider` trait in `testrunner-core`:
```rust
pub struct CypressProvider;

impl Provider for CypressProvider {
    fn name(&self) -> &str { "cypress" }
    fn extensions(&self) -> &[&str] { &[".cy.ts", ".cy.js"] }
    fn supports_path(&self, path: &Path) -> bool { ... }
}

#[async_trait]
impl TestRunnerProvider for CypressProvider {
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError> { ... }
    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError> { ... }
}
```

2. Register in `create_executor()` factory function

## Why

### Why SEA Architecture?

1. **Extensibility** - Add new test frameworks without touching core code
2. **Testability** - Mock `TestRunnerProvider` at SPI layer for unit tests
3. **Separation** - Types, contracts, and implementation are cleanly separated
4. **Reusability** - Use `testrunner-common` types without the full implementation

### Why Unified API?

Before SWE TestRunner, each framework had its own CLI:
```bash
npx playwright test
npx cypress run
npx jest
npx vitest run
```

Each with different:
- Configuration options
- Output formats
- Exit codes

SWE TestRunner provides one API:
```rust
let (run_id, stream) = executor.run(path, config, files).await?;
```

Benefits:
- Consistent experience across frameworks
- Framework-agnostic tooling
- Easy framework switching

### Why Event Streaming?

Test output can be verbose and long-running. Event streaming provides:

1. **Real-time feedback** - See output as tests run
2. **Progress tracking** - Know how many tests passed/failed
3. **Cancellation** - Stop tests mid-run if needed
4. **Resource efficiency** - No buffering entire output in memory

## See Also

- [Architecture](3-design/architecture.md) - Detailed diagrams and data flow
- [Testing Strategy](5-testing/strategy.md) - Test organization
