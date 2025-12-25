# CodeGuard User Workflows

## Workflow 1: Rename File in ProjectExplorer

### Scenario
Developer wants to rename `Button.tsx` to `PrimaryButton.tsx`.

### Steps

1. **User Action**: Right-click `Button.tsx` → Select "Rename"

2. **CodeGuard Analysis**:
   - System scans project for files importing `Button.tsx`
   - Finds 5 files with imports:
     - `src/App.tsx`
     - `src/pages/Home.tsx`
     - `src/pages/Settings.tsx`
     - `src/components/index.ts`
     - `src/components/Button.test.tsx`

3. **Dialog Display**:
   ```
   ┌─────────────────────────────────────────┐
   │ ⚠️  File Change Warning                 │
   ├─────────────────────────────────────────┤
   │ You are about to rename Button.tsx      │
   │                                         │
   │ This file is referenced by 5 files:     │
   │                                         │
   │ Imports (4):                            │
   │  📄 src/App.tsx:3                       │
   │  📄 src/pages/Home.tsx:5                │
   │  📄 src/pages/Settings.tsx:2            │
   │  📄 src/components/index.ts:7           │
   │                                         │
   │ Test Files (1):                         │
   │  🧪 src/components/Button.test.tsx      │
   │                                         │
   │ [✓] Auto-update import paths            │
   ├─────────────────────────────────────────┤
   │              [Cancel] [Proceed]         │
   └─────────────────────────────────────────┘
   ```

4. **User Decision**:
   - **Option A**: Click "Proceed" with auto-update enabled
     - File renamed to `PrimaryButton.tsx`
     - All 4 import statements updated automatically
     - Test file association noted but not renamed
   - **Option B**: Click "Proceed" with auto-update disabled
     - File renamed
     - Imports become broken (user's responsibility)
   - **Option C**: Click "Cancel"
     - No changes made

5. **Result** (if proceeded with auto-update):
   ```typescript
   // Before in App.tsx
   import { Button } from './components/Button';

   // After in App.tsx
   import { Button } from './components/PrimaryButton';
   ```

---

## Workflow 2: Delete File with References

### Scenario
Developer wants to delete an unused utility file, but it's actually still imported.

### Steps

1. **User Action**: Right-click `utils/deprecated.ts` → Select "Delete"

2. **CodeGuard Analysis**:
   - Finds 2 files still importing this utility
   - No associated test files

3. **Dialog Display**:
   ```
   ┌─────────────────────────────────────────┐
   │ ⚠️  File Change Warning                 │
   ├─────────────────────────────────────────┤
   │ You are about to delete deprecated.ts   │
   │                                         │
   │ ⚠️ This will BREAK 2 imports:           │
   │                                         │
   │  📄 src/services/api.ts:12              │
   │     import { oldHelper } from '../...   │
   │                                         │
   │  📄 src/utils/index.ts:3                │
   │     export * from './deprecated';       │
   │                                         │
   ├─────────────────────────────────────────┤
   │           [Cancel] [Delete Anyway]      │
   └─────────────────────────────────────────┘
   ```

4. **User Decision**:
   - Realizes the file is still in use
   - Clicks "Cancel"
   - Investigates usages before deciding

---

## Workflow 3: Move File to Different Directory

### Scenario
Developer reorganizes code by moving `Header.tsx` from `components/` to `components/layout/`.

### Steps

1. **User Action**: Drag `Header.tsx` to `components/layout/` folder

2. **CodeGuard Analysis**:
   - Detects move operation
   - Scans for imports of the old path

3. **Dialog Display**:
   ```
   ┌─────────────────────────────────────────┐
   │ ⚠️  File Change Warning                 │
   ├─────────────────────────────────────────┤
   │ Moving Header.tsx to components/layout/ │
   │                                         │
   │ 3 imports will need updating:           │
   │                                         │
   │  📄 src/App.tsx:2                       │
   │     './components/Header'               │
   │     → './components/layout/Header'      │
   │                                         │
   │  📄 src/pages/Dashboard.tsx:4           │
   │  📄 src/pages/Profile.tsx:3             │
   │                                         │
   │ [✓] Auto-update import paths            │
   ├─────────────────────────────────────────┤
   │              [Cancel] [Proceed]         │
   └─────────────────────────────────────────┘
   ```

4. **Automatic Update**:
   - Import paths recalculated based on new location
   - Relative paths preserved where possible

---

## Workflow 4: External File Rename (Terminal)

### Scenario
Developer renames a file using the terminal while SWE Studio is open.

### Steps

1. **External Action**:
   ```bash
   mv src/utils/helpers.ts src/utils/stringHelpers.ts
   ```

2. **File Watcher Detection**:
   - `notify` crate detects rename event
   - Event debounced (100ms)
   - Analyzed for import impact

3. **Toast Notification**:
   ```
   ┌─────────────────────────────────────────┐
   │ 📁 File renamed externally              │
   │                                         │
   │ helpers.ts → stringHelpers.ts           │
   │ 4 files have broken imports             │
   │                                         │
   │              [Dismiss] [Fix Imports]    │
   └─────────────────────────────────────────┘
   ```

4. **Problems Panel Entry**:
   - New entry added: "Broken import: helpers.ts"
   - Click to see affected files
   - "Fix" action available

5. **User Clicks "Fix Imports"**:
   - All import paths updated automatically
   - Toast dismissed
   - Problems panel entry removed

---

## Workflow 5: Git Branch Switch with Moved Files

### Scenario
Developer switches to a branch where file structure is different.

### Steps

1. **User Action**: `git checkout feature/restructure`

2. **File Watcher Detection**:
   - Multiple file events detected
   - Debounced and deduplicated
   - Analyzed for broken imports

3. **Notification** (if imports broken):
   ```
   ┌─────────────────────────────────────────┐
   │ 📁 Multiple files changed               │
   │                                         │
   │ Branch switch detected file changes     │
   │ 12 potential broken imports             │
   │                                         │
   │            [Dismiss] [View Details]     │
   └─────────────────────────────────────────┘
   ```

4. **Problems Panel**:
   - Lists all broken imports
   - Grouped by file
   - Bulk "Fix All" action available

---

## Workflow 6: No References Found

### Scenario
Developer renames a file that isn't imported anywhere.

### Steps

1. **User Action**: Right-click `README.md` → "Rename"

2. **CodeGuard Analysis**:
   - Scans for references
   - Finds none

3. **Direct Proceed**:
   - No dialog shown
   - Inline rename input appears immediately
   - User types new name and presses Enter

---

## Workflow 7: Rust Module Rename

### Scenario
Developer renames a Rust module.

### Steps

1. **User Action**: Rename `src/utils/parser.rs` to `src/utils/json_parser.rs`

2. **CodeGuard Analysis**:
   - Detects Rust file
   - Scans for `use` and `mod` statements
   - Finds:
     ```rust
     // src/utils/mod.rs
     mod parser;
     pub use parser::Parser;

     // src/main.rs
     use utils::parser::Parser;
     ```

3. **Dialog Display**:
   - Shows 2 Rust references
   - Auto-update will change `mod parser` to `mod json_parser`
   - Updates `use` paths

---

## Error Scenarios

### Scenario A: Large Project Timeout

1. Project has 50,000+ files
2. Analysis takes too long
3. Show progress indicator with cancel option
4. Option to proceed without full analysis

### Scenario B: Permission Denied

1. User tries to rename protected file
2. OS denies permission
3. Show error with explanation
4. No import updates attempted

### Scenario C: Circular Import Detection

1. File A imports B, B imports A
2. Both shown in impact analysis
3. Warning about circular dependency
4. Proceed still allowed
