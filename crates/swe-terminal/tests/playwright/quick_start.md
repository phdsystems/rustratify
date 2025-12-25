# Quick Start Guide

Get started with the Playwright integration tests for swe-terminal in 5 minutes.

## Installation

```bash
# Navigate to the test directory
cd /home/adentic/swe-studio/crates/swe-terminal/tests/playwright

# Install dependencies
npm install

# Install Playwright browsers (first time only)
npx playwright install
```

## Run Your First Test

```bash
# Run all tests
npm test

# Run a specific test file
npx playwright test session-lifecycle.spec.ts

# Run in UI mode (recommended for development)
npm run test:ui
```

## Example: Writing Your First Test

Create a new file `tests/my-first-test.spec.ts`:

```typescript
import { test, expect } from '@playwright/test';
import { createDefaultSession, writeCommand, closeSession, encodeBase64 } from './helpers';

test.describe('My First Terminal Test', () => {
  test('should create a session and run a command', async ({ request }) => {
    // Create a session
    const sessionId = await createDefaultSession(request);
    console.log('Created session:', sessionId);

    // Write a command
    await writeCommand(request, sessionId, 'echo "Hello, Terminal!"\n');

    // Verify session exists
    const infoResponse = await request.get(`/sessions/${sessionId}`);
    expect(infoResponse.status()).toBe(200);

    const info = await infoResponse.json();
    expect(info.active).toBe(true);

    // Clean up
    await closeSession(request, sessionId);
  });
});
```

## Test Structure

Every test follows this pattern:

```typescript
test('test name', async ({ request }) => {
  // 1. Setup: Create session
  const response = await request.post('/sessions', {
    data: { rows: 24, cols: 80 }
  });
  const { session_id } = await response.json();

  // 2. Action: Do something
  await request.post(`/sessions/${session_id}/write`, {
    data: { data: encodeBase64('echo test\n') }
  });

  // 3. Assert: Verify result
  expect(response.status()).toBe(200);

  // 4. Cleanup: Close session
  await request.delete(`/sessions/${session_id}`);
});
```

## Common Operations

### Create a Session
```typescript
const response = await request.post('/sessions', {
  data: { rows: 24, cols: 80 }
});
const { session_id } = await response.json();
```

### Write to Terminal
```typescript
import { encodeBase64 } from './helpers';

await request.post(`/sessions/${session_id}/write`, {
  data: { data: encodeBase64('echo hello\n') }
});
```

### Resize Terminal
```typescript
await request.put(`/sessions/${session_id}/resize`, {
  data: { rows: 30, cols: 120 }
});
```

### Close Session
```typescript
await request.delete(`/sessions/${session_id}`);
```

### List All Sessions
```typescript
const response = await request.get('/sessions');
const sessions = await response.json();
```

## Using Helper Functions

The `helpers.ts` file provides useful utilities:

```typescript
import {
  createDefaultSession,
  writeCommand,
  closeSession,
  resizeSession,
  ControlSequences,
  AnsiColors,
} from './helpers';

test('using helpers', async ({ request }) => {
  // Easy session creation
  const sessionId = await createDefaultSession(request);

  // Write command with helper
  await writeCommand(request, sessionId, 'ls -la\n');

  // Send control sequence
  await writeCommand(request, sessionId, ControlSequences.CTRL_C);

  // Resize
  await resizeSession(request, sessionId, 30, 120);

  // Cleanup
  await closeSession(request, sessionId);
});
```

## Debugging Tips

### See the browser
```bash
npm run test:headed
```

### Step through tests
```bash
npm run test:debug
```

### Check test harness logs
```bash
RUST_LOG=debug npm test
```

### View specific test output
```bash
npx playwright test session-lifecycle.spec.ts --reporter=list
```

## Next Steps

1. Read the full [README.md](./README.md) for detailed documentation
2. Explore existing test files in `tests/` directory
3. Check out the test harness implementation in `test-harness/src/main.rs`
4. Add your own tests based on the examples

## Cheat Sheet

```bash
# Run tests
npm test                    # All tests
npm run test:ui            # UI mode
npm run test:headed        # See browser
npm run test:debug         # Debug mode

# Reports
npm run test:report        # View HTML report

# Harness
npm run start:harness      # Start harness manually
npm run build:harness      # Build harness

# Cleanup
npm run clean              # Remove test artifacts
```

## Common Issues

**Port 3000 in use?**
```bash
lsof -ti:3000 | xargs kill -9
```

**Tests timeout?**
Increase timeout in `playwright.config.ts`.

**Compilation errors?**
```bash
cd test-harness && cargo clean && cargo build
```

Happy testing!
