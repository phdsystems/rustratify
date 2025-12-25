# SWE TestRunner - Architecture

> "Unified test execution across frameworks"

## Overview

**SWE TestRunner** is a test execution framework built on the Rustratify SEA (Separation of Extension from API) pattern. It provides a unified interface for detecting, listing, and executing tests across different frameworks (Playwright, Cypress, Jest, etc.) while streaming test events in real-time.

This document describes the architecture, data flow, and component interactions.

## High-Level Architecture

```mermaid
flowchart TB
    subgraph Consumers["Consumer Layer"]
        GUI[GUI Backend<br/>Tauri Commands]
        TUI[TUI Application<br/>Test Panel]
        CLI[CLI Tools]
    end

    subgraph Facade["L5: Facade (swe-testrunner)"]
        CreateExecutor[create_executor<br/>Factory Function]
        Exports[Re-exports:<br/>Types, Traits, Providers]
    end

    subgraph API["L3: API Layer (testrunner-api)"]
        TestExecutor[TestExecutor<br/>Async Trait]
        TestDetector[TestDetector<br/>Async Trait]
        TEMethods[run<br/>cancel<br/>status]
        TDMethods[detect<br/>list_tests]
    end

    subgraph SPI["L2: SPI Layer (testrunner-spi)"]
        TRProvider[TestRunnerProvider<br/>Async Trait]
        TRPMethods[detect<br/>list_tests]
    end

    subgraph Common["L1: Common Layer (testrunner-common)"]
        Types[Types:<br/>TestConfig<br/>TestResult]
        Events[Events:<br/>TestEvent<br/>TestOutput]
        Errors[Errors:<br/>TestRunnerError]
    end

    subgraph Core["L4: Core Layer (testrunner-core)"]
        DefaultExecutor[DefaultTestExecutor]
        Playwright[PlaywrightProvider]
        Cypress[CypressProvider<br/>Future]
        Jest[JestProvider<br/>Future]
        Registry[ProviderRegistry]
    end

    GUI --> Facade
    TUI --> Facade
    CLI --> Facade

    Facade --> API
    Facade --> Common

    API --> SPI
    API --> Common

    SPI --> Common

    Core --> SPI
    Core --> Common
    DefaultExecutor --> Registry
    Registry --> Playwright
    Registry --> Cypress
    Registry --> Jest
```

## Design Philosophy

### Key Architectural Decisions

1. **Provider Abstraction**: `TestRunnerProvider` trait defines HOW tests are detected and listed
   - PlaywrightProvider: Detects Playwright via package.json and config files
   - CypressProvider: (Future) Cypress detection
   - JestProvider: (Future) Jest detection

2. **Framework Agnostic**: Same API regardless of underlying test framework
   - Unified test execution interface
   - Consistent event streaming
   - Common configuration model

3. **Async-First Design**: All traits are async from day one
   - Non-blocking test execution
   - Real-time event streaming via channels
   - Process management with tokio

4. **Event Streaming**: Push-based event model using `rustratify::EventStream`
   - Real-time test output (stdout/stderr)
   - Progress updates
   - Completion notifications

## Five-Layer Architecture

Following the Rustratify SEA pattern, swe-testrunner is organized into five distinct layers:

```
swe-testrunner/
├── testrunner-common/   # L1: Shared types, config, errors, events
├── testrunner-spi/      # L2: TestRunnerProvider trait (provider interface)
├── testrunner-api/      # L3: TestExecutor, TestDetector traits (consumer interface)
├── testrunner-core/     # L4: Implementation (providers + default executor)
└── testrunner/          # L5: Facade (re-exports + factory functions)
```

### L1: Common Layer (testrunner-common)

**Purpose:** Shared data structures and types used across all layers

**Key Types:**

```rust
/// Configuration for test execution
pub struct TestConfig {
    pub reporter: Option<String>,
    pub workers: Option<usize>,
    pub headed: Option<bool>,
    pub browser: Option<String>,
    pub timeout: Option<u64>,
    pub retries: Option<u32>,
    pub grep: Option<String>,
    pub project: Option<String>,
    pub update_snapshots: Option<bool>,
    pub ui: Option<bool>,
    pub debug: Option<bool>,
}

/// Output from a test process
pub struct TestOutput {
    pub run_id: String,
    pub line: String,
    pub stream: String,      // "stdout" or "stderr"
    pub timestamp: u64,
}

/// Status of a test run
pub struct TestRunStatus {
    pub run_id: String,
    pub status: String,      // "running", "completed", "failed", "cancelled"
    pub total_tests: u32,
    pub passed: u32,
    pub failed: u32,
    pub skipped: u32,
    pub duration_ms: u64,
}

/// Events emitted during test execution
pub enum TestEvent {
    Output(TestOutput),
    Progress(TestRunStatus),
    Complete(TestRunStatus),
}

/// Errors that can occur during test running
pub enum TestRunnerError {
    NotDetected,
    ProcessSpawnFailed(String),
    ProcessKilled,
    InvalidConfig(String),
    IoError(std::io::Error),
}
```

**Dependencies:** Standard library, serde, thiserror

### L2: SPI Layer (testrunner-spi)

**Purpose:** Service Provider Interface - trait that framework providers implement

**Key Trait:**

```rust
use async_trait::async_trait;
use rustratify::Provider;

/// Test runner provider trait
///
/// Extends rustratify::Provider with test-runner specific async methods.
#[async_trait]
pub trait TestRunnerProvider: Provider {
    /// Detect if this provider is configured in the project
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError>;

    /// List test files in the project
    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError>;
}

/// Result of provider detection
pub struct DetectionResult {
    pub is_configured: bool,
    pub config_path: Option<PathBuf>,
    pub version: Option<String>,
}

/// Represents a test file
pub struct TestFile {
    pub path: PathBuf,
    pub relative_path: PathBuf,
    pub framework: String,
}
```

**Dependencies:** testrunner-common, async-trait, rustratify

### L3: API Layer (testrunner-api)

**Purpose:** Consumer-facing async API for test execution

**Key Traits:**

```rust
use async_trait::async_trait;
use rustratify::EventStream;

/// Stream of test events
pub type TestEventStream = EventStream<TestEvent>;

/// Main consumer API for executing tests
#[async_trait]
pub trait TestExecutor: Send + Sync {
    /// Run tests and return a stream of events
    async fn run(
        &self,
        project_path: &Path,
        config: TestConfig,
        test_files: Option<Vec<String>>,
    ) -> Result<(u32, TestEventStream), TestRunnerError>;

    /// Cancel a running test by run_id
    async fn cancel(&self, run_id: u32) -> Result<(), TestRunnerError>;

    /// Get status of a test run
    async fn status(&self, run_id: u32) -> Result<Option<TestRunStatus>, TestRunnerError>;
}

/// API for detecting test frameworks
#[async_trait]
pub trait TestDetector: Send + Sync {
    /// Detect which test framework is configured
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError>;

    /// List all test files in the project
    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError>;
}
```

**Dependencies:** testrunner-common, testrunner-spi, async-trait, rustratify

### L4: Core Layer (testrunner-core)

**Purpose:** Default implementations of providers and executor

**Key Components:**

#### DefaultTestExecutor

Implements `TestExecutor` and `TestDetector` by delegating to providers via registry.

```rust
pub struct DefaultTestExecutor {
    registry: Arc<ProviderRegistry>,
    running_tests: Arc<RwLock<HashMap<u32, RunningTest>>>,
    next_run_id: Arc<RwLock<u32>>,
}

struct RunningTest {
    run_id: u32,
    status: TestRunStatus,
    cancelled: Arc<AtomicBool>,
    child: Option<Child>,
}
```

#### PlaywrightProvider

Implements `TestRunnerProvider` for Playwright test framework.

```rust
pub struct PlaywrightProvider;

impl Provider for PlaywrightProvider {
    fn name(&self) -> &str { "playwright" }

    fn extensions(&self) -> &[&str] {
        &[".spec.ts", ".spec.js", ".test.ts", ".test.js"]
    }

    fn supports_path(&self, path: &Path) -> bool {
        self.has_playwright_dependency(path) || self.find_config(path).is_some()
    }
}

#[async_trait]
impl TestRunnerProvider for PlaywrightProvider {
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError> {
        // Check package.json for @playwright/test
        // Look for playwright.config.ts/js
    }

    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError> {
        // Walk directory tree
        // Find files matching extensions
    }
}
```

#### ProviderRegistry

Registry for managing test framework providers.

```rust
use rustratify::Registry;

pub type ProviderRegistry = Registry<dyn TestRunnerProvider>;

pub trait ProviderRegistryExt {
    fn find_provider(&self, project_path: &Path) -> Option<&dyn TestRunnerProvider>;
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError>;
    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError>;
}
```

**Dependencies:** testrunner-common, testrunner-spi, testrunner-api, tokio, rustratify, walkdir

### L5: Facade Layer (swe-testrunner)

**Purpose:** Single entry point for consumers with convenience functions

```rust
// Re-export everything from lower layers
pub use test_runner_common::*;
pub use test_runner_api::{TestExecutor, TestDetector, TestEventStream};
pub use test_runner_spi::TestRunnerProvider;

// Re-export core implementations
pub use test_runner_core::{
    DefaultTestExecutor,
    PlaywrightProvider,
    ProviderRegistry,
};

/// Create a new test executor with default configuration
pub fn create_executor() -> impl TestExecutor {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    DefaultTestExecutor::new(registry)
}
```

## Data Flow

### Test Detection Flow

```mermaid
sequenceDiagram
    participant Consumer
    participant Facade as swe-testrunner (L5)
    participant Executor as TestExecutor (L3)
    participant Core as DefaultTestExecutor (L4)
    participant Registry as ProviderRegistry (L4)
    participant Provider as PlaywrightProvider (L4)

    Consumer->>Facade: create_executor()
    Facade->>Core: DefaultTestExecutor::new()
    Core->>Registry: ProviderRegistry::new()
    Registry->>Provider: register(PlaywrightProvider)
    Registry-->>Core: registry
    Core-->>Facade: executor
    Facade-->>Consumer: impl TestExecutor

    Consumer->>Executor: detect(&project_path)
    Executor->>Core: detect(&project_path)
    Core->>Registry: find_provider(&project_path)
    Registry->>Provider: supports_path(&project_path)
    Provider-->>Registry: true
    Registry-->>Core: &PlaywrightProvider
    Core->>Provider: detect(&project_path)

    Note over Provider: Check package.json<br/>Find config file

    Provider-->>Core: DetectionResult
    Core-->>Executor: DetectionResult
    Executor-->>Consumer: DetectionResult
```

### Test Execution Flow

```mermaid
sequenceDiagram
    participant Consumer
    participant Executor as TestExecutor
    participant Core as DefaultTestExecutor
    participant Process as Child Process
    participant Channel as mpsc::channel

    Consumer->>Executor: run(&project_path, config, files)
    Executor->>Core: run(&project_path, config, files)

    Core->>Core: generate_run_id()
    Core->>Core: build_playwright_args()

    Core->>Process: Command::new("npx").spawn()
    Process-->>Core: Child

    Core->>Channel: mpsc::channel(100)
    Channel-->>Core: (tx, rx)

    Core->>Core: spawn stdout reader task
    Core->>Core: spawn stderr reader task
    Core->>Core: spawn completion waiter task

    Core-->>Executor: (run_id, EventStream)
    Executor-->>Consumer: (run_id, EventStream)

    loop Event Stream
        Process->>Channel: stdout/stderr line
        Channel->>Consumer: TestEvent::Output
    end

    Process->>Channel: exit
    Channel->>Consumer: TestEvent::Complete
```

### Event Streaming Architecture

```mermaid
flowchart LR
    subgraph Process["Test Process"]
        NPX[npx playwright test]
        Stdout[stdout]
        Stderr[stderr]
    end

    subgraph Async["Async Runtime"]
        StdoutTask[Stdout Reader<br/>tokio::spawn]
        StderrTask[Stderr Reader<br/>tokio::spawn]
        WaitTask[Completion Waiter<br/>tokio::spawn]
        Channel[mpsc::channel<br/>Buffer: 100]
        Stream[EventStream<br/>ReceiverStream]
    end

    subgraph Consumer["Consumer"]
        Handler[Event Handler<br/>while let Some]
    end

    NPX --> Stdout
    NPX --> Stderr
    Stdout --> StdoutTask
    Stderr --> StderrTask
    StdoutTask -->|TestEvent::Output| Channel
    StderrTask -->|TestEvent::Output| Channel
    WaitTask -->|TestEvent::Complete| Channel
    Channel --> Stream
    Stream --> Handler

    style Process fill:#2d2d2d
    style Async fill:#1e3a5f
    style Consumer fill:#1a472a
```

## Configuration Architecture

```mermaid
classDiagram
    class TestConfig {
        +Option~String~ reporter
        +Option~usize~ workers
        +Option~bool~ headed
        +Option~String~ browser
        +Option~u64~ timeout
        +Option~u32~ retries
        +Option~String~ grep
        +Option~String~ project
        +Option~bool~ update_snapshots
        +Option~bool~ ui
        +Option~bool~ debug
    }

    class DetectionResult {
        +bool is_configured
        +Option~PathBuf~ config_path
        +Option~String~ version
    }

    class TestFile {
        +PathBuf path
        +PathBuf relative_path
        +String framework
    }

    class TestRunStatus {
        +String run_id
        +String status
        +u32 total_tests
        +u32 passed
        +u32 failed
        +u32 skipped
        +u64 duration_ms
    }

    class TestEvent {
        <<enumeration>>
        Output(TestOutput)
        Progress(TestRunStatus)
        Complete(TestRunStatus)
    }

    TestEvent *-- TestRunStatus
```

## State Management

```mermaid
stateDiagram-v2
    [*] --> Created: create_executor()

    Created --> Detecting: detect(&project_path)
    Detecting --> Detected: framework found
    Detecting --> NotDetected: no framework

    Detected --> Running: run(config)
    Running --> Running: Output events
    Running --> Running: Progress events

    Running --> Completed: exit code 0
    Running --> Failed: exit code != 0
    Running --> Cancelled: cancel(run_id)

    Completed --> [*]
    Failed --> [*]
    Cancelled --> [*]
    NotDetected --> [*]

    note right of Running
        Streaming stdout/stderr
        Tracking test progress
        Managing child process
    end note
```

## Extension Points

### Adding New Test Framework Providers

To add a new test framework (e.g., Cypress):

1. **Create provider in L4 (testrunner-core)**:
```rust
pub struct CypressProvider;

impl Provider for CypressProvider {
    fn name(&self) -> &str { "cypress" }

    fn extensions(&self) -> &[&str] {
        &[".cy.ts", ".cy.js", ".spec.cy.ts", ".spec.cy.js"]
    }

    fn supports_path(&self, path: &Path) -> bool {
        self.has_cypress_dependency(path) || self.find_config(path).is_some()
    }
}

#[async_trait]
impl TestRunnerProvider for CypressProvider {
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError> {
        // Check for cypress in package.json
        // Look for cypress.config.ts/js
    }

    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError> {
        // Walk cypress/e2e directory
    }
}
```

2. **Register in factory function**:
```rust
pub fn create_executor() -> impl TestExecutor {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    registry.register(Box::new(CypressProvider::new())); // NEW
    DefaultTestExecutor::new(registry)
}
```

## Error Handling

```mermaid
flowchart TD
    A[Operation] --> B{Error?}
    B -->|No| C[Success]
    B -->|Yes| D{Error Type}

    D -->|No Framework| E[TestRunnerError::NotDetected]
    D -->|Spawn Failed| F[TestRunnerError::ProcessSpawnFailed]
    D -->|Process Killed| G[TestRunnerError::ProcessKilled]
    D -->|Bad Config| H[TestRunnerError::InvalidConfig]
    D -->|I/O Error| I[TestRunnerError::IoError]

    E --> J[Return Error]
    F --> J
    G --> J
    H --> J
    I --> J

    style E fill:#cc6600
    style F fill:#cc0000
    style G fill:#cc6600
    style H fill:#cc6600
    style I fill:#cc0000
```

## Integration with SWE Studio

```mermaid
flowchart TB
    subgraph GUI["Tauri Backend"]
        CMD[test_run<br/>Command]
        Handler[Event Handler]
    end

    subgraph Core["swe-testrunner"]
        Executor[TestExecutor]
        Stream[EventStream]
    end

    subgraph Frontend["React UI"]
        TestPanel[Test Panel<br/>Component]
        Results[Test Results<br/>Display]
    end

    Frontend -->|IPC: run_tests| CMD
    CMD -->|run()| Executor
    Executor -->|events| Stream
    Stream -->|emit| Handler
    Handler -->|IPC: test_event| TestPanel
    TestPanel --> Results

    style GUI fill:#2d2d2d
    style Core fill:#1e3a5f
    style Frontend fill:#1a472a
```

## Future Enhancements

### Phase 1 - Core Framework (Complete)
- [x] PlaywrightProvider
- [x] Test detection and listing
- [x] Process execution with streaming
- [x] Cancellation support

### Phase 2 - Additional Frameworks
- [ ] CypressProvider
- [ ] JestProvider
- [ ] VitestProvider
- [ ] MochaProvider

### Phase 3 - Advanced Features
- [ ] Test result parsing (not just streaming)
- [ ] Coverage reporting
- [ ] Parallel test execution management
- [ ] Test history and trends

### Phase 4 - IDE Integration
- [ ] VS Code extension
- [ ] IntelliJ plugin
- [ ] Watch mode

## ASCII Art Diagrams

### Layer Dependencies

```
┌─────────────────────────────────────────────────────────┐
│                  L5: Facade (swe-testrunner)               │
│  ┌─────────────────────────────────────────────────┐   │
│  │ create_executor()                               │   │
│  │ Re-exports: All types, traits, implementations  │   │
│  └─────────────────────────────────────────────────┘   │
└────────────────────┬────────────────────────────────────┘
                     │
        ┌────────────┴────────────┐
        ↓                         ↓
┌──────────────────┐      ┌──────────────────┐
│ L3: API Layer    │      │ L4: Core Layer   │
│ (testrunner-api)│      │ (testrunner-core)
│                  │      │                  │
│ TestExecutor     │←─────┤ DefaultExecutor  │
│ TestDetector     │      │ PlaywrightProv.  │
│ (traits)         │      │ Registry         │
└────────┬─────────┘      └────────┬─────────┘
         │                         │
         ↓                         ↓
┌─────────────────────────────────────────┐
│      L2: SPI Layer (testrunner-spi)    │
│                                         │
│        TestRunnerProvider (trait)       │
│       detect, list_tests                │
└────────────────┬────────────────────────┘
                 │
                 ↓
┌─────────────────────────────────────────┐
│  L1: Common Layer (testrunner-common)  │
│                                         │
│  Config, Events, Errors, Types          │
│  TestConfig, TestEvent, etc.            │
└─────────────────────────────────────────┘
```

### Event Flow

```
┌──────────┐         ┌──────────┐         ┌──────────┐
│ Consumer │         │ Executor │         │ Process  │
└────┬─────┘         └────┬─────┘         └────┬─────┘
     │                    │                    │
     │ run(config)        │                    │
     │───────────────────>│                    │
     │                    │ spawn              │
     │                    │───────────────────>│
     │                    │                    │ npx playwright
     │                    │                    │ test
     │                    │                    │
     │ (run_id,           │                    │
     │  EventStream)      │                    │
     │<───────────────────│                    │
     │                    │                    │
     │ TestEvent          │ stdout/stderr      │
     │<───────────────────│<───────────────────│
     │ ::Output           │                    │
     │                    │                    │
     │ TestEvent          │ exit               │
     │<───────────────────│<───────────────────│
     │ ::Complete         │                    │
```

---

## References

- [SWE Studio Architecture](../../../doc/3-design/architecture.md) - Overall system architecture
- [swe-terminal Architecture](../../swe-terminal/doc/3-design/architecture.md) - Similar SEA implementation
- [Rustratify Framework](../../../doc/4-development/developer-guide.md#rustratify-framework) - SEA pattern documentation
- [Playwright Documentation](https://playwright.dev/) - Playwright test framework

---

## Document History

| Date | Version | Author | Changes |
|------|---------|--------|---------|
| 2025-12-17 | 1.0 | Development Team | Initial architecture document |
