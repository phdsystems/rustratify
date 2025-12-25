# FQL Overview

> **TLDR:** FQL (File Query Language) is a DSL for searching files and code, combining Lucene-style syntax with file system awareness.

## Table of Contents
- [What](#what)
- [How](#how)
- [Why](#why)

## What

FQL provides powerful file and code search:

**Features:**
- Content search with regex support
- Path/glob filtering
- Metadata filtering (size, modified date)
- Code intelligence (symbols, definitions, references)
- Boolean operators (AND, OR, NOT)

**Example Queries:**
```fql
path:src/*.ts AND content:"useState"
ext:md AND modified:<7d
def:MyComponent AND path:components/
```

## How

### Architecture

FQL follows the SEA (Service Extension Architecture) pattern:

| Layer | Purpose |
|-------|---------|
| L1: fql-common | Shared types (tokens, AST, results) |
| L2: fql-spi | Provider traits (backends) |
| L3: fql-api | Consumer traits (query engine) |
| L4: fql-core | Implementation |
| L5: fql | Public facade |

### Query Flow

1. **Lexer** tokenizes query string
2. **Parser** builds AST
3. **Optimizer** reorders for efficiency
4. **Executor** coordinates backends

## Why

### Why FQL?

1. **Unified search** - One language for all search needs
2. **Optimized execution** - Query planner optimizes backend calls
3. **Extensible** - Add new operators via SPI
4. **IDE integration** - Autocomplete, syntax highlighting

### Why SEA Architecture?

1. **Testability** - Mock backends via SPI
2. **Flexibility** - Swap implementations
3. **Separation** - Clear boundaries between layers
