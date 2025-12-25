# swe-ql Architecture

> **TLDR:** Layered architecture with shared core (lexer/parser/executor) and multiple facades (gql, fql). No ql-common - types distributed to appropriate layers.

## Layer Overview

| Layer | Crate | Purpose |
|-------|-------|---------|
| L3 | ql-api | QueryEngine trait, QueryResult, Row trait, Error types |
| L2 | ql-spi | Backend traits (GitBackend, FileBackend) |
| L4 | ql-core | Lexer, Parser, Optimizer, Executor, Tokens, AST |
| L5 | gql | Git facade + domain types (CommitRow, BranchRow, etc.) |
| L5 | fql | File facade + domain types (FileRow, SymbolRow, etc.) |

## Dependency Graph

```
                    ┌─────┐  ┌─────┐
         L5 Facade  │ gql │  │ fql │
                    └──┬──┘  └──┬──┘
                       │       │
                       ▼       ▼
         L4 Core    ┌─────────────────────┐
                    │      ql-core        │
                    │  Lexer, Parser,     │
                    │  Optimizer, Exec    │
                    └─────────┬───────────┘
                              │
              ┌───────────────┼───────────────┐
              ▼               ▼               ▼
         L3 API         ┌─────────┐     L2 SPI
                        │ ql-api  │     ┌─────────┐
                        │ Engine  │     │ ql-spi  │
                        │ Result  │     │ Backend │
                        │ Error   │     │ Traits  │
                        └─────────┘     └─────────┘
```

## Type Distribution (No ql-common)

| Type | Location | Reason |
|------|----------|--------|
| `Token`, `TokenKind`, `Span` | ql-core | Only lexer/parser use them |
| `Statement`, `Expression`, AST | ql-core | Parser produces them |
| `QueryEngine` trait | ql-api | Consumer contract |
| `QueryResult`, `QueryStats` | ql-api | Shared result types |
| `Row` trait | ql-api | Generic row contract |
| `QlError`, `Result` | ql-api | Shared error handling |
| `GitBackend` trait | ql-spi | Provider contract |
| `FileBackend` trait | ql-spi | Provider contract |
| `CommitRow`, `BranchRow`, etc. | gql | Git-specific |
| `FileRow`, `SymbolRow`, etc. | fql | File-specific |

## Query Flow

```
┌──────────────┐
│ Query String │  "SELECT * FROM commits WHERE author = 'elvis'"
└──────┬───────┘
       ▼
┌──────────────┐
│    Lexer     │  → Tokens: [SELECT, STAR, FROM, COMMITS, WHERE, ...]
└──────┬───────┘
       ▼
┌──────────────┐
│    Parser    │  → AST: Statement::Select { table: Commits, where: ... }
└──────┬───────┘
       ▼
┌──────────────┐
│  Optimizer   │  → Reorder conditions by cost
└──────┬───────┘
       ▼
┌──────────────┐
│   Executor   │  → Dispatch to appropriate backend
└──────┬───────┘
       ▼
┌──────────────┐
│   Backend    │  → git2 or CLI (gql) / ripgrep or tree-sitter (fql)
└──────┬───────┘
       ▼
┌──────────────┐
│ QueryResult  │  → Rows of data
└──────────────┘
```

## Backend Selection

### gql Backends

| Operation | git2 | CLI |
|-----------|------|-----|
| SELECT (commits, branches, tags) | ✓ | |
| SELECT (status) | ✓ | |
| INSERT (commits) | ✓ | |
| CHECKOUT | ✓ | |
| REBASE, MERGE, CHERRY_PICK | | ✓ |
| PUSH, PULL, FETCH | | ✓ |
| STASH | | ✓ |

### fql Backends

| Operation | ripgrep | tree-sitter | walkdir |
|-----------|---------|-------------|---------|
| SELECT FROM files | | | ✓ |
| WHERE content LIKE | ✓ | | |
| SELECT FROM symbols | | ✓ | |
| SELECT FROM references | | ✓ | |

## Extensibility

### Adding a New Facade

1. Create new crate (e.g., `kql/` for Kubernetes)
2. Define domain row types (`PodRow`, `ServiceRow`)
3. Implement `QueryEngine` trait
4. Register tables in executor
5. Implement backend traits

### Adding a New Table

1. Add table to facade's table enum
2. Add row type implementing `Row` trait
3. Add parser support if new syntax needed
4. Implement backend query method

### Adding a New Backend

1. Implement `GitBackend` or `FileBackend` trait in ql-spi
2. Add backend to facade's backend registry
3. Implement query methods
