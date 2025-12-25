# DQL Setup Guide

## Prerequisites

### Required

- **Rust** 1.70+ (with cargo)
- **Docker** 20.10+ (Docker Desktop, Docker Engine, or Podman)

### Verify Installation

```bash
# Check Rust
rustc --version
cargo --version

# Check Docker
docker --version
docker compose version
```

## Building

### Clone Repository

```bash
git clone https://github.com/phdsystems/swe-studio.git
cd swe-studio/crates/swe-ql
```

### Build DQL

```bash
# Build all crates in workspace
cargo build

# Build only dql
cargo build -p dql

# Build with release optimizations
cargo build --release -p dql
```

### Run Tests

```bash
# All tests
cargo test

# DQL tests only
cargo test -p dql

# With output
cargo test -p dql -- --nocapture

# Specific test
cargo test -p dql test_parse_select_containers
```

## Development Setup

### IDE Configuration

**VS Code** (recommended):

1. Install rust-analyzer extension
2. Open `swe-studio/crates/swe-ql` folder
3. rust-analyzer will auto-configure

**IntelliJ IDEA**:

1. Install Rust plugin
2. Open as existing project
3. Import Cargo project

### Workspace Structure

```
swe-ql/
├── Cargo.toml          # Workspace manifest
├── ql-api/             # Query engine API
├── ql-spi/             # Backend traits
├── ql-core/            # Lexer, Parser, AST
├── gql/                # Git Query Language
├── fql/                # File Query Language
└── dql/                # Docker Query Language (NEW)
    ├── Cargo.toml
    ├── src/
    │   ├── lib.rs
    │   ├── backend.rs
    │   └── rows.rs
    └── doc/
```

### Dependencies

DQL depends on:

```toml
[dependencies]
ql-api.workspace = true      # QueryEngine trait
ql-spi.workspace = true      # DockerBackend trait
ql-core.workspace = true     # Lexer, Parser
async-trait.workspace = true # Async trait support
serde.workspace = true       # Serialization
serde_json.workspace = true  # JSON parsing
tokio.workspace = true       # Async runtime
```

## Running DQL

### As Library

```rust
use dql::{Dql, QueryEngine};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dql = Dql::new()?;

    let result = dql.execute("SELECT * FROM containers").await?;
    println!("{:?}", result);

    Ok(())
}
```

### Example Project

Create a new project:

```bash
cargo new my-docker-tool
cd my-docker-tool
```

Add to `Cargo.toml`:

```toml
[dependencies]
dql = { path = "../swe-studio/crates/swe-ql/dql" }
tokio = { version = "1", features = ["full"] }
```

Write `src/main.rs`:

```rust
use dql::{Dql, QueryEngine};

#[tokio::main]
async fn main() {
    let dql = Dql::new().expect("Docker not available");

    // List running containers
    let result = dql.execute("SELECT name, image FROM containers WHERE status = 'running'")
        .await
        .expect("Query failed");

    for row in result.rows {
        println!("{:?}", row);
    }
}
```

Run:

```bash
cargo run
```

## Docker Configuration

### Docker Desktop

DQL works out of the box with Docker Desktop on macOS and Windows.

### Docker Engine (Linux)

Ensure your user is in the docker group:

```bash
sudo usermod -aG docker $USER
# Log out and back in
```

### Podman

DQL supports Podman as a Docker-compatible alternative:

```bash
# Install podman-docker for CLI compatibility
sudo apt install podman-docker
```

### Remote Docker Host

Set the `DOCKER_HOST` environment variable:

```bash
export DOCKER_HOST=tcp://remote-host:2375
```

## Troubleshooting

### "Docker not available"

1. Verify Docker is running:
```bash
docker ps
```

2. Check Docker socket permissions:
```bash
ls -la /var/run/docker.sock
```

3. For rootless Docker, set DOCKER_HOST:
```bash
export DOCKER_HOST=unix://$XDG_RUNTIME_DIR/docker.sock
```

### "Permission denied"

On Linux, add user to docker group:

```bash
sudo usermod -aG docker $USER
newgrp docker
```

### Build Errors

1. Update Rust:
```bash
rustup update stable
```

2. Clean and rebuild:
```bash
cargo clean
cargo build
```

### Test Failures

Some tests require Docker to be running with specific containers. Run the full test suite with:

```bash
# Start test containers
docker run -d --name dql-test nginx
docker run -d --name dql-test-2 redis

# Run tests
cargo test -p dql

# Cleanup
docker rm -f dql-test dql-test-2
```
