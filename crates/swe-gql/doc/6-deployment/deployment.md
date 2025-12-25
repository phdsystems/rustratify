# GQL Deployment Guide

> **TLDR:** swe-gql is a library crate. Embed in your application, no standalone deployment.

## Overview

swe-gql is a Rust library, not a standalone service. It's embedded into applications that need Git query capabilities.

## Integration Modes

### As Rust Dependency

```toml
# Cargo.toml
[dependencies]
swe-gql = { path = "../swe-gql/swe-gql" }
# or from registry (when published):
# swe-gql = "0.1"
```

```rust
use swe_gql::{Gql, QueryEngine};

async fn query_repo(path: &str, query: &str) -> Result<Vec<Row>> {
    let gql = Gql::open(path)?;
    let result = gql.execute(query).await?;
    Ok(result.rows)
}
```

### In Tauri Backend

```rust
// gui/backend/src/commands/git.rs
use swe_gql::{Gql, QueryEngine};

#[tauri::command]
pub async fn execute_gql(repo_path: String, query: String) -> Result<QueryResult, String> {
    let gql = Gql::open(&repo_path).map_err(|e| e.to_string())?;
    gql.execute(&query).await.map_err(|e| e.to_string())
}
```

### As REST API

```rust
// Example using axum
use axum::{routing::post, Router, Json};
use swe_gql::{Gql, QueryEngine};

#[derive(Deserialize)]
struct QueryRequest {
    repo_path: String,
    query: String,
}

async fn execute_query(Json(req): Json<QueryRequest>) -> Json<QueryResult> {
    let gql = Gql::open(&req.repo_path).unwrap();
    let result = gql.execute(&req.query).await.unwrap();
    Json(result)
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/query", post(execute_query));
    axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();
}
```

## Build Profiles

### Development

```toml
# Cargo.toml
[profile.dev]
opt-level = 0
debug = true
```

### Release

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

### Size-Optimized

```toml
[profile.release-small]
inherits = "release"
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

## Platform Considerations

### Windows

- git2 uses native Windows git libraries
- CLI backend uses `git.exe` from PATH
- No special configuration needed

### Linux

- Ensure libgit2 is available (or use vendored)
- CLI backend uses `git` from PATH

### macOS

- Similar to Linux
- libgit2 via Homebrew or vendored

### Cross-Compilation

```bash
# Cross-compile for Linux from macOS/Windows
cross build --target x86_64-unknown-linux-gnu --release

# Requires cross: cargo install cross
```

## Feature Flags

```toml
# Cargo.toml
[features]
default = ["git2-backend", "cli-backend"]
git2-backend = ["git2"]
cli-backend = []
vendored-libgit2 = ["git2/vendored-libgit2"]
```

Usage:
```bash
# Without git2 (CLI only)
cargo build --no-default-features --features cli-backend

# With vendored libgit2 (easier deployment)
cargo build --features vendored-libgit2
```

## Monitoring

### Logging

```rust
// Enable logging in your application
env_logger::init();
// or
tracing_subscriber::fmt::init();
```

### Metrics

```rust
// Example: Track query execution time
use std::time::Instant;

async fn execute_with_metrics(gql: &Gql, query: &str) -> Result<QueryResult> {
    let start = Instant::now();
    let result = gql.execute(query).await;
    let elapsed = start.elapsed();

    metrics::histogram!("gql.query.duration_ms", elapsed.as_millis() as f64);

    result
}
```

## Security Considerations

1. **Input Validation**: GQL parser validates syntax, but validate repo paths
2. **Path Traversal**: Validate repo paths don't escape allowed directories
3. **Resource Limits**: Set LIMIT on queries to prevent memory exhaustion
4. **Timeouts**: Use QueryOptions timeout to prevent long-running queries

```rust
use swe_gql::{Gql, QueryEngine, QueryOptions};

async fn safe_query(gql: &Gql, query: &str) -> Result<QueryResult> {
    let options = QueryOptions::new()
        .with_limit(1000)           // Max 1000 rows
        .with_timeout(30_000);      // 30 second timeout

    gql.execute_with_options(query, options).await
}
```

## Troubleshooting

### Common Issues

| Issue | Solution |
|-------|----------|
| git2 linking errors | Use `vendored-libgit2` feature |
| CLI backend fails | Ensure `git` is in PATH |
| Slow queries | Add LIMIT, use explain() to analyze |
| Memory usage | Use streaming for large result sets |

### Debug Mode

```rust
// Enable debug logging
std::env::set_var("RUST_LOG", "swe_gql=debug");
env_logger::init();
```
