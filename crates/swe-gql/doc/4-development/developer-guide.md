# GQL Developer Guide

> **TLDR:** Follow SEA pattern, write tests, use clippy, submit PRs.

## Supported Operations

GQL supports **12 operations** across SQL and Git categories.

### SQL Operations (4)

| Operation | Syntax | Description |
|-----------|--------|-------------|
| `SELECT` | `SELECT columns FROM table [WHERE cond] [ORDER BY col] [LIMIT n]` | Query data |
| `INSERT` | `INSERT INTO table (cols) VALUES (vals)` | Create records |
| `UPDATE` | `UPDATE table SET col = val [WHERE cond]` | Modify records |
| `DELETE` | `DELETE FROM table [WHERE cond]` | Remove records |

**Examples:**
```sql
SELECT * FROM commits WHERE author = 'elvis' LIMIT 10;
SELECT name, ahead, behind FROM branches WHERE remote = 'origin';
SELECT file, additions, deletions FROM diff;
INSERT INTO commits (message, files) VALUES ('fix bug', ['src/main.rs']);
UPDATE branches SET name = 'new-name' WHERE name = 'old-name';
DELETE FROM tags WHERE name = 'v0.1.0';
```

### Git Operations (8)

| Operation | Syntax | Description | Backend |
|-----------|--------|-------------|---------|
| `REBASE` | `REBASE branch ON target` | Rebase branch onto target | CLI |
| `STASH` | `STASH PUSH 'msg'` / `STASH POP` / `STASH LIST` | Stash changes | CLI |
| `CHERRY_PICK` | `CHERRY_PICK commit1, commit2, ...` | Apply commits | CLI |
| `MERGE` | `MERGE branch` | Merge branch | CLI |
| `CHECKOUT` | `CHECKOUT branch` | Switch branches | git2 |
| `PUSH` | `PUSH [FORCE] [remote] [branch]` | Push to remote | CLI |
| `PULL` | `PULL [REBASE] [remote] [branch]` | Pull from remote | CLI |
| `FETCH` | `FETCH [PRUNE] [remote]` | Fetch from remote | CLI |

**Examples:**
```sql
-- Rebase
REBASE feature ON main;

-- Stash
STASH PUSH 'WIP: feature work';
STASH POP;
STASH POP 0;
STASH LIST;

-- Cherry-pick
CHERRY_PICK abc123;
CHERRY_PICK abc123, def456, 789ghi;

-- Merge
MERGE feature;

-- Checkout
CHECKOUT main;
CHECKOUT feature-branch;

-- Push
PUSH;                       -- Push current branch to tracking remote
PUSH origin;                -- Push to specific remote
PUSH origin main;           -- Push specific branch
PUSH FORCE origin feature;  -- Force push

-- Pull
PULL;                       -- Pull from tracking remote
PULL origin;                -- Pull from specific remote
PULL origin main;           -- Pull specific branch
PULL REBASE;                -- Pull with rebase
PULL REBASE origin main;    -- Pull with rebase from specific remote/branch

-- Fetch
FETCH;                      -- Fetch all remotes
FETCH origin;               -- Fetch specific remote
FETCH PRUNE;                -- Fetch with prune (remove stale refs)
FETCH PRUNE origin;         -- Fetch specific remote with prune
```

### Available Tables

| Table | Description | Key Columns |
|-------|-------------|-------------|
| `commits` | Commit history | `id`, `message`, `author`, `date`, `parents` |
| `branches` | Local/remote branches | `name`, `remote`, `ahead`, `behind`, `is_head` |
| `tags` | Repository tags | `name`, `commit`, `message`, `tagger`, `date` |
| `diff` | File changes | `file`, `status`, `additions`, `deletions` |
| `blame` | Line attribution | `line`, `content`, `commit`, `author`, `date` |
| `status` | Working tree status | `file`, `status`, `staged` |
| `remotes` | Remote repositories | `name`, `url`, `push_url` |
| `stashes` | Stash entries | `index`, `message`, `branch`, `commit` |
| `files` | File tree | `path`, `name`, `is_dir`, `size` |

## Code Organization

### Layer Responsibilities

| Layer | Crate | Add Here |
|-------|-------|----------|
| L1 | gql-common | New token types, AST nodes, data types, errors |
| L2 | gql-spi | New backend traits, filter types |
| L3 | gql-api | New consumer-facing traits |
| L4 | gql-core | Lexer/parser changes, new backends |
| L5 | swe-gql | Re-exports only |

### Dependency Rules

- Lower layers cannot depend on higher layers
- gql-common has no internal dependencies
- gql-spi depends only on gql-common
- gql-api depends only on gql-common
- gql-core depends on all lower layers
- swe-gql depends on all layers

## Adding Features

### New SQL Keyword

1. Add to `gql-common/src/token.rs`:
   ```rust
   pub enum TokenKind {
       // ...
       MyNewKeyword,
   }
   ```

2. Add to lexer keyword mapping in `gql-core/src/lexer.rs`:
   ```rust
   fn keyword_or_identifier(&self, value: &str) -> TokenKind {
       match value.to_uppercase().as_str() {
           // ...
           "MYNEWKEYWORD" => TokenKind::MyNewKeyword,
           _ => TokenKind::Identifier(value.to_string()),
       }
   }
   ```

3. Add parser support in `gql-core/src/parser.rs`

4. Add tests

### New Table Type

1. Add to `gql-common/src/ast.rs`:
   ```rust
   pub enum Table {
       // ...
       MyNewTable { param: Option<String> },
   }
   ```

2. Add row type to `gql-common/src/types.rs`:
   ```rust
   pub struct MyNewTableRow {
       pub field1: String,
       pub field2: i32,
   }
   ```

3. Add to Row enum:
   ```rust
   pub enum Row {
       // ...
       MyNewTable(MyNewTableRow),
   }
   ```

4. Add parser support
5. Add backend implementation
6. Add tests

### New Git Operation

1. If supported by git2:
   - Add to `gql-spi/src/backend.rs` trait
   - Implement in `gql-core/src/backends/git2_backend.rs`

2. If CLI only:
   - Add to `gql-spi/src/cli.rs` trait
   - Implement in `gql-core/src/backends/cli_backend.rs`

3. Add AST node if new statement type
4. Add parser support
5. Add executor support
6. Add tests

## Testing

### Unit Tests

Place inline with code:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_my_function() {
        let result = my_function();
        assert_eq!(result, expected);
    }
}
```

### Integration Tests

Place in `tests/` directory:

```rust
// gql-core/tests/integration.rs
use gql_core::{Lexer, Parser};

#[test]
fn test_full_query_pipeline() {
    let query = "SELECT * FROM commits";
    let mut lexer = Lexer::new(query);
    let tokens = lexer.tokenize().unwrap();
    let mut parser = Parser::new(tokens);
    let stmt = parser.parse().unwrap();
    assert!(matches!(stmt, Statement::Select(_)));
}
```

### Async Tests

```rust
#[tokio::test]
async fn test_async_operation() {
    let engine = GqlEngine::new();
    let result = engine.execute("SELECT * FROM commits").await;
    assert!(result.is_ok());
}
```

## Code Style

### Naming Conventions

| Type | Convention | Example |
|------|------------|---------|
| Types/Structs | PascalCase | `CommitRow` |
| Functions | snake_case | `parse_select` |
| Constants | SCREAMING_SNAKE | `MAX_LIMIT` |
| Modules | snake_case | `git2_backend` |

### Documentation

```rust
/// Brief description of the function.
///
/// More detailed explanation if needed.
///
/// # Arguments
///
/// * `query` - The GQL query string to parse
///
/// # Returns
///
/// The parsed statement or an error
///
/// # Errors
///
/// Returns `GqlError::Parse` if the query syntax is invalid
///
/// # Examples
///
/// ```
/// let stmt = parse("SELECT * FROM commits").unwrap();
/// ```
pub fn parse(query: &str) -> Result<Statement> {
    // ...
}
```

### Error Handling

Use the `GqlError` enum for all errors:

```rust
// Good
return Err(GqlError::parse("unexpected token", span));

// Also good - use ? for propagation
let tokens = lexer.tokenize()?;

// Avoid - don't use unwrap in library code
let tokens = lexer.tokenize().unwrap(); // Bad!
```

## Pull Request Process

1. **Branch**: Create feature branch from `main`
   ```bash
   git checkout -b feature/my-feature
   ```

2. **Code**: Implement changes following style guide

3. **Test**: Ensure all tests pass
   ```bash
   cargo test
   cargo clippy -- -D warnings
   cargo fmt -- --check
   ```

4. **Commit**: Use conventional commit messages
   ```
   feat(parser): add support for UNION queries
   fix(lexer): handle escaped quotes in strings
   docs(readme): update quick start example
   ```

5. **PR**: Submit pull request with description

## Performance Considerations

### Optimization Tips

1. **Avoid allocations in hot paths**
   ```rust
   // Good - reuse buffer
   let mut buffer = String::with_capacity(1024);

   // Avoid - repeated allocations
   let s = format!("{}", value);
   ```

2. **Use iterators instead of collecting**
   ```rust
   // Good - lazy evaluation
   commits.iter().filter(|c| c.author == author)

   // Avoid - unnecessary collection
   commits.iter().filter(|c| c.author == author).collect::<Vec<_>>()
   ```

3. **Early return for filters**
   ```rust
   // Good - short circuit
   if !matches_filter(commit) {
       continue;
   }
   ```

### Benchmarking

```rust
// benches/parser_bench.rs
use criterion::{criterion_group, criterion_main, Criterion};

fn bench_parse(c: &mut Criterion) {
    c.bench_function("parse_select", |b| {
        b.iter(|| {
            let mut lexer = Lexer::new("SELECT * FROM commits");
            let tokens = lexer.tokenize().unwrap();
            let mut parser = Parser::new(tokens);
            parser.parse().unwrap()
        })
    });
}

criterion_group!(benches, bench_parse);
criterion_main!(benches);
```

## Debugging

### Logging

```rust
use log::{debug, info, warn, error};

pub fn execute(&self, query: &str) -> Result<QueryResult> {
    debug!("Executing query: {}", query);
    // ...
    info!("Query completed in {}ms", elapsed);
}
```

### Tracing

```rust
use tracing::{instrument, info_span};

#[instrument(skip(self))]
pub fn parse(&mut self) -> Result<Statement> {
    let _span = info_span!("parse_statement").entered();
    // ...
}
```

## Questions?

- Check existing code for patterns
- Read the [Architecture](../3-design/architecture.md) docs
- Ask in team chat
