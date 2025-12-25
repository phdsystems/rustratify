# CodeGuard Sequence Diagrams

## 1. File Rename with Impact Analysis

```mermaid
sequenceDiagram
    participant User
    participant ProjectExplorer
    participant CodeGuardStore
    participant TauriBackend
    participant SweCodeguard
    participant ImportImpactDialog

    User->>ProjectExplorer: Right-click → Rename
    ProjectExplorer->>CodeGuardStore: analyzeImpact(path, 'rename')
    CodeGuardStore->>CodeGuardStore: setIsAnalyzing(true)
    CodeGuardStore->>TauriBackend: invoke('analyze_file_references')
    TauriBackend->>SweCodeguard: analyze_references(root, target)
    SweCodeguard->>SweCodeguard: scan_imports()
    SweCodeguard->>SweCodeguard: find_test_files()
    SweCodeguard-->>TauriBackend: ImpactAnalysis
    TauriBackend-->>CodeGuardStore: ImpactAnalysis

    alt No references found
        CodeGuardStore->>ProjectExplorer: proceed directly
        ProjectExplorer->>User: Show rename input
    else References found
        CodeGuardStore->>ImportImpactDialog: show(analysis)
        ImportImpactDialog->>User: Display affected files

        alt User confirms
            User->>ImportImpactDialog: Click "Proceed"
            ImportImpactDialog->>CodeGuardStore: confirmOperation()
            CodeGuardStore->>TauriBackend: invoke('rename_path')

            opt Auto-update enabled
                CodeGuardStore->>TauriBackend: invoke('update_imports')
                TauriBackend->>SweCodeguard: update_imports()
                SweCodeguard-->>TauriBackend: UpdateResult
            end

            TauriBackend-->>CodeGuardStore: Success
            CodeGuardStore->>ProjectExplorer: refreshFileTree()
        else User cancels
            User->>ImportImpactDialog: Click "Cancel"
            ImportImpactDialog->>CodeGuardStore: cancelOperation()
            CodeGuardStore->>CodeGuardStore: clear pendingOperation
        end
    end
```

## 2. File Delete with Warning

```mermaid
sequenceDiagram
    participant User
    participant ProjectExplorer
    participant CodeGuardStore
    participant TauriBackend
    participant ImportImpactDialog

    User->>ProjectExplorer: Right-click → Delete
    ProjectExplorer->>CodeGuardStore: analyzeImpact(path, 'delete')
    CodeGuardStore->>TauriBackend: invoke('analyze_file_references')
    TauriBackend-->>CodeGuardStore: ImpactAnalysis

    alt No references
        CodeGuardStore->>ProjectExplorer: proceed with simple confirm
        ProjectExplorer->>User: window.confirm("Delete file?")
        User->>ProjectExplorer: Confirm
        ProjectExplorer->>TauriBackend: invoke('delete_path')
    else Has references
        CodeGuardStore->>ImportImpactDialog: show(analysis)
        ImportImpactDialog->>User: "This will break N imports"

        alt User proceeds anyway
            User->>ImportImpactDialog: Click "Delete Anyway"
            ImportImpactDialog->>TauriBackend: invoke('delete_path')
            TauriBackend-->>CodeGuardStore: Success
            Note over CodeGuardStore: Broken imports now exist
        else User cancels
            User->>ImportImpactDialog: Click "Cancel"
        end
    end
```

## 3. External File Change Detection

```mermaid
sequenceDiagram
    participant Terminal
    participant FileSystem
    participant NotifyCrate
    participant FileWatcher
    participant TauriBackend
    participant Frontend
    participant BrokenImportToast
    participant ProblemsPanel

    Terminal->>FileSystem: mv old.ts new.ts
    FileSystem->>NotifyCrate: inotify/FSEvents event
    NotifyCrate->>FileWatcher: RawEvent
    FileWatcher->>FileWatcher: debounce(100ms)
    FileWatcher->>FileWatcher: filter(gitignore)
    FileWatcher->>TauriBackend: FileChangeEvent::Renamed
    TauriBackend->>Frontend: emit('codeguard-file-changed')
    Frontend->>Frontend: codeGuardStore.handleExternalChange()
    Frontend->>TauriBackend: invoke('analyze_file_references', oldPath)
    TauriBackend-->>Frontend: ImpactAnalysis

    alt Has broken imports
        Frontend->>BrokenImportToast: show("File moved externally")
        Frontend->>ProblemsPanel: addBrokenImport(files)

        opt User clicks "Fix imports"
            User->>BrokenImportToast: Click "Fix"
            BrokenImportToast->>TauriBackend: invoke('update_imports')
            TauriBackend-->>Frontend: Success
            Frontend->>BrokenImportToast: hide()
            Frontend->>ProblemsPanel: removeBrokenImport()
        end
    end
```

## 4. Import Path Update Flow

```mermaid
sequenceDiagram
    participant CodeGuardStore
    participant TauriBackend
    participant Updater
    participant FileSystem

    CodeGuardStore->>TauriBackend: invoke('update_imports', {old, new, files})
    TauriBackend->>Updater: update_imports(root, old, new, files)

    loop For each affected file
        Updater->>Updater: transform_import_path(old, new, from_file)
        Note over Updater: Calculate new relative path
        Updater->>FileSystem: read_file(path)
        FileSystem-->>Updater: content
        Updater->>Updater: apply_replacements(content, changes)
        Updater->>FileSystem: write_file(path, new_content)
    end

    Updater-->>TauriBackend: UpdateResult { files_updated, errors }
    TauriBackend-->>CodeGuardStore: UpdateResult
```

## 5. File Watcher Lifecycle

```mermaid
sequenceDiagram
    participant App
    participant TauriBackend
    participant FileWatcher
    participant NotifyCrate

    App->>TauriBackend: Project opened
    TauriBackend->>TauriBackend: invoke('start_file_watcher', root)
    TauriBackend->>FileWatcher: FileWatcher::new(root)
    FileWatcher->>NotifyCrate: RecommendedWatcher::new()
    FileWatcher->>NotifyCrate: watcher.watch(root, Recursive)
    Note over FileWatcher: Watching started

    loop While project open
        NotifyCrate-->>FileWatcher: File events
        FileWatcher->>TauriBackend: FileChangeEvent
        TauriBackend->>App: emit('codeguard-file-changed')
    end

    App->>TauriBackend: Project closed
    TauriBackend->>TauriBackend: invoke('stop_file_watcher')
    TauriBackend->>FileWatcher: drop(watcher)
    FileWatcher->>NotifyCrate: watcher.unwatch(root)
    Note over FileWatcher: Watching stopped
```

## 6. Test File Mapping

```mermaid
sequenceDiagram
    participant Analyzer
    participant FileSystem

    Analyzer->>Analyzer: find_test_files("src/Button.tsx")

    Note over Analyzer: Check common patterns

    Analyzer->>FileSystem: exists("src/Button.test.tsx")?
    FileSystem-->>Analyzer: true

    Analyzer->>FileSystem: exists("src/Button.spec.tsx")?
    FileSystem-->>Analyzer: false

    Analyzer->>FileSystem: exists("src/__tests__/Button.tsx")?
    FileSystem-->>Analyzer: false

    Analyzer->>FileSystem: exists("tests/Button.test.tsx")?
    FileSystem-->>Analyzer: false

    Analyzer-->>Analyzer: ["src/Button.test.tsx"]
```
