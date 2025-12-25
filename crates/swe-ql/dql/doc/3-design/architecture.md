# DQL Architecture

## Overview

DQL (Docker Query Language) is a SQL-like interface for Docker operations. It follows the same architectural patterns as GQL (Git) and FQL (Files) in the swe-ql workspace.

## Layer Diagram

```
┌───────────────────────────────────────────────────────┐
│                     User Query                         │
│     "SELECT * FROM containers WHERE status = 'running'"│
└───────────────────────────┬───────────────────────────┘
                            │
┌───────────────────────────▼───────────────────────────┐
│                   DQL Facade (L5)                      │
│    ┌─────────┐    ┌─────────┐    ┌─────────────────┐  │
│    │   Dql   │───▶│ Execute │───▶│ DockerCliBackend│  │
│    └─────────┘    └─────────┘    └─────────────────┘  │
└───────────────────────────┬───────────────────────────┘
                            │
┌───────────────────────────▼───────────────────────────┐
│                   QL-Core (L4)                         │
│    ┌─────────┐    ┌─────────┐    ┌─────────────────┐  │
│    │  Lexer  │───▶│ Parser  │───▶│    Optimizer    │  │
│    └─────────┘    └─────────┘    └─────────────────┘  │
│          │              │                              │
│    ┌─────▼─────┐  ┌─────▼─────┐                       │
│    │  Tokens   │  │    AST    │                       │
│    └───────────┘  └───────────┘                       │
└───────────────────────────────────────────────────────┘
                            │
┌───────────────────────────▼───────────────────────────┐
│               Docker CLI Backend                       │
│    ┌─────────────┐    ┌─────────────────────────────┐ │
│    │   docker    │    │   docker compose            │ │
│    │   ps/images │    │   up/down/ps                │ │
│    │   volume/   │    │                             │ │
│    │   network   │    │                             │ │
│    └─────────────┘    └─────────────────────────────┘ │
└───────────────────────────────────────────────────────┘
```

## Crate Responsibilities

### ql-api (L3) - Consumer Contract

Defines the public API that all query engines implement:

```rust
#[async_trait]
pub trait QueryEngine: Send + Sync {
    async fn execute(&self, query: &str) -> Result<QueryResult>;
    async fn execute_with_options(&self, query: &str, options: QueryOptions) -> Result<QueryResult>;
    fn validate(&self, query: &str) -> Result<()>;
    fn path(&self) -> Option<&Path>;
}
```

### ql-spi (L2) - Service Provider Interface

Defines the `DockerBackend` trait that backend implementations must satisfy:

```rust
#[async_trait]
pub trait DockerBackend: Send + Sync {
    // Queries
    async fn query_containers(&self, filters: Option<&ContainerFilters>) -> Result<Vec<ContainerData>>;
    async fn query_images(&self, filters: Option<&ImageFilters>) -> Result<Vec<ImageData>>;
    async fn query_volumes(&self, filters: Option<&VolumeFilters>) -> Result<Vec<VolumeData>>;
    async fn query_networks(&self, filters: Option<&NetworkFilters>) -> Result<Vec<NetworkData>>;
    async fn query_services(&self, compose_file: Option<&Path>) -> Result<Vec<ServiceData>>;

    // Container lifecycle
    async fn start_container(&self, name: &str) -> Result<()>;
    async fn stop_container(&self, name: &str) -> Result<()>;
    // ... more operations
}
```

### ql-core (L4) - Query Processing Pipeline

Provides shared parsing infrastructure:

- **Lexer**: Tokenizes query strings, recognizes Docker keywords (START, STOP, CONTAINER, etc.)
- **Parser**: Builds AST from tokens, handles Docker-specific statements
- **AST**: Statement and Expression types for Docker operations
- **Optimizer**: Query optimization (reorder WHERE conditions by cost)

### dql (L5) - Public Facade

The main entry point for users:

```rust
pub struct Dql {
    backend: DockerCliBackend,
}

impl Dql {
    pub fn new() -> Result<Self>;
}

impl QueryEngine for Dql {
    // Implementation
}
```

## Data Flow

### Query Execution

```
1. User calls: dql.execute("SELECT * FROM containers WHERE status = 'running'")
                    │
2. Lexer tokenizes: [SELECT, *, FROM, CONTAINERS, WHERE, ...]
                    │
3. Parser builds AST: SelectStatement {
                        table: "containers",
                        where_clause: Some(Expression::Comparison { ... })
                      }
                    │
4. Executor dispatches to backend:
                    │
5. Backend executes: docker ps --format json --filter status=running
                    │
6. Results converted to QueryResult with ContainerRow items
```

### Operation Execution

```
1. User calls: dql.execute("STOP CONTAINER myapp")
                    │
2. Lexer tokenizes: [STOP, CONTAINER, Identifier("myapp")]
                    │
3. Parser builds AST: StopContainerStatement { name: "myapp" }
                    │
4. Executor dispatches to backend:
                    │
5. Backend executes: docker stop myapp
                    │
6. Returns WriteResult with success/failure
```

## Docker CLI Integration

DQL uses the Docker CLI rather than the Docker API socket for several reasons:

1. **Portability**: Works with Docker Desktop, Podman, containerd
2. **Security**: No socket access required
3. **Authentication**: Uses existing Docker credentials
4. **Compatibility**: Supports all Docker features

### Command Mapping

| DQL Query | Docker CLI Command |
|-----------|-------------------|
| `SELECT * FROM containers` | `docker ps -a --format json` |
| `SELECT * FROM images` | `docker images --format json` |
| `SELECT * FROM volumes` | `docker volume ls --format json` |
| `SELECT * FROM networks` | `docker network ls --format json` |
| `START CONTAINER x` | `docker start x` |
| `STOP CONTAINER x` | `docker stop x` |
| `COMPOSE UP ./file` | `docker compose -f ./file up -d` |

## Error Handling

Errors are categorized as:

- **Parse errors**: Invalid query syntax
- **Docker errors**: Docker CLI failures
- **Backend errors**: Communication/execution issues

```rust
pub enum DqlError {
    Parse { message: String, span: Span },
    DockerNotAvailable,
    ContainerNotFound(String),
    ImageNotFound(String),
    Backend(String),
}
```

## Extension Points

### Adding New Tables

1. Add table token to `ql-core/src/token.rs`
2. Add keyword recognition to `ql-core/src/lexer.rs`
3. Add table handling to `ql-core/src/parser.rs`
4. Add query method to `DockerBackend` trait
5. Implement in `DockerCliBackend`

### Adding New Operations

1. Add statement tokens to `ql-core/src/token.rs`
2. Add statement type to `ql-core/src/ast.rs`
3. Add parsing logic to `ql-core/src/parser.rs`
4. Add operation method to `DockerBackend` trait
5. Implement in `DockerCliBackend`
