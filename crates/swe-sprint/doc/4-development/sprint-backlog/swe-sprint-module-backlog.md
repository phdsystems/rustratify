# swe-sprint SEA Module - Feature Backlog

**Module**: swe-sprint
**Purpose**: Sprint board management for AI Agent ↔ Engineer workflow
**Status**: Planning
**Created**: 2025-12-18

## Overview

The swe-sprint module enables integrated sprint board management within SWE Studio, providing a seamless workflow between AI agents (like Claude Code) and human engineers. It supports markdown-based sprint boards, backlog management, and real-time synchronization.

---

## Epic 1: Core Types (sprint-common)

Foundation types and enums for sprint management.

### SPR-001: Task Type with Status, Priority, Assignee, Dates
**Priority**: P0
**Effort**: M
**Status**: Done
**Description**: Define the core Task type with fields for id, title, description, status, priority, assignee, created_at, updated_at, due_date, and optional metadata.
**Acceptance Criteria**:
- Task struct includes all standard fields
- Serializable to/from JSON and markdown
- Validation for required fields
- Support for optional metadata (tags, labels, links)

### SPR-002: Epic Type with Tasks Collection
**Priority**: P0
**Effort**: M
**Status**: Done
**Description**: Define Epic type that groups related tasks with fields for id, title, description, tasks collection, progress tracking, and dates.
**Acceptance Criteria**:
- Epic struct contains tasks as Vec<Task>
- Auto-calculate progress from task statuses
- Support nested epic metadata
- Serialization compatibility

### SPR-003: SprintBoard Type with Epics, Metadata
**Priority**: P0
**Effort**: M
**Status**: Done
**Description**: Define SprintBoard type as top-level container with epics, sprint metadata, timeline, and goals.
**Acceptance Criteria**:
- SprintBoard contains Vec<Epic>
- Metadata includes sprint name, start/end dates, goals
- Support for sprint velocity tracking
- Version tracking for board state

### SPR-004: BacklogItem Type for Sprint-Backlog Items
**Priority**: P0
**Effort**: S
**Status**: Done
**Description**: Define BacklogItem type for items not yet assigned to a sprint, with prioritization and effort estimation.
**Acceptance Criteria**:
- BacklogItem includes priority, effort, stakeholder
- Support for backlog refinement metadata
- Conversion to Task when moving to sprint
- Grooming status tracking

### SPR-005: Status Enum (Backlog, ToDo, InProgress, InReview, Done)
**Priority**: P0
**Effort**: S
**Status**: Done
**Description**: Define Status enum with standard workflow states and transition validation.
**Acceptance Criteria**:
- Enum values: Backlog, ToDo, InProgress, InReview, Done
- Display names and colors for UI
- Valid state transitions defined
- Serialization to string representation

### SPR-006: Priority Enum (P0-P3) with Effort Sizing
**Priority**: P0
**Effort**: S
**Status**: Done
**Description**: Define Priority enum (P0=Critical, P1=High, P2=Medium, P3=Low) and Effort enum (S, M, L, XL).
**Acceptance Criteria**:
- Priority enum with 4 levels
- Effort enum with size categories
- T-shirt sizing to story points mapping
- Priority level descriptions

---

## Epic 2: Provider Traits (sprint-spi)

Service Provider Interface for pluggable implementations.

### SPR-007: SprintStorage Trait (CRUD for Sprint Boards)
**Priority**: P0
**Effort**: M
**Status**: Done
**Description**: Define trait for sprint board storage with async CRUD operations.
**Acceptance Criteria**:
- Trait methods: create, read, update, delete, list
- Async trait support
- Error handling types defined
- Support for query filters

### SPR-008: BacklogStorage Trait (CRUD for Backlogs)
**Priority**: P0
**Effort**: M
**Status**: Done
**Description**: Define trait for backlog storage with prioritization and filtering.
**Acceptance Criteria**:
- CRUD operations for backlog items
- Priority-based queries
- Bulk operations support
- Archive/restore capabilities

### SPR-009: SyncProvider Trait (Sync Backlog ↔ Sprint)
**Priority**: P1
**Effort**: L
**Status**: Done
**Description**: Define trait for synchronizing backlog items with sprint boards and detecting drift.
**Acceptance Criteria**:
- Detect changes in both directions
- Conflict resolution strategies
- Sync status reporting
- Rollback support

### SPR-010: MarkdownParser Trait (Parse/Serialize Markdown)
**Priority**: P0
**Effort**: M
**Status**: Done
**Description**: Define trait for parsing and serializing sprint boards to/from markdown format.
**Acceptance Criteria**:
- Parse markdown to SprintBoard
- Serialize SprintBoard to markdown
- Support for metadata in frontmatter
- Preserve formatting and comments

---

## Epic 3: Core Implementation (sprint-core)

Core business logic and markdown processing.

### SPR-011: Markdown Sprint Board Parser
**Priority**: P0
**Effort**: L
**Status**: Done
**Description**: Implement markdown parser that converts sprint board markdown files into SprintBoard structs.
**Acceptance Criteria**:
- Parse epics as H2 sections
- Parse tasks as list items with metadata
- Extract frontmatter for board metadata
- Handle malformed input gracefully
- Support for custom markdown extensions

### SPR-012: Markdown Sprint Board Serializer
**Priority**: P0
**Effort**: L
**Status**: Done
**Description**: Implement serializer that converts SprintBoard structs to well-formatted markdown.
**Acceptance Criteria**:
- Generate consistent markdown format
- Include frontmatter with metadata
- Preserve task ordering and nesting
- Support for pretty-printing options
- Round-trip compatibility with parser

### SPR-013: Backlog Parser/Serializer
**Priority**: P1
**Effort**: M
**Status**: Done
**Description**: Implement parser and serializer for backlog markdown files.
**Acceptance Criteria**:
- Parse backlog items with priority/effort
- Support for backlog sections (Now, Next, Later)
- Serialize to readable markdown format
- Maintain item metadata

### SPR-014: Sync Engine (Detect Drift Between Backlog/Sprint)
**Priority**: P1
**Effort**: XL
**Status**: Done
**Description**: Implement sync engine that detects and resolves differences between backlog and sprint boards.
**Acceptance Criteria**:
- Detect new items in either source
- Identify status changes
- Detect moved/deleted items
- Generate sync report with conflicts
- Apply sync strategies (manual, auto-merge)

### SPR-015: DocScanner Integration
**Priority**: P1
**Effort**: M
**Status**: To Do
**Description**: Integrate with DocScanner to auto-discover sprint and backlog markdown files.
**Acceptance Criteria**:
- Scan workspace for sprint boards
- Detect backlog files
- Index by project/sprint name
- Cache scan results
- Watch for new files

### SPR-016: File Watcher for Live Updates
**Priority**: P2
**Effort**: M
**Status**: Done
**Description**: Implement file watcher to detect external changes to sprint/backlog files and reload in UI.
**Acceptance Criteria**:
- Watch sprint board files
- Debounce rapid changes
- Emit update events
- Handle file deletions
- Support multi-file projects

---

## Epic 4: Tauri Integration

Tauri commands for frontend-backend communication.

### SPR-017: get_sprint_boards Command
**Priority**: P0
**Effort**: S
**Status**: To Do
**Description**: Tauri command to list all sprint boards in the workspace.
**Acceptance Criteria**:
- Returns list of sprint board metadata
- Includes path, name, status, dates
- Filtered by active/completed
- Error handling for I/O failures

### SPR-018: get_sprint_board Command (by Path)
**Priority**: P0
**Effort**: S
**Status**: To Do
**Description**: Tauri command to load a specific sprint board by file path.
**Acceptance Criteria**:
- Parse and return full SprintBoard
- Include all epics and tasks
- Handle missing/invalid files
- Return structured error types

### SPR-019: update_task_status Command
**Priority**: P0
**Effort**: M
**Status**: To Do
**Description**: Tauri command to update a task's status and write back to markdown file.
**Acceptance Criteria**:
- Validate status transition
- Update markdown file atomically
- Emit change event
- Support batch updates
- Preserve file formatting

### SPR-020: create_sprint_board Command
**Priority**: P1
**Effort**: M
**Status**: To Do
**Description**: Tauri command to create a new sprint board from template.
**Acceptance Criteria**:
- Accept sprint metadata (name, dates, goals)
- Use template or empty board
- Write to specified path
- Validate path uniqueness
- Return created board

### SPR-021: sync_sprint_with_backlog Command
**Priority**: P1
**Effort**: L
**Status**: To Do
**Description**: Tauri command to trigger sync between sprint board and backlog.
**Acceptance Criteria**:
- Run sync engine
- Return sync report with conflicts
- Support dry-run mode
- Apply sync if no conflicts
- Emit sync events

### SPR-022: get_sprint_overview Command
**Priority**: P2
**Effort**: M
**Status**: To Do
**Description**: Tauri command to get sprint overview with metrics (velocity, burndown, completion).
**Acceptance Criteria**:
- Calculate completion percentage
- Task distribution by status
- Task distribution by assignee
- Effort tracking
- Historical data if available

---

## Epic 5: UI Components

React/TypeScript components for sprint board visualization.

### SPR-023: SprintBoardViewer Component
**Priority**: P0
**Effort**: L
**Status**: To Do
**Description**: Main component to display sprint board with epics and tasks in structured view.
**Acceptance Criteria**:
- Display epics as collapsible sections
- Show tasks with metadata
- Filter by status, assignee, priority
- Search functionality
- Refresh on file changes

### SPR-024: KanbanBoard Component (Drag-Drop)
**Priority**: P1
**Effort**: XL
**Status**: To Do
**Description**: Kanban-style board with columns for each status and drag-drop task movement.
**Acceptance Criteria**:
- Columns for Backlog, ToDo, InProgress, InReview, Done
- Drag-drop tasks between columns
- Update status on drop
- Visual feedback during drag
- Keyboard navigation support
- Responsive layout

### SPR-025: TaskCard Component
**Priority**: P0
**Effort**: M
**Status**: To Do
**Description**: Card component to display individual task with key information and actions.
**Acceptance Criteria**:
- Show title, status, priority, assignee
- Color coding by priority
- Click to open details
- Quick actions (status change, assign)
- Effort indicator
- Due date warning

### SPR-026: TaskEditor Modal
**Priority**: P1
**Effort**: L
**Status**: To Do
**Description**: Modal dialog for editing task details with form validation.
**Acceptance Criteria**:
- Form for all task fields
- Validation for required fields
- Save changes to backend
- Cancel/discard changes
- Delete task option
- Markdown editor for description

### SPR-027: SprintOverview Dashboard
**Priority**: P2
**Effort**: L
**Status**: To Do
**Description**: Dashboard with sprint metrics, charts, and progress visualization.
**Acceptance Criteria**:
- Progress bar for sprint completion
- Task distribution pie chart
- Burndown chart (if historical data)
- Velocity metrics
- Blockers/risks section
- Export to PDF/image

### SPR-028: BacklogViewer Component
**Priority**: P1
**Effort**: M
**Status**: To Do
**Description**: Component to view and manage backlog items with prioritization.
**Acceptance Criteria**:
- List backlog items by priority
- Reorder items (drag-drop)
- Add new items
- Move items to sprint
- Effort estimation UI
- Grooming status

### SPR-029: SyncStatus Indicator
**Priority**: P2
**Effort**: S
**Status**: To Do
**Description**: UI indicator showing sync status between backlog and sprint with actions.
**Acceptance Criteria**:
- Show sync state (synced, drift, syncing)
- Display conflict count
- Trigger manual sync
- Show last sync timestamp
- Visual alert for conflicts

---

## Epic 6: AI Agent Integration

Integration with Claude Code and other AI agents.

### SPR-030: Claude Code Hook for Sprint Updates
**Priority**: P1
**Effort**: L
**Status**: To Do
**Description**: Integration hook allowing Claude Code to read sprint boards and update task status.
**Acceptance Criteria**:
- Expose sprint board to Claude context
- Claude can query current sprint
- Claude can update task status with reasoning
- Log all AI-driven changes
- Human approval for critical changes

### SPR-031: Auto-Create Tasks from Commits
**Priority**: P2
**Effort**: L
**Status**: To Do
**Description**: Automatically create or update tasks based on git commit messages with task IDs.
**Acceptance Criteria**:
- Parse commit messages for task IDs (e.g., SPR-001)
- Update task status based on commit
- Link commits to tasks
- Support conventional commits
- Configurable automation rules

### SPR-032: Status Verification Workflow
**Priority**: P2
**Effort**: M
**Status**: To Do
**Description**: Workflow for AI to verify task status against actual code changes and test results.
**Acceptance Criteria**:
- Check tests pass before marking Done
- Verify code changes match task description
- Flag inconsistencies
- Suggest status updates
- Human override option

---

## Summary Statistics

**Total Features**: 32

### By Status
- Done: 15 features (47%)
- To Do: 17 features (53%)
- In Progress: 0 features

### By Priority
- P0 (Critical): 14 features
- P1 (High): 11 features
- P2 (Medium): 7 features
- P3 (Low): 0 features

### By Effort
- S (Small): 5 features
- M (Medium): 13 features
- L (Large): 10 features
- XL (Extra Large): 2 features

### By Epic
| Epic | Features | Done | To Do |
|------|----------|------|-------|
| Epic 1 (Core Types) | 6 | 6 | 0 |
| Epic 2 (Provider Traits) | 4 | 4 | 0 |
| Epic 3 (Core Implementation) | 6 | 5 | 1 |
| Epic 4 (Tauri Integration) | 6 | 0 | 6 |
| Epic 5 (UI Components) | 7 | 0 | 7 |
| Epic 6 (AI Agent Integration) | 3 | 0 | 3 |

---

## Implementation Notes

### Phase 1: Foundation (Epics 1-2)
Start with core types and traits to establish the domain model and contracts.

### Phase 2: Core Engine (Epic 3)
Implement markdown parsing, serialization, and sync engine.

### Phase 3: Backend Integration (Epic 4)
Build Tauri commands for frontend communication.

### Phase 4: UI Development (Epic 5)
Develop React components with focus on SprintBoardViewer and KanbanBoard first.

### Phase 5: AI Integration (Epic 6)
Integrate with Claude Code and enable AI-driven sprint management.

### Dependencies
- Requires DocScanner for file discovery
- Uses swe-vcs for git integration (SPR-031)
- Integrates with Tauri event system
- React/TypeScript frontend framework

### Testing Strategy
- Unit tests for parsers and serializers
- Integration tests for sync engine
- E2E tests for Tauri commands
- UI component tests with Playwright
- AI integration smoke tests
