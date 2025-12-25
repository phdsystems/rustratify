# Documentation Scanner Data Flow Architecture

**TLDR:** This document describes the complete data flow architecture for the swe-docscan module, showing how documentation compliance scanning requests flow from the frontend through Tauri backend to the SEA-layered core implementation, including file validation, module detection, and SDLC folder structure enforcement.

## Table of Contents

- [Overview](#overview)
- [Layer Architecture](#layer-architecture)
- [Data Flow Diagram](#data-flow-diagram)
- [Frontend Layer](#frontend-layer)
- [Backend Layer](#backend-layer)
- [Core Layer (SEA Pattern)](#core-layer-sea-pattern)
- [Scanning Pipeline](#scanning-pipeline)
- [Validation Flow](#validation-flow)
- [Module Detection Flow](#module-detection-flow)
- [Folder Validation Flow](#folder-validation-flow)
- [Caching Mechanism](#caching-mechanism)
- [Data Transformations](#data-transformations)
- [File References](#file-references)

## Overview

The documentation scanner follows a three-tier architecture with caching for performance:

1. **Frontend** - React UI displaying documentation compliance reports
2. **Backend** - Tauri command handlers exposing scan functionality
3. **Core** - SEA-patterned implementation with file system scanning and validation

## Layer Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                         FRONTEND                                     │
│                    gui/frontend/src/                                 │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐                  │
│  │ components/ │  │   stores/   │  │   hooks/    │                  │
│  │ (docs UI)   │  │ docStore.ts │  │ useTauri()  │                  │
│  └─────────────┘  └─────────────┘  └─────────────┘                  │
└─────────────────────────────────────────────────────────────────────┘
                           │ Tauri IPC
                           │ Commands: scan_project_documentation
                           │ Returns: DocumentationReportDto
┌──────────────────────────┼──────────────────────────────────────────┐
│                         BACKEND                                      │
│                    gui/backend/src/commands/documentation/           │
│  ┌──────────────────────────────────────────────────────┐            │
│  │  Tauri Command Handlers                              │            │
│  │  - scan_project_documentation(path) -> ReportDto    │            │
│  │  - scan_project_documentation_with_config(...)       │            │
│  │  - invalidate_documentation_cache(path) -> ()        │            │
│  │  - get_documentation_config() -> Config              │            │
│  └──────────────────────────────────────────────────────┘            │
│                           │                                          │
│                           │ DocscanService::new()                    │
│                           │ API trait: DocumentationService          │
└───────────────────────────┼──────────────────────────────────────────┘
                           │
┌───────────────────────────┼──────────────────────────────────────────┐
│                         CORE (SEA Pattern)                           │
│                    crates/swe-docscan/                               │
│                                                                       │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L3: API (docscan-api/)                                      │    │
│  │   Trait: DocumentationService                               │    │
│  │   Methods: scan_project, scan_project_with_config,          │    │
│  │            get_cached_report, invalidate_cache              │    │
│  │   Types: ServiceResult, ServiceError                        │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                           │                                          │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L4: Core (docscan-core/)                                    │    │
│  │   DocscanService                                            │    │
│  │   FileSystemScanner                                         │    │
│  │   MarkdownValidator                                         │    │
│  │   ScanCache (Arc<RwLock<HashMap<String, CacheEntry>>>)      │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                           │                                          │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L2: SPI (docscan-spi/)                                      │    │
│  │   Traits:                                                   │    │
│  │   - DocumentationScanner (scan, invalidate_cache)           │    │
│  │   - ContentValidator (validate_content, has_tldr, has_toc)  │    │
│  │   - ModuleDetector (detect_modules)                         │    │
│  │   - FileChecker (check_file)                                │    │
│  │   Types: ModuleInfo, ScanResult, ScanError                  │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                           │                                          │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L1: Common (docscan-common/)                                │    │
│  │   Types: DocumentationReport, DocumentationConfig,          │    │
│  │          FileValidation, ModuleReport, FolderViolation      │    │
│  │   Config: root_compulsory, module_compulsory,               │    │
│  │           sdlc_folders, allowed_subfolders                  │    │
│  └─────────────────────────────────────────────────────────────┘    │
└───────────────────────────────────────────────────────────────────────┘
                           │
                           │ File System Access
                           ▼
                    ┌──────────────┐
                    │  walkdir     │
                    │ std::fs      │
                    │ Path queries │
                    └──────────────┘
```

## Data Flow Diagram

### Complete Scanning Flow

```
┌──────────┐                                                    ┌──────────┐
│ Frontend │                                                    │ Backend  │
│  React   │                                                    │  Tauri   │
└────┬─────┘                                                    └────┬─────┘
     │                                                               │
     │ 1. invoke('scan_project_documentation', {                     │
     │    project_path: "/home/user/swe-studio"                      │
     │ })                                                             │
     ├──────────────────────────────────────────────────────────────>│
     │                                                               │
     │                                    2. DocscanService::new()   │
     │                                       ↓                       │
     │                                    3. service.scan_project()  │
     │                                       ↓                       │
     │                          ┌────────────┴────────────┐          │
     │                          │ DocscanService          │          │
     │                          │ (docscan-core/)         │          │
     │                          └────────────┬────────────┘          │
     │                                       │                       │
     │                          4. scanner.scan(project_path, config)│
     │                                       ↓                       │
     │                          ┌────────────────────────┐           │
     │                          │ FileSystemScanner      │           │
     │                          │ (docscan-core/)        │           │
     │                          └────────┬───────────────┘           │
     │                                   │                           │
     │                          5. Check cache first                 │
     │                          if cached { return cached }          │
     │                                   │                           │
     │                          6. Validate project exists           │
     │                                   │                           │
     │                          7. Scan root files                   │
     │                          - README.md                          │
     │                          - CONTRIBUTING.md                    │
     │                          - LICENSE                            │
     │                                   │                           │
     │                          8. Detect modules                    │
     │                          walkdir(crates/)                     │
     │                          find Cargo.toml files                │
     │                                   │                           │
     │                          9. For each module:                  │
     │                             scan module docs                  │
     │                             - module/README.md                │
     │                             - module/doc/0-admin/index.md     │
     │                                   │                           │
     │                          10. Scan folder structure            │
     │                              validate SDLC compliance         │
     │                                   │                           │
     │                          11. Finalize report                  │
     │                              calculate compliance %           │
     │                                   │                           │
     │                          12. Cache result                     │
     │                                   │                           │
     │                          ┌────────▼───────────┐               │
     │                          │ DocumentationReport│               │
     │                          └────────┬───────────┘               │
     │                                   │                           │
     │                          Convert to DTO                       │
     │                                   ▼                           │
     │<──────────────────────────────────┴───────────────────────────┤
     │ DocumentationReportDto {                                      │
     │   projectPath, scanTimestamp, overallCompliance,              │
     │   rootFiles, modules, totalRequired, totalPresent,            │
     │   filesMissingTldr, filesMissingToc, folderViolations         │
     │ }                                                             │
     │                                                               │
```

## Frontend Layer

**Location:** `/home/adentic/swe-studio/gui/frontend/src/`

### Stores

- **documentationStore.ts** - Zustand store for documentation state
  - Scan results
  - Compliance metrics
  - Violation tracking

### Data Structures (TypeScript)

```typescript
interface DocumentationReportDto {
  projectPath: string;
  scanTimestamp: string;
  overallCompliance: number;
  rootFiles: FileValidationDto[];
  modules: ModuleReportDto[];
  totalRequired: number;
  totalPresent: number;
  totalMissing: number;
  filesMissingTldr: string[];
  filesMissingToc: string[];
  folderViolations: FolderViolationDto[];
}

interface FileValidationDto {
  path: string;
  exists: boolean;
  hasTldr?: boolean;
  hasToc?: boolean;
  sectionCount?: number;
}

interface ModuleReportDto {
  moduleName: string;
  modulePath: string;
  files: FileValidationDto[];
  compliancePercentage: number;
  missingCount: number;
  issuesCount: number;
}

interface FolderViolationDto {
  path: string;
  violationType: "UnauthorizedFolder" | "NestedFolder" | "OutsideSdlc";
  message: string;
}
```

## Backend Layer

**Location:** `/home/adentic/swe-studio/gui/backend/src/commands/documentation/mod.rs`

### Tauri Command Handlers

```rust
#[tauri::command]
pub async fn scan_project_documentation(
    project_path: String,
) -> Result<DocumentationReportDto, String>
```

**Flow:**
1. Create `DocscanService::new()`
2. Call `service.scan_project(&project_path).await`
3. Receive `DocumentationReport`
4. Convert to `DocumentationReportDto` (DTO pattern)
5. Return to frontend via Tauri IPC

### Data Transformation

```
Input: project_path: String (from frontend)
    ↓
DocscanService::scan_project(&project_path)
    ↓
DocumentationReport (Core type)
    ↓ Into<DocumentationReportDto>
DocumentationReportDto (Backend DTO)
    ↓ Tauri IPC (serialize as JSON)
Frontend TypeScript type
```

## Core Layer (SEA Pattern)

### L3: API Layer

**Location:** `/home/adentic/swe-studio/crates/swe-docscan/docscan-api/src/service.rs`

Service trait defining consumer contract:

```rust
#[async_trait]
pub trait DocumentationService: Send + Sync {
    /// Scan project documentation
    async fn scan_project(&self, project_path: &str)
        -> ServiceResult<DocumentationReport>;

    /// Scan project with custom configuration
    async fn scan_project_with_config(
        &self,
        project_path: &str,
        config: &DocumentationConfig,
    ) -> ServiceResult<DocumentationReport>;

    /// Get cached report if available
    async fn get_cached_report(&self, project_path: &str)
        -> Option<DocumentationReport>;

    /// Invalidate cached report for a project
    async fn invalidate_cache(&self, project_path: &str);

    /// Check if a project has been scanned
    async fn is_scanned(&self, project_path: &str) -> bool;
}
```

### L4: Core Implementation

**Location:** `/home/adentic/swe-studio/crates/swe-docscan/docscan-core/src/service.rs`

```rust
pub struct DocscanService {
    scanner: Arc<FileSystemScanner>,
    config: DocumentationConfig,
}

impl DocscanService {
    pub fn new() -> Self {
        Self {
            scanner: Arc::new(FileSystemScanner::new()),
            config: DocumentationConfig::default(),
        }
    }
}
```

**Delegation Flow:**
```
DocscanService::scan_project()
    ↓
scanner.scan(Path, Config)
    ↓
FileSystemScanner::scan()
    ↓
DocumentationReport
```

### L2: SPI Layer

**Location:** `/home/adentic/swe-studio/crates/swe-docscan/docscan-spi/src/scanner.rs`

Provider interfaces:

```rust
pub trait DocumentationScanner: Send + Sync {
    fn scan(
        &self,
        project_path: &Path,
        config: &DocumentationConfig,
    ) -> ScanResult<DocumentationReport>;

    fn invalidate_cache(&self, project_path: &Path);
}

pub trait ContentValidator: Send + Sync {
    fn validate_content(&self, content: &str) -> (bool, bool, usize);
    fn has_tldr(&self, content: &str) -> bool;
    fn has_toc(&self, content: &str) -> bool;
    fn count_sections(&self, content: &str) -> usize;
}

pub trait ModuleDetector: Send + Sync {
    fn detect_modules(
        &self,
        project_path: &Path,
        config: &DocumentationConfig,
    ) -> ScanResult<Vec<ModuleInfo>>;
}

pub trait FileChecker: Send + Sync {
    fn check_file(
        &self,
        base_path: &Path,
        relative_path: &str,
        validator: &dyn ContentValidator,
    ) -> ScanResult<FileValidation>;
}
```

### L4: Scanner Implementation

**Location:** `/home/adentic/swe-studio/crates/swe-docscan/docscan-core/src/scanner.rs`

```rust
pub struct FileSystemScanner {
    cache: ScanCache,
    validator: MarkdownValidator,
}

impl FileSystemScanner {
    fn scan_root_files(&self, ...) -> Vec<FileValidation>
    fn scan_module(&self, ...) -> ModuleReport
    fn scan_folder_violations(&self, ...) -> Vec<FolderViolation>
}
```

**Implements all SPI traits:**
- `DocumentationScanner`
- `ModuleDetector`
- `FileChecker`

### L1: Common Types

**Location:** `/home/adentic/swe-studio/crates/swe-docscan/docscan-common/src/types.rs`

```rust
pub struct DocumentationReport {
    pub project_path: String,
    pub scan_timestamp: DateTime<Utc>,
    pub overall_compliance: f64,
    pub root_files: Vec<FileValidation>,
    pub modules: Vec<ModuleReport>,
    pub total_required: usize,
    pub total_present: usize,
    pub total_missing: usize,
    pub files_missing_tldr: Vec<String>,
    pub files_missing_toc: Vec<String>,
    pub folder_violations: Vec<FolderViolation>,
}

pub struct FileValidation {
    pub path: String,
    pub exists: bool,
    pub has_tldr: Option<bool>,
    pub has_toc: Option<bool>,
    pub section_count: Option<usize>,
}

pub struct ModuleReport {
    pub module_name: String,
    pub module_path: String,
    pub files: Vec<FileValidation>,
    pub compliance_percentage: f64,
    pub missing_count: usize,
    pub issues_count: usize,
}

pub struct FolderViolation {
    pub path: String,
    pub violation_type: FolderViolationType,
    pub message: String,
}

pub enum FolderViolationType {
    UnauthorizedFolder,  // Subfolder not in allowed_subfolders
    NestedFolder,        // Folder depth > 2
    OutsideSdlc,        // Folder not under SDLC structure
}
```

### Configuration

**Location:** `/home/adentic/swe-studio/crates/swe-docscan/docscan-common/src/config.rs`

```rust
pub struct DocumentationConfig {
    // Root-level compulsory files
    pub root_compulsory: Vec<String>,
    // Module-level compulsory files
    pub module_compulsory: Vec<String>,
    // Directories to search for modules
    pub module_directories: Vec<String>,
    // File markers that identify modules
    pub module_markers: Vec<String>,
    // SDLC folder structure (0-admin, 1-requirements, etc.)
    pub sdlc_folders: Vec<String>,
    // Allowed subfolders within SDLC folders
    pub allowed_subfolders: Vec<String>,
    // Enable/disable folder validation
    pub validate_folders: bool,
}
```

## Scanning Pipeline

```
┌────────────────────────────────────────────────────────────────┐
│ 1. CACHE CHECK                                                 │
│    FileSystemScanner::scan()                                   │
│    → cache.get(project_path)                                   │
│    if cached && not expired → return cached report             │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ 2. PROJECT VALIDATION                                          │
│    if !project_path.exists() → ScanError::ProjectNotFound     │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ 3. ROOT FILES SCAN                                             │
│    For each file in config.root_compulsory:                    │
│      - "README.md"                                             │
│      - "CONTRIBUTING.md"                                       │
│      - "LICENSE"                                               │
│    → check_file(project_path, file, validator)                │
│    → FileValidation { exists, has_tldr, has_toc, sections }   │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ 4. MODULE DETECTION                                            │
│    detect_modules(project_path, config)                        │
│    → walkdir(config.module_directories)                        │
│    → find files matching config.module_markers                 │
│    → Vec<ModuleInfo { name, path }>                            │
│                                                                 │
│    Example:                                                    │
│    - crates/swe-testrunner/Cargo.toml → "swe-testrunner"      │
│    - crates/swe-testgen/Cargo.toml → "swe-testgen"            │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ 5. MODULE FILES SCAN                                           │
│    For each module:                                            │
│      For each file in config.module_compulsory:                │
│        - "README.md"                                           │
│        - "doc/0-admin/index.md"                                │
│        - "doc/1-requirements/index.md"                         │
│        - etc.                                                  │
│      → check_file(module.path, file, validator)               │
│      → ModuleReport { name, files, compliance %, ... }         │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ 6. FOLDER STRUCTURE VALIDATION                                 │
│    scan_folder_violations(doc_path, config)                    │
│    → walkdir(project_path/doc)                                 │
│    → Check each folder:                                        │
│       - Is it in SDLC structure? (0-admin, 1-requirements...)  │
│       - Is subfolder allowed? (adr, guides, quality-centre...) │
│       - Is depth <= 2?                                         │
│    → Vec<FolderViolation>                                      │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ 7. REPORT FINALIZATION                                         │
│    report.finalize()                                           │
│    - Calculate total_required, total_present, total_missing    │
│    - Calculate overall_compliance percentage                   │
│    - Collect files_missing_tldr, files_missing_toc             │
│    - Set scan_timestamp                                        │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ 8. CACHE STORAGE                                               │
│    cache.set(project_path, report.clone())                     │
│    - Store with 15-minute TTL                                  │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ OUTPUT: DocumentationReport                                    │
└────────────────────────────────────────────────────────────────┘
```

## Validation Flow

### Content Validation

```
┌────────────────────────────────────────────────────────────────┐
│ File Path: "README.md"                                         │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ FileChecker::check_file(base_path, "README.md", validator)    │
│                                                                 │
│ 1. Build full path: base_path.join("README.md")               │
│ 2. Check existence: full_path.exists()                         │
│    if !exists → FileValidation::missing("README.md")           │
│ 3. Read content: fs::read_to_string(full_path)                │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ MarkdownValidator::validate_content(content)                   │
│ (docscan-core/src/validator.rs)                               │
│                                                                 │
│ 1. TLDR Detection:                                             │
│    - Regex: r">\s*\*\*TLDR:?\*\*"                             │
│    - Case-insensitive search                                   │
│    → has_tldr: bool                                            │
│                                                                 │
│ 2. TOC Detection:                                              │
│    - Look for "## Table of Contents"                           │
│    - Or "## Contents"                                          │
│    - Or markdown list with links: [Title](#anchor)            │
│    → has_toc: bool                                             │
│                                                                 │
│ 3. Section Counting:                                           │
│    - Count H2 headers: lines starting with "## "              │
│    → section_count: usize                                      │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ FileValidation {                                               │
│   path: "README.md",                                           │
│   exists: true,                                                │
│   has_tldr: Some(true),                                        │
│   has_toc: Some(true),                                         │
│   section_count: Some(8)                                       │
│ }                                                              │
└────────────────────────────────────────────────────────────────┘
```

**Validator Implementation:**

**Location:** `/home/adentic/swe-studio/crates/swe-docscan/docscan-core/src/validator.rs`

```rust
pub struct MarkdownValidator;

impl ContentValidator for MarkdownValidator {
    fn has_tldr(&self, content: &str) -> bool {
        // Matches: > **TLDR:** or > **TLDR**
        let re = regex::Regex::new(r">\s*\*\*TLDR:?\*\*").unwrap();
        re.is_match(content)
    }

    fn has_toc(&self, content: &str) -> bool {
        content.contains("## Table of Contents")
            || content.contains("## Contents")
            || /* check for markdown list with links */
    }

    fn count_sections(&self, content: &str) -> usize {
        content.lines()
            .filter(|line| line.starts_with("## "))
            .count()
    }
}
```

## Module Detection Flow

```
┌────────────────────────────────────────────────────────────────┐
│ ModuleDetector::detect_modules(project_path, config)          │
│                                                                 │
│ Config:                                                        │
│   module_directories: ["crates", "packages", "services"]      │
│   module_markers: ["Cargo.toml", "package.json"]              │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ For each module_directory:                                     │
│   search_path = project_path.join(module_directory)           │
│   if !search_path.exists() → continue                         │
│                                                                 │
│   walkdir::WalkDir::new(search_path)                           │
│     .max_depth(2)  // Don't go too deep                       │
│     .into_iter()                                               │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ For each entry:                                                │
│   file_name = entry.file_name()                               │
│                                                                 │
│   if module_markers.contains(file_name):                       │
│     // Found a module marker                                   │
│     parent = entry.path().parent()                            │
│     module_name = parent.file_name()                          │
│                                                                 │
│     // Skip workspace root Cargo.toml                          │
│     if parent == project_path → continue                      │
│                                                                 │
│     // Skip hidden directories                                 │
│     if module_name.starts_with('.') → continue                │
│                                                                 │
│     modules.push(ModuleInfo {                                  │
│       name: module_name.to_string(),                          │
│       path: parent.to_path_buf()                              │
│     })                                                         │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ Sort modules by name for consistent ordering                   │
│ → Vec<ModuleInfo>                                              │
│                                                                 │
│ Example output:                                                │
│ [                                                              │
│   ModuleInfo {                                                 │
│     name: "swe-docscan",                                       │
│     path: "/home/user/project/crates/swe-docscan"             │
│   },                                                           │
│   ModuleInfo {                                                 │
│     name: "swe-testgen",                                       │
│     path: "/home/user/project/crates/swe-testgen"             │
│   },                                                           │
│   ModuleInfo {                                                 │
│     name: "swe-testrunner",                                    │
│     path: "/home/user/project/crates/swe-testrunner"          │
│   }                                                            │
│ ]                                                              │
└────────────────────────────────────────────────────────────────┘
```

## Folder Validation Flow

### SDLC Folder Structure Enforcement

```
┌────────────────────────────────────────────────────────────────┐
│ scan_folder_violations(doc_path, config)                       │
│                                                                 │
│ Input: doc_path = "/project/doc" or "/project/module/doc"     │
│                                                                 │
│ Config:                                                        │
│   sdlc_folders: [                                              │
│     "0-admin", "1-requirements", "2-analysis",                 │
│     "3-design", "4-development", "5-testing",                  │
│     "6-deployment", "7-operations", "8-support"                │
│   ]                                                            │
│   allowed_subfolders: [                                        │
│     "adr", "templates", "guides", "quality-centre",            │
│     "diagrams", "api", "data-model"                            │
│   ]                                                            │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ walkdir::WalkDir::new(doc_path)                                │
│   .min_depth(1)  // Skip doc/ itself                           │
│   .filter(|e| e.file_type().is_dir())                          │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ For each directory:                                            │
│   rel_path = entry.path().strip_prefix(doc_path)              │
│   components = rel_path.split('/').collect()                  │
│                                                                 │
│   Example paths:                                               │
│   - "3-design"          → [3-design]                           │
│   - "3-design/adr"      → [3-design, adr]                      │
│   - "3-design/adr/2024" → [3-design, adr, 2024]                │
│   - "misc"              → [misc]                               │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ VALIDATION RULES:                                              │
│                                                                 │
│ 1. First-level folder must be SDLC folder                      │
│    if !sdlc_folders.contains(components[0]):                   │
│      → FolderViolation::OutsideSdlc                            │
│                                                                 │
│ 2. Subfolders must be in allowed list                          │
│    if components.len() >= 2:                                   │
│      if !allowed_subfolders.contains(components[1]):           │
│        → FolderViolation::UnauthorizedFolder                   │
│                                                                 │
│ 3. Maximum depth is 2 levels                                   │
│    if components.len() > 2:                                    │
│      → FolderViolation::NestedFolder                           │
└────────────┬───────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────┐
│ Vec<FolderViolation>                                           │
│                                                                 │
│ Example violations:                                            │
│ [                                                              │
│   FolderViolation {                                            │
│     path: "misc",                                              │
│     violation_type: OutsideSdlc,                               │
│     message: "Folder 'misc' is outside SDLC structure"        │
│   },                                                           │
│   FolderViolation {                                            │
│     path: "3-design/tmp",                                      │
│     violation_type: UnauthorizedFolder,                        │
│     message: "Unauthorized subfolder 'tmp' in 3-design"       │
│   },                                                           │
│   FolderViolation {                                            │
│     path: "3-design/adr/2024",                                 │
│     violation_type: NestedFolder,                              │
│     message: "Nested folder detected: 3-design/adr/2024"      │
│   }                                                            │
│ ]                                                              │
└────────────────────────────────────────────────────────────────┘
```

## Caching Mechanism

**Location:** `/home/adentic/swe-studio/crates/swe-docscan/docscan-core/src/cache.rs`

```rust
pub struct ScanCache {
    cache: Arc<RwLock<HashMap<String, CacheEntry>>>,
}

struct CacheEntry {
    report: DocumentationReport,
    timestamp: SystemTime,
    ttl: Duration,  // Default: 15 minutes
}

impl ScanCache {
    pub fn get(&self, project_path: &str) -> Option<DocumentationReport> {
        let cache = self.cache.read().unwrap();
        cache.get(project_path).and_then(|entry| {
            if entry.is_expired() {
                None
            } else {
                Some(entry.report.clone())
            }
        })
    }

    pub fn set(&self, project_path: &str, report: DocumentationReport) {
        let mut cache = self.cache.write().unwrap();
        cache.insert(
            project_path.to_string(),
            CacheEntry {
                report,
                timestamp: SystemTime::now(),
                ttl: Duration::from_secs(15 * 60),  // 15 minutes
            },
        );
    }

    pub fn invalidate(&self, project_path: &str) {
        let mut cache = self.cache.write().unwrap();
        cache.remove(project_path);
    }
}
```

### Cache Flow

```
┌─────────────────────────┐
│ scan_project(path)      │
└────────┬────────────────┘
         │
         ▼
    ┌────────────┐
    │ Check Cache│
    └────┬───┬───┘
         │   │
    HIT  │   │ MISS
         │   │
         ▼   ▼
    ┌────────────┐      ┌────────────┐
    │Return      │      │Perform     │
    │Cached      │      │Full Scan   │
    │Report      │      └────┬───────┘
    └────────────┘           │
                            ▼
                       ┌────────────┐
                       │Store in    │
                       │Cache       │
                       └────┬───────┘
                            │
                            ▼
                       ┌────────────┐
                       │Return      │
                       │Report      │
                       └────────────┘
```

## Data Transformations

### Core to DTO Conversion

```
Core (docscan-common)
┌─────────────────────────┐
│ DocumentationReport {   │
│   project_path: String, │
│   scan_timestamp:       │
│     DateTime<Utc>,      │
│   overall_compliance:   │
│     f64,                │
│   root_files:           │
│     Vec<FileValidation>,│
│   modules:              │
│     Vec<ModuleReport>,  │
│   folder_violations:    │
│     Vec<FolderViolation>│
│ }                       │
└────────────┬────────────┘
             │ Into<DocumentationReportDto>
             ▼
Backend DTO
┌─────────────────────────┐
│ DocumentationReportDto {│
│   projectPath: String,  │
│   scanTimestamp: String,│ (RFC3339 format)
│   overallCompliance: f64│
│   rootFiles:            │
│     Vec<FileValidationDto>
│   modules:              │
│     Vec<ModuleReportDto>│
│   folderViolations:     │
│     Vec<FolderViolationDto>
│ }                       │
└────────────┬────────────┘
             │ Tauri IPC (JSON)
             ▼
Frontend TypeScript
┌─────────────────────────┐
│ interface               │
│ DocumentationReportDto  │
│ (camelCase fields)      │
└─────────────────────────┘
```

### FolderViolation Conversion

```
Core Type
┌─────────────────────────┐
│ FolderViolation {       │
│   path: String,         │
│   violation_type:       │
│     FolderViolationType,│
│   message: String       │
│ }                       │
│                         │
│ enum FolderViolationType│
│   UnauthorizedFolder    │
│   NestedFolder          │
│   OutsideSdlc           │
└────────────┬────────────┘
             │
             ▼
DTO Type
┌─────────────────────────┐
│ FolderViolationDto {    │
│   path: String,         │
│   violation_type: String│ ("UnauthorizedFolder")
│   message: String       │
│ }                       │
└─────────────────────────┘
```

## File References

### Frontend
- `/home/adentic/swe-studio/gui/frontend/src/stores/documentationStore.ts` - Documentation state store
- `/home/adentic/swe-studio/gui/frontend/src/App.tsx` - App integration

### Backend
- `/home/adentic/swe-studio/gui/backend/src/commands/documentation/mod.rs` - Tauri command handlers
- `/home/adentic/swe-studio/gui/backend/Cargo.toml` - Dependencies on docscan

### Core Crates
- `/home/adentic/swe-studio/crates/swe-docscan/docscan/` - Facade crate
- `/home/adentic/swe-studio/crates/swe-docscan/docscan-api/` - L3 API traits
  - `src/service.rs` - DocumentationService trait
  - `src/error.rs` - ServiceError types
- `/home/adentic/swe-studio/crates/swe-docscan/docscan-core/` - L4 implementations
  - `src/service.rs` - DocscanService
  - `src/scanner.rs` - FileSystemScanner
  - `src/validator.rs` - MarkdownValidator
  - `src/cache.rs` - ScanCache
- `/home/adentic/swe-studio/crates/swe-docscan/docscan-spi/` - L2 provider traits
  - `src/scanner.rs` - Scanner traits
  - `src/error.rs` - ScanError types
- `/home/adentic/swe-studio/crates/swe-docscan/docscan-common/` - L1 common types
  - `src/types.rs` - Report and validation types
  - `src/config.rs` - DocumentationConfig

### Tests
- `/home/adentic/swe-studio/crates/swe-docscan/docscan-core/tests/` - Core tests
  - `integration_tests.rs` - Integration tests
  - `integration/service_test.rs` - Service tests
  - `integration/scanner_test.rs` - Scanner tests
