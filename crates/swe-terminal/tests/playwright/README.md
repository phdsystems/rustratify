# Playwright Integration Tests for swe-terminal

This directory contains end-to-end integration tests for the `swe-terminal` crate using Playwright. Since `swe-terminal` is a Rust library (not a web application), these tests work by:

1. Starting a test harness server that exposes the terminal API over HTTP
2. Running Playwright tests that interact with this API
3. Verifying terminal functionality through HTTP requests and Server-Sent Events (SSE)

## Architecture

```
┌─────────────────────┐
│  Playwright Tests   │
│   (TypeScript)      │
└──────────┬──────────┘
           │ HTTP/SSE
           ▼
┌─────────────────────┐
│   Test Harness      │
│   (Rust/Axum)       │
└──────────┬──────────┘
           │
           ▼
┌─────────────────────┐
│   swe-terminal      │
│   (Rust Library)    │
└─────────────────────┘
```

## Test Coverage

### 1. Session Lifecycle (`session-lifecycle.spec.ts`)
- Creating terminal sessions
- Listing active sessions
- Getting session information
- Closing sessions
- Multiple concurrent sessions
- Session metadata tracking

### 2. Terminal I/O (`terminal-io.spec.ts`)
- Writing commands to terminal
- Reading output events via SSE
- Handling special characters (Ctrl+C, Enter, Tab, etc.)
- Control sequences (arrow keys, Home, End)
- ANSI escape codes
- Unicode support
- Base64 encoding/decoding

### 3. Resize & Multiple Sessions (`terminal-resize-multisession.spec.ts`)
- Resizing terminal dimensions
- Multiple resize operations
- Managing multiple concurrent sessions
- Session isolation
- Concurrent operations
- Stress testing

### 4. Error Handling (`error-handling.spec.ts`)
- Invalid session IDs
- Invalid input data
- Double-close scenarios
- API validation
- Concurrent access
- Edge cases

## Prerequisites

- **Node.js** 18.0.0 or higher
- **Rust** 1.70.0 or higher
- **Cargo** (Rust package manager)

## Setup

1. **Install Node dependencies:**

```bash
npm install
```

2. **Build the test harness (optional - it auto-builds when running tests):**

```bash
npm run build:harness
```

## Running Tests

### Run all tests
```bash
npm test
```

### Run tests in debug mode
```bash
npm run test:debug
```

### Run tests in UI mode (interactive)
```bash
npm run test:ui
```

### Run tests with browser visible
```bash
npm run test:headed
```

### View test report
```bash
npm run test:report
```

### Run specific test file
```bash
npx playwright test session-lifecycle.spec.ts
```

### Run tests matching a pattern
```bash
npx playwright test --grep "resize"
```

## Test Harness

The test harness is a Rust binary (`test-harness/`) that:

- Exposes the terminal service via HTTP REST API
- Provides SSE endpoints for streaming terminal output
- Handles Base64 encoding for binary data
- Manages session lifecycle

### API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/health` | Health check |
| POST | `/sessions` | Create new session |
| GET | `/sessions` | List all sessions |
| GET | `/sessions/:id` | Get session info |
| DELETE | `/sessions/:id` | Close session |
| POST | `/sessions/:id/write` | Write data to session |
| PUT | `/sessions/:id/resize` | Resize session |
| GET | `/sessions/:id/events` | SSE stream of events |

### Starting Harness Manually

```bash
npm run start:harness
```

The harness will start on `http://localhost:3000`.

## Configuration

Edit `playwright.config.ts` to customize:

- Test timeout settings
- Number of workers
- Reporter configuration
- Test harness startup timeout
- Base URL

## Directory Structure

```
tests/playwright/
├── README.md                    # This file
├── package.json                 # Node dependencies
├── tsconfig.json               # TypeScript config
├── playwright.config.ts        # Playwright config
├── .gitignore                  # Git ignore rules
├── test-harness/               # Rust test harness
│   ├── Cargo.toml
│   └── src/
│       └── main.rs
└── tests/                      # Test files
    ├── session-lifecycle.spec.ts
    ├── terminal-io.spec.ts
    ├── terminal-resize-multisession.spec.ts
    └── error-handling.spec.ts
```

## Writing New Tests

1. Create a new `.spec.ts` file in the `tests/` directory
2. Import test utilities:
   ```typescript
   import { test, expect } from '@playwright/test';
   ```
3. Use the `request` fixture to make API calls:
   ```typescript
   test('my test', async ({ request }) => {
     const response = await request.post('/sessions', {
       data: { rows: 24, cols: 80 }
     });
     expect(response.status()).toBe(200);
   });
   ```

### Helper Functions

Base64 encoding for writing to terminal:

```typescript
function encodeBase64(str: string): string {
  return Buffer.from(str).toString('base64');
}

// Usage
await request.post(`/sessions/${session_id}/write`, {
  data: { data: encodeBase64('echo hello\n') }
});
```

## CI/CD Integration

The tests are designed to run in CI environments:

- Set `CI=true` environment variable
- Tests will run with 2 retries
- Single worker for consistency
- Test harness won't reuse existing server

Example GitHub Actions:

```yaml
- name: Install Node dependencies
  run: |
    cd crates/swe-terminal/tests/playwright
    npm ci

- name: Install Playwright browsers
  run: |
    cd crates/swe-terminal/tests/playwright
    npx playwright install --with-deps

- name: Run tests
  run: |
    cd crates/swe-terminal/tests/playwright
    npm test
```

## Debugging

### View browser during tests
```bash
npm run test:headed
```

### Step through tests interactively
```bash
npm run test:debug
```

### View trace for failed tests
After a test run, traces are saved in `test-results/`. You can view them:
```bash
npx playwright show-trace test-results/.../trace.zip
```

### Check test harness logs
The test harness outputs logs to stdout. Set `RUST_LOG` environment variable:
```bash
RUST_LOG=debug npm test
```

## Troubleshooting

### Port 3000 already in use
Kill the process using port 3000:
```bash
lsof -ti:3000 | xargs kill -9
```

### Tests timing out
Increase timeout in `playwright.config.ts`:
```typescript
timeout: 60000, // 60 seconds
```

### Rust compilation errors
Ensure all dependencies are up to date:
```bash
cd test-harness
cargo update
cargo build
```

### Test harness won't start
Build manually and check for errors:
```bash
npm run build:harness
npm run start:harness
```

## Best Practices

1. **Clean up sessions**: Always close sessions in tests to prevent leaks
2. **Use unique data**: Avoid hardcoded session IDs; use created IDs
3. **Test isolation**: Don't depend on state from other tests
4. **Error checking**: Always verify HTTP status codes
5. **Timeouts**: Add appropriate waits for async operations

## Performance Notes

- Tests run sequentially (`workers: 1`) to avoid port conflicts
- Each test should complete in under 30 seconds
- The test harness compiles on first run (may take 1-2 minutes)
- Subsequent runs reuse the built binary
- **All 63 tests complete in ~6 seconds** after spawn_blocking optimization

### spawn_blocking Fix

The test harness uses `spawn_blocking` for PTY reads to prevent tokio thread starvation. This ensures stress tests (rapid session creation, many concurrent writes) complete reliably without timeouts.

## Contributing

When adding new tests:

1. Follow the existing test structure
2. Add descriptive test names
3. Group related tests in `describe` blocks
4. Update this README if adding new test files
5. Ensure tests pass both locally and in CI

## License

MIT
