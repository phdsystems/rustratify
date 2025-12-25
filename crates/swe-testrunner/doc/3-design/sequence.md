# Sequence Diagrams

> **TLDR:** Documents the actual call sequences through the Frontend → Backend → Core layers for all test runner operations, including detection, execution, cancellation, and status checking.

## Table of Contents

- [Overview](#overview)
- [detect_playwright Sequence](#detect_playwright-sequence)
- [run_playwright_tests Sequence](#run_playwright_tests-sequence)
- [cancel_playwright_tests Sequence](#cancel_playwright_tests-sequence)
- [get_test_run_status Sequence](#get_test_run_status-sequence)
- [list_test_files Sequence](#list_test_files-sequence)
- [start_playwright_ui Sequence](#start_playwright_ui-sequence)

## Overview

This document describes the actual call sequences for the swe-testrunner SEA module. The module follows the SEA (Service-Event-API) pattern with 5 layers:

- **L5 (Facade)**: `crates/swe-testrunner/testrunner/src/lib.rs`
- **L4 (Core)**: `crates/swe-testrunner/testrunner-core/src/`
- **L3 (API)**: `crates/swe-testrunner/testrunner-api/src/lib.rs`
- **L2 (SPI)**: `crates/swe-testrunner/testrunner-spi/src/lib.rs`
- **L1 (Common)**: `crates/swe-testrunner/testrunner-common/src/lib.rs`

## detect_playwright Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
gui/frontend/src/           gui/backend/src/                crates/swe-testrunner/
components/                 commands/testing/               testrunner-core/src/
TestRunner.tsx              mod.rs                          executor.rs
     │                           │                              │
     │ invoke("detect_           │                              │
     │ playwright",              │                              │
     │ {project_path})           │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ get_executor()               │
     │                           │ .await                       │
     │                           │ (lazy_static EXECUTOR)       │
     │                           │                              │
     │                           │ executor.read().await        │
     │                           │ (RwLock<Option<Box<         │
     │                           │  dyn TestExecutor>>>)        │
     │                           │                              │
     │                           │ Cast to TestDetector trait   │
     │                           │ (via downcast_ref or         │
     │                           │  manual detection)           │
     │                           │                              │
     │                           │ detect_playwright_manual()   │
     │                           │ - Check config files         │
     │                           │   (playwright.config.ts/js)  │
     │                           │ - Check package.json         │
     │                           │   for @playwright/test       │
     │                           │                              │
     │<──────────────────────────┤                              │
     │ PlaywrightDetection {     │                              │
     │   detected: bool,         │                              │
     │   config_path: Option,    │                              │
     │   version: Option         │                              │
     │ }                         │                              │
```

**Key Implementation Details:**
- Backend uses lazy_static to maintain singleton executor
- Detection is manual (file system based) rather than delegating to core
- Checks for: `playwright.config.ts`, `playwright.config.js`, `playwright.config.mjs`
- Parses `package.json` to find `@playwright/test` in dependencies

## run_playwright_tests Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
gui/frontend/src/           gui/backend/src/                crates/swe-testrunner/
components/                 commands/testing/               testrunner-core/src/
TestRunner.tsx              mod.rs                          executor.rs
     │                           │                              │
     │ invoke("run_              │                              │
     │ playwright_tests",        │                              │
     │ {app, project_path,       │                              │
     │  config, test_files})     │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ get_executor().await         │
     │                           │                              │
     │                           │ Convert PlaywrightConfig     │
     │                           │ -> TestConfig                │
     │                           │                              │
     │                           │ executor.run(                │
     │                           │   project_path,              │
     │                           │   config,                    │
     │                           │   test_files)                │
     │                           ├─────────────────────────────>│
     │                           │                              │
     │                           │                              │ generate_run_id()
     │                           │                              │ (atomic increment)
     │                           │                              │
     │                           │                              │ build_playwright_args()
     │                           │                              │ - Add --reporter
     │                           │                              │ - Add --workers
     │                           │                              │ - Add --browser
     │                           │                              │ - Add test files
     │                           │                              │
     │                           │                              │ Command::new("npx")
     │                           │                              │ .args(["playwright", "test", ...])
     │                           │                              │ .current_dir(project_path)
     │                           │                              │ .stdout(Stdio::piped())
     │                           │                              │ .stderr(Stdio::piped())
     │                           │                              │ .spawn()
     │                           │                              │
     │                           │                              │ Store in running_tests
     │                           │                              │ HashMap<u32, RunningTest>
     │                           │                              │
     │                           │                              │ Create mpsc::channel
     │                           │                              │ for TestEvent stream
     │                           │                              │
     │                           │                              │ Spawn stdout reader task
     │                           │                              │ Spawn stderr reader task
     │                           │                              │ Spawn completion waiter
     │                           │                              │
     │                           │<─────────────────────────────┤
     │                           │ (run_id, TestEventStream)    │
     │                           │                              │
     │                           │ Spawn tokio task to          │
     │                           │ consume stream:              │
     │                           │   while stream.next() {      │
     │                           │     match event {            │
     │                           │       TestEvent::Output =>   │
     │                           │         emit("test-output")  │
     │                           │       TestEvent::Progress => │
     │                           │         emit("test-progress")│
     │                           │       TestEvent::Complete => │
     │                           │         emit("test-run-      │
     │                           │               complete")     │
     │                           │     }                        │
     │                           │   }                          │
     │                           │                              │
     │<──────────────────────────┤                              │
     │ run_id: u32               │                              │
     │                           │                              │
     │ listen("test-output")     │                              │
     │<──────────────────────────┤                              │
     │ TestOutput {              │                              │
     │   run_id, line,           │                              │
     │   stream, timestamp       │                              │
     │ }                         │                              │
     │                           │                              │
     │ listen("test-progress")   │                              │
     │<──────────────────────────┤                              │
     │ TestRunStatus {           │                              │
     │   status, passed,         │                              │
     │   failed, duration        │                              │
     │ }                         │                              │
     │                           │                              │
     │ listen("test-run-         │                              │
     │        complete")         │                              │
     │<──────────────────────────┤                              │
     │ TestRunStatus {           │                              │
     │   status: "completed"     │                              │
     │ }                         │                              │
```

**Key Implementation Details:**
- Core creates 3 async tasks: stdout reader, stderr reader, completion waiter
- Events are sent through `mpsc::channel` converted to `TestEventStream`
- Backend spawns a task to consume the stream and emit Tauri events
- Frontend listens to Tauri events for real-time updates
- Test process runs via `npx playwright test` with configured arguments

## cancel_playwright_tests Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
gui/frontend/src/           gui/backend/src/                crates/swe-testrunner/
components/                 commands/testing/               testrunner-core/src/
TestRunner.tsx              mod.rs                          executor.rs
     │                           │                              │
     │ invoke("cancel_           │                              │
     │ playwright_tests",        │                              │
     │ {run_id})                 │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ get_executor().await         │
     │                           │                              │
     │                           │ executor.cancel(run_id)      │
     │                           ├─────────────────────────────>│
     │                           │                              │
     │                           │                              │ running_tests.write()
     │                           │                              │ .await
     │                           │                              │
     │                           │                              │ if let Some(running)
     │                           │                              │   cancelled.store(
     │                           │                              │     true,
     │                           │                              │     Ordering::SeqCst)
     │                           │                              │
     │                           │                              │   child.kill().await
     │                           │                              │
     │                           │                              │   status.status =
     │                           │                              │     "cancelled"
     │                           │<─────────────────────────────┤
     │                           │ Ok(())                       │
     │<──────────────────────────┤                              │
     │ true                      │                              │
```

**Key Implementation Details:**
- Uses `Arc<AtomicBool>` for thread-safe cancellation flag
- Kills the child process via `child.kill()`
- Updates status in `running_tests` HashMap
- Cancellation flag stops stdout/stderr reader tasks

## get_test_run_status Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
gui/frontend/src/           gui/backend/src/                crates/swe-testrunner/
components/                 commands/testing/               testrunner-core/src/
TestRunner.tsx              mod.rs                          executor.rs
     │                           │                              │
     │ invoke("get_test_         │                              │
     │ run_status",              │                              │
     │ {run_id})                 │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ get_executor().await         │
     │                           │                              │
     │                           │ executor.status(run_id)      │
     │                           ├─────────────────────────────>│
     │                           │                              │
     │                           │                              │ running_tests.read()
     │                           │                              │ .await
     │                           │                              │
     │                           │                              │ tests.get(&run_id)
     │                           │                              │ .map(|t| t.status
     │                           │                              │       .clone())
     │                           │<─────────────────────────────┤
     │                           │ Option<TestRunStatus>        │
     │<──────────────────────────┤                              │
     │ TestRunStatus {           │                              │
     │   run_id, status,         │                              │
     │   total_tests, passed,    │                              │
     │   failed, skipped,        │                              │
     │   duration_ms             │                              │
     │ }                         │                              │
```

**Key Implementation Details:**
- Uses read lock on `running_tests` HashMap for non-blocking access
- Returns `None` if run_id not found
- Status values: "running", "completed", "failed", "cancelled"

## list_test_files Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
gui/frontend/src/           gui/backend/src/                crates/swe-testrunner/
components/                 commands/testing/
TestRunner.tsx              mod.rs                          (Not Used)
     │                           │
     │ invoke("list_test_        │
     │ files",                   │
     │ {project_path})           │
     ├──────────────────────────>│
     │                           │
     │                           │ Check directories:
     │                           │ - tests/
     │                           │ - test/
     │                           │ - e2e/
     │                           │ - specs/
     │                           │ - spec/
     │                           │ - __tests__/
     │                           │ - src/
     │                           │
     │                           │ find_test_files() recursively
     │                           │ Match patterns:
     │                           │ - *.spec.ts
     │                           │ - *.spec.js
     │                           │ - *.test.ts
     │                           │ - *.test.js
     │                           │ - *.e2e.ts
     │                           │ - *.e2e.js
     │                           │
     │                           │ Make paths relative to
     │                           │ project_path
     │<──────────────────────────┤
     │ Vec<String>               │
```

**Key Implementation Details:**
- Implemented entirely in backend (no core delegation)
- Uses `std::fs::read_dir` for file system traversal
- Recursive directory walking via `find_test_files()`
- Returns relative paths from project root

## start_playwright_ui Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
gui/frontend/src/           gui/backend/src/                crates/swe-testrunner/
components/                 commands/testing/               testrunner-core/src/
TestRunner.tsx              mod.rs                          executor.rs
     │                           │                              │
     │ invoke("start_            │                              │
     │ playwright_ui",           │                              │
     │ {app, project_path,       │                              │
     │  port})                   │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ Create PlaywrightConfig      │
     │                           │ with ui: Some(true)          │
     │                           │                              │
     │                           │ Delegate to                  │
     │                           │ run_playwright_tests()       │
     │                           │ (see above sequence)         │
     │                           ├─────────────────────────────>│
     │                           │                              │
     │                           │                              │ Executes with --ui flag
     │                           │<─────────────────────────────┤
     │<──────────────────────────┤                              │
     │ run_id: u32               │                              │
```

**Key Implementation Details:**
- Convenience wrapper around `run_playwright_tests()`
- Sets `ui: Some(true)` in config
- Opens Playwright UI mode on specified port (default: 9323)
- Returns run_id for tracking
