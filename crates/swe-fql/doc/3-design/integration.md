# FQL System Integration

```mermaid
graph TB
    subgraph SWEStudio["SWE Studio"]
        subgraph GUI["GUI Layer"]
            SearchPanel[Search Panel]
            FilePicker[File Picker]
            CommandPalette[Command Palette]
        end

        subgraph FQL["FQL Engine"]
            Parser[FQL Parser]
            Executor[Query Executor]
        end

        subgraph Core["Core Services"]
            FileService[File Service]
            ProjectService[Project Service]
            IndexService[Index Service]
        end
    end

    subgraph External["External Tools"]
        RipGrep[ripgrep]
        TreeSitter[Tree-sitter]
        LSP[Language Servers]
    end

    subgraph Storage["Storage"]
        FS[(File System)]
        Cache[(Metadata Cache)]
        Index[(Search Index)]
    end

    SearchPanel --> Parser
    FilePicker --> Parser
    CommandPalette --> Parser

    Parser --> Executor
    Executor --> FileService
    Executor --> IndexService

    FileService --> RipGrep
    FileService --> FS
    IndexService --> TreeSitter
    IndexService --> LSP
    IndexService --> Index

    ProjectService --> Cache
    RipGrep --> FS
    TreeSitter --> FS
```

## Integration Points

| Component | FQL Integration | Purpose |
|-----------|-----------------|---------|
| Search Panel | Primary consumer | Main FQL query interface |
| File Picker | Query filtering | Filter files with FQL syntax |
| Command Palette | Quick search | FQL shortcuts and commands |
| File Service | Backend adapter | Delegates to ripgrep/FS |
| Index Service | Code intelligence | Symbols, refs, definitions |
| Project Service | Context provider | Workspace scope, gitignore |

## Data Flow

1. **Input** - GUI components send FQL query strings
2. **Parse** - FQL Engine tokenizes and builds AST
3. **Execute** - Executor coordinates backend searches
4. **Aggregate** - Results collected from multiple backends
5. **Stream** - Results returned incrementally to GUI

## API Boundaries

```
GUI Layer ──[FQL String]──> FQL Engine ──[Search Request]──> Core Services
                                │
                                └──[Results Stream]──> GUI Layer
```
