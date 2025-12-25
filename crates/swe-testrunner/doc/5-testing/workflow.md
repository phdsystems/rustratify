# Testing Workflow

This document describes the testing pipeline for swe-testrunner.

## Test Layers

```
┌─────────────────────────────────────────────────────────────────┐
│                      Integration Tests                          │
│              (Real project detection & execution)               │
└─────────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────────────────────────────────────┐
│                     DefaultTestExecutor                         │
│                      (testrunner-core)                         │
└─────────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────────────────────────────────────┐
│                     ProviderRegistry                            │
│                      (testrunner-core)                         │
└─────────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────────────────────────────────────┐
│                    PlaywrightProvider                           │
│               (testrunner-core/playwright.rs)                  │
└─────────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────────────────────────────────────┐
│                    Test Fixtures                                │
│              (playwright-project, no-tests-project)             │
└─────────────────────────────────────────────────────────────────┘
```

## Test Types

### 1. Unit Tests (Rust)

Location: `testrunner-core/src/**/*.rs` (inline tests)

```bash
cargo test -p testrunner-core --lib
```

Tests individual functions in isolation.

### 2. Integration Tests (Rust)

Location: `testrunner-core/tests/integration/*.rs`

```bash
cargo test -p testrunner-core --test integration_tests
```

Tests complete workflows with real fixtures:
- `detection_test.rs` - Framework detection
- `playwright_test.rs` - Playwright provider specifics
- `executor_test.rs` - Test execution

### 3. Test Fixtures

Location: `testrunner-core/tests/fixtures/`

```
fixtures/
├── playwright-project/    # Project with Playwright configured
│   ├── package.json       # Contains @playwright/test
│   ├── playwright.config.ts
│   └── tests/
│       └── example.spec.ts
└── no-tests-project/      # Project without test framework
    └── package.json       # No test dependencies
```

## Running Tests

### Run All Tests

```bash
cargo test -p testrunner-core -p testrunner-spi -p testrunner-api -p testrunner-common -p swe-testrunner
```

### Run Specific Test File

```bash
cargo test -p testrunner-core --test integration_tests playwright
```

### Run with Output

```bash
cargo test -p testrunner-core -- --nocapture
```

## Test Coverage by Layer

| Layer | Test Type | Coverage |
|-------|-----------|----------|
| L1 Common | Unit | Types, serialization |
| L2 SPI | Unit | Trait definitions |
| L3 API | Unit | Trait definitions |
| L4 Core | Unit + Integration | Provider logic, executor |
| L5 Facade | Integration | Factory functions |

## Key Test Cases

### Provider Detection

```rust
#[tokio::test]
async fn test_playwright_provider_supports_returns_true() {
    let provider = PlaywrightProvider::new();
    let project_path = get_fixture_path("playwright-project");

    assert!(provider.supports_path(&project_path));
}

#[tokio::test]
async fn test_playwright_provider_detect_finds_config() {
    let provider = PlaywrightProvider::new();
    let project_path = get_fixture_path("playwright-project");

    let result = provider.detect(&project_path).await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_configured);
}
```

### Test File Discovery

```rust
#[tokio::test]
async fn test_playwright_provider_list_tests_finds_spec_files() {
    let provider = PlaywrightProvider::new();
    let project_path = get_fixture_path("playwright-project");

    let result = provider.list_tests(&project_path).await;
    assert!(result.is_ok());

    let test_files = result.unwrap();
    assert!(!test_files.is_empty());
    assert!(test_files.iter().any(|f|
        f.relative_path.to_string_lossy().contains("example.spec.ts")
    ));
}
```

### Executor Creation

```rust
#[tokio::test]
async fn test_executor_creation() {
    let registry = ProviderRegistry::new();
    let _executor = DefaultTestExecutor::new(registry);
}

#[tokio::test]
async fn test_run_id_generation() {
    let registry = ProviderRegistry::new();
    let executor = DefaultTestExecutor::new(registry);

    let id1 = executor.generate_run_id().await;
    let id2 = executor.generate_run_id().await;

    assert_eq!(id1, 1);
    assert_eq!(id2, 2);
}
```

## CI Pipeline

```yaml
- name: Check
  run: cargo check -p testrunner-core --all-targets

- name: Clippy
  run: cargo clippy -p testrunner-core -- -D warnings

- name: Test
  run: cargo test -p testrunner-core --all-targets

- name: Doc
  run: cargo doc -p testrunner-core --no-deps
```

## Adding New Tests

### For New Providers

1. Create fixture project in `tests/fixtures/`
2. Add detection test in `tests/integration/`
3. Add list_tests test
4. Verify provider name and extensions

### For New Features

1. Add unit test in source file
2. Add integration test if needed
3. Update fixtures if required

## Debugging Tests

### Verbose Output

```bash
RUST_LOG=debug cargo test -p testrunner-core -- --nocapture
```

### Single Test

```bash
cargo test -p testrunner-core test_playwright_provider_detect
```

## Test Execution Sequence

```mermaid
sequenceDiagram
    participant Dev as Developer
    participant Cargo as cargo test
    participant Test as Test Function
    participant Executor as DefaultTestExecutor
    participant Registry as ProviderRegistry
    participant Provider as PlaywrightProvider
    participant Fixture as Test Fixture

    Dev->>Cargo: cargo test -p testrunner-core
    Cargo->>Test: run test_playwright_detection()

    Test->>Test: get_fixture_path("playwright-project")
    Test->>Fixture: resolve path

    Test->>Registry: ProviderRegistry::new()
    Registry->>Provider: register(PlaywrightProvider)
    Registry-->>Test: registry

    Test->>Executor: DefaultTestExecutor::new(registry)
    Executor-->>Test: executor

    Test->>Executor: detect(&fixture_path)
    Executor->>Registry: find_provider(&path)
    Registry->>Provider: supports_path(&path)

    Note over Provider: Check package.json<br/>Find playwright.config.ts

    Provider-->>Registry: true
    Registry-->>Executor: &PlaywrightProvider

    Executor->>Provider: detect(&path)
    Provider->>Fixture: read package.json
    Fixture-->>Provider: contents
    Provider->>Fixture: find config file
    Fixture-->>Provider: playwright.config.ts

    Provider-->>Executor: DetectionResult { is_configured: true }
    Executor-->>Test: DetectionResult

    Test->>Test: assert!(result.is_configured)
    Test-->>Cargo: test passed
    Cargo-->>Dev: ok
```

## Integration Test Pipeline

```mermaid
flowchart TB
    subgraph Developer["Developer Machine"]
        IDE[IDE / Terminal]
    end

    subgraph Tests["Test Layers"]
        Unit[Unit Tests<br/>testrunner-core/src/*.rs]
        Integration[Integration Tests<br/>testrunner-core/tests/]
    end

    subgraph Fixtures["Test Fixtures"]
        PW[playwright-project/<br/>package.json<br/>playwright.config.ts<br/>tests/*.spec.ts]
        NoTest[no-tests-project/<br/>package.json]
    end

    subgraph Core["testrunner-core"]
        Executor[DefaultTestExecutor]
        Registry[ProviderRegistry]
        Playwright[PlaywrightProvider]
    end

    IDE -->|cargo test| Tests

    Unit --> Executor
    Unit --> Registry
    Unit --> Playwright

    Integration --> Fixtures
    Integration --> Executor

    Executor --> Registry
    Registry --> Playwright
    Playwright --> Fixtures

    style Tests fill:#1e3a5f
    style Fixtures fill:#2d4a3e
    style Core fill:#2d2d2d
```

## Test Run Workflow

```mermaid
sequenceDiagram
    participant Test as Integration Test
    participant Executor as DefaultTestExecutor
    participant Provider as PlaywrightProvider
    participant Process as npx playwright
    participant Channel as mpsc::channel

    Test->>Executor: run(&project_path, config, files)
    Executor->>Executor: generate_run_id()
    Executor->>Provider: build_command(config)

    Provider-->>Executor: Command args

    Executor->>Process: spawn("npx", ["playwright", "test", ...])
    Process-->>Executor: Child process

    Executor->>Channel: mpsc::channel(100)
    Channel-->>Executor: (tx, rx)

    par Async Tasks
        Executor->>Executor: spawn stdout_reader
    and
        Executor->>Executor: spawn stderr_reader
    and
        Executor->>Executor: spawn completion_waiter
    end

    Executor-->>Test: (run_id, EventStream)

    loop Test Output
        Process->>Channel: stdout line
        Channel->>Test: TestEvent::Output
    end

    Process->>Channel: exit code
    Channel->>Test: TestEvent::Complete

    Test->>Test: Assert results
```

## Provider Detection Workflow

```mermaid
flowchart TD
    subgraph Detection["Framework Detection"]
        Start[Project Path]
        Start --> CheckPkg{package.json<br/>exists?}

        CheckPkg -->|yes| ReadPkg[Read package.json]
        CheckPkg -->|no| NotFound[Not Detected]

        ReadPkg --> CheckDep{Has @playwright/test<br/>dependency?}
        CheckDep -->|yes| FoundDep[Dependency Found]
        CheckDep -->|no| CheckConfig

        FoundDep --> FindConfig
        CheckConfig{Config file<br/>exists?}
        CheckConfig -->|yes| FindConfig[Find Config]
        CheckConfig -->|no| NotFound

        FindConfig --> ConfigTypes{Config Type}
        ConfigTypes --> TS[playwright.config.ts]
        ConfigTypes --> JS[playwright.config.js]
        ConfigTypes --> MTS[playwright.config.mts]

        TS --> Detected[DetectionResult<br/>is_configured: true]
        JS --> Detected
        MTS --> Detected
    end

    subgraph Result["Detection Result"]
        Detected --> Return[Return to Executor]
        NotFound --> ReturnNo[Return Not Detected]
    end

    style Detection fill:#1e3a5f
    style Result fill:#2d4a3e
```

## Test Maintenance

- Keep fixtures minimal (only necessary files)
- Use `get_fixture_path()` helper for portability
- Clean up any created files in tests
- Use `#[tokio::test]` for async tests
