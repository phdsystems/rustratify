# DQL Developer Guide

## Overview

This guide covers developing with and extending DQL (Docker Query Language).

## Query Operations

### SELECT Queries

Query Docker objects using SQL-like syntax:

```sql
-- All containers
SELECT * FROM containers;

-- Running containers only
SELECT * FROM containers WHERE status = 'running';

-- Specific columns
SELECT id, name, image FROM containers;

-- With ordering and limit
SELECT * FROM images ORDER BY size DESC LIMIT 10;

-- Filter by multiple conditions
SELECT * FROM containers WHERE status = 'running' AND image LIKE 'nginx%';
```

### Container Operations

```sql
-- Start a container
START CONTAINER myapp;

-- Stop a container
STOP CONTAINER myapp;

-- Restart a container
RESTART CONTAINER myapp;

-- Remove a container (force optional)
REMOVE CONTAINER myapp;
REMOVE CONTAINER myapp FORCE;

-- Execute command in container
EXEC CONTAINER myapp 'ls -la /app';
```

### Image Operations

```sql
-- Pull an image
PULL IMAGE nginx:latest;
PULL IMAGE redis:7;

-- Build an image
BUILD IMAGE myapp:v1 FROM ./Dockerfile;
BUILD IMAGE myapp:v1 FROM ./docker/Dockerfile.prod;

-- Remove an image
REMOVE IMAGE nginx:old;
```

### Volume Operations

```sql
-- Create a volume
CREATE VOLUME mydata;

-- Remove a volume
REMOVE VOLUME mydata;

-- Query volumes
SELECT * FROM volumes WHERE driver = 'local';
```

### Network Operations

```sql
-- Create a network
CREATE NETWORK mynet;
CREATE NETWORK mynet DRIVER bridge;

-- Remove a network
REMOVE NETWORK mynet;

-- Query networks
SELECT * FROM networks WHERE driver = 'bridge';
```

### Compose Operations

```sql
-- Start a compose stack
COMPOSE UP ./docker-compose.yml;

-- Stop a compose stack
COMPOSE DOWN ./docker-compose.yml;

-- Restart services
COMPOSE RESTART myservice;

-- Query services
SELECT * FROM services;
```

## Available Tables

### containers

| Column | Type | Description |
|--------|------|-------------|
| id | String | Container ID |
| name | String | Container name |
| image | String | Image name |
| status | String | Status (running, exited, etc.) |
| state | String | State (running, paused, etc.) |
| ports | String | Port mappings |
| created | String | Creation timestamp |
| size | Optional<u64> | Container size |

### images

| Column | Type | Description |
|--------|------|-------------|
| id | String | Image ID |
| repository | String | Repository name |
| tag | String | Image tag |
| size | u64 | Image size in bytes |
| created | String | Creation timestamp |
| dangling | bool | Is dangling image |

### volumes

| Column | Type | Description |
|--------|------|-------------|
| name | String | Volume name |
| driver | String | Volume driver |
| mountpoint | String | Mount path |
| scope | String | Volume scope |

### networks

| Column | Type | Description |
|--------|------|-------------|
| id | String | Network ID |
| name | String | Network name |
| driver | String | Network driver |
| scope | String | Network scope |
| internal | bool | Is internal network |

### services

| Column | Type | Description |
|--------|------|-------------|
| name | String | Service name |
| image | String | Service image |
| status | String | Service status |
| ports | String | Port mappings |
| replicas | String | Replica count |

## Adding New Features

### Adding a New Table

1. **Add token to `ql-core/src/token.rs`**:
```rust
// In TokenKind enum
MyTable,
```

2. **Add keyword recognition to `ql-core/src/lexer.rs`**:
```rust
"MYTABLE" => TokenKind::MyTable,
```

3. **Add to parser's table name handler in `ql-core/src/parser.rs`**:
```rust
TokenKind::MyTable => "mytable".to_string(),
```

4. **Add query method to `DockerBackend` trait in `ql-spi/src/docker.rs`**:
```rust
async fn query_mytable(&self) -> Result<Vec<MyTableData>>;
```

5. **Add data type**:
```rust
pub struct MyTableData {
    pub field1: String,
    // ...
}
```

6. **Implement in `DockerCliBackend`**:
```rust
async fn query_mytable(&self) -> Result<Vec<MyTableData>> {
    // Execute docker command and parse output
}
```

### Adding a New Operation

1. **Add tokens to `ql-core/src/token.rs`**:
```rust
MyOp, MyTarget,
```

2. **Add statement struct to `ql-core/src/ast.rs`**:
```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MyOpStatement {
    pub target: String,
}
```

3. **Add to Statement enum**:
```rust
MyOp(MyOpStatement),
```

4. **Add parsing in `ql-core/src/parser.rs`**:
```rust
fn parse_my_op(&mut self) -> Result<Statement> {
    self.expect(&TokenKind::MyOp)?;
    self.expect(&TokenKind::MyTarget)?;
    let target = self.parse_identifier()?;
    Ok(Statement::MyOp(MyOpStatement { target }))
}
```

5. **Add to parse_statement dispatch**:
```rust
TokenKind::MyOp => self.parse_my_op(),
```

6. **Add to `DockerBackend` trait**:
```rust
async fn my_op(&self, target: &str) -> Result<()>;
```

7. **Implement in backend**.

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_select_containers() {
        let stmt = parse("SELECT * FROM containers").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.table, "containers");
        }
    }

    #[test]
    fn test_parse_start_container() {
        let stmt = parse("START CONTAINER myapp").unwrap();
        if let Statement::StartContainer(s) = stmt {
            assert_eq!(s.name, "myapp");
        }
    }
}
```

### Integration Tests

```rust
#[tokio::test]
async fn test_query_containers() {
    let dql = Dql::new().unwrap();
    let result = dql.execute("SELECT * FROM containers").await.unwrap();
    // Verify result structure
}
```

## Code Organization

```
dql/
├── Cargo.toml
├── src/
│   ├── lib.rs       # Dql struct, QueryEngine impl
│   ├── backend.rs   # DockerCliBackend implementation
│   └── rows.rs      # Row types (ContainerRow, ImageRow, etc.)
└── doc/
    ├── overview.md
    ├── 3-design/
    │   └── architecture.md
    ├── 4-development/
    │   ├── developer-guide.md
    │   └── setup-guide.md
    └── 6-deployment/
        └── deployment.md
```

## Error Handling

Use `ql_api::Result` and `ql_api::QlError`:

```rust
use ql_api::{Result, QlError};

fn my_function() -> Result<()> {
    // For parse errors
    Err(QlError::parse("invalid syntax", format!("{}", position)))

    // For backend errors
    Err(QlError::Backend("Docker not available".into()))

    // For unknown table
    Err(QlError::UnknownTable("invalid_table".into()))
}
```
