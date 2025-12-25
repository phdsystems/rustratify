# swe-gql Overview

> **TLDR:** swe-gql is a SQL-like query language for Git operations. **What:** Query commits, branches, tags with familiar SQL syntax. **How:** Lexer/Parser/Optimizer/Executor pipeline with git2 and CLI backends. **Why:** Unified interface for Git data access, type-safe, optimized queries.

## Table of Contents

- [What is swe-gql?](#what-is-swe-gql)
- [Quick Start](#quick-start)
- [Query Syntax](#query-syntax)
- [Architecture](#architecture)
- [Available Tables](#available-tables)

## What is swe-gql?

GQL (Git Query Language) provides a SQL-like interface for querying and manipulating Git repositories. Instead of learning multiple git commands, use familiar SQL syntax:

```sql
-- Find commits by author
SELECT * FROM commits WHERE author = 'elvis' LIMIT 10;

-- List branches with tracking info
SELECT name, ahead, behind FROM branches WHERE remote = 'origin';

-- Complex operations
REBASE feature ON main;
```

## Quick Start

```rust
use swe_gql::{Gql, QueryEngine};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Open repository
    let gql = Gql::open(".")?;

    // Query commits
    let result = gql.execute("SELECT * FROM commits LIMIT 5").await?;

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
SELECT * FROM commits;
SELECT id, message, author FROM commits WHERE date > '2025-01-01';
SELECT name FROM branches WHERE merged = true;
SELECT file, additions, deletions FROM diff;
```

### INSERT (Write)

```sql
INSERT INTO table (columns) VALUES (values)
```

Example:
```sql
INSERT INTO commits (message, files) VALUES ('fix bug', ['src/main.rs']);
```

### Git Operations

```sql
REBASE branch ON target;
STASH PUSH 'message';
STASH POP;
CHERRY_PICK commit1, commit2;
MERGE branch;
CHECKOUT branch;
PUSH origin main;
PUSH FORCE origin feature;
PULL origin main;
PULL REBASE;
FETCH origin;
FETCH PRUNE;
```

## Architecture

```
┌─────────────────────────────────────────┐
│            GQL Query                     │
│  "SELECT * FROM commits WHERE ..."       │
├─────────────────────────────────────────┤
│  Lexer → Parser → Optimizer → Executor   │
├──────────────────┬──────────────────────┤
│   git2 Backend   │    CLI Backend        │
│   (native ops)   │    (complex ops)      │
└──────────────────┴──────────────────────┘
```

### SEA Pattern (5 Layers)

| Layer | Crate | Purpose |
|-------|-------|---------|
| L1 | gql-common | Tokens, AST, Types, Errors |
| L2 | gql-spi | GitBackend, GitCliBackend traits |
| L3 | gql-api | QueryEngine trait |
| L4 | gql-core | Lexer, Parser, Optimizer, Executor |
| L5 | swe-gql | Public facade |

## Available Tables

| Table | Description | Columns |
|-------|-------------|---------|
| commits | Commit history | id, message, author, date, parents |
| branches | Local/remote branches | name, remote, ahead, behind, is_head |
| tags | Repository tags | name, commit, message, tagger, date |
| diff | File changes | file, status, additions, deletions |
| blame | Line attribution | line, content, commit, author, date |
| status | Working tree status | file, status, staged |
| remotes | Remote repositories | name, url, push_url |
| stashes | Stash entries | index, message, branch, commit |
| files | File tree | path, name, is_dir, size |

## Backend Selection

| Operation | git2 | CLI |
|-----------|------|-----|
| SELECT FROM commits/branches/tags | Yes | - |
| SELECT FROM status | Yes | - |
| INSERT INTO commits | Yes | - |
| CHECKOUT | Yes | - |
| REBASE | - | Yes |
| STASH | - | Yes |
| CHERRY_PICK | - | Yes |
| MERGE | - | Yes |
| PUSH | - | Yes |
| PULL | - | Yes |
| FETCH | - | Yes |

## Cost-Based Optimization

The optimizer reorders WHERE conditions by cost:

```
Low cost (fast):  id, branch, tag lookups
Medium cost:      author, date filters
High cost:        message content search
Very high cost:   diff, blame operations
```

Example optimization:
```sql
-- Before optimization
SELECT * FROM commits WHERE message LIKE '%bug%' AND id = 'abc123'

-- After optimization (id check first)
SELECT * FROM commits WHERE id = 'abc123' AND message LIKE '%bug%'
```

## Error Handling

```rust
use swe_gql::{Gql, GqlError, QueryEngine};

match gql.execute("SELECT * FROM commits").await {
    Ok(result) => println!("Found {} commits", result.len()),
    Err(GqlError::Parse { message, span }) => {
        println!("Parse error at {}: {}", span.start, message);
    }
    Err(GqlError::GitOperation(msg)) => {
        println!("Git error: {}", msg);
    }
    Err(e) => println!("Error: {}", e),
}
```

## Documentation

### Design (3-design/)

- [Architecture](3-design/architecture.md) - System design, layer responsibilities, data flow
- [Workflow](3-design/workflow.md) - Query processing pipeline, execution flow
- [Sequence](3-design/sequence.md) - Sequence diagrams for key operations
- [Toolchain](3-design/toolchain.md) - Build tools, dependencies, CI/CD

### Development (4-development/)

- [Developer Guide](4-development/developer-guide.md) - All 12 operations, code organization, adding features
- [Setup Guide](4-development/setup-guide.md) - Environment setup, building, testing

### Deployment (6-deployment/)

- [Deployment](6-deployment/deployment.md) - Release process, versioning
