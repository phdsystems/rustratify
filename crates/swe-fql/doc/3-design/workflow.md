# FQL Query Processing Workflow

```mermaid
flowchart TD
    Start([User Enters Query]) --> Validate{Valid Syntax?}

    Validate -->|No| ShowError[Display Syntax Error]
    ShowError --> Start

    Validate -->|Yes| Tokenize[Tokenize Query]
    Tokenize --> Parse[Parse to AST]
    Parse --> Optimize[Optimize Query Plan]

    Optimize --> Analyze{Analyze Conditions}

    Analyze --> PathFilter{Has Path Filter?}
    PathFilter -->|Yes| ApplyPath[Apply Path/Glob Filter First]
    PathFilter -->|No| AllFiles[Start with All Files]

    ApplyPath --> MetaFilter{Has Metadata Filter?}
    AllFiles --> MetaFilter

    MetaFilter -->|Yes| ApplyMeta[Filter by Size/Modified]
    MetaFilter -->|No| ContentSearch

    ApplyMeta --> ContentSearch{Has Content Search?}

    ContentSearch -->|Yes| SearchContent[Search File Contents]
    ContentSearch -->|No| CodeFilter

    SearchContent --> CodeFilter{Has Code Operators?}

    CodeFilter -->|Yes| SearchSymbols[Search Symbols/Refs]
    CodeFilter -->|No| Collect

    SearchSymbols --> Collect[Collect Results]

    Collect --> Stream[Stream Results to UI]
    Stream --> Display([Display Results])
```

## Processing Phases

| Phase | Operation | Purpose |
|-------|-----------|---------|
| 1 | Validation | Check query syntax before processing |
| 2 | Tokenization | Break query into tokens |
| 3 | Parsing | Build Abstract Syntax Tree |
| 4 | Optimization | Reorder for efficiency (path before content) |
| 5 | Path Filtering | Narrow file set using globs |
| 6 | Metadata Filtering | Filter by size, modified date |
| 7 | Content Search | Search file contents with ripgrep |
| 8 | Code Analysis | Search symbols, references, definitions |
| 9 | Streaming | Return results as they're found |

## Optimization Rules

1. **Path filters first** - Reduce file set before expensive operations
2. **Metadata before content** - Quick checks before file reads
3. **Parallel execution** - Independent conditions run concurrently
4. **Early termination** - Stop when limit reached
5. **Result streaming** - Don't wait for all results
