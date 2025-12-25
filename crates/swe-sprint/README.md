# swe-sprint

> "Sprint boards that speak both human and AI"

Sprint board management for AI Agent and Engineer workflow collaboration, following the **SEA (Service-Extension-API)** architecture pattern.

## TLDR

Git-native sprint board management with markdown storage. AI agents and engineers collaborate on the same sprint boards through bidirectional sync. Parses markdown sprint boards, tracks tasks across status columns, syncs with backlog, and provides programmatic access for AI-driven workflow automation.

## Quick Start

```rust
use sprint::{SprintBoard, Task, TaskStatus, Priority, Effort};

fn main() {
    // Create a task
    let task = Task {
        id: "SPR-001".to_string(),
        title: "Implement markdown parser".to_string(),
        description: Some("Parse sprint boards from markdown files".to_string()),
        status: TaskStatus::InProgress,
        priority: Priority::P0,
        assignee: Some("alice".to_string()),
        effort: Some(Effort::Large),
        labels: vec!["parser".to_string()],
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        due_date: None,
        metadata: None,
    };

    println!("Task: {} - {}", task.id, task.title);
}
```

## Module Structure

```
swe-sprint/
├── sprint-common/   # L1: Types (Task, Epic, SprintBoard, BacklogItem)
├── sprint-spi/      # L2: Provider traits (SprintStorage, SyncProvider, MarkdownParser)
├── sprint-core/     # L4: Implementation (markdown parser, sync engine) - Coming Soon
└── sprint/          # L5: Facade (public API)
```

### Layer Responsibilities

| Layer | Purpose | Status |
|-------|---------|--------|
| `sprint-common` | Core types: Task, Epic, SprintBoard, BacklogItem, errors | Implemented |
| `sprint-spi` | Provider traits: SprintStorage, BacklogStorage, SyncProvider, MarkdownParser | Implemented |
| `sprint-core` | Markdown parser, sync engine, storage implementations | Planned |
| `sprint` | Facade: re-exports all public APIs | Implemented |

## Architecture Overview

This crate follows the SEA (Service-Extension-API) pattern with 4 distinct layers:

### Layer 1: sprint-common (Types & Errors)
- **Purpose**: Core data structures and error types
- **Dependencies**: `serde`, `chrono`, `thiserror`
- **Exports**:
  - Types: `Task`, `Epic`, `SprintBoard`, `BacklogItem`
  - Enums: `TaskStatus`, `Priority`, `Effort`
  - Errors: `SprintError` with comprehensive error handling

### Layer 2: sprint-spi (Service Provider Interface)
- **Purpose**: Provider traits for pluggable implementations
- **Dependencies**: `sprint-common`, `async-trait`
- **Exports**:
  - `SprintStorage` - CRUD operations for sprint boards
  - `BacklogStorage` - CRUD operations for backlog items
  - `SyncProvider` - Bidirectional sync between backlog and sprint
  - `MarkdownParser` - Parse and serialize markdown sprint boards

### Layer 3: sprint-core (Implementation) - Coming Soon
- **Purpose**: Concrete implementations
- **Dependencies**: `sprint-common`, `sprint-spi`, `tokio`, `async-trait`
- **Exports**:
  - `MarkdownSprintParser` - Parse markdown to SprintBoard
  - `SprintSyncEngine` - Detect and resolve drift between backlog and sprint
  - `FileSystemSprintStorage` - File-based storage implementation

### Layer 4: sprint (Facade)
- **Purpose**: Public API facade
- **Dependencies**: All layers
- **Exports**: All public types, traits, and implementations

## Usage

### Task Management

```rust
use sprint::{Task, TaskStatus, Priority, Effort};

// Define task statuses
let statuses = vec![
    TaskStatus::Backlog,
    TaskStatus::Todo,
    TaskStatus::InProgress,
    TaskStatus::InReview,
    TaskStatus::Done,
];

// Define priorities
let priority = Priority::P0;  // Critical
let priority = Priority::P1;  // High
let priority = Priority::P2;  // Medium
let priority = Priority::P3;  // Low

// Define effort sizes
let effort = Effort::Small;   // S
let effort = Effort::Medium;  // M
let effort = Effort::Large;   // L
let effort = Effort::XLarge;  // XL
```

### Sprint Board Structure

```rust
use sprint::{SprintBoard, Epic, Task};

// Sprint board contains epics, which contain tasks
// SprintBoard -> Vec<Epic> -> Vec<Task>
```

## Markdown Schema

Sprint boards are stored as markdown files with the following structure:

```markdown
---
sprint: "Sprint 5"
start_date: "2024-12-16"
end_date: "2024-12-30"
goal: "Implement sprint management module"
---

# Sprint 5 Board

## Epic: Core Types [6/6]

### Backlog

### Todo

- [ ] **[SPR-001]** Implement markdown parser (L) @alice
  - Parse sprint boards from markdown files
  - Priority: P0

### In Progress

- [ ] **[SPR-002]** Create sync engine (XL) @bob
  - Detect drift between backlog and sprint
  - Priority: P0
  - **Blocker**: Waiting on parser completion

### In Review

### Done

- [x] **[SPR-003]** Design sprint types (M) @alice
  - Completed: 2024-12-18
```

## Architecture Benefits

1. **Git-Native Workflow**: Sprint data stored in markdown, versioned with code
2. **AI-Friendly**: Clear markdown structure and programmatic APIs for AI agents
3. **Separation of Concerns**: Each layer has a well-defined responsibility
4. **Testability**: Easy to mock providers and services for testing
5. **Extensibility**: New storage backends can be added without changing the API
6. **Type Safety**: Strong typing with Rust's type system ensures correctness
7. **Bidirectional Sync**: Changes propagate between backlog and sprint boards

## Integration Points

### DocScanner Integration
- Leverage existing markdown parsing infrastructure
- Auto-discover sprint board files in workspace
- Index sprint boards for search

### Git Integration
- Track sprint changes in git history
- Link tasks to git branches and commits
- Auto-update task status from commit messages

### AI Agent Integration
- Expose sprint context to AI agents
- Allow agents to update sprint status programmatically
- Sprint-aware prompts and tools for Claude Code

### Workflow Integration
- Show active sprint item in workflow sidebar
- Surface blockers in workflow alerts
- Workflow phases can update sprint status

## Build

```bash
# Build the entire module
cargo build -p sprint

# Build individual layers
cargo build -p sprint-common
cargo build -p sprint-spi
cargo build -p sprint-core  # Coming soon

# Run tests
cargo test -p sprint
```

## Development Status

| Component | Status | Notes |
|-----------|--------|-------|
| Types & Errors | Implemented | Task, Epic, SprintBoard, BacklogItem |
| Provider Traits | Implemented | SprintStorage, SyncProvider, MarkdownParser |
| Markdown Parser | Planned | Parse/serialize sprint boards |
| Sync Engine | Planned | Detect and resolve backlog/sprint drift |
| Storage Implementation | Planned | File-based storage |
| Facade | Implemented | Re-exports all public APIs |

## Documentation

- [Overview](./doc/overview.md) - What, How, Why - Full technical documentation
- [Architecture ADR](../../doc/3-design/adr/003-swe-sprint-module-design.md) - Architectural Decision Record
- [Feature Backlog](../../doc/1-planning/sprint-backlog/swe-sprint-module-backlog.md) - Complete feature roadmap

## Roadmap

### Phase 1: Foundation (Current)
- [x] Create sprint-common types
- [x] Define sprint-spi traits
- [x] Create facade crate
- [x] Write documentation

### Phase 2: Core Implementation
- [ ] Implement markdown parser
- [ ] Implement markdown serializer
- [ ] Create file-based storage
- [ ] Write unit tests

### Phase 3: Sync Engine
- [ ] Implement drift detection
- [ ] Add conflict resolution strategies
- [ ] Create sync reports
- [ ] Integration tests

### Phase 4: Backend Integration
- [ ] Add Tauri commands
- [ ] Integrate with DocScanner
- [ ] Add file watching
- [ ] E2E tests

### Phase 5: UI Components
- [ ] Create SprintBoardViewer
- [ ] Add KanbanBoard with drag-drop
- [ ] Build TaskEditor modal
- [ ] Sprint metrics dashboard

### Phase 6: AI Integration
- [ ] Expose sprint context to AI agents
- [ ] Enable AI-driven status updates
- [ ] Add git commit integration
- [ ] Status verification workflow

## Future Enhancements

- [ ] Complete sprint-core implementation (parser, sync engine, storage)
- [ ] Add Tauri commands for frontend integration
- [ ] Build React UI components for sprint visualization
- [ ] Integrate with AI agents for autonomous sprint management
- [ ] Add support for sub-tasks and hierarchical epics
- [ ] Implement time tracking beyond story points
- [ ] Add sprint metrics and burndown charts
- [ ] Support multiple active sprints simultaneously

## License

Part of the SWE Studio project - MIT License
