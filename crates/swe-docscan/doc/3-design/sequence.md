# Sequence Diagrams

> **TLDR:** Documents the actual call sequences through the Frontend → Backend → Core layers for all documentation scanning operations, including project scanning, cache management, and configuration.

## Table of Contents

- [Overview](#overview)
- [scan_project_documentation Sequence](#scan_project_documentation-sequence)
- [scan_project_documentation_with_config Sequence](#scan_project_documentation_with_config-sequence)
- [invalidate_documentation_cache Sequence](#invalidate_documentation_cache-sequence)
- [get_documentation_config Sequence](#get_documentation_config-sequence)

## Overview

This document describes the actual call sequences for the swe-docscan SEA module. The module follows the SEA (Service-Event-API) pattern with 5 layers:

- **L5 (Facade)**: `crates/swe-docscan/docscan/src/lib.rs`
- **L4 (Core)**: `crates/swe-docscan/docscan-core/src/`
- **L3 (API)**: `crates/swe-docscan/docscan-api/src/lib.rs`
- **L2 (SPI)**: `crates/swe-docscan/docscan-spi/src/lib.rs`
- **L1 (Common)**: `crates/swe-docscan/docscan-common/src/lib.rs`

## scan_project_documentation Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
gui/frontend/src/           gui/backend/src/                crates/swe-docscan/
components/                 commands/documentation/         docscan-core/src/
documentation/              mod.rs                          service.rs + scanner.rs
DocPanel.tsx
     │                           │                              │
     │ invoke("scan_project_     │                              │
     │ documentation",           │                              │
     │ {project_path})           │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ info!("scan called")         │
     │                           │                              │
     │                           │ DocscanService::new()        │
     │                           │   Creates:                   │
     │                           │   - FileSystemScanner        │
     │                           │   - DocumentationConfig      │
     │                           │     ::default()              │
     │                           │                              │
     │                           │ service.scan_project(        │
     │                           │   &project_path)             │
     │                           ├─────────────────────────────>│
     │                           │                              │
     │                           │                              │ DocscanService::
     │                           │                              │ scan_project()
     │                           │                              │   Delegates to
     │                           │                              │   scan_project_with_
     │                           │                              │   config(path, &self.
     │                           │                              │   config)
     │                           │                              │
     │                           │                              │ Path::new(project_path)
     │                           │                              │
     │                           │                              │ scanner.scan(path,
     │                           │                              │   config)
     │                           │                              │   │
     │                           │                              │   └─> FileSystemScanner
     │                           │                              │       ::scan()
     │                           │                              │
     │                           │                              │ Check cache first:
     │                           │                              │   cache.get(&path_str)
     │                           │                              │   if Some(cached):
     │                           │                              │     return cached
     │                           │                              │
     │                           │                              │ Validate project exists
     │                           │                              │
     │                           │                              │ Create new report:
     │                           │                              │   DocumentationReport
     │                           │                              │   ::new(path_str)
     │                           │                              │
     │                           │                              │ scan_root_files():
     │                           │                              │   For each in
     │                           │                              │   config.root_compulsory:
     │                           │                              │     check_file(
     │                           │                              │       project_path,
     │                           │                              │       rel_path,
     │                           │                              │       validator)
     │                           │                              │       │
     │                           │                              │       └─> Checks existence
     │                           │                              │           Read content
     │                           │                              │           validator.
     │                           │                              │           validate_content()
     │                           │                              │             - has_tldr?
     │                           │                              │             - has_toc?
     │                           │                              │             - section_count
     │                           │                              │
     │                           │                              │ detect_modules():
     │                           │                              │   For module_dir in
     │                           │                              │   config.module_directories:
     │                           │                              │     WalkDir(search_path)
     │                           │                              │     .max_depth(2)
     │                           │                              │     For each entry:
     │                           │                              │       if matches
     │                           │                              │       module_markers:
     │                           │                              │         Add ModuleInfo {
     │                           │                              │           name, path
     │                           │                              │         }
     │                           │                              │   Sort modules by name
     │                           │                              │
     │                           │                              │ For each module:
     │                           │                              │   scan_module(module,
     │                           │                              │     config)
     │                           │                              │     For each in
     │                           │                              │     config.module_
     │                           │                              │     compulsory:
     │                           │                              │       check_file()
     │                           │                              │       -> FileValidation
     │                           │                              │     Build ModuleReport
     │                           │                              │
     │                           │                              │ scan_folder_violations():
     │                           │                              │   Root doc/:
     │                           │                              │     WalkDir(doc_path)
     │                           │                              │     .min_depth(1)
     │                           │                              │     Check each dir:
     │                           │                              │       - Is SDLC folder?
     │                           │                              │       - Is subfolder
     │                           │                              │         allowed?
     │                           │                              │       - Is nesting too
     │                           │                              │         deep?
     │                           │                              │     Create violations:
     │                           │                              │       - OutsideSdlc
     │                           │                              │       - UnauthorizedFolder
     │                           │                              │       - NestedFolder
     │                           │                              │
     │                           │                              │   For each module's doc/:
     │                           │                              │     Same checks
     │                           │                              │     Prefix paths with
     │                           │                              │     module name
     │                           │                              │
     │                           │                              │ report.finalize()
     │                           │                              │   Calculate:
     │                           │                              │   - total_required
     │                           │                              │   - total_present
     │                           │                              │   - total_missing
     │                           │                              │   - overall_compliance
     │                           │                              │   - files_missing_tldr
     │                           │                              │   - files_missing_toc
     │                           │                              │
     │                           │                              │ cache.set(path_str,
     │                           │                              │   report.clone())
     │                           │<─────────────────────────────┤
     │                           │ DocumentationReport          │
     │                           │                              │
     │                           │ Convert to                   │
     │                           │ DocumentationReportDto       │
     │                           │   (serialize timestamps,     │
     │                           │    convert types for         │
     │                           │    frontend)                 │
     │<──────────────────────────┤                              │
     │ DocumentationReportDto {  │                              │
     │   project_path,           │                              │
     │   scan_timestamp,         │                              │
     │   overall_compliance,     │                              │
     │   root_files,             │                              │
     │   modules,                │                              │
     │   total_required,         │                              │
     │   total_present,          │                              │
     │   total_missing,          │                              │
     │   files_missing_tldr,     │                              │
     │   files_missing_toc,      │                              │
     │   folder_violations       │                              │
     │ }                         │                              │
```

**Key Implementation Details:**

1. **Cache Strategy**:
   - Cache checked first before scanning
   - 15-minute TTL (implemented in `ScanCache`)
   - Cache key is project path string

2. **Root Files Scanned**:
   - README.md
   - CHANGELOG.md
   - CONTRIBUTING.md
   - LICENSE
   - doc/index.md

3. **Module Detection**:
   - Searches in `crates/`, `packages/`, `modules/`
   - Markers: `Cargo.toml`, `package.json`, `go.mod`, `pom.xml`, `build.gradle`
   - Max depth: 2 levels
   - Skips workspace root markers

4. **Module Files Scanned** (per module):
   - README.md
   - doc/0-meta/overview.md
   - doc/1-requirements/requirements.md
   - doc/2-architecture/architecture.md
   - doc/3-design/design.md
   - doc/4-development/development.md
   - doc/5-testing/testing.md
   - doc/6-deployment/deployment.md
   - doc/7-operations/operations.md
   - doc/8-maintenance/maintenance.md

5. **Content Validation** (`MarkdownValidator`):
   - TLDR: Checks for `> **TLDR:**` pattern
   - TOC: Checks for `## Table of Contents` or `## Contents`
   - Sections: Counts `##` headers

6. **Folder Validation**:
   - SDLC folders: 0-meta through 8-maintenance
   - Allowed subfolders: adr, guides, diagrams, examples, api, architecture, patterns, metrics, scripts, templates
   - Checks nesting depth (max 2 levels)

## scan_project_documentation_with_config Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
gui/frontend/src/           gui/backend/src/                crates/swe-docscan/
components/                 commands/documentation/         docscan-core/src/
documentation/              mod.rs                          service.rs
DocPanel.tsx
     │                           │                              │
     │ invoke("scan_project_     │                              │
     │ documentation_with_       │                              │
     │ config", {project_path,   │                              │
     │ config})                  │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ info!("scan with config")    │
     │                           │                              │
     │                           │ DocscanService::new()        │
     │                           │                              │
     │                           │ service.scan_project_        │
     │                           │ with_config(                 │
     │                           │   &project_path,             │
     │                           │   &config)                   │
     │                           ├─────────────────────────────>│
     │                           │                              │
     │                           │                              │ scanner.scan(path,
     │                           │                              │   config)
     │                           │                              │
     │                           │                              │ (Same scanning process
     │                           │                              │  as above, but uses
     │                           │                              │  custom config instead
     │                           │                              │  of default)
     │                           │<─────────────────────────────┤
     │                           │ DocumentationReport          │
     │<──────────────────────────┤                              │
     │ DocumentationReportDto    │                              │
```

**Key Implementation Details:**
- Allows custom configuration override
- Custom config can modify:
  - `root_compulsory`: List of required root files
  - `module_compulsory`: List of required module files
  - `module_directories`: Where to search for modules
  - `module_markers`: Files that indicate a module
  - `sdlc_folders`: Allowed SDLC folder names
  - `allowed_subfolders`: Allowed subfolder names
  - `validate_folders`: Enable/disable folder validation

## invalidate_documentation_cache Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
gui/frontend/src/           gui/backend/src/                crates/swe-docscan/
components/                 commands/documentation/         docscan-core/src/
documentation/              mod.rs                          scanner.rs
DocPanel.tsx
     │                           │                              │
     │ invoke("invalidate_       │                              │
     │ documentation_cache",     │                              │
     │ {project_path})           │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ info!("invalidate cache")    │
     │                           │                              │
     │                           │ DocscanService::new()        │
     │                           │                              │
     │                           │ service.invalidate_cache(    │
     │                           │   &project_path)             │
     │                           ├─────────────────────────────>│
     │                           │                              │
     │                           │                              │ scanner.invalidate_
     │                           │                              │ cache(
     │                           │                              │   Path::new(
     │                           │                              │     project_path))
     │                           │                              │   │
     │                           │                              │   └─> cache.invalidate(
     │                           │                              │         &path_str)
     │                           │                              │
     │                           │                              │ ScanCache::invalidate():
     │                           │                              │   cache.write().await
     │                           │                              │   cache.remove(key)
     │                           │<─────────────────────────────┤
     │                           │ ()                           │
     │<──────────────────────────┤                              │
     │ Success                   │                              │
```

**Key Implementation Details:**
- Cache is `Arc<RwLock<HashMap<String, CachedReport>>>`
- CachedReport contains:
  - `report: DocumentationReport`
  - `cached_at: Instant`
- Cache uses write lock for invalidation
- Next scan will bypass cache and perform fresh scan

## get_documentation_config Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
gui/frontend/src/           gui/backend/src/                crates/swe-docscan/
components/                 commands/documentation/         docscan-common/src/
documentation/              mod.rs                          config.rs
DocPanel.tsx
     │                           │                              │
     │ invoke("get_              │                              │
     │ documentation_config")    │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ DocumentationConfig          │
     │                           │ ::default()                  │
     │                           │   │                          │
     │                           │   └─> Creates config with:   │
     │                           │       root_compulsory: [     │
     │                           │         "README.md",         │
     │                           │         "CHANGELOG.md",      │
     │                           │         ...                  │
     │                           │       ]                      │
     │                           │       module_compulsory: [   │
     │                           │         "README.md",         │
     │                           │         "doc/0-meta/         │
     │                           │          overview.md",       │
     │                           │         ...                  │
     │                           │       ]                      │
     │                           │       module_directories: [  │
     │                           │         "crates",            │
     │                           │         "packages",          │
     │                           │         "modules"            │
     │                           │       ]                      │
     │                           │       module_markers: [      │
     │                           │         "Cargo.toml",        │
     │                           │         "package.json",      │
     │                           │         ...                  │
     │                           │       ]                      │
     │                           │       sdlc_folders: [        │
     │                           │         "0-meta",            │
     │                           │         "1-requirements",    │
     │                           │         ...                  │
     │                           │       ]                      │
     │                           │       allowed_subfolders: [  │
     │                           │         "adr",               │
     │                           │         "guides",            │
     │                           │         ...                  │
     │                           │       ]                      │
     │                           │       validate_folders: true │
     │<──────────────────────────┤                              │
     │ DocumentationConfig       │                              │
```

**Key Implementation Details:**
- Synchronous operation (no async)
- Returns default configuration
- Frontend can use this to:
  - Display expected documentation structure
  - Validate user input
  - Show customization options
  - Display folder structure rules

## Internal Scanner Flow

The `FileSystemScanner` orchestrates several internal components:

```
FileSystemScanner
     │
     ├─> ScanCache (15-minute TTL)
     │   - get(project_path) -> Option<Report>
     │   - set(project_path, report)
     │   - invalidate(project_path)
     │
     ├─> MarkdownValidator
     │   - validate_content(content) -> (has_tldr, has_toc, section_count)
     │   - Regex patterns for TLDR and TOC
     │
     ├─> ModuleDetector trait
     │   - detect_modules(path, config) -> Vec<ModuleInfo>
     │   - Uses walkdir for file system traversal
     │
     ├─> FileChecker trait
     │   - check_file(base, rel_path, validator) -> FileValidation
     │   - Reads file content
     │   - Delegates validation to MarkdownValidator
     │
     └─> DocumentationScanner trait
         - scan(path, config) -> DocumentationReport
         - Orchestrates full scan process
         - Manages cache
         - Builds comprehensive report
```

## Data Flow Summary

1. **Request** → Frontend invokes Tauri command
2. **Backend** → Creates service instance, calls API method
3. **Service** → Delegates to scanner with config
4. **Scanner** → Checks cache, detects modules, scans files
5. **Validator** → Validates markdown content (TLDR, TOC)
6. **Report** → Aggregates results, calculates compliance
7. **Cache** → Stores report for future requests
8. **Response** → Converts to DTO, returns to frontend
9. **Frontend** → Displays compliance dashboard
