# SWE-Sprint Architecture Design Backlog

**Module:** swe-sprint
**Version:** 0.1.0
**Last Updated:** 2025-12-18
**Owner:** Architecture Team

## Overview

This backlog tracks the architecture design work required to implement the swe-sprint module following the SEA (Shared Engine Architecture) pattern. The module provides sprint board and backlog management capabilities with markdown-based persistence.

---

## ARCH-SPR-001: SEA Module Structure

**Priority:** P0 - Critical
**Effort:** 3 days
**Status:** Not Started
**Dependencies:** None

### Description

Define the complete 5-layer SEA structure for the swe-sprint module, ensuring proper separation of concerns and dependency management.

### Deliverables

1. **Layer Definitions**
   - `swe-sprint-common/`: Shared types, traits, and constants
   - `swe-sprint-spi/`: Service Provider Interface for external dependencies
   - `swe-sprint-api/`: Public API contracts and domain models
   - `swe-sprint-core/`: Business logic implementation
   - `swe-sprint-facade/`: High-level orchestration layer

2. **Dependency Graph**
   ```
   facade → core → api → spi
                  ↓       ↓
              common ← common
   ```
   - Document allowed dependencies between layers
   - Define public re-exports from facade
   - Establish version compatibility rules

3. **Public API Surface**
   - `SprintBoard` - Sprint board operations
   - `Backlog` - Backlog management
   - `SprintSync` - Synchronization engine
   - `SprintValidator` - Validation rules
   - Type exports for external consumers

4. **Integration Points**
   - File system access via spi
   - Event emission via spi
   - Logging via spi
   - Configuration via spi

### Acceptance Criteria

- [ ] All 5 layers created with Cargo.toml
- [ ] Dependency graph documented in architecture diagrams
- [ ] Public API surface documented in facade/README.md
- [ ] No circular dependencies between layers
- [ ] All integration points defined in spi layer

---

## ARCH-SPR-002: Markdown Schema Design

**Priority:** P0 - Critical
**Effort:** 5 days
**Status:** Not Started
**Dependencies:** ARCH-SPR-001

### Description

Define the markdown schema for sprint boards and backlogs, including parser grammar, serialization format, and validation rules.

### Deliverables

1. **Sprint Board Markdown Structure**
   ```markdown
   # Sprint [N]: [Name]

   **Duration:** [Start Date] - [End Date]
   **Status:** [Active|Completed|Planned]
   **Team:** [Team Name]

   ## Goals
   - Goal 1
   - Goal 2

   ## Stories

   ### TODO
   - [ ] **[STORY-ID]** Title (Priority: P0, Points: 5)

   ### IN PROGRESS
   - [ ] **[STORY-ID]** Title (Priority: P1, Points: 3)

   ### DONE
   - [x] **[STORY-ID]** Title (Priority: P2, Points: 2)
   ```

2. **Backlog Markdown Structure**
   ```markdown
   # Product Backlog

   **Last Updated:** [ISO Date]
   **Next Sprint:** [Sprint Number]

   ## Prioritized Items

   ### Epic: [Epic Name]
   - [ ] **[STORY-ID]** Title (Priority: P0, Effort: 5, Status: Ready)
   - [ ] **[STORY-ID]** Title (Priority: P1, Effort: 3, Status: Draft)

   ### Epic: [Epic Name]
   - [ ] **[STORY-ID]** Title (Priority: P2, Effort: 8, Status: Blocked)
   ```

3. **Parser Grammar**
   - Use `pulldown-cmark` for markdown parsing
   - Define AST structure for sprint/backlog elements
   - Regex patterns for metadata extraction
   - Story ID format: `[A-Z]+-[0-9]+` or custom pattern
   - Metadata format: `(Key: Value, Key: Value)`

4. **Serialization Format**
   - Round-trip guarantee: parse → modify → serialize → parse
   - Preserve comments and whitespace where possible
   - Canonical formatting rules
   - Diff-friendly output (consistent ordering)

5. **Validation Rules**
   - Required sections present
   - Valid story IDs
   - Valid metadata values (Priority, Points, Status)
   - Date format validation
   - Cross-reference validation (backlog items exist in sprints)

### Acceptance Criteria

- [ ] Markdown schema documented with examples
- [ ] Parser implementation in `swe-sprint-core`
- [ ] Serializer implementation with round-trip tests
- [ ] Validation rules implemented
- [ ] 100+ test cases for parsing edge cases
- [ ] Performance: Parse 1000-item backlog in <100ms

---

## ARCH-SPR-003: Sync Algorithm Design

**Priority:** P0 - Critical
**Effort:** 8 days
**Status:** Not Started
**Dependencies:** ARCH-SPR-002

### Description

Design the synchronization algorithm for keeping backlog and sprint boards in sync, handling conflicts, detecting drift, and merging changes.

### Deliverables

1. **Sync Strategy**
   - **Source of Truth:** Backlog is master, sprints are views
   - **Sync Direction:** Bidirectional with conflict resolution
   - **Sync Triggers:**
     - Manual: User-initiated sync command
     - Automatic: On file change detection
     - Scheduled: Periodic validation (configurable)

2. **Conflict Resolution Rules**
   ```
   Priority Order:
   1. Sprint board changes (for active sprints)
   2. Backlog changes (for future sprints)
   3. Timestamp-based (last write wins)
   4. User confirmation (for critical conflicts)

   Conflict Types:
   - Status mismatch: Sprint DONE but Backlog IN PROGRESS
   - Metadata mismatch: Different priorities/points
   - Story missing: In sprint but not in backlog
   - Story duplicate: Same ID in multiple sprints
   ```

3. **Drift Detection Algorithm**
   - Hash-based change detection for stories
   - Metadata comparison (priority, points, status)
   - Cross-reference validation (story IDs)
   - Orphan detection (stories in sprint but not backlog)
   - Duplicate detection (same story in multiple sprints)

4. **Merge Strategies**
   - **Additive Merge:** New stories added to both sides
   - **Status Propagation:** DONE in sprint → update backlog
   - **Metadata Sync:** Priority/points changes propagate
   - **Three-Way Merge:** For concurrent edits
   - **Manual Merge:** For unresolvable conflicts

5. **State Transitions**
   ```
   Backlog State Machine:
   Draft → Ready → In Progress → Done → Archived

   Sprint State Machine:
   TODO → In Progress → Review → Done

   Sync Rules:
   - Sprint DONE → Backlog Done
   - Backlog Done ≠> Sprint Done (prevent reverse sync)
   - Sprint IN PROGRESS → Backlog In Progress (optional)
   ```

6. **Performance Considerations**
   - Incremental sync (only changed items)
   - Batch updates for multiple changes
   - Async processing for large backlogs
   - Progress reporting for long operations

### Acceptance Criteria

- [ ] Sync algorithm documented with state diagrams
- [ ] Conflict resolution rules implemented
- [ ] Drift detection with 99%+ accuracy
- [ ] Merge strategies tested with 50+ scenarios
- [ ] Performance: Sync 1000-item backlog in <1s
- [ ] User notification for conflicts requiring manual resolution

---

## ARCH-SPR-004: Tauri IPC Design

**Priority:** P1 - High
**Effort:** 4 days
**Status:** Not Started
**Dependencies:** ARCH-SPR-001, ARCH-SPR-003

### Description

Define the Tauri IPC interface for frontend-backend communication, including command signatures, event patterns, error handling, and async patterns.

### Deliverables

1. **Command Signatures**
   ```rust
   // Sprint Board Operations
   #[tauri::command]
   async fn load_sprint_board(sprint_id: String) -> Result<SprintBoard, String>;

   #[tauri::command]
   async fn save_sprint_board(board: SprintBoard) -> Result<(), String>;

   #[tauri::command]
   async fn move_story(
       sprint_id: String,
       story_id: String,
       from_status: String,
       to_status: String
   ) -> Result<(), String>;

   // Backlog Operations
   #[tauri::command]
   async fn load_backlog() -> Result<Backlog, String>;

   #[tauri::command]
   async fn update_story_priority(
       story_id: String,
       priority: u8
   ) -> Result<(), String>;

   // Sync Operations
   #[tauri::command]
   async fn sync_backlog_to_sprints() -> Result<SyncReport, String>;

   #[tauri::command]
   async fn detect_drift() -> Result<DriftReport, String>;

   // Validation
   #[tauri::command]
   async fn validate_sprint(sprint_id: String) -> Result<ValidationReport, String>;
   ```

2. **Event Emission for Live Updates**
   ```typescript
   // Frontend event listeners
   type SprintEvent =
     | { type: 'story_moved', payload: StoryMovedPayload }
     | { type: 'story_updated', payload: StoryUpdatedPayload }
     | { type: 'sync_started', payload: SyncStartedPayload }
     | { type: 'sync_completed', payload: SyncCompletedPayload }
     | { type: 'drift_detected', payload: DriftDetectedPayload }
     | { type: 'validation_failed', payload: ValidationFailedPayload };

   // Backend emission
   app_handle.emit_all("sprint:story_moved", payload)?;
   ```

3. **Error Handling Patterns**
   ```rust
   #[derive(Debug, thiserror::Error)]
   pub enum SprintError {
       #[error("Sprint not found: {0}")]
       SprintNotFound(String),

       #[error("Invalid story ID: {0}")]
       InvalidStoryId(String),

       #[error("Parse error: {0}")]
       ParseError(String),

       #[error("IO error: {0}")]
       IoError(#[from] std::io::Error),

       #[error("Sync conflict: {0}")]
       SyncConflict(String),
   }

   // Convert to frontend-friendly errors
   impl From<SprintError> for String {
       fn from(err: SprintError) -> String {
           format!("{{\"type\": \"{}\", \"message\": \"{}\"}}",
                   error_type(&err), err)
       }
   }
   ```

4. **Async Patterns**
   - Use Tauri's async command support
   - Long-running operations with progress events
   - Cancellation support for sync operations
   - Concurrent command handling
   - Request deduplication for rapid calls

5. **Type Safety**
   - Generate TypeScript types from Rust using `ts-rs`
   - Shared type definitions for frontend/backend
   - Runtime validation on IPC boundary

### Acceptance Criteria

- [ ] All command signatures documented
- [ ] Event types defined with TypeScript types
- [ ] Error handling patterns implemented
- [ ] Async patterns tested with concurrent requests
- [ ] TypeScript types auto-generated from Rust
- [ ] IPC call latency <10ms for simple operations

---

## ARCH-SPR-005: UI State Management

**Priority:** P1 - High
**Effort:** 5 days
**Status:** Not Started
**Dependencies:** ARCH-SPR-004

### Description

Design the Zustand store for sprint board UI state management, including optimistic updates for drag-drop and real-time sync with the file system.

### Deliverables

1. **Zustand Store Design (sprintStore.ts)**
   ```typescript
   interface SprintStore {
     // State
     currentSprint: SprintBoard | null;
     backlog: Backlog | null;
     syncStatus: 'idle' | 'syncing' | 'error';
     driftReport: DriftReport | null;

     // Actions
     loadSprint: (sprintId: string) => Promise<void>;
     loadBacklog: () => Promise<void>;
     moveStory: (storyId: string, fromStatus: string, toStatus: string) => Promise<void>;
     updateStoryPriority: (storyId: string, priority: number) => Promise<void>;
     syncBacklog: () => Promise<void>;
     detectDrift: () => Promise<void>;

     // Selectors
     getStoriesByStatus: (status: string) => Story[];
     getStoryById: (id: string) => Story | undefined;
     hasUnsyncedChanges: () => boolean;
   }
   ```

2. **Optimistic Updates for Drag-Drop**
   ```typescript
   // Optimistic update pattern
   moveStory: async (storyId, fromStatus, toStatus) => {
     // 1. Optimistically update UI
     const optimisticState = applyMove(get().currentSprint, storyId, toStatus);
     set({ currentSprint: optimisticState });

     try {
       // 2. Call backend
       await invoke('move_story', { storyId, fromStatus, toStatus });
     } catch (error) {
       // 3. Rollback on error
       const rollbackState = applyMove(optimisticState, storyId, fromStatus);
       set({ currentSprint: rollbackState });
       throw error;
     }
   }
   ```

3. **Real-Time Sync with File System**
   - Listen to file change events from Tauri
   - Debounce rapid changes (300ms default)
   - Auto-reload sprint board on external changes
   - Conflict detection for concurrent edits
   - User notification for external changes

4. **Undo/Redo Support**
   - Action history for reversible operations
   - Undo stack (limit: 50 actions)
   - Keyboard shortcuts (Ctrl+Z, Ctrl+Shift+Z)
   - Persist history to session storage

5. **Performance Optimizations**
   - Immer for immutable updates
   - Shallow equality checks for re-renders
   - Memoized selectors
   - Virtualization for large story lists

### Acceptance Criteria

- [ ] Zustand store implemented with full type safety
- [ ] Optimistic updates tested with error scenarios
- [ ] Real-time sync working with <500ms latency
- [ ] Undo/redo support for all state-changing actions
- [ ] UI re-renders only on relevant state changes
- [ ] Support for 500+ stories without performance degradation

---

## ARCH-SPR-006: DocScanner Integration

**Priority:** P2 - Medium
**Effort:** 3 days
**Status:** Not Started
**Dependencies:** ARCH-SPR-002, ARCH-SPR-003

### Description

Extend the DocScanner module to validate sprint boards and backlogs, ensuring synchronization compliance and reporting issues.

### Deliverables

1. **Extend DocumentationConfig**
   ```toml
   # .swe-studio/swe-config.toml
   [doc_scanner.sprint_validation]
   enabled = true
   backlog_path = "doc/backlog/product-backlog.md"
   sprint_path_pattern = "doc/sprints/sprint-*.md"

   [doc_scanner.sprint_validation.rules]
   require_story_ids = true
   require_priorities = true
   require_effort_estimates = true
   max_sprint_stories = 20
   max_story_points = 100
   ```

2. **Validation Rules**
   - **Structural Validation:**
     - Required sections present (Goals, Stories, TODO/IN PROGRESS/DONE)
     - Valid markdown structure
     - Proper story ID format

   - **Synchronization Validation:**
     - All sprint stories exist in backlog
     - No duplicate story IDs across sprints
     - Status consistency (sprint DONE → backlog Done)
     - Metadata consistency (priority, points)

   - **Business Rules:**
     - Sprint capacity not exceeded (configurable)
     - Story points sum within limits
     - Priority distribution balanced
     - No orphaned stories

3. **Compliance Reporting**
   ```rust
   pub struct SprintComplianceReport {
       pub sprint_id: String,
       pub validation_date: DateTime<Utc>,
       pub status: ComplianceStatus,
       pub violations: Vec<Violation>,
       pub warnings: Vec<Warning>,
       pub metrics: SprintMetrics,
   }

   pub struct Violation {
       pub rule: String,
       pub severity: Severity,
       pub location: Location,
       pub message: String,
       pub suggestion: Option<String>,
   }
   ```

4. **Integration with CI/CD**
   - CLI command: `swe-studio validate sprint --sprint-id 1`
   - Exit code 1 on validation failures
   - JSON output for CI parsing
   - Optional: GitHub Actions integration

### Acceptance Criteria

- [ ] DocumentationConfig extended with sprint validation settings
- [ ] All validation rules implemented
- [ ] Compliance report generated with actionable suggestions
- [ ] CLI integration for manual/automated validation
- [ ] Performance: Validate 10 sprints in <2s

---

## ARCH-SPR-007: File Watcher Design

**Priority:** P2 - Medium
**Effort:** 4 days
**Status:** Not Started
**Dependencies:** ARCH-SPR-001, ARCH-SPR-004

### Description

Design the file watching strategy for sprint directories to enable real-time updates when markdown files change externally.

### Deliverables

1. **Watch Strategy**
   - Use `notify` crate for cross-platform file watching
   - Watch patterns:
     - `doc/backlog/*.md`
     - `doc/sprints/*.md`
     - `.swe-studio/swe-config.toml` (for config changes)
   - Recursive watching with depth limit
   - Ignore temporary files (`.tmp`, `.swp`, `~`)

2. **Debouncing for Rapid Changes**
   ```rust
   pub struct DebouncedWatcher {
       watcher: RecommendedWatcher,
       debounce_duration: Duration, // Default: 300ms
       pending_events: HashMap<PathBuf, Instant>,
   }

   // Debounce algorithm
   // - Collect events for debounce_duration
   // - Emit single event after quiet period
   // - Coalesce multiple changes to same file
   ```

3. **Cross-Platform Considerations**
   - **Linux:** inotify (efficient, native)
   - **macOS:** FSEvents (efficient, native)
   - **Windows:** ReadDirectoryChangesW (polling fallback)
   - **WSL:** Handle dual filesystem access
   - Network drives: Polling with longer intervals

4. **Event Processing**
   ```rust
   pub enum FileEvent {
       Created(PathBuf),
       Modified(PathBuf),
       Deleted(PathBuf),
       Renamed(PathBuf, PathBuf),
   }

   // Event handler
   async fn handle_file_event(event: FileEvent) -> Result<()> {
       match event {
           FileEvent::Modified(path) if is_sprint_file(&path) => {
               reload_sprint(&path).await?;
               emit_to_frontend("sprint:updated", path).await?;
           },
           FileEvent::Modified(path) if is_backlog_file(&path) => {
               reload_backlog(&path).await?;
               detect_drift().await?;
           },
           _ => {}
       }
       Ok(())
   }
   ```

5. **Resource Management**
   - Lazy watcher initialization (start on first sprint load)
   - Graceful shutdown on app close
   - Error recovery for watcher failures
   - Configurable watch enable/disable

6. **Conflict Detection**
   - Track last known file hash
   - Detect concurrent edits (UI + external)
   - Notify user of conflicts
   - Offer merge/reload options

### Acceptance Criteria

- [ ] File watcher implemented with cross-platform support
- [ ] Debouncing prevents event floods
- [ ] Event processing with <500ms latency
- [ ] Conflict detection for concurrent edits
- [ ] Resource cleanup on shutdown
- [ ] Tested on Linux, macOS, Windows, WSL

---

## ARCH-SPR-008: AI Agent Protocol

**Priority:** P3 - Low
**Effort:** 5 days
**Status:** Not Started
**Dependencies:** ARCH-SPR-002, ARCH-SPR-003

### Description

Define the protocol for AI agents (like Claude Code) to update sprint boards and backlogs programmatically with verification and hooks.

### Deliverables

1. **Agent API**
   ```rust
   pub trait SprintAgent {
       /// Update story status with verification
       async fn update_story_status(
           &self,
           story_id: &str,
           new_status: StoryStatus,
           reason: &str,
       ) -> Result<UpdateReceipt>;

       /// Add new story to backlog
       async fn add_story(
           &self,
           story: Story,
           verification: VerificationProof,
       ) -> Result<String>;

       /// Complete sprint with validation
       async fn complete_sprint(
           &self,
           sprint_id: &str,
           summary: SprintSummary,
       ) -> Result<()>;
   }
   ```

2. **Verification Protocol**
   - **Pre-Update Validation:**
     - Story exists in backlog
     - Valid status transition
     - Agent has permission (config-based)

   - **Post-Update Verification:**
     - Markdown round-trip successful
     - No sync conflicts introduced
     - Compliance rules still pass

   - **Verification Proof:**
     ```rust
     pub struct VerificationProof {
         pub agent_id: String,
         pub timestamp: DateTime<Utc>,
         pub signature: String, // HMAC of change
         pub justification: String,
     }
     ```

3. **Hook Integration Points**
   ```rust
   pub enum SprintHook {
       PreStoryUpdate(Story, StoryStatus),
       PostStoryUpdate(Story, Story),
       PreSprintComplete(SprintBoard),
       PostSprintComplete(SprintBoard, SprintSummary),
       OnSyncConflict(ConflictReport),
   }

   pub trait SprintHookHandler {
       async fn handle_hook(&self, hook: SprintHook) -> Result<HookAction>;
   }

   pub enum HookAction {
       Allow,
       Deny(String),
       ModifyAndAllow(Story),
   }
   ```

4. **Claude Code Integration**
   - **Task Completion Hook:**
     - On task completion, Claude Code updates sprint board
     - Move story from TODO → IN PROGRESS → DONE
     - Add completion timestamp and notes

   - **Git Commit Integration:**
     - Parse commit message for story IDs
     - Auto-update story status from commits
     - Link commits to stories in sprint board

   - **Interactive Mode:**
     - Prompt user before updating sprint board
     - Show diff of proposed changes
     - Allow user confirmation/rejection

5. **Audit Trail**
   ```markdown
   ## Story History

   ### [STORY-123] Implement authentication
   - 2025-12-18 10:00: Created by user@example.com
   - 2025-12-18 11:30: Status changed TODO → IN PROGRESS by claude-agent
   - 2025-12-18 15:45: Status changed IN PROGRESS → DONE by claude-agent
     - Reason: Completed with commit abc123
     - Verification: HMAC-SHA256(...)
   ```

6. **Safety Mechanisms**
   - Rate limiting for agent updates
   - Rollback capability for agent changes
   - Manual override for agent actions
   - Configurable agent permissions

### Acceptance Criteria

- [ ] Agent API defined with clear contracts
- [ ] Verification protocol implemented with cryptographic proofs
- [ ] Hook system allows custom extensions
- [ ] Claude Code integration tested end-to-end
- [ ] Audit trail captures all agent actions
- [ ] Safety mechanisms prevent runaway updates

---

## Backlog Metadata

### Priority Legend
- **P0 - Critical:** Blocking for MVP
- **P1 - High:** Required for full functionality
- **P2 - Medium:** Important but not blocking
- **P3 - Low:** Nice to have, future enhancement

### Effort Estimates
- Effort measured in developer-days
- Assumes single developer with domain knowledge
- Includes design, implementation, testing, documentation

### Status Values
- **Not Started:** Planning phase
- **In Design:** Architecture being designed
- **In Progress:** Implementation underway
- **In Review:** Code review / testing
- **Completed:** Merged and validated
- **Blocked:** Waiting on dependencies

---

## Implementation Sequence

### Phase 1: Foundation (Weeks 1-2)
1. ARCH-SPR-001: SEA Module Structure
2. ARCH-SPR-002: Markdown Schema Design

### Phase 2: Core Logic (Weeks 3-4)
3. ARCH-SPR-003: Sync Algorithm Design
4. ARCH-SPR-007: File Watcher Design

### Phase 3: Integration (Weeks 5-6)
5. ARCH-SPR-004: Tauri IPC Design
6. ARCH-SPR-005: UI State Management

### Phase 4: Validation & Extensions (Weeks 7-8)
7. ARCH-SPR-006: DocScanner Integration
8. ARCH-SPR-008: AI Agent Protocol

---

## Success Metrics

- **Performance:** Sync 1000-item backlog in <1s
- **Reliability:** 99.9% sync accuracy
- **Usability:** <10ms IPC latency for UI operations
- **Maintainability:** <5% cross-layer dependencies
- **Extensibility:** New features via hooks without core changes

---

## Notes

- This backlog focuses on architecture design, not implementation
- Each item should produce design documents, diagrams, and API contracts
- Implementation backlogs will be created after architecture approval
- Cross-reference with `swe-sprint-requirements.md` for feature alignment
