# CodeGuard Backlog

## Priority Levels
- **P0**: Must have for MVP
- **P1**: Should have for v1.0
- **P2**: Nice to have
- **P3**: Future consideration

---

## P0 - MVP Features

### CG-001: Basic Import Analysis
**Description**: Scan TypeScript/JavaScript files for import statements referencing a target file.
**Acceptance Criteria**:
- Detect ES6 imports: `import { X } from './path'`
- Detect default imports: `import X from './path'`
- Detect re-exports: `export { X } from './path'`
- Return list of files with line numbers
**Estimate**: M

### CG-002: Test File Mapping
**Description**: Identify test files associated with a source file.
**Acceptance Criteria**:
- Map `Foo.tsx` to `Foo.test.tsx`, `Foo.spec.tsx`
- Check `__tests__/Foo.tsx` pattern
- Return list of associated test files
**Estimate**: S

### CG-003: Impact Dialog Component
**Description**: Modal dialog showing files that will be affected by a rename/delete.
**Acceptance Criteria**:
- Display list of importing files with line numbers
- Display associated test files
- Checkbox for auto-update imports
- Cancel and Proceed buttons
- Delete variant with warning styling
**Estimate**: M

### CG-004: ProjectExplorer Integration
**Description**: Hook into rename/delete operations to trigger analysis.
**Acceptance Criteria**:
- Intercept handleRename before showing input
- Intercept handleDelete before confirm
- Show dialog if references found
- Proceed directly if no references
**Estimate**: M

### CG-005: Tauri Command Wrappers
**Description**: Create Tauri commands that call swe-codeguard library.
**Acceptance Criteria**:
- `analyze_file_references` command
- Proper error handling and serialization
- Type definitions match frontend expectations
**Estimate**: S

---

## P1 - v1.0 Features

### CG-006: Import Path Updater
**Description**: Automatically update import paths after rename/move.
**Acceptance Criteria**:
- Calculate new relative paths correctly
- Handle both relative and absolute imports
- Preserve import formatting (quotes, semicolons)
- Report success/failure for each file
**Estimate**: L

### CG-007: File Watcher
**Description**: Watch file system for external changes.
**Acceptance Criteria**:
- Use notify crate for cross-platform watching
- Debounce rapid events (100ms)
- Respect gitignore patterns
- Emit Tauri events for changes
**Estimate**: L

### CG-008: External Change Toast
**Description**: Show notification when external change breaks imports.
**Acceptance Criteria**:
- Toast notification with file info
- "Fix Imports" action button
- "Dismiss" option
- Auto-dismiss after 10 seconds
**Estimate**: M

### CG-009: Rust Language Support
**Description**: Add support for Rust use/mod statements.
**Acceptance Criteria**:
- Detect `use crate::path`
- Detect `use super::path`
- Detect `mod name;`
- Handle pub use re-exports
**Estimate**: M

### CG-010: Python Language Support
**Description**: Add support for Python import statements.
**Acceptance Criteria**:
- Detect `import module`
- Detect `from module import name`
- Handle relative imports
**Estimate**: M

---

## P2 - Nice to Have

### CG-011: Go Language Support
**Description**: Add support for Go import statements.
**Acceptance Criteria**:
- Detect `import "path"`
- Detect grouped imports
**Estimate**: S

### CG-012: Java Language Support
**Description**: Add support for Java import statements.
**Acceptance Criteria**:
- Detect `import package.Class;`
- Detect wildcard imports
**Estimate**: S

### CG-013: Problems Panel Integration
**Description**: Show broken imports in Problems panel.
**Acceptance Criteria**:
- Add "Broken Import" diagnostic type
- Click to navigate to file/line
- "Fix" action in context menu
- Clear when fixed
**Estimate**: M

### CG-014: Bulk Fix Action
**Description**: Fix all broken imports at once.
**Acceptance Criteria**:
- "Fix All" button in Problems panel
- Progress indicator for large operations
- Report results
**Estimate**: M

### CG-015: Import Preview
**Description**: Show preview of import changes before applying.
**Acceptance Criteria**:
- Diff view of changes
- Accept/reject individual changes
- Apply selected changes only
**Estimate**: L

### CG-016: Dynamic Import Detection
**Description**: Detect dynamic imports with string literals.
**Acceptance Criteria**:
- Detect `import('./path')`
- Detect `require('./path')`
- Flag as potentially breakable
**Estimate**: M

---

## P3 - Future Consideration

### CG-017: Rename Suggestion
**Description**: Suggest renaming associated test file when source renamed.
**Acceptance Criteria**:
- Detect when test file naming doesn't match
- Offer to rename test file
- Update test file imports

### CG-018: Circular Dependency Warning
**Description**: Warn when operation creates or affects circular imports.
**Acceptance Criteria**:
- Detect circular import chains
- Show warning in dialog
- Explain impact

### CG-019: Cross-Package References
**Description**: Handle monorepo cross-package imports.
**Acceptance Criteria**:
- Understand workspace structure
- Track package.json/Cargo.toml references
- Update package imports

### CG-020: History/Undo
**Description**: Track import changes for potential undo.
**Acceptance Criteria**:
- Store change history
- Offer undo after auto-update
- Integration with git

### CG-021: Configuration
**Description**: User-configurable CodeGuard settings.
**Acceptance Criteria**:
- Enable/disable auto-update default
- Custom test file patterns
- Excluded directories
- Language-specific settings

---

## Story Point Reference
- **S (Small)**: 1-2 hours
- **M (Medium)**: Half day to 1 day
- **L (Large)**: 2-3 days
- **XL (Extra Large)**: 1 week+
