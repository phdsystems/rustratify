# swe-gql

SQL-like query language for Git operations.

```sql
SELECT * FROM commits WHERE author = 'elvis' LIMIT 10;
PUSH origin main;
PULL REBASE;
```

## Quick Start

```rust
use swe_gql::{Gql, QueryEngine};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gql = Gql::open(".")?;
    let result = gql.execute("SELECT * FROM commits LIMIT 5").await?;
    println!("{:?}", result);
    Ok(())
}
```

## Documentation

See [doc/overview.md](doc/overview.md) for full documentation.
