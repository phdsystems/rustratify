# FQL Query Execution Sequence

```mermaid
sequenceDiagram
    participant U as User
    participant UI as Search UI
    participant L as Lexer
    participant P as Parser
    participant O as Optimizer
    participant E as Executor
    participant RG as ripgrep
    participant FS as File System
    participant C as Cache

    U->>UI: Enter query "path:src/*.ts AND content:useState"
    UI->>L: tokenize(query)
    L-->>UI: tokens[]

    UI->>P: parse(tokens)
    P-->>UI: AST

    UI->>O: optimize(AST)
    O->>O: Reorder: path filter before content
    O-->>UI: optimizedAST

    UI->>E: execute(optimizedAST)

    rect rgb(240, 248, 255)
        Note over E,FS: Phase 1: Path Filtering
        E->>FS: glob("src/*.ts")
        FS-->>E: matchingFiles[]
    end

    rect rgb(255, 248, 240)
        Note over E,C: Phase 2: Metadata Check
        E->>C: getMetadata(matchingFiles)
        C-->>E: fileMetadata[]
    end

    rect rgb(240, 255, 240)
        Note over E,RG: Phase 3: Content Search
        E->>RG: search("useState", filteredFiles)
        RG-->>E: contentMatches[]
    end

    E-->>UI: results (streaming)

    loop For each result
        UI->>U: Display result
    end
```

## Message Flow

| Step | From | To | Message | Description |
|------|------|----|---------|-------------|
| 1 | User | UI | Query string | User enters FQL query |
| 2 | UI | Lexer | tokenize() | Break into tokens |
| 3 | UI | Parser | parse() | Build AST |
| 4 | UI | Optimizer | optimize() | Reorder for efficiency |
| 5 | UI | Executor | execute() | Start query execution |
| 6 | Executor | File System | glob() | Match file paths |
| 7 | Executor | Cache | getMetadata() | Check file metadata |
| 8 | Executor | ripgrep | search() | Search file contents |
| 9 | Executor | UI | results | Stream results back |
| 10 | UI | User | Display | Show each result |

## Execution Phases

- **Phase 1 (Blue)**: Path filtering - fastest, reduces file set
- **Phase 2 (Orange)**: Metadata check - uses cached data
- **Phase 3 (Green)**: Content search - most expensive, runs last
