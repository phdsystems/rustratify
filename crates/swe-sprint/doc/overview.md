# swe-sprint Overview

> **TLDR:** Git-native sprint board management with markdown storage following SEA pattern. Enables AI agents and engineers to collaborate on sprint boards through bidirectional sync. Parses markdown sprint boards, tracks tasks across status columns (Backlog → Todo → In Progress → In Review → Done), syncs with product backlog, and provides programmatic APIs for AI-driven workflow automation.

## Table of Contents
- [What](#what)
- [How](#how)
- [Why](#why)

## What

swe-sprint is a sprint board management system designed for seamless collaboration between AI agents (like Claude Code) and human engineers. It provides git-native sprint tracking through markdown files, enabling both humans and AI to read, update, and synchronize sprint state.

**Core Features:**

- **Markdown-Based Sprint Boards** - Human-readable, git-friendly sprint storage
- **Bidirectional Sync** - Sync between product backlog and active sprint boards
- **AI-Native APIs** - Clear programmatic access for AI agents to read and update sprint status
- **SEA Architecture** - Clean 4-layer architecture (Common, SPI, Core, Facade)
- **Task Management** - Full lifecycle management (Backlog → Todo → In Progress → In Review → Done)
- **Epic Grouping** - Organize tasks into epics for better sprint structure

**Supported Workflows:**

| Workflow | Description |
|----------|-------------|
| **Sprint Planning** | Create sprint board, populate from backlog, assign tasks |
| **Daily Standup** | View task status, update progress, identify blockers |
| **AI Collaboration** | AI agents autonomously update task status as they work |
| **Sprint Review** | Track completion metrics, identify carry-over items |
| **Backlog Sync** | Detect drift between backlog and sprint, resolve conflicts |

**Data Model:**

```
SprintBoard
├── Metadata (sprint name, dates, goal)
└── Epics (grouped tasks)
    └── Tasks
        ├── ID, Title, Description
        ├── Status (Backlog, Todo, InProgress, InReview, Done)
        ├── Priority (P0-P3)
        ├── Effort (S, M, L, XL)
        ├── Assignee, Labels, Due Date
        └── Metadata (custom fields)
```

## How

### Architecture

swe-sprint follows the 4-layer SEA (Service-Extension-API) architecture pattern:

```
┌─────────────────────────────────────────────┐
│         sprint (L5: Facade)                 │  ← Users import this
│  Re-exports all public APIs                 │
└─────────────────────────────────────────────┘
                    │
┌─────────────────────────────────────────────┐
│      sprint-core (L4: Core)                 │
│  - MarkdownSprintParser                     │  ← Core implementations
│  - SprintSyncEngine                         │     (Coming Soon)
│  - FileSystemSprintStorage                  │
└─────────────────────────────────────────────┘
                    │
        ┌───────────┴───────────┐
        ▼                       ▼
┌──────────────────┐  ┌──────────────────┐
│  sprint-spi (L2) │  │ sprint-common    │
│  - SprintStorage │  │  (L1)            │  ← Trait definitions
│  - SyncProvider  │  │  - Task, Epic    │     & data types
│  - MarkdownParser│  │  - SprintBoard   │
└──────────────────┘  │  - SprintError   │
                      └──────────────────┘
```

### Layer Responsibilities

#### Layer 1: sprint-common (Types & Errors)

**Purpose:** Shared data types and error definitions used across all layers.

**Key Types:**

```rust
// Core task type
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub status: TaskStatus,
    pub priority: Priority,
    pub assignee: Option<String>,
    pub effort: Option<Effort>,
    pub labels: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub due_date: Option<DateTime<Utc>>,
    pub metadata: Option<HashMap<String, String>>,
}

// Task status workflow
pub enum TaskStatus {
    Backlog,
    Todo,
    InProgress,
    InReview,
    Done,
}

// Priority levels
pub enum Priority {
    P0,  // Critical
    P1,  // High
    P2,  // Medium
    P3,  // Low
}

// Effort estimation
pub enum Effort {
    Small,   // S - 1-2 story points
    Medium,  // M - 3-5 story points
    Large,   // L - 8-13 story points
    XLarge,  // XL - 20+ story points
}

// Epic groups related tasks
pub struct Epic {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub tasks: Vec<Task>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// Sprint board container
pub struct SprintBoard {
    pub id: String,
    pub name: String,
    pub goal: String,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub epics: Vec<Epic>,
    pub metadata: HashMap<String, String>,
}

// Backlog item (before sprint assignment)
pub struct BacklogItem {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub priority: Priority,
    pub effort: Option<Effort>,
    pub labels: Vec<String>,
    pub stakeholder: Option<String>,
    pub created_at: DateTime<Utc>,
}

// Error types
pub enum SprintError {
    ParseError(String),
    StorageError(String),
    SyncError(String),
    ValidationError(String),
    NotFound(String),
}
```

#### Layer 2: sprint-spi (Service Provider Interface)

**Purpose:** Provider traits for pluggable implementations.

**Key Traits:**

```rust
// Storage for sprint boards
#[async_trait]
pub trait SprintStorage: Send + Sync {
    async fn create(&self, board: SprintBoard) -> Result<SprintBoard, SprintError>;
    async fn read(&self, id: &str) -> Result<SprintBoard, SprintError>;
    async fn update(&self, board: SprintBoard) -> Result<SprintBoard, SprintError>;
    async fn delete(&self, id: &str) -> Result<(), SprintError>;
    async fn list(&self) -> Result<Vec<SprintBoard>, SprintError>;
}

// Storage for backlog items
#[async_trait]
pub trait BacklogStorage: Send + Sync {
    async fn create(&self, item: BacklogItem) -> Result<BacklogItem, SprintError>;
    async fn read(&self, id: &str) -> Result<BacklogItem, SprintError>;
    async fn update(&self, item: BacklogItem) -> Result<BacklogItem, SprintError>;
    async fn delete(&self, id: &str) -> Result<(), SprintError>;
    async fn list_by_priority(&self) -> Result<Vec<BacklogItem>, SprintError>;
}

// Sync between backlog and sprint
#[async_trait]
pub trait SyncProvider: Send + Sync {
    async fn detect_drift(&self, backlog: &[BacklogItem], sprint: &SprintBoard)
        -> Result<SyncStatus, SprintError>;
    async fn sync(&self, strategy: SyncStrategy) -> Result<SyncReport, SprintError>;
}

// Markdown parsing and serialization
pub trait MarkdownParser: Send + Sync {
    fn parse(&self, markdown: &str) -> Result<SprintBoard, SprintError>;
    fn serialize(&self, board: &SprintBoard) -> Result<String, SprintError>;
}
```

#### Layer 3: sprint-core (Implementation) - Coming Soon

**Purpose:** Concrete implementations of all SPI traits.

**Planned Components:**

```rust
// Markdown parser implementation
pub struct MarkdownSprintParser;

impl MarkdownParser for MarkdownSprintParser {
    fn parse(&self, markdown: &str) -> Result<SprintBoard, SprintError> {
        // Parse frontmatter for metadata
        // Parse H2 headers as epics
        // Parse list items as tasks with metadata
        // Extract status from section headers
        // Return SprintBoard
    }

    fn serialize(&self, board: &SprintBoard) -> Result<String, SprintError> {
        // Generate frontmatter with metadata
        // Generate H2 headers for epics
        // Generate status sections (Backlog, Todo, etc.)
        // Format tasks as markdown list items
        // Return formatted markdown string
    }
}

// Sync engine implementation
pub struct SprintSyncEngine {
    backlog_storage: Arc<dyn BacklogStorage>,
    sprint_storage: Arc<dyn SprintStorage>,
}

impl SyncProvider for SprintSyncEngine {
    async fn detect_drift(&self, backlog: &[BacklogItem], sprint: &SprintBoard)
        -> Result<SyncStatus, SprintError> {
        // Compare backlog items with sprint tasks
        // Detect new items in backlog
        // Detect status changes in sprint
        // Identify moved/deleted items
        // Return drift report
    }

    async fn sync(&self, strategy: SyncStrategy) -> Result<SyncReport, SprintError> {
        // Apply sync strategy (manual, auto-merge, etc.)
        // Resolve conflicts
        // Update both backlog and sprint
        // Return sync report
    }
}

// File-based storage implementation
pub struct FileSystemSprintStorage {
    base_path: PathBuf,
    parser: Arc<dyn MarkdownParser>,
}

impl SprintStorage for FileSystemSprintStorage {
    async fn create(&self, board: SprintBoard) -> Result<SprintBoard, SprintError> {
        // Serialize board to markdown
        // Write to file at base_path/sprint-{id}.md
        // Return created board
    }

    async fn read(&self, id: &str) -> Result<SprintBoard, SprintError> {
        // Read markdown file from base_path/sprint-{id}.md
        // Parse markdown to SprintBoard
        // Return board
    }

    // ... other CRUD operations
}
```

#### Layer 4: sprint (Facade)

**Purpose:** Public API that re-exports all functionality.

**Usage:**

```rust
use sprint::{
    // Types
    Task, Epic, SprintBoard, BacklogItem,
    TaskStatus, Priority, Effort,

    // Traits
    SprintStorage, BacklogStorage, SyncProvider, MarkdownParser,

    // Implementations (when available)
    // MarkdownSprintParser, SprintSyncEngine, FileSystemSprintStorage,

    // Errors
    SprintError,
};
```

### Markdown Schema

Sprint boards use a structured markdown format:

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

- [ ] **[SPR-001]** Design sprint markdown schema (M) @alice
  - Define task structure with all fields
  - Document status transition rules
  - Priority: P0
  - Labels: design, documentation

### In Progress

- [ ] **[SPR-002]** Implement markdown parser (L) @bob
  - Parse markdown to SprintBoard struct
  - Extract all task metadata
  - Priority: P0
  - **Blocker**: Waiting on schema finalization

### In Review

- [ ] **[SPR-003]** Add parser unit tests (S) @alice
  - Test valid markdown parsing
  - Test error handling for malformed input
  - Priority: P1

### Done

- [x] **[SPR-004]** Create ADR for sprint module (M) @alice
  - Completed: 2024-12-18
  - Document architecture decisions and alternatives
```

**Schema Rules:**

1. **Frontmatter**: YAML metadata with sprint name, dates, goal
2. **H1 Header**: Sprint board title
3. **H2 Headers**: Epic titles with optional progress `[completed/total]`
4. **H3 Headers**: Status sections (Backlog, Todo, In Progress, In Review, Done)
5. **List Items**: Tasks with format `- [ ] **[ID]** Title (Effort) @assignee`
6. **Task Metadata**: Indented lines under task with key-value pairs
7. **Blockers**: Special metadata line starting with `**Blocker:**`

### Sync Engine Workflow

The sync engine detects and resolves drift between backlog and sprint boards:

```
1. Load Backlog + Sprint Board
         ↓
2. Detect Drift
   - New items in backlog
   - Status changes in sprint
   - Moved/deleted items
         ↓
3. Generate Sync Report
   - Items to add to sprint
   - Items to update in backlog
   - Conflicts requiring resolution
         ↓
4. Apply Sync Strategy
   - Manual: Present conflicts to user
   - Auto-merge: Apply non-conflicting changes
   - Backlog-wins: Prefer backlog state
   - Sprint-wins: Prefer sprint state
         ↓
5. Update Both Sources
   - Write updated sprint board
   - Update backlog items
         ↓
6. Return Sync Report
   - Changes applied
   - Conflicts resolved
   - Remaining conflicts
```

### Integration Points

#### DocScanner Integration

```rust
// Use DocScanner to discover sprint boards
let scanner = DocScanner::new();
let sprint_files = scanner.scan("doc/4-development/sprint/*.md").await?;

// Parse discovered files
for file in sprint_files {
    let content = fs::read_to_string(file).await?;
    let board = parser.parse(&content)?;
    println!("Found sprint: {}", board.name);
}
```

#### Git Integration

```rust
// Link tasks to git commits
let task = Task { id: "SPR-001", ... };

// Commit message includes task ID
git commit -m "feat(sprint): implement parser

Implements markdown parsing for sprint boards.

Task: SPR-001"

// Auto-update task status from commit
if commit_message.contains("Task: SPR-001") {
    task.status = TaskStatus::Done;
    sprint_storage.update(task).await?;
}
```

#### AI Agent Integration

```rust
// AI agent reads current sprint
let sprint = sprint_storage.read("current").await?;
println!("AI: I see {} tasks in progress",
    sprint.epics.iter()
        .flat_map(|e| &e.tasks)
        .filter(|t| t.status == TaskStatus::InProgress)
        .count()
);

// AI agent updates task status
let mut task = sprint.find_task("SPR-002")?;
task.status = TaskStatus::Done;
task.updated_at = Utc::now();
sprint_storage.update(sprint).await?;

println!("AI: Completed task SPR-002");
```

### Usage Examples

#### Basic Sprint Creation

```rust
use sprint::{SprintBoard, Epic, Task, TaskStatus, Priority, Effort};
use chrono::Utc;

// Create a sprint board
let board = SprintBoard {
    id: "sprint-5".to_string(),
    name: "Sprint 5".to_string(),
    goal: "Implement sprint management module".to_string(),
    start_date: Utc::now(),
    end_date: Utc::now() + chrono::Duration::days(14),
    epics: vec![],
    metadata: HashMap::new(),
};

// Add an epic
let mut epic = Epic {
    id: "epic-1".to_string(),
    title: "Core Types".to_string(),
    description: Some("Foundation types for sprint system".to_string()),
    tasks: vec![],
    created_at: Utc::now(),
    updated_at: Utc::now(),
};

// Add a task
let task = Task {
    id: "SPR-001".to_string(),
    title: "Design sprint markdown schema".to_string(),
    description: Some("Define task structure with all fields".to_string()),
    status: TaskStatus::Todo,
    priority: Priority::P0,
    assignee: Some("alice".to_string()),
    effort: Some(Effort::Medium),
    labels: vec!["design".to_string(), "documentation".to_string()],
    created_at: Utc::now(),
    updated_at: Utc::now(),
    due_date: None,
    metadata: None,
};

epic.tasks.push(task);
board.epics.push(epic);
```

#### Parsing Markdown Sprint Board

```rust
use sprint::{MarkdownParser, MarkdownSprintParser};

// Read markdown file
let markdown = fs::read_to_string("doc/4-development/sprint/current.md").await?;

// Parse to SprintBoard
let parser = MarkdownSprintParser;
let board = parser.parse(&markdown)?;

println!("Sprint: {}", board.name);
println!("Goal: {}", board.goal);
println!("Epics: {}", board.epics.len());

// Find tasks in progress
for epic in &board.epics {
    for task in &epic.tasks {
        if task.status == TaskStatus::InProgress {
            println!("In Progress: {} - {}", task.id, task.title);
        }
    }
}
```

#### Updating Task Status

```rust
use sprint::{SprintStorage, FileSystemSprintStorage, TaskStatus};

// Create storage
let storage = FileSystemSprintStorage::new("doc/4-development/sprint");

// Load sprint
let mut board = storage.read("sprint-5").await?;

// Find and update task
if let Some(task) = board.find_task_mut("SPR-001") {
    task.status = TaskStatus::InProgress;
    task.updated_at = Utc::now();
}

// Save updated board
storage.update(board).await?;
```

#### Syncing Backlog with Sprint

```rust
use sprint::{BacklogStorage, SprintStorage, SyncProvider, SprintSyncEngine};

// Create storage instances
let backlog_storage = FileSystemBacklogStorage::new("doc/1-planning/backlog");
let sprint_storage = FileSystemSprintStorage::new("doc/4-development/sprint");

// Create sync engine
let sync_engine = SprintSyncEngine::new(backlog_storage, sprint_storage);

// Load backlog and sprint
let backlog_items = backlog_storage.list_by_priority().await?;
let sprint_board = sprint_storage.read("current").await?;

// Detect drift
let drift = sync_engine.detect_drift(&backlog_items, &sprint_board).await?;

println!("New items in backlog: {}", drift.new_items.len());
println!("Status changes in sprint: {}", drift.updated_items.len());
println!("Conflicts: {}", drift.conflicts.len());

// Sync with auto-merge strategy
let report = sync_engine.sync(SyncStrategy::AutoMerge).await?;

println!("Synced {} items", report.synced_count);
println!("Conflicts requiring manual resolution: {}", report.conflicts.len());
```

## Why

### Why SEA Architecture?

1. **Separation of Concerns**: Each layer has a single, well-defined responsibility
2. **Testability**: Easy to mock storage, parsers, and sync providers for testing
3. **Extensibility**: New storage backends (database, cloud) can be added without changing API
4. **Reusability**: Use types and traits independently without full implementation
5. **Clear Contracts**: Traits define clear boundaries between layers

### Why Markdown Storage?

Compared to alternatives:

| Storage | Git-Friendly | Human-Readable | AI-Friendly | Query Speed | Merge Conflicts |
|---------|--------------|----------------|-------------|-------------|-----------------|
| **Markdown** | ✅ Excellent | ✅ Excellent | ✅ Excellent | ⚠️ Moderate | ✅ Manageable |
| Database (SQLite) | ❌ Binary format | ❌ Not readable | ⚠️ Requires SQL | ✅ Fast | ❌ Difficult |
| JSON | ⚠️ Okay | ⚠️ Okay | ✅ Good | ⚠️ Moderate | ⚠️ Difficult |
| External Tool (Jira) | ❌ No git | ❌ Web only | ❌ API only | ✅ Fast | N/A |

**Markdown Advantages:**

1. **Git-Native**: Every change tracked in version control
2. **Human-Editable**: Engineers can edit directly in text editor
3. **AI-Readable**: Clear structure for AI agents to parse and understand
4. **Diff-Friendly**: Git diffs show exactly what changed
5. **No External Dependencies**: Self-contained in repository
6. **Offline-First**: No internet or database required
7. **Transparent**: No hidden state, everything visible in files

### Why Bidirectional Sync?

**Problem**: Backlog and sprint boards can get out of sync.

**Scenarios:**

1. **Engineer updates backlog**: Adds new high-priority items that should be in sprint
2. **AI updates sprint**: Marks tasks done but doesn't update backlog status
3. **Manual edits**: Engineer edits markdown file directly, bypassing sync
4. **Concurrent changes**: Multiple agents/engineers making changes simultaneously

**Solution**: Sync engine detects drift and provides resolution strategies.

**Benefits:**

1. **Consistency**: Ensure backlog and sprint stay in sync
2. **Flexibility**: Support both backlog-first and sprint-first workflows
3. **Conflict Resolution**: Handle concurrent edits gracefully
4. **Audit Trail**: Track all sync operations in git history

### Why AI-Native Design?

**Traditional project management tools** (Jira, Linear, etc.) are designed for human interaction through web UIs. AI agents struggle with:

- Complex web scraping to read current state
- API authentication and rate limits
- Inconsistent data formats
- Hidden business logic

**swe-sprint is designed for AI from the ground up:**

1. **Markdown Format**: AI can read and understand sprint boards naturally
2. **Clear APIs**: Programmatic access to all sprint operations
3. **Explicit State**: All sprint state visible in markdown files
4. **No Authentication**: Local filesystem access, no API keys
5. **Consistent Schema**: Predictable markdown structure for parsing

**Example AI Workflow:**

```
1. AI reads sprint board markdown
2. AI understands current task: "SPR-002: Implement parser"
3. AI generates parser code
4. AI runs tests, verifies implementation
5. AI updates task status to "Done"
6. AI writes updated markdown back to file
7. Human engineer sees updated sprint board in UI
8. Git commit shows exact changes AI made
```

### Why Git-Native Workflow?

**Benefits:**

1. **Version History**: Full audit trail of all sprint changes
2. **Branching**: Experiment with sprint planning in branches
3. **Code Colocation**: Sprint boards live alongside code they describe
4. **Diff Review**: Code review includes sprint changes
5. **Rollback**: Easy to revert incorrect sprint updates
6. **Blame**: See who changed what and when
7. **Distributed**: No central server required

**Example Git Workflow:**

```bash
# Create feature branch
git checkout -b feature/parser-implementation

# Update sprint board (manually or via AI)
# Mark SPR-002 as "In Progress"
vim doc/4-development/sprint/current.md

# Commit sprint update
git add doc/4-development/sprint/current.md
git commit -m "sprint: start SPR-002 - implement parser"

# Implement feature
# ... code changes ...

# Update sprint board when done
# Mark SPR-002 as "Done"
vim doc/4-development/sprint/current.md

# Commit completion
git add doc/4-development/sprint/current.md src/parser.rs
git commit -m "feat(sprint): implement markdown parser

Implements markdown parsing for sprint boards.

Task: SPR-002"

# Push and create PR
git push origin feature/parser-implementation
gh pr create --title "Implement markdown parser (SPR-002)"

# PR includes both code changes AND sprint board updates
# Reviewer sees complete picture of what changed
```

### Why This Over External Tools?

| Aspect | swe-sprint | Jira | Linear | GitHub Projects |
|--------|-----------|------|--------|-----------------|
| **Git Integration** | Native (markdown in repo) | External | External | GitHub-only |
| **AI Access** | Direct file access | API (rate limited) | API (rate limited) | GraphQL API |
| **Offline Support** | Yes | No | No | No |
| **Data Ownership** | Full (local files) | Vendor lock-in | Vendor lock-in | GitHub lock-in |
| **Customization** | Complete | Limited | Limited | Limited |
| **Cost** | Free | Paid | Paid | Free (GitHub users) |
| **Learning Curve** | Low (markdown) | High | Medium | Medium |
| **Human Editing** | Text editor | Web UI only | Web UI only | Web UI only |
| **Version Control** | Git | Audit log | Audit log | Activity log |

**When to use swe-sprint:**

- ✅ Small to medium teams (1-10 engineers)
- ✅ Git-centric workflow
- ✅ AI agent collaboration
- ✅ Self-hosted/offline development
- ✅ Full control over process and data

**When NOT to use swe-sprint:**

- ❌ Large teams (50+ engineers)
- ❌ Need mobile apps
- ❌ Stakeholders require web dashboard
- ❌ Complex reporting requirements
- ❌ Multiple cross-team dependencies

## See Also

- [Module README](../README.md) - Quick start and usage examples
- [Architecture ADR](../../../doc/3-design/adr/003-swe-sprint-module-design.md) - Detailed architectural decisions
- [Feature Backlog](../../../doc/1-planning/sprint-backlog/swe-sprint-module-backlog.md) - Complete feature roadmap with 32 planned features

## Future Enhancements

- **Multi-Sprint Support**: Manage multiple sprints simultaneously
- **Historical Analytics**: Track velocity, burndown, and completion trends over time
- **Sub-Tasks**: Hierarchical task breakdown with parent-child relationships
- **Time Tracking**: Actual hours tracking beyond story point estimation
- **Custom Workflows**: User-defined status transitions beyond default 5-state workflow
- **Sprint Templates**: Predefined sprint structures for common project types
- **Automation Rules**: Auto-move tasks based on git commits, test results, etc.
- **Calendar Integration**: Sync sprint dates with external calendars
- **Notification System**: Alerts for blockers, overdue tasks, sprint completion
- **Export Formats**: Generate PDF reports, CSV exports, burndown chart images

## License

Part of the SWE Studio project - MIT License
