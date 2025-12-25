# Test Architecture

## Overview

The Playwright integration tests for `swe-terminal` use a client-server architecture where:
- The **server** is a Rust binary that wraps the terminal library
- The **client** is Playwright running TypeScript tests

## System Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     Playwright Test Suite                    │
│                        (TypeScript)                           │
├───────────────┬───────────────┬───────────────┬──────────────┤
│  Session      │  Terminal I/O │   Resize &    │   Error      │
│  Lifecycle    │               │ Multi-Session │  Handling    │
└───────┬───────┴───────┬───────┴───────┬───────┴──────┬───────┘
        │               │               │              │
        └───────────────┴───────────────┴──────────────┘
                        │
                        │ HTTP/REST API + SSE
                        │
        ┌───────────────▼───────────────┐
        │      Test Harness Server      │
        │        (Axum/Tokio)           │
        │                               │
        │  - REST API endpoints         │
        │  - SSE for terminal events    │
        │  - Base64 encoding/decoding   │
        │  - Session management         │
        └───────────────┬───────────────┘
                        │
                        │ Rust API
                        │
        ┌───────────────▼───────────────┐
        │     swe-terminal Library      │
        │                               │
        │  ┌─────────────────────────┐  │
        │  │  TerminalService (L3)   │  │
        │  │  - create_session()     │  │
        │  │  - write()              │  │
        │  │  - event_stream()       │  │
        │  │  - resize()             │  │
        │  │  - close()              │  │
        │  └──────────┬──────────────┘  │
        │             │                 │
        │  ┌──────────▼──────────────┐  │
        │  │ DefaultTerminalService  │  │
        │  │      (L4 Core)          │  │
        │  └──────────┬──────────────┘  │
        │             │                 │
        │  ┌──────────▼──────────────┐  │
        │  │  ExecutionEnvironment   │  │
        │  │       (L2 SPI)          │  │
        │  └──────────┬──────────────┘  │
        │             │                 │
        │  ┌──────────▼──────────────┐  │
        │  │   LocalPtyEnvironment   │  │
        │  │    (PTY Management)     │  │
        │  └─────────────────────────┘  │
        └───────────────────────────────┘
                        │
                        │ OS PTY API
                        │
        ┌───────────────▼───────────────┐
        │      Operating System         │
        │    Pseudo-Terminal (PTY)      │
        └───────────────────────────────┘
```

## Request Flow

### Creating a Session

```
Playwright Test
    │
    │ POST /sessions { rows: 24, cols: 80 }
    ▼
Test Harness
    │
    │ service.create_session(config, size)
    ▼
DefaultTerminalService
    │
    │ generate_session_id()
    │ get_environment("local-pty")
    ▼
LocalPtyEnvironment
    │
    │ spawn(shell_config, size)
    ▼
OS PTY
    │
    │ Returns PTY handle
    ◄───┘
    │
    │ SessionHandle
    ◄───┘
    │
    │ SessionId
    ◄───┘
    │
    │ { session_id: 1 }
    ◄───┘
```

### Writing to Terminal

```
Playwright Test
    │
    │ POST /sessions/1/write { data: "ZWNobyBoaQo=" } (base64)
    ▼
Test Harness
    │
    │ decode_base64("ZWNobyBoaQo=") → "echo hi\n"
    │ service.write(session_id, data)
    ▼
DefaultTerminalService
    │
    │ lookup session mapping
    │ get environment handle
    ▼
LocalPtyEnvironment
    │
    │ write(handle, data)
    ▼
OS PTY
    │
    │ Writes to PTY master
    │ Shell receives input
    └─► Shell Process
```

### Reading Terminal Output (SSE)

```
Playwright Test
    │
    │ GET /sessions/1/events (SSE stream)
    ▼
Test Harness
    │
    │ service.event_stream(session_id)
    ▼
DefaultTerminalService
    │
    │ lookup session mapping
    │ get environment stream
    ▼
LocalPtyEnvironment
    │
    │ Stream<TerminalEvent>
    └─► PTY Reader Thread
            │
            │ Reads from PTY master
            │ Emits OutputEvent
            ▼
        Test Harness
            │
            │ Serialize to JSON
            │ Send as SSE event
            ▼
        Playwright Test
            │
            │ Receives: data: {"type":"output","session_id":1,"data":"aGVsbG8="}
            └─► Test assertions
```

## Data Encoding

### Why Base64?

Terminal data can contain binary sequences (ANSI codes, control characters) that don't
serialize well in JSON. We use Base64 encoding for terminal I/O:

```
Text Input:     "echo hello\n"
                    │
                    │ Buffer.from(...).toString('base64')
                    ▼
Base64:         "ZWNobyBoZWxsbyAK"
                    │
                    │ HTTP POST
                    ▼
Test Harness:   base64::decode()
                    │
                    ▼
Binary:         [101, 99, 104, 111, 32, 104, 101, 108, 108, 111, 10]
                    │
                    ▼
                PTY write
```

## API Endpoints

### REST Endpoints

| Method | Path | Purpose | Request | Response |
|--------|------|---------|---------|----------|
| GET | `/health` | Health check | - | "OK" |
| POST | `/sessions` | Create session | `{rows, cols}` | `{session_id}` |
| GET | `/sessions` | List sessions | - | `[SessionInfo]` |
| GET | `/sessions/:id` | Get session info | - | `SessionInfo` |
| DELETE | `/sessions/:id` | Close session | - | 200 OK |
| POST | `/sessions/:id/write` | Write data | `{data: base64}` | 200 OK |
| PUT | `/sessions/:id/resize` | Resize | `{rows, cols}` | 200 OK |
| GET | `/sessions/:id/events` | Event stream (SSE) | - | SSE stream |

### SSE Event Format

```
event: message
data: {"type":"output","session_id":1,"data":"aGVsbG8="}

event: message
data: {"type":"resized","session_id":1,"size":{"rows":30,"cols":120}}

event: message
data: {"type":"exited","session_id":1,"exit_code":0}

event: message
data: {"type":"error","session_id":1,"message":"Something failed"}
```

## Test Categories

### 1. Session Lifecycle Tests
- Session creation with various configurations
- Listing and querying sessions
- Session metadata tracking
- Proper cleanup and resource management

### 2. Terminal I/O Tests
- Writing commands and input
- Special character handling (Ctrl+C, Tab, etc.)
- Control sequences (arrow keys, etc.)
- ANSI escape codes
- Unicode support
- Binary data handling

### 3. Resize & Multi-Session Tests
- Dynamic terminal resizing
- Multiple concurrent sessions
- Session isolation
- Concurrent operations
- Stress testing

### 4. Error Handling Tests
- Invalid session IDs
- Malformed requests
- Double-close scenarios
- Concurrent access edge cases
- API validation

## Test Isolation

Each test is isolated:

```typescript
test('my test', async ({ request }) => {
  // 1. Create fresh session
  const session_id = await createSession();

  // 2. Perform operations
  // ...

  // 3. Clean up (important!)
  await closeSession(session_id);
});
```

Tests run sequentially (`workers: 1`) to avoid:
- Port conflicts (all use port 3000)
- Resource contention in PTY allocation
- Inconsistent test results from parallel execution

## Performance Considerations

### Test Harness Startup
- First run: ~1-2 minutes (Rust compilation)
- Subsequent runs: <1 second (uses cached binary)
- CI: Always compiles fresh

### Test Execution
- Session creation: ~10-50ms
- Write operations: ~1-5ms
- Event streaming: Real-time (SSE)
- Session cleanup: ~5-10ms

### Resource Usage
- Each session uses one OS PTY
- PTY limit varies by OS (typically 256-4096)
- Tests clean up sessions to avoid exhaustion

## Extending the Test Suite

### Adding New Test Files

```typescript
// tests/my-feature.spec.ts
import { test, expect } from '@playwright/test';
import { createDefaultSession, closeSession } from './helpers';

test.describe('My Feature', () => {
  test('should do something', async ({ request }) => {
    const sessionId = await createDefaultSession(request);
    try {
      // Test logic here
    } finally {
      await closeSession(request, sessionId);
    }
  });
});
```

### Adding New Harness Endpoints

```rust
// test-harness/src/main.rs

async fn my_new_handler(
    State(state): State<AppState>,
    Path(session_id): Path<u32>,
) -> Result<Json<MyResponse>, ErrorResponse> {
    // Implementation
}

// In main():
.route("/sessions/:id/my-endpoint", get(my_new_handler))
```

## Debugging Tools

### Playwright Inspector
```bash
npm run test:debug
```
- Step through tests
- Inspect requests/responses
- View test execution timeline

### Playwright Trace Viewer
```bash
npx playwright show-trace test-results/.../trace.zip
```
- Replay test execution
- View network activity
- Inspect screenshots

### Test Harness Logs
```bash
RUST_LOG=debug npm test
```
- See Rust-level logging
- Debug session management
- Track PTY operations

## CI/CD Integration

Tests are designed for CI environments:

```yaml
# .github/workflows/test.yml
- name: Run Playwright tests
  run: |
    cd crates/swe-terminal/tests/playwright
    npm ci
    npx playwright install --with-deps
    npm test
  env:
    CI: true
    RUST_LOG: info
```

Considerations:
- Single worker prevents race conditions
- Retries handle transient failures
- No browser reuse in CI
- Logs captured for debugging
