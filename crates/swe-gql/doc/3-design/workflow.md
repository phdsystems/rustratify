# GQL Query Processing Workflow

> **TLDR:** Query → Tokenize → Parse → Optimize → Execute → Result

## Workflow Diagram

```
                                    GQL Query
                                        │
                                        ▼
                        ┌───────────────────────────────┐
                        │           LEXER               │
                        │   Tokenize query string       │
                        └───────────────┬───────────────┘
                                        │ Vec<Token>
                                        ▼
                        ┌───────────────────────────────┐
                        │           PARSER              │
                        │   Build Abstract Syntax Tree  │
                        └───────────────┬───────────────┘
                                        │ Statement (AST)
                                        ▼
                        ┌───────────────────────────────┐
                        │         OPTIMIZER             │
                        │   Reorder for efficiency      │
                        └───────────────┬───────────────┘
                                        │ Optimized AST
                                        ▼
                        ┌───────────────────────────────┐
                        │          EXECUTOR             │
                        │   Select backend & execute    │
                        └───────────────┬───────────────┘
                                        │
                        ┌───────────────┴───────────────┐
                        ▼                               ▼
              ┌─────────────────┐             ┌─────────────────┐
              │   git2 Backend  │             │   CLI Backend   │
              │   (native ops)  │             │   (fallback)    │
              └────────┬────────┘             └────────┬────────┘
                       │                               │
                       └───────────────┬───────────────┘
                                       │
                                       ▼
                        ┌───────────────────────────────┐
                        │         QueryResult           │
                        │   rows, total_count, stats    │
                        └───────────────────────────────┘
```

## Step-by-Step

### 1. Lexical Analysis (Tokenization)

Input: `"SELECT * FROM commits WHERE author = 'elvis'"`

Output:
```
[
    Token { kind: Select, literal: "SELECT" },
    Token { kind: Star, literal: "*" },
    Token { kind: From, literal: "FROM" },
    Token { kind: Commits, literal: "commits" },
    Token { kind: Where, literal: "WHERE" },
    Token { kind: Identifier("author"), literal: "author" },
    Token { kind: Equals, literal: "=" },
    Token { kind: String("elvis"), literal: "'elvis'" },
    Token { kind: Eof, literal: "" }
]
```

### 2. Parsing (AST Construction)

Input: Token stream

Output:
```rust
Statement::Select(SelectStatement {
    columns: vec![Column::Star],
    from: Table::Commits,
    where_clause: Some(Expression::Comparison(ComparisonExpr {
        left: Box::new(Expression::Column("author")),
        operator: ComparisonOperator::Equals,
        right: Box::new(Expression::Literal(Value::String("elvis"))),
    })),
    order_by: None,
    limit: None,
    offset: None,
})
```

### 3. Optimization

Before:
```sql
SELECT * FROM commits WHERE message LIKE '%bug%' AND id = 'abc123'
```

After (id check moved first - cheaper):
```sql
SELECT * FROM commits WHERE id = 'abc123' AND message LIKE '%bug%'
```

Optimization rules:
- Reorder AND conditions by cost (cheaper first)
- Short-circuit evaluation for OR
- Push filters closer to data source

### 4. Backend Selection

```rust
match statement {
    Statement::Select(_) => {
        // Use git2 backend for all SELECT queries
        git2_backend.execute(statement)
    }
    Statement::Rebase(_) | Statement::Stash(_) | Statement::CherryPick(_) => {
        // CLI required for complex operations
        cli_backend.execute(statement)
    }
    _ => git2_backend.execute(statement)
}
```

### 5. Execution

**git2 Backend (native):**
```rust
async fn query_commits(&self, filter: &CommitFilter) -> Result<Vec<CommitRow>> {
    let repo = self.repo()?;
    let mut revwalk = repo.revwalk()?;
    revwalk.push_head()?;

    for oid in revwalk {
        let commit = repo.find_commit(oid)?;
        // Apply filters
        if let Some(author) = &filter.author {
            if !commit.author().name().contains(author) {
                continue;
            }
        }
        // Build row
        rows.push(CommitRow { ... });
    }
    Ok(rows)
}
```

**CLI Backend (fallback):**
```rust
async fn rebase(&self, branch: &str, onto: &str) -> Result<()> {
    Command::new("git")
        .args(["rebase", onto, branch])
        .current_dir(&self.repo_path)
        .output()?;
    Ok(())
}
```

### 6. Result Assembly

```rust
QueryResult {
    rows: vec![
        Row::Commit(CommitRow { id: "abc123", message: "fix bug", ... }),
        Row::Commit(CommitRow { id: "def456", message: "update", ... }),
    ],
    total_count: 2,
    truncated: false,
    columns: vec!["id", "message", "author", "date"],
    stats: QueryStats {
        parse_time_ms: 1,
        optimize_time_ms: 0,
        execute_time_ms: 15,
        total_time_ms: 16,
        objects_scanned: 100,
        cache_hit: false,
    },
}
```

## Error Handling Flow

```
┌─────────────────────────────────────────────────────────────┐
│                       Query Execution                        │
├─────────────────────────────────────────────────────────────┤
│  Lexer Error?  ──Yes──> GqlError::Parse { message, span }   │
│       │                                                      │
│      No                                                      │
│       ▼                                                      │
│  Parser Error? ──Yes──> GqlError::UnexpectedToken { ... }   │
│       │                                                      │
│      No                                                      │
│       ▼                                                      │
│  Unknown Table? ─Yes──> GqlError::UnknownTable(name)        │
│       │                                                      │
│      No                                                      │
│       ▼                                                      │
│  Git Error?    ──Yes──> GqlError::GitOperation(msg)         │
│       │                                                      │
│      No                                                      │
│       ▼                                                      │
│  CLI Required? ──Yes──> GqlError::RequiresCli(op)           │
│       │                                                      │
│      No                                                      │
│       ▼                                                      │
│  Success ────────────> Ok(QueryResult)                       │
└─────────────────────────────────────────────────────────────┘
```
