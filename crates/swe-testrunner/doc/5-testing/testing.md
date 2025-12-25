# swe-testrunner Tests

See [Testing Strategy](strategy.md) for general rules.

## Test Organization

| Category | Location | Dependencies | Run Command |
|----------|----------|--------------|-------------|
| Unit | `src/*.rs` | **Mocks** | `cargo test -p testrunner-core --lib` |
| Integration | `tests/integration/` | **Real components** | `cargo test -p testrunner-core --test integration_tests` |
| E2E | `tests/e2e/` | **Fixtures + real systems** | `cargo test -p testrunner-core --test e2e_tests -- --ignored` |

## Directory Structure

```
crates/swe-testrunner/testrunner-core/tests/
├── e2e/                    # E2E tests (real Playwright execution)
│   ├── mod.rs
│   └── playwright_e2e.rs
├── e2e_tests.rs            # E2E entry point
├── integration/            # Integration tests (real components)
│   ├── mod.rs
│   ├── detection_test.rs
│   ├── executor_test.rs
│   └── playwright_test.rs
├── integration_tests.rs    # Integration entry point
└── fixtures/               # Test data
    └── playwright-project/
```

## Test Modules

### Integration Tests

#### `detection_test.rs`
- Playwright config file detection
- package.json dependency scanning
- Version extraction

#### `executor_test.rs`
- Executor lifecycle
- Run ID generation
- Status tracking

#### `playwright_test.rs`
- Provider registration
- Command building
- Event streaming (without spawning)

### E2E Tests

#### `playwright_e2e.rs`
Real Playwright execution tests (requires Node.js + npm).

- `e2e_run_playwright_test_to_completion` - Full test run
- `e2e_cancel_running_test` - Cancellation handling
- `e2e_run_specific_test_file` - Targeted test execution

## Requirements

### E2E Test Setup

```bash
cd crates/swe-testrunner/testrunner-core/tests/fixtures/playwright-project
npm install
```

### Running E2E Tests

```bash
# All E2E tests
cargo test -p testrunner-core --test e2e_tests -- --ignored

# Specific test
cargo test -p testrunner-core --test e2e_tests e2e_run_playwright -- --ignored
```

## Fixtures

The `fixtures/playwright-project/` contains a minimal Playwright project:

```
playwright-project/
├── package.json
├── playwright.config.ts
└── tests/
    └── example.spec.ts
```
