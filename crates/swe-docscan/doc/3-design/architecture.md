# swe-docscan Architecture

> **TLDR:** swe-docscan follows the SEA (Structurally-Extensible Architecture) framework with 5 distinct layers: common, spi, api, core, and facade, providing a modular and testable documentation scanning system.

## Table of Contents
- [Overview](#overview)
- [SEA 5-Layer Structure](#sea-5-layer-structure)
- [Layer Responsibilities](#layer-responsibilities)
- [Data Flow](#data-flow)
- [Key Components](#key-components)
- [Design Decisions](#design-decisions)

## Overview

The swe-docscan module is designed to scan Rust workspace projects for documentation compliance. It validates that required documentation files exist, checks for TLDR sections after titles, verifies Table of Contents presence, and ensures proper folder structure within the SDLC framework.

The architecture strictly follows the SEA framework to ensure modularity, testability, and extensibility.

## SEA 5-Layer Structure

```
┌─────────────────────────────────────────┐
│         docscan (L5: Facade)            │
│  - Re-exports public API                │
│  - Single entry point for consumers     │
└─────────────────────────────────────────┘
                    │
                    ▼
┌─────────────────────────────────────────┐
│      docscan-core (L4: Core)            │
│  - FileSystemScanner                    │
│  - DocscanService                       │
│  - MarkdownValidator                    │
│  - ScanCache                            │
└─────────────────────────────────────────┘
                    │
        ┌───────────┴───────────┐
        ▼                       ▼
┌──────────────────┐  ┌──────────────────┐
│  docscan-api     │  │  docscan-spi     │
│  (L3: API)       │  │  (L2: SPI)       │
│  - Service       │  │  - Scanner       │
│    traits        │  │    traits        │
│  - Error types   │  │  - Detector      │
│                  │  │    traits        │
└──────────────────┘  └──────────────────┘
        │                       │
        └───────────┬───────────┘
                    ▼
┌─────────────────────────────────────────┐
│    docscan-common (L1: Common)          │
│  - DocumentationConfig                  │
│  - DocumentationReport                  │
│  - FileValidation                       │
│  - ModuleReport                         │
│  - FolderViolation                      │
└─────────────────────────────────────────┘
```

## Layer Responsibilities

### L1: Common (docscan-common)
**Purpose:** Shared data types and models used across all layers.

**Contents:**
- `DocumentationConfig`: Configuration for what to scan and validate
- `DocumentationReport`: Complete scan results with compliance metrics
- `FileValidation`: Validation results for individual files
- `ModuleReport`: Documentation report for a single module
- `FolderViolation`: Represents folder structure violations

**Dependencies:** None (foundation layer)

### L2: SPI (docscan-spi)
**Purpose:** Service Provider Interface - defines contracts for implementations.

**Contents:**
- `DocumentationScanner`: Main scanning trait
- `ModuleDetector`: Trait for detecting modules in a project
- `FileChecker`: Trait for checking individual files
- `ContentValidator`: Trait for validating file content
- `ScanError`: Error types for SPI operations

**Dependencies:** docscan-common

**Design:** Trait-based to allow multiple implementations (filesystem, remote, etc.)

### L3: API (docscan-api)
**Purpose:** Consumer-facing API that applications use.

**Contents:**
- `DocumentationService`: High-level async service trait
- `ServiceError`: User-facing error types
- `ServiceResult`: Type alias for service operations

**Dependencies:** docscan-common

**Design:** Async trait for future-proofing and integration with async systems

### L4: Core (docscan-core)
**Purpose:** Concrete implementations of SPI and API traits.

**Contents:**
- `FileSystemScanner`: Implements `DocumentationScanner`, `ModuleDetector`, `FileChecker`
- `DocscanService`: Implements `DocumentationService`
- `MarkdownValidator`: Implements `ContentValidator` for markdown files
- `ScanCache`: Thread-safe caching for scan results

**Dependencies:** docscan-common, docscan-spi, docscan-api

**Design:** Production-ready implementations with caching, error handling, and performance optimizations

### L5: Facade (docscan)
**Purpose:** Single entry point that re-exports the public API.

**Contents:**
- Re-exports from docscan-core (implementations)
- Re-exports from docscan-api (service traits)
- Re-exports from docscan-common (types)

**Dependencies:** All other layers

**Design:** Simplifies consumption by providing a single crate to import

## Data Flow

### 1. Scan Initiation
```
User Code
    │
    ▼
DocscanService::scan_project()
    │
    ▼
FileSystemScanner::scan()
    │
    └─> Check cache
        │
        ▼ (cache miss)
        Continue to scanning
```

### 2. Module Detection
```
FileSystemScanner::detect_modules()
    │
    ▼
Walk config.module_directories
    │
    ▼
Find config.module_markers (e.g., Cargo.toml)
    │
    ▼
Return Vec<ModuleInfo>
```

### 3. File Validation
```
FileSystemScanner::check_file()
    │
    ▼
Check if file exists
    │
    ├─> Missing: Return FileValidation::missing()
    │
    └─> Found: Read file content
            │
            ▼
        MarkdownValidator::validate_content()
            │
            ├─> Check for TLDR pattern
            ├─> Check for TOC pattern
            └─> Count H2 sections
            │
            ▼
        Return FileValidation::found()
```

### 4. Folder Validation
```
FileSystemScanner::scan_folder_violations()
    │
    ▼
Walk doc/ directory
    │
    ▼
For each subdirectory:
    │
    ├─> Check if in SDLC folders (1-requirements, 2-planning, etc.)
    │   │
    │   └─> No: FolderViolation::outside_sdlc()
    │
    └─> Yes: Check subfolder authorization
        │
        ├─> Not in allowed_subfolders: FolderViolation::unauthorized()
        │
        └─> Check nesting depth
            │
            └─> Depth > 2: FolderViolation::nested()
```

### 5. Report Generation
```
FileSystemScanner::scan()
    │
    ├─> Scan root files
    ├─> Detect and scan modules
    ├─> Scan folder violations
    │
    ▼
DocumentationReport::finalize()
    │
    ├─> Calculate total_required, total_present
    ├─> Calculate overall_compliance
    ├─> Collect files_missing_tldr
    ├─> Collect files_missing_toc
    │
    ▼
Cache and return report
```

## Key Components

### FileSystemScanner
The primary implementation of the scanning logic. Responsibilities:
- Module detection via filesystem walking
- File existence and content validation
- Folder structure validation
- Result caching for performance

**Key Methods:**
- `scan()`: Main entry point, orchestrates entire scan
- `detect_modules()`: Finds modules based on marker files
- `check_file()`: Validates individual file with content validator
- `scan_folder_violations()`: Detects SDLC folder structure violations

### DocscanService
High-level async service wrapping the scanner. Responsibilities:
- Async API for service-oriented architectures
- Configuration management
- Cache management delegation

**Key Methods:**
- `scan_project()`: Scan with default config
- `scan_project_with_config()`: Scan with custom config
- `get_cached_report()`: Retrieve cached results
- `invalidate_cache()`: Clear cache for a project

### MarkdownValidator
Validates markdown file content for documentation standards. Responsibilities:
- TLDR detection (blockquote with "TLDR:" pattern)
- Table of Contents detection
- Section counting (H2 headers)

**Key Method:**
- `validate_content()`: Returns (has_tldr, has_toc, section_count)

### ScanCache
Thread-safe cache for scan results. Responsibilities:
- Store reports by project path
- Provide fast lookup for repeated scans
- Support cache invalidation

**Implementation:** Uses `parking_lot::RwLock<HashMap<String, DocumentationReport>>`

## Design Decisions

### Why SEA Framework?
- **Modularity**: Each layer has clear boundaries and responsibilities
- **Testability**: Traits allow easy mocking and testing
- **Extensibility**: New implementations can be added without changing existing code
- **Maintainability**: Clear structure makes codebase navigation easier

### Why Caching?
- **Performance**: Avoid re-scanning unchanged projects
- **Efficiency**: Particularly important in CI/CD pipelines
- **Flexibility**: Cache can be invalidated when needed

### Why Async Service Layer?
- **Future-proofing**: Allows integration with async ecosystems
- **Flexibility**: Can add remote scanning, parallel processing, etc.
- **Compatibility**: Works well with modern Rust web frameworks

### Why Separate SPI and API?
- **Separation of Concerns**: Provider contracts (SPI) vs consumer contracts (API)
- **Flexibility**: Different evolution paths for implementers vs consumers
- **Clarity**: Makes the architecture more explicit and understandable

### Why Thread-Safe Cache?
- **Concurrency**: Multiple threads can scan different projects simultaneously
- **Safety**: Prevents data races in multi-threaded environments
- **Performance**: Read-write lock allows multiple concurrent readers
