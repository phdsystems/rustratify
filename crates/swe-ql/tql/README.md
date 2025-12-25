# TQL - Testing Query Language

SQL-like queries for test management and execution: tests, suites, coverage, and snapshots.

## Overview

TQL provides a familiar SQL-like interface for querying and managing test data across different testing frameworks (Jest, pytest, JUnit, etc.).

## Features

- **Query Tests**: Search and filter tests by status, suite, name, etc.
- **Query Suites**: View test suite statistics and results
- **Query Runs**: Track test run history and results
- **Code Coverage**: Analyze code coverage metrics
- **Flaky Tests**: Identify and track unreliable tests
- **Snapshot Management**: Manage test snapshots

## Tables

- `tests` - Individual test cases
- `suites` - Test suites
- `runs` - Test run history
- `coverage` - Code coverage data
- `flaky_tests` - Tests with inconsistent results
- `snapshots` - Test snapshots

## Operations (Coming Soon)

Once added to the ql-core parser, TQL will support:
- `RUN TEST` - Execute a specific test
- `RUN SUITE` - Execute a test suite
- `SKIP TEST` - Mark a test to be skipped
- `QUARANTINE TEST` - Quarantine a flaky test
- `UPDATE SNAPSHOT` - Update a test snapshot

## Example Usage

```rust
use tql::{Tql, MockTestingBackend};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = MockTestingBackend::new();
    let tql = Tql::new(backend);

    // Query failed tests
    let result = tql.execute("SELECT * FROM tests WHERE status = 'failed'").await?;
    println!("{:?}", result);

    // Check code coverage
    let result = tql.execute("SELECT * FROM coverage WHERE percentage < 80").await?;
    println!("{:?}", result);

    // Find flaky tests
    let result = tql.execute("SELECT * FROM flaky_tests").await?;
    println!("{:?}", result);

    Ok(())
}
```

## Architecture

TQL follows the same pattern as other QL domain languages:

- `backend.rs` - Defines the `TestingBackend` trait for different test frameworks
- `rows.rs` - Row types for query results
- `lib.rs` - Main query engine implementing `QueryEngine` trait

## Testing

Run tests with:
```bash
cargo test -p tql
```

All 21 tests pass successfully.

## Integration

Add to your `Cargo.toml`:
```toml
[dependencies]
tql = { path = "path/to/tql" }
```
