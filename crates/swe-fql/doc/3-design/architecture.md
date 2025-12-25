# FQL Internal Architecture

This document describes the internal architecture of the FQL crate, implementing the layered SEA pattern.

## Crate Structure

```
swe-fql/
├── fql-common/         # L1: Shared types and utilities
├── fql-spi/           # L2: Service Provider Interface
├── fql-api/           # L3: Consumer API traits
├── fql-core/          # L4: Core implementation
└── fql/               # L5: Public facade
```

## Layer Responsibilities

### L1: fql-common

**Purpose:** Shared types used across all layers

**Contents:**
- Token types (Keyword, Operator, Identifier, String, etc.)
- AST node definitions (BinaryOp, UnaryOp, FieldExpr, etc.)
- Result types (SearchResult, Match, Location)
- Error types (ParseError, ExecutionError)

**Dependencies:** None (foundation layer)

### L2: fql-spi

**Purpose:** Service Provider Interface for backend implementations

**Contents:**
- `ContentSearchProvider` - Content search backends (ripgrep)
- `PathProvider` - File system path/glob matching
- `MetadataProvider` - File metadata queries
- `SymbolProvider` - Code symbol/reference search

**Dependencies:** fql-common

### L3: fql-api

**Purpose:** Consumer-facing API traits

**Contents:**
- `QueryEngine` - High-level query execution
- `Parser` - Query string parsing
- `Optimizer` - Query optimization
- `ResultStream` - Streaming result iterator

**Dependencies:** fql-common, fql-spi

### L4: fql-core

**Purpose:** Concrete implementations

**Contents:**
- Lexer implementation
- Parser implementation
- Query optimizer
- Executor (coordinates SPI providers)
- Default providers (ripgrep, std::fs, etc.)

**Dependencies:** fql-common, fql-spi, fql-api

### L5: fql

**Purpose:** Public facade and convenience API

**Contents:**
- Re-exports of public types
- Builder patterns
- High-level convenience functions
- Documentation and examples

**Dependencies:** fql-core

## Data Flow

```
┌─────────────────────────────────────────────────────────────┐
│ L5: fql (Public Facade)                                     │
│  - Builder patterns                                          │
│  - Convenience functions                                     │
└─────────────────────────────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────────┐
│ L4: fql-core (Implementation)                               │
│  - Lexer, Parser, Optimizer, Executor                       │
└─────────────────────────────────────────────────────────────┘
                            │
                ┌───────────┴───────────┐
                ▼                       ▼
┌─────────────────────────┐   ┌─────────────────────────────┐
│ L3: fql-api             │   │ L2: fql-spi                 │
│  - QueryEngine trait    │   │  - Provider traits          │
│  - Consumer interfaces  │   │  - Backend abstractions     │
└─────────────────────────┘   └─────────────────────────────┘
                │                       │
                └───────────┬───────────┘
                            ▼
                ┌─────────────────────────┐
                │ L1: fql-common          │
                │  - Shared types         │
                │  - AST, Tokens, Results │
                └─────────────────────────┘
```

## Component Diagram

```mermaid
graph TB
    subgraph L5["L5: fql (Public Facade)"]
        Builder[Query Builder]
        Facade[Convenience API]
    end

    subgraph L4["L4: fql-core (Implementation)"]
        Lexer[Lexer]
        Parser[Parser]
        Optimizer[Query Optimizer]
        Executor[Query Executor]
    end

    subgraph L3["L3: fql-api (Consumer Traits)"]
        QueryEngine[QueryEngine Trait]
        ResultStream[ResultStream Trait]
    end

    subgraph L2["L2: fql-spi (Provider Traits)"]
        ContentProvider[ContentSearchProvider]
        PathProvider[PathProvider]
        MetaProvider[MetadataProvider]
        SymbolProvider[SymbolProvider]
    end

    subgraph L1["L1: fql-common (Shared Types)"]
        AST[AST Nodes]
        Tokens[Token Types]
        Results[Result Types]
        Errors[Error Types]
    end

    Builder --> Parser
    Facade --> Executor

    Parser --> Lexer
    Parser --> AST
    Optimizer --> AST
    Executor --> Optimizer
    Executor --> ContentProvider
    Executor --> PathProvider
    Executor --> MetaProvider
    Executor --> SymbolProvider

    QueryEngine -.implements.-> Executor
    ContentProvider -.uses.-> Results
    PathProvider -.uses.-> Results
```

## Design Principles

1. **Separation of Concerns**
   - Each layer has a clear, distinct responsibility
   - Dependencies flow downward only

2. **Testability**
   - Mock implementations via SPI traits
   - Test each layer independently

3. **Extensibility**
   - Add new backends by implementing SPI traits
   - Add new query features at the appropriate layer

4. **Performance**
   - Query optimizer reorders operations
   - Streaming results avoid memory overhead
   - Lazy evaluation where possible

## Related Documents

- [Integration](integration.md) - System-wide integration
- [Class Diagram](class.md) - AST node structure
- [Sequence Diagram](sequence.md) - Query execution flow
- [Workflow](workflow.md) - Query processing flowchart
