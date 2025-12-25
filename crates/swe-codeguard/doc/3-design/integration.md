# CodeGuard Integration Guide

## Overview

This guide explains how to integrate swe-codeguard with the SWE Studio backend (Rust/Tauri) and frontend (React/TypeScript).

## Backend Integration

### 1. Add Dependency

In `gui/backend/Cargo.toml`:

```toml
[dependencies]
swe-codeguard = { path = "../../crates/swe-codeguard" }
```

### 2. Create Command Module

Create `gui/backend/src/commands/codeguard/mod.rs`:

```rust
use swe_codeguard::{
    analyzer::{analyze_references, ImpactAnalysis},
    updater::{update_imports, UpdateResult},
    watcher::{FileWatcher, FileChangeEvent},
};
use tauri::{AppHandle, Emitter, Manager};
use std::sync::Mutex;
use once_cell::sync::Lazy;

// Global watcher state
static FILE_WATCHER: Lazy<Mutex<Option<FileWatcher>>> = Lazy::new(|| Mutex::new(None));

#[tauri::command]
pub async fn analyze_file_references(
    root: String,
    target_path: String,
) -> Result<ImpactAnalysis, String> {
    analyze_references(&root, &target_path)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn codeguard_update_imports(
    root: String,
    old_path: String,
    new_path: String,
    affected_files: Vec<String>,
) -> Result<UpdateResult, String> {
    update_imports(&root, &old_path, &new_path, &affected_files)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn start_file_watcher(
    app: AppHandle,
    root: String,
) -> Result<(), String> {
    let (watcher, mut rx) = FileWatcher::new(&root)
        .map_err(|e| e.to_string())?;

    // Store watcher
    {
        let mut guard = FILE_WATCHER.lock().unwrap();
        *guard = Some(watcher);
    }

    // Spawn event forwarding task
    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(event) = rx.recv().await {
            if let Err(e) = app_clone.emit("codeguard-file-changed", &event) {
                tracing::error!("Failed to emit file change event: {}", e);
            }
        }
    });

    Ok(())
}

#[tauri::command]
pub async fn stop_file_watcher() -> Result<(), String> {
    let mut guard = FILE_WATCHER.lock().unwrap();
    *guard = None; // Dropping stops the watcher
    Ok(())
}
```

### 3. Register Commands

In `gui/backend/src/main.rs`:

```rust
mod commands;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            // ... existing commands ...
            commands::codeguard::analyze_file_references,
            commands::codeguard::codeguard_update_imports,
            commands::codeguard::start_file_watcher,
            commands::codeguard::stop_file_watcher,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### 4. Export Module

In `gui/backend/src/commands/mod.rs`:

```rust
pub mod codeguard;
```

## Frontend Integration

### 1. Create Store

Create `gui/frontend/src/stores/codeGuardStore.ts`:

```typescript
import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import { listen, UnlistenFn } from '@tauri-apps/api/event';

interface FileReference {
  sourceFile: string;
  line: number;
  importStatement: string;
  referenceType: string;
}

interface ImpactAnalysis {
  importingFiles: FileReference[];
  testFiles: string[];
  totalAffected: number;
}

interface PendingOperation {
  type: 'rename' | 'move' | 'delete';
  sourcePath: string;
  targetPath?: string;
  impact: ImpactAnalysis | null;
}

interface FileChangeEvent {
  eventType: string;
  path: string;
  newPath?: string;
}

interface CodeGuardState {
  pendingOperation: PendingOperation | null;
  isAnalyzing: boolean;
  showConfirmDialog: boolean;
  autoUpdateImports: boolean;
  brokenImports: FileReference[];

  // Actions
  analyzeImpact: (path: string, operation: 'rename' | 'move' | 'delete', newPath?: string) => Promise<void>;
  confirmOperation: () => Promise<void>;
  cancelOperation: () => void;
  setAutoUpdateImports: (value: boolean) => void;
  handleExternalChange: (event: FileChangeEvent) => Promise<void>;
  fixBrokenImports: () => Promise<void>;
  startWatcher: (root: string) => Promise<void>;
  stopWatcher: () => Promise<void>;
}

export const useCodeGuardStore = create<CodeGuardState>((set, get) => ({
  pendingOperation: null,
  isAnalyzing: false,
  showConfirmDialog: false,
  autoUpdateImports: true,
  brokenImports: [],

  analyzeImpact: async (path, operation, newPath) => {
    set({ isAnalyzing: true });

    try {
      const rootPath = useProjectStore.getState().rootPath;
      const analysis = await invoke<ImpactAnalysis>('analyze_file_references', {
        root: rootPath,
        targetPath: path,
      });

      if (analysis.totalAffected > 0) {
        set({
          pendingOperation: { type: operation, sourcePath: path, targetPath: newPath, impact: analysis },
          showConfirmDialog: true,
        });
      } else {
        set({ pendingOperation: { type: operation, sourcePath: path, targetPath: newPath, impact: null } });
        // Proceed directly - no references found
      }
    } catch (error) {
      console.error('Failed to analyze impact:', error);
    } finally {
      set({ isAnalyzing: false });
    }
  },

  confirmOperation: async () => {
    const { pendingOperation, autoUpdateImports } = get();
    if (!pendingOperation) return;

    // Execute the operation (handled by caller)
    // If auto-update enabled and operation is rename/move, update imports
    if (autoUpdateImports && pendingOperation.type !== 'delete' && pendingOperation.targetPath) {
      const rootPath = useProjectStore.getState().rootPath;
      const affectedFiles = pendingOperation.impact?.importingFiles.map(f => f.sourceFile) || [];

      await invoke('codeguard_update_imports', {
        root: rootPath,
        oldPath: pendingOperation.sourcePath,
        newPath: pendingOperation.targetPath,
        affectedFiles,
      });
    }

    set({ pendingOperation: null, showConfirmDialog: false });
  },

  cancelOperation: () => {
    set({ pendingOperation: null, showConfirmDialog: false });
  },

  setAutoUpdateImports: (value) => {
    set({ autoUpdateImports: value });
  },

  handleExternalChange: async (event) => {
    if (event.eventType === 'Renamed' || event.eventType === 'Deleted') {
      const rootPath = useProjectStore.getState().rootPath;
      const analysis = await invoke<ImpactAnalysis>('analyze_file_references', {
        root: rootPath,
        targetPath: event.path,
      });

      if (analysis.totalAffected > 0) {
        set({ brokenImports: analysis.importingFiles });
        // Show toast notification
      }
    }
  },

  fixBrokenImports: async () => {
    // Implementation for fixing broken imports from external changes
  },

  startWatcher: async (root) => {
    await invoke('start_file_watcher', { root });
  },

  stopWatcher: async () => {
    await invoke('stop_file_watcher');
  },
}));

// Import project store for root path
import { useProjectStore } from './projectStore';
```

### 2. Create Dialog Component

Create `gui/frontend/src/components/codeguard/ImportImpactDialog.tsx`:

```typescript
import { AlertTriangle, File, X, Check } from 'lucide-react';
import { useCodeGuardStore } from '../../stores/codeGuardStore';

export function ImportImpactDialog() {
  const {
    showConfirmDialog,
    pendingOperation,
    autoUpdateImports,
    setAutoUpdateImports,
    confirmOperation,
    cancelOperation,
  } = useCodeGuardStore();

  if (!showConfirmDialog || !pendingOperation?.impact) return null;

  const { type, sourcePath, impact } = pendingOperation;
  const fileName = sourcePath.split('/').pop();

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50">
      <div className="bg-surface rounded-lg shadow-xl w-[500px] max-h-[80vh] flex flex-col">
        {/* Header */}
        <div className="p-4 border-b border-border flex items-center gap-3">
          <AlertTriangle className="text-yellow-500" size={24} />
          <h2 className="text-lg font-semibold">File Change Warning</h2>
          <button onClick={cancelOperation} className="ml-auto p-1 hover:bg-surface-hover rounded">
            <X size={18} />
          </button>
        </div>

        {/* Content */}
        <div className="p-4 flex-1 overflow-auto">
          <p className="mb-4">
            You are about to <strong>{type}</strong> <code>{fileName}</code>
          </p>

          <p className="text-text-muted mb-2">
            This file is referenced by {impact.totalAffected} file(s):
          </p>

          {/* Importing files */}
          <div className="mb-4">
            <h3 className="font-medium mb-2">Imports ({impact.importingFiles.length})</h3>
            <div className="bg-input-bg rounded p-2 max-h-40 overflow-auto">
              {impact.importingFiles.map((ref, i) => (
                <div key={i} className="flex items-center gap-2 py-1 text-sm">
                  <File size={14} className="text-text-muted" />
                  <span>{ref.sourceFile}</span>
                  <span className="text-text-muted">:{ref.line}</span>
                </div>
              ))}
            </div>
          </div>

          {/* Test files */}
          {impact.testFiles.length > 0 && (
            <div className="mb-4">
              <h3 className="font-medium mb-2">Test Files ({impact.testFiles.length})</h3>
              <div className="bg-input-bg rounded p-2">
                {impact.testFiles.map((file, i) => (
                  <div key={i} className="flex items-center gap-2 py-1 text-sm">
                    <File size={14} className="text-green-500" />
                    <span>{file}</span>
                  </div>
                ))}
              </div>
            </div>
          )}

          {/* Auto-update option (only for rename/move) */}
          {type !== 'delete' && (
            <label className="flex items-center gap-2 cursor-pointer">
              <input
                type="checkbox"
                checked={autoUpdateImports}
                onChange={(e) => setAutoUpdateImports(e.target.checked)}
                className="rounded"
              />
              <span>Auto-update import paths</span>
            </label>
          )}
        </div>

        {/* Footer */}
        <div className="p-4 border-t border-border flex justify-end gap-2">
          <button
            onClick={cancelOperation}
            className="px-4 py-2 border border-border rounded hover:bg-surface-hover"
          >
            Cancel
          </button>
          <button
            onClick={confirmOperation}
            className={`px-4 py-2 rounded flex items-center gap-2 ${
              type === 'delete'
                ? 'bg-red-600 hover:bg-red-700 text-white'
                : 'bg-accent hover:bg-accent-hover text-white'
            }`}
          >
            <Check size={16} />
            {type === 'delete' ? 'Delete Anyway' : 'Proceed'}
          </button>
        </div>
      </div>
    </div>
  );
}
```

### 3. Integrate with ProjectExplorer

In `gui/frontend/src/components/project_explorer/ProjectExplorer.tsx`:

```typescript
import { useCodeGuardStore } from '../../stores/codeGuardStore';
import { ImportImpactDialog } from '../codeguard/ImportImpactDialog';

// In the component:
const { analyzeImpact, pendingOperation, showConfirmDialog } = useCodeGuardStore();

// Modify handleRename:
const handleRename = async (node: FileNode) => {
  setContextMenu({ ...contextMenu, visible: false });
  await analyzeImpact(node.path, 'rename');

  // If no dialog shown (no references), proceed with rename
  if (!useCodeGuardStore.getState().showConfirmDialog) {
    // Show rename input as usual
  }
};

// Modify handleDelete:
const handleDelete = async (node: FileNode) => {
  setContextMenu({ ...contextMenu, visible: false });
  await analyzeImpact(node.path, 'delete');

  // If no dialog shown (no references), proceed with simple confirm
  if (!useCodeGuardStore.getState().showConfirmDialog) {
    const confirmed = window.confirm(`Delete "${node.name}"?`);
    if (confirmed) {
      // ... delete logic
    }
  }
};

// In JSX, add the dialog:
return (
  <div>
    {/* ... existing content ... */}
    <ImportImpactDialog />
  </div>
);
```

### 4. Start Watcher on Project Open

In `gui/frontend/src/App.tsx`:

```typescript
import { useCodeGuardStore } from './stores/codeGuardStore';
import { listen } from '@tauri-apps/api/event';

// In useEffect for project changes:
useEffect(() => {
  if (rootPath) {
    // Start file watcher
    useCodeGuardStore.getState().startWatcher(rootPath);

    // Listen for file change events
    const unlisten = listen('codeguard-file-changed', (event) => {
      useCodeGuardStore.getState().handleExternalChange(event.payload);
    });

    return () => {
      useCodeGuardStore.getState().stopWatcher();
      unlisten.then(fn => fn());
    };
  }
}, [rootPath]);
```

## Testing

### Backend Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_analyze_typescript_imports() {
        let dir = tempdir().unwrap();
        // Create test files...

        let analysis = analyze_references(
            dir.path().to_str().unwrap(),
            dir.path().join("Button.tsx").to_str().unwrap(),
        ).unwrap();

        assert_eq!(analysis.importing_files.len(), 2);
    }
}
```

### Frontend Tests

```typescript
// E2E test
test('shows impact dialog on rename with references', async ({ page }) => {
  await page.locator('[data-testid="activity-files"]').click();
  await page.locator('[data-testid="tree-file"]').first().click({ button: 'right' });
  await page.getByText('Rename').click();

  // Should show impact dialog if file has references
  await expect(page.getByText('File Change Warning')).toBeVisible();
});
```
