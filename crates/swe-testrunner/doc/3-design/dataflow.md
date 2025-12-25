# Test Runner Data Flow Architecture

**TLDR:** This document describes the complete data flow architecture for the swe-testrunner module, showing how test execution requests flow from the frontend through Tauri backend to the SEA-layered core implementation, including event streaming and process management.

## Table of Contents

- [Overview](#overview)
- [Layer Architecture](#layer-architecture)
- [Data Flow Diagram](#data-flow-diagram)
- [Frontend Layer](#frontend-layer)
- [Backend Layer](#backend-layer)
- [Core Layer (SEA Pattern)](#core-layer-sea-pattern)
- [Event Streaming Flow](#event-streaming-flow)
- [Test Detection Flow](#test-detection-flow)
- [Data Transformations](#data-transformations)
- [File References](#file-references)

## Overview

The test runner follows a three-tier architecture with event streaming for real-time test execution feedback:

1. **Frontend** - React UI components that initiate test runs
2. **Backend** - Tauri command handlers that bridge frontend and core
3. **Core** - SEA-patterned Rust implementation with provider registry

## Layer Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                         FRONTEND                                     │
│                    gui/frontend/src/                                 │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐                  │
│  │ components/ │  │   hooks/    │  │   stores/   │                  │
│  │ qa/         │  │ useTauri()  │  │   testing   │                  │
│  └─────────────┘  └─────────────┘  └─────────────┘                  │
└─────────────────────────────────────────────────────────────────────┘
                           │ Tauri IPC (invoke/listen)
                           │ Commands: run_playwright_tests
                           │ Events: test-output, test-progress, test-run-complete
┌──────────────────────────┼──────────────────────────────────────────┐
│                         BACKEND                                      │
│                    gui/backend/src/commands/testing/                 │
│  ┌──────────────────────────────────────────────────────┐            │
│  │  Tauri Command Handlers                              │            │
│  │  - run_playwright_tests(config, files) -> run_id    │            │
│  │  - detect_playwright(path) -> PlaywrightDetection   │            │
│  │  - cancel_playwright_tests(run_id) -> bool          │            │
│  │  - get_test_run_status(run_id) -> TestRunStatus     │            │
│  └──────────────────────────────────────────────────────┘            │
│                           │                                          │
│                           │ create_executor()                        │
│                           │ API traits: TestExecutor, TestDetector   │
└───────────────────────────┼──────────────────────────────────────────┘
                           │
┌───────────────────────────┼──────────────────────────────────────────┐
│                         CORE (SEA Pattern)                           │
│                    crates/swe-testrunner/                            │
│                                                                       │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L3: API (testrunner-api/)                                   │    │
│  │   Traits: TestExecutor, TestDetector                        │    │
│  │   Types: TestEventStream, TestConfig, TestRunStatus         │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                           │                                          │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L4: Core (testrunner-core/)                                 │    │
│  │   DefaultTestExecutor ──> implements TestExecutor           │    │
│  │   ProviderRegistry ──> manages TestRunnerProviders          │    │
│  │   Running Tests Map (Arc<RwLock<HashMap<u32, RunningTest>>>)│    │
│  └─────────────────────────────────────────────────────────────┘    │
│                           │                                          │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L2: SPI (testrunner-spi/)                                   │    │
│  │   Trait: TestRunnerProvider                                 │    │
│  │   Extends: rustratify::Provider                             │    │
│  │   Methods: detect(), list_tests()                           │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                           │                                          │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L4: Providers (testrunner-core/)                            │    │
│  │   PlaywrightProvider ──> implements TestRunnerProvider      │    │
│  │   (Future: CypressProvider, JestProvider, etc.)             │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                           │                                          │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L1: Common (testrunner-common/)                             │    │
│  │   Types: TestEvent, TestOutput, TestResult, TestRunStatus   │    │
│  │   Errors: TestRunnerError                                   │    │
│  └─────────────────────────────────────────────────────────────┘    │
└───────────────────────────────────────────────────────────────────────┘
                           │
                           │ Process Execution
                           ▼
                    ┌──────────────┐
                    │   npx        │
                    │  playwright  │
                    │    test      │
                    └──────────────┘
```

## Data Flow Diagram

### Complete Request-Response Flow

```
┌──────────┐                                                    ┌──────────┐
│ Frontend │                                                    │ Backend  │
│  React   │                                                    │  Tauri   │
└────┬─────┘                                                    └────┬─────┘
     │                                                               │
     │ 1. invoke('run_playwright_tests', {                           │
     │    project_path: "/path/to/project",                          │
     │    config: { reporter: "json", workers: 4, ... },             │
     │    test_files: ["tests/example.spec.ts"]                      │
     │ })                                                             │
     ├──────────────────────────────────────────────────────────────>│
     │                                                               │
     │                                          2. get_executor()    │
     │                                             ↓                 │
     │                                          EXECUTOR: Arc<RwLock>│
     │                                             ↓                 │
     │                                          3. executor.run()    │
     │                                             ↓                 │
     │                          ┌──────────────────┴────────┐        │
     │                          │ DefaultTestExecutor       │        │
     │                          │ (testrunner-core/)        │        │
     │                          └──────────┬────────────────┘        │
     │                                     │                         │
     │                          4. generate_run_id() -> u32          │
     │                          5. build_playwright_args()           │
     │                          6. spawn npx playwright test         │
     │                                     │                         │
     │                          ┌──────────▼────────────┐            │
     │                          │  Child Process        │            │
     │                          │  - stdout pipe        │            │
     │                          │  - stderr pipe        │            │
     │                          └──────────┬────────────┘            │
     │                                     │                         │
     │                          7. Create mpsc::channel<TestEvent>   │
     │                          8. Spawn stdout/stderr readers       │
     │                          9. Store in running_tests map        │
     │                                     │                         │
     │<────────────────────────────────────┴─────────────────────────┤
     │ Returns: run_id (u32)                                         │
     │                                                               │
     │ 10. listen('test-output', callback)                           │
     │ 11. listen('test-progress', callback)                         │
     │ 12. listen('test-run-complete', callback)                     │
     │<──────────────────────────────────────────────────────────────┤
     │ TestEvent::Output { run_id, line, stream, timestamp }        │
     │<──────────────────────────────────────────────────────────────┤
     │ TestEvent::Progress { run_id, status, total_tests, ... }     │
     │<──────────────────────────────────────────────────────────────┤
     │ TestEvent::Complete { run_id, status, passed, failed, ... }  │
     │                                                               │
```

## Frontend Layer

**Location:** `/home/adentic/swe-studio/gui/frontend/src/`

### Components

- **QA Components** - Test runner UI
  - Invoke Tauri commands via `invoke()`
  - Listen to test events via `listen()`
  - Display real-time test output and progress

### Data Structures (TypeScript)

```typescript
interface PlaywrightConfig {
  reporter?: string;
  workers?: number;
  headed?: boolean;
  browser?: string;
  timeout?: number;
  retries?: number;
  // ... other config options
}

interface TestOutput {
  run_id: string;
  line: string;
  stream: "stdout" | "stderr";
  timestamp: number;
}

interface TestRunStatus {
  run_id: string;
  status: "running" | "completed" | "failed" | "cancelled";
  total_tests: number;
  passed: number;
  failed: number;
  skipped: number;
  duration_ms: number;
}
```

## Backend Layer

**Location:** `/home/adentic/swe-studio/gui/backend/src/commands/testing/mod.rs`

### Tauri Command Handlers

```rust
#[tauri::command]
pub async fn run_playwright_tests(
    app: AppHandle,
    project_path: String,
    config: PlaywrightConfig,
    test_files: Option<Vec<String>>,
) -> Result<u32, String>
```

**Flow:**
1. Get or create singleton `EXECUTOR` (lazy_static)
2. Convert `PlaywrightConfig` to `TestConfig`
3. Call `executor.run()` to get `(run_id, event_stream)`
4. Spawn async task to consume event stream
5. Emit Tauri events: `test-output`, `test-progress`, `test-run-complete`
6. Return `run_id` to frontend

### Data Transformation

```
PlaywrightConfig (Frontend DTO)
    ↓ From<PlaywrightConfig> for TestConfig
TestConfig (Core Type)
    ↓ executor.run()
TestEventStream (rustratify::EventStream)
    ↓ while let Some(event) = stream.next().await
TestEvent (Core Type)
    ↓ app.emit()
Tauri Event (IPC)
    ↓ Frontend listener
TypeScript Event Handler
```

## Core Layer (SEA Pattern)

### L3: API Layer

**Location:** `/home/adentic/swe-studio/crates/swe-testrunner/testrunner-api/src/lib.rs`

Defines consumer contracts:

```rust
#[async_trait]
pub trait TestExecutor: Send + Sync {
    async fn run(
        &self,
        project_path: &Path,
        config: TestConfig,
        test_files: Option<Vec<String>>,
    ) -> Result<(u32, TestEventStream), TestRunnerError>;

    async fn cancel(&self, run_id: u32) -> Result<(), TestRunnerError>;
    async fn status(&self, run_id: u32) -> Result<Option<TestRunStatus>, TestRunnerError>;
}

#[async_trait]
pub trait TestDetector: Send + Sync {
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError>;
    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError>;
}
```

### L4: Core Implementation

**Location:** `/home/adentic/swe-studio/crates/swe-testrunner/testrunner-core/src/executor.rs`

```rust
pub struct DefaultTestExecutor {
    registry: Arc<ProviderRegistry>,
    running_tests: Arc<RwLock<HashMap<u32, RunningTest>>>,
    next_run_id: Arc<RwLock<u32>>,
}
```

**Run Flow:**
1. Generate unique `run_id`
2. Build command arguments from config
3. Spawn `npx playwright test` with `Stdio::piped()`
4. Create `mpsc::channel` for events
5. Spawn async tasks for stdout/stderr reading
6. Store in `running_tests` map with cancellation flag
7. Return `(run_id, ReceiverStream::new(rx))`

### L2: SPI Layer

**Location:** `/home/adentic/swe-studio/crates/swe-testrunner/testrunner-spi/src/lib.rs`

Provider interface extending rustratify:

```rust
#[async_trait]
pub trait TestRunnerProvider: Provider {
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError>;
    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError>;
}
```

### L4: Provider Implementation

**Location:** `/home/adentic/swe-studio/crates/swe-testrunner/testrunner-core/src/playwright.rs`

```rust
pub struct PlaywrightProvider;

impl TestRunnerProvider for PlaywrightProvider {
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError> {
        // Check for playwright.config.ts/js
        // Check package.json for @playwright/test
    }
}
```

### L1: Common Types

**Location:** `/home/adentic/swe-studio/crates/swe-testrunner/testrunner-common/src/lib.rs`

Shared types across all layers:

```rust
pub enum TestEvent {
    Output(TestOutput),      // Line-by-line output
    Progress(TestRunStatus), // Periodic status updates
    Complete(TestRunStatus), // Final status
}

pub struct TestConfig {
    pub reporter: Option<String>,
    pub workers: Option<usize>,
    pub browser: Option<String>,
    // ... other config fields
}
```

## Event Streaming Flow

```
┌────────────────────────────────────────────────────────────────┐
│ Child Process (npx playwright test)                           │
│                                                                │
│  stdout ───┐                              stderr ───┐          │
└────────────┼────────────────────────────────────────┼──────────┘
             │                                        │
             ▼                                        ▼
      ┌─────────────┐                         ┌─────────────┐
      │ tokio::spawn│                         │ tokio::spawn│
      │ stdout task │                         │ stderr task │
      └──────┬──────┘                         └──────┬──────┘
             │                                        │
             │ BufReader::lines()                     │
             │                                        │
             ▼                                        ▼
      ┌──────────────────────────────────────────────────────┐
      │        mpsc::Sender<TestEvent>                       │
      │  tx.send(TestEvent::Output { run_id, line, ... })    │
      └──────────────────┬───────────────────────────────────┘
                         │
                         ▼
              ┌──────────────────────┐
              │ mpsc::Receiver       │
              │ ReceiverStream       │
              └──────────┬───────────┘
                         │
                         │ TestEventStream
                         │
                         ▼
              ┌──────────────────────┐
              │ Backend Task         │
              │ while let Some(event)│
              │   app.emit(event)    │
              └──────────┬───────────┘
                         │
                         │ Tauri IPC
                         ▼
              ┌──────────────────────┐
              │ Frontend Listener    │
              │ useEffect(() => {    │
              │   listen('event')    │
              │ })                   │
              └──────────────────────┘
```

## Test Detection Flow

```
Frontend: invoke('detect_playwright', { project_path })
    ↓
Backend: detect_playwright(project_path: String)
    ↓
get_executor() -> Arc<RwLock<Option<Box<dyn TestExecutor>>>>
    ↓
executor.detect(project_path) (as TestDetector trait)
    ↓
DefaultTestExecutor::detect()
    ↓
registry.detect(project_path)
    ↓
ProviderRegistry::find_provider(project_path)
    ↓
provider.detect(project_path) (PlaywrightProvider)
    ↓
Check Files:
    - playwright.config.ts
    - playwright.config.js
    - package.json (@playwright/test dependency)
    ↓
DetectionResult {
    is_configured: bool,
    config_path: Option<PathBuf>,
    version: Option<String>,
}
    ↓
Convert to Common::DetectionResult
    ↓
Convert to PlaywrightDetection (Backend DTO)
    ↓
Return to Frontend
```

## Data Transformations

### Config Flow

```
Frontend (TypeScript)
┌─────────────────────────┐
│ PlaywrightConfig {      │
│   reporter: "json",     │
│   workers: 4,           │
│   browser: "chromium"   │
│ }                       │
└────────────┬────────────┘
             │ Tauri IPC (JSON)
             ▼
Backend (Rust DTO)
┌─────────────────────────┐
│ PlaywrightConfig {      │
│   reporter: Some(...),  │
│   workers: Some(4),     │
│   browser: Some(...)    │
│ }                       │
└────────────┬────────────┘
             │ From<PlaywrightConfig> for TestConfig
             ▼
Core (Common Type)
┌─────────────────────────┐
│ TestConfig {            │
│   reporter: Option<..>, │
│   workers: Option<..>,  │
│   browser: Option<..>   │
│ }                       │
└─────────────────────────┘
```

### Event Flow

```
Core (testrunner-common)
┌──────────────────────────┐
│ TestEvent::Output {      │
│   run_id: String,        │
│   line: String,          │
│   stream: String,        │
│   timestamp: u64         │
│ }                        │
└────────────┬─────────────┘
             │ mpsc::channel -> ReceiverStream
             ▼
Backend (Consume Stream)
┌──────────────────────────┐
│ while let Some(event) {  │
│   match event {          │
│     TestEvent::Output    │
│   }                      │
│ }                        │
└────────────┬─────────────┘
             │ app.emit("test-output", &output)
             ▼
Frontend (Event Listener)
┌──────────────────────────┐
│ listen("test-output",    │
│   (event) => {           │
│     updateOutput(event)  │
│   }                      │
│ )                        │
└──────────────────────────┘
```

## File References

### Frontend
- `/home/adentic/swe-studio/gui/frontend/src/components/qa/` - Test runner UI components
- `/home/adentic/swe-studio/gui/frontend/tests/e2e/qa/` - E2E tests for test runner

### Backend
- `/home/adentic/swe-studio/gui/backend/src/commands/testing/mod.rs` - Tauri command handlers
- `/home/adentic/swe-studio/gui/backend/Cargo.toml` - Dependencies on swe-testrunner

### Core Crates
- `/home/adentic/swe-studio/crates/swe-testrunner/testrunner/` - Facade crate
- `/home/adentic/swe-studio/crates/swe-testrunner/testrunner-api/` - L3 API traits
- `/home/adentic/swe-studio/crates/swe-testrunner/testrunner-core/` - L4 implementations
  - `src/executor.rs` - DefaultTestExecutor
  - `src/registry.rs` - ProviderRegistry
  - `src/playwright.rs` - PlaywrightProvider
- `/home/adentic/swe-studio/crates/swe-testrunner/testrunner-spi/` - L2 provider traits
- `/home/adentic/swe-studio/crates/swe-testrunner/testrunner-common/` - L1 common types

### Tests
- `/home/adentic/swe-studio/crates/swe-testrunner/testrunner-core/tests/` - Core tests
  - `integration_tests.rs` - Integration tests
  - `e2e_tests.rs` - End-to-end tests
  - `integration/` - Per-module integration tests
