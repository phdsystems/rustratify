# GQL Architecture

> **TLDR:** 5-layer SEA architecture with Lexer→Parser→Optimizer→Executor pipeline. git2 for native ops, CLI fallback for complex ops.

## Table of Contents

- [Overview](#overview)
- [Layer Structure](#layer-structure)
- [Data Flow](#data-flow)
- [Component Details](#component-details)
- [Backend Selection](#backend-selection)

## Overview

```
┌─────────────────────────────────────────────────────────────┐
│                         swe-gql                              │
│                      (L5: Facade)                            │
├─────────────────────────────────────────────────────────────┤
│                         gql-core                             │
│                    (L4: Implementation)                      │
│  ┌─────────┐  ┌────────┐  ┌───────────┐  ┌──────────┐       │
│  │  Lexer  │→ │ Parser │→ │ Optimizer │→ │ Executor │       │
│  └─────────┘  └────────┘  └───────────┘  └──────────┘       │
│                                               │              │
│                              ┌────────────────┴─────────┐   │
│                              ▼                          ▼   │
│                        ┌──────────┐              ┌─────────┐│
│                        │   git2   │              │   CLI   ││
│                        │ Backend  │              │ Backend ││
│                        └──────────┘              └─────────┘│
├─────────────────────────────────────────────────────────────┤
│                         gql-api                              │
│                    (L3: Consumer API)                        │
│               QueryEngine, ResultStream                      │
├─────────────────────────────────────────────────────────────┤
│                         gql-spi                              │
│                  (L2: Provider Interface)                    │
│            GitBackend, GitCliBackend traits                  │
├─────────────────────────────────────────────────────────────┤
│                        gql-common                            │
│                     (L1: Foundation)                         │
│           Tokens, AST, Types, Errors, Results                │
└─────────────────────────────────────────────────────────────┘
```

## Layer Structure

### L1: gql-common (Foundation)

Shared types used by all layers:

```rust
// Token types
pub enum TokenKind {
    Select, From, Where, // SQL keywords
    Commits, Branches,   // Table names
    And, Or, Not,        // Operators
    Identifier(String),  // Identifiers
    String(String),      // Literals
}

// AST nodes
pub enum Statement {
    Select(SelectStatement),
    Insert(InsertStatement),
    Rebase(RebaseStatement),
    // ...
}

// Data types
pub struct CommitRow { id, message, author, date, ... }
pub struct BranchRow { name, remote, ahead, behind, ... }

// Errors
pub enum GqlError {
    Parse { message, span },
    GitOperation(String),
    // ...
}
```

### L2: gql-spi (Provider Interface)

Traits for backend implementations:

```rust
#[async_trait(?Send)]
pub trait GitBackend {
    async fn query_commits(&self, filter: &CommitFilter) -> Result<Vec<CommitRow>>;
    async fn query_branches(&self, filter: &BranchFilter) -> Result<Vec<BranchRow>>;
    async fn create_commit(&self, message: &str, files: &[String]) -> Result<CommitRow>;
    // ...
}

#[async_trait]
pub trait GitCliBackend {
    async fn rebase(&self, branch: &str, onto: &str) -> Result<()>;
    async fn stash_push(&self, message: Option<&str>) -> Result<String>;
    // ...
}
```

### L3: gql-api (Consumer API)

Public traits for consumers:

```rust
#[async_trait]
pub trait QueryEngine {
    async fn execute(&self, query: &str) -> Result<QueryResult>;
    fn validate(&self, query: &str) -> Result<Statement>;
    fn explain(&self, query: &str) -> Result<ExecutionPlan>;
}
```

### L4: gql-core (Implementation)

Core components:

| Component | Purpose | Key Methods |
|-----------|---------|-------------|
| Lexer | Tokenization | `tokenize() -> Vec<Token>` |
| Parser | AST construction | `parse() -> Statement` |
| Optimizer | Query optimization | `optimize(&mut Statement)` |
| Executor | Query execution | `execute(Statement) -> QueryResult` |
| Git2Backend | Native git ops | Implements `GitBackend` |
| CliBackend | CLI fallback | Implements `GitCliBackend` |

### L5: swe-gql (Facade)

Public API and re-exports:

```rust
pub use gql_common::{Statement, CommitRow, GqlError, ...};
pub use gql_api::{QueryEngine, QueryOptions, ...};
pub use gql_core::{GqlEngine as Gql, ...};

pub fn open(path: &Path) -> Result<Gql> { ... }
```

## Data Flow

```
1. Query String
   "SELECT * FROM commits WHERE author = 'elvis'"
                    │
                    ▼
2. Lexer (tokenize)
   [SELECT, STAR, FROM, COMMITS, WHERE, IDENTIFIER("author"),
    EQUALS, STRING("elvis"), EOF]
                    │
                    ▼
3. Parser (parse)
   Statement::Select {
       columns: [Star],
       from: Table::Commits,
       where_clause: Some(Comparison {
           left: Column("author"),
           op: Equals,
           right: Literal("elvis")
       })
   }
                    │
                    ▼
4. Optimizer (optimize)
   - Reorder AND conditions by cost
   - Push filters down
                    │
                    ▼
5. Executor (execute)
   - Select backend (git2 or CLI)
   - Execute query
   - Build QueryResult
                    │
                    ▼
6. QueryResult
   { rows: [CommitRow, ...], total_count: 10, ... }
```

## Component Details

### Lexer

Tokenizes SQL-like queries with Git extensions:

```rust
pub struct Lexer {
    input: Vec<char>,
    position: usize,
}

impl Lexer {
    pub fn tokenize(&mut self) -> Result<Vec<Token>> { ... }
}
```

Features:
- SQL keywords (SELECT, FROM, WHERE, etc.)
- Git keywords (REBASE, STASH, CHERRY_PICK)
- Table names (commits, branches, tags)
- String/number literals
- Comparison operators

### Parser

Recursive descent parser:

```rust
pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn parse(&mut self) -> Result<Statement> {
        match self.current_kind() {
            TokenKind::Select => self.parse_select(),
            TokenKind::Rebase => self.parse_rebase(),
            // ...
        }
    }
}
```

Operator precedence:
1. Parentheses (highest)
2. NOT
3. AND
4. OR (lowest)

### Optimizer

Cost-based query optimization:

```rust
pub struct Optimizer;

impl Optimizer {
    pub fn optimize(&self, stmt: &mut Statement) { ... }
    pub fn explain(&self, stmt: &Statement) -> ExecutionPlan { ... }
}
```

Cost estimates:
| Operation | Cost |
|-----------|------|
| id lookup | 1 |
| branch/tag lookup | 2 |
| author/date filter | 3 |
| message search | 5 |
| diff/blame | 8-20 |

### Executor

Coordinates backend execution:

```rust
pub struct GqlEngine {
    repo_path: Option<PathBuf>,
}

impl QueryEngine for GqlEngine {
    async fn execute(&self, query: &str) -> Result<QueryResult> {
        let stmt = self.parse_query(query)?;
        self.optimizer.optimize(&mut stmt);
        self.execute_statement(&stmt).await
    }
}
```

## Backend Selection

| Operation | Backend | Reason |
|-----------|---------|--------|
| query_commits | git2 | Native revwalk API |
| query_branches | git2 | Native branch API |
| query_tags | git2 | Native tag API |
| query_status | git2 | Native status API |
| create_commit | git2 | Native commit API |
| rebase | CLI | Not in git2 |
| stash | CLI | Not in git2 |
| cherry_pick | CLI | Not in git2 |
| bisect | CLI | Not in git2 |

## Thread Safety

- `GitBackend` uses `#[async_trait(?Send)]` because git2::Repository is not Sync
- For concurrent access, wrap in `Mutex<Git2Backend>`
- CLI backend is fully Send + Sync

## Dependencies

```
swe-gql
└── gql-core
    ├── gql-api
    │   └── gql-common
    ├── gql-spi
    │   └── gql-common
    └── gql-common

External:
├── git2 = "0.19"
├── tokio
├── async-trait
├── chrono
├── serde
└── thiserror
```
