# DQL Overview

> **TLDR:** dql is a SQL-like query language for Docker operations. **What:** Query containers, images, volumes, networks with familiar SQL syntax. **How:** Lexer/Parser/Executor pipeline with Docker CLI backend. **Why:** Unified interface for Docker management, type-safe queries.

## Table of Contents

- [What is DQL?](#what-is-dql)
- [Quick Start](#quick-start)
- [Query Syntax](#query-syntax)
- [Architecture](#architecture)
- [Available Tables](#available-tables)

## What is DQL?

DQL (Docker Query Language) provides a SQL-like interface for querying and managing Docker resources. Instead of learning multiple docker commands, use familiar SQL syntax:

```sql
-- Find running containers
SELECT * FROM containers WHERE status = 'running';

-- List large images
SELECT repository, tag, size FROM images ORDER BY size DESC LIMIT 10;

-- Query volumes by driver
SELECT * FROM volumes WHERE driver = 'local';

-- Container lifecycle
START CONTAINER myapp;
STOP CONTAINER myapp;

-- Compose operations
COMPOSE UP ./docker-compose.yml;
```

## Quick Start

```rust
use dql::{Dql, QueryEngine};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create DQL instance (verifies Docker is available)
    let dql = Dql::new()?;

    // Query containers
    let result = dql.execute("SELECT * FROM containers LIMIT 5").await?;

    for row in result.rows {
        println!("{:?}", row);
    }

    Ok(())
}
```

## Query Syntax

### SELECT (Read)

```sql
SELECT columns FROM table [WHERE conditions] [ORDER BY column] [LIMIT n]
```

Examples:
```sql
SELECT * FROM containers;
SELECT id, name, image FROM containers WHERE status = 'running';
SELECT name, size FROM volumes WHERE driver = 'local';
SELECT * FROM images WHERE dangling = true;
```

### Container Operations

```sql
START CONTAINER name;
STOP CONTAINER name;
RESTART CONTAINER name;
REMOVE CONTAINER name;
EXEC CONTAINER name 'command';
```

### Image Operations

```sql
PULL IMAGE name:tag;
BUILD IMAGE name FROM ./Dockerfile;
REMOVE IMAGE name;
```

### Volume/Network Operations

```sql
CREATE VOLUME name;
REMOVE VOLUME name;
CREATE NETWORK name;
REMOVE NETWORK name;
```

### Compose Operations

```sql
COMPOSE UP ./docker-compose.yml;
COMPOSE DOWN ./docker-compose.yml;
COMPOSE RESTART service_name;
```

## Architecture

```
┌─────────────────────────────────────────┐
│            DQL Query                     │
│  "SELECT * FROM containers WHERE ..."    │
├─────────────────────────────────────────┤
│  Lexer → Parser → Executor              │
├─────────────────────────────────────────┤
│           Docker CLI Backend             │
│  (docker ps, docker images, etc.)        │
└─────────────────────────────────────────┘
```

### Component Responsibilities

| Layer | Crate | Purpose |
|-------|-------|---------|
| L2 | ql-spi | DockerBackend trait |
| L3 | ql-api | QueryEngine trait |
| L4 | ql-core | Lexer, Parser, Docker tokens/AST |
| L5 | dql | Public facade, CLI backend |

## Available Tables

| Table | Description | Columns |
|-------|-------------|---------|
| containers | Docker containers | id, name, image, status, state, ports, created, size |
| images | Docker images | id, repository, tag, size, created, dangling |
| volumes | Docker volumes | name, driver, mountpoint, scope |
| networks | Docker networks | id, name, driver, scope, internal |
| services | Compose services | name, image, status, ports, replicas |

## Backend: Docker CLI

DQL uses the Docker CLI for all operations:
- `docker ps --format json` for containers
- `docker images --format json` for images
- `docker volume ls --format json` for volumes
- `docker network ls --format json` for networks
- `docker compose ps --format json` for services

This approach:
- Avoids requiring Docker socket access
- Works with Docker Desktop, Podman, etc.
- Supports all Docker authentication methods

## Error Handling

```rust
use dql::{Dql, DqlError, QueryEngine};

match dql.execute("SELECT * FROM containers").await {
    Ok(result) => println!("Found {} containers", result.rows.len()),
    Err(DqlError::DockerNotAvailable) => {
        println!("Docker is not running");
    }
    Err(DqlError::Parse { message, span }) => {
        println!("Parse error at {}: {}", span.start, message);
    }
    Err(e) => println!("Error: {}", e),
}
```

## Documentation

### Design (3-design/)

- [Architecture](3-design/architecture.md) - System design, layer responsibilities, data flow

### Development (4-development/)

- [Developer Guide](4-development/developer-guide.md) - All operations, adding features, testing
- [Setup Guide](4-development/setup-guide.md) - Prerequisites, building, running tests

### Deployment (6-deployment/)

- [Deployment](6-deployment/deployment.md) - Release process, versioning
