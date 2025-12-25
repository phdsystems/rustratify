# swe-fql

> **TLDR:** File Query Language (FQL) - a DSL for searching files and code in software projects.

## Table of Contents
- [Quick Start](#quick-start)
- [Structure](#structure)
- [Documentation](#documentation)

## Quick Start

```rust
use fql::Fql;

let fql = Fql::new("/path/to/project");
let results = fql.query("path:src/*.ts AND content:useState").await?;
```

## Structure

```
swe-fql/
├── fql-common/   # L1: Types
├── fql-spi/      # L2: Provider traits
├── fql-api/      # L3: Consumer traits
├── fql-core/     # L4: Implementation
└── fql/          # L5: Facade
```

## Documentation

- [Overview](./doc/overview.md) - What, How, Why
- [Architecture](./doc/3-design/architecture.md) - Internal design
- [Integration](./doc/3-design/integration.md) - System integration
