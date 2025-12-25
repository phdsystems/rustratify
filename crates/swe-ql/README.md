# swe-ql

SQL-like query language for software engineering.

```sql
SELECT * FROM commits WHERE author = 'elvis' LIMIT 10;
SELECT * FROM files WHERE path LIKE 'src/**/*.ts';
PUSH origin main;
```

## Quick Start

```rust
use gql::{Gql, QueryEngine};
use fql::{Fql, QueryEngine};

// Git queries
let gql = Gql::open(".")?;
let commits = gql.execute("SELECT * FROM commits LIMIT 5").await?;

// File queries
let fql = Fql::open(".")?;
let files = fql.execute("SELECT * FROM files WHERE ext = 'rs'").await?;
```

## Documentation

See [doc/overview.md](doc/overview.md) for full documentation.
