# swe-ql Overview

> **TLDR:** swe-ql is a unified SQL-like query language for software engineering. Query Git repos, files, and code with familiar SQL syntax. Two facades (gql, fql) share a common core.

## What is swe-ql?

A SQL-like DSL for querying software engineering data:

```sql
-- Git queries (gql)
SELECT * FROM commits WHERE author = 'elvis' LIMIT 10;
SELECT name, ahead, behind FROM branches WHERE remote = 'origin';
PUSH origin main;
PULL REBASE;

-- File queries (fql)
SELECT * FROM files WHERE path LIKE 'src/**/*.ts';
SELECT * FROM symbols WHERE name = 'useState' AND kind = 'function';
SELECT * FROM references WHERE symbol = 'MyComponent';
```

## Architecture

```
swe-ql/
├── ql-api/      # L3: QueryEngine, QueryResult, Row trait, Errors
├── ql-spi/      # L2: Backend traits (GitBackend, FileBackend)
├── ql-core/     # L4: Lexer, Parser, Optimizer, Executor, Tokens, AST
├── gql/         # L5: Git facade
└── fql/         # L5: File facade
```

### Dependency Graph

```
ql-api  ←─────────────────┐
   ↑                      │
ql-spi ──────→ ql-core ───┘
                  ↑
            ┌─────┴─────┐
           gql         fql
```

## Facades

### gql - Git Query Language

| Table | Description |
|-------|-------------|
| `commits` | Commit history |
| `branches` | Local/remote branches |
| `tags` | Repository tags |
| `diff` | File changes |
| `blame` | Line attribution |
| `status` | Working tree |
| `remotes` | Remote repos |
| `stashes` | Stash entries |

**Operations:** SELECT, INSERT, REBASE, STASH, CHERRY_PICK, MERGE, CHECKOUT, PUSH, PULL, FETCH

### fql - File Query Language

| Table | Description |
|-------|-------------|
| `files` | File system entries |
| `symbols` | Code symbols (functions, classes) |
| `references` | Symbol references |
| `imports` | Import statements |
| `definitions` | Symbol definitions |

**Operations:** SELECT

## Quick Start

```rust
// Git queries
use gql::{Gql, QueryEngine};

let gql = Gql::open(".")?;
let result = gql.execute("SELECT * FROM commits LIMIT 5").await?;

// File queries
use fql::{Fql, QueryEngine};

let fql = Fql::open(".")?;
let result = fql.execute("SELECT * FROM files WHERE ext = 'rs'").await?;
```

## Documentation

### Design (3-design/)

- [Architecture](3-design/architecture.md) - System design, layers, data flow

### Development (4-development/)

- [Developer Guide](4-development/developer-guide.md) - Contributing, adding features

### Deployment (6-deployment/)

- [Deployment](6-deployment/deployment.md) - Release process
