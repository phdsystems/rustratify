# swe-docscan Overview

> **TLDR:** Documentation scanner that validates project structure against compulsory files defined in module-governance.md. Detects modules, checks file existence, and validates content (TLDR/TOC).

## Table of Contents
- [What](#what)
- [How](#how)
- [Why](#why)

## What

The docscan module provides documentation compliance scanning for SWE Studio projects.

**Features:**
- Scan project for compulsory documentation files
- Detect modules (Cargo.toml-based)
- Validate markdown content (TLDR presence, TOC presence)
- Cache scan results (30-second TTL)
- Generate compliance reports

**Compulsory Files - Root:**
- `README.md`
- `doc/overview.md`
- `doc/1-requirements/brd.md`
- `doc/4-development/developer-guide.md`
- `doc/6-operation/ops-manual.md`

**Compulsory Files - Per Module:**
- `README.md`
- `doc/overview.md`
- `doc/3-design/architecture.md`
- `doc/3-design/sequence.md`
- `doc/3-design/workflow.md`
- `doc/3-design/toolchain.md`
- `doc/4-development/developer-guide.md`
- `doc/4-development/setup-guide.md`
- `doc/5-testing/testing-strategy.md`

## How

### Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    docscan (L5 Facade)                      │
├─────────────────────────────────────────────────────────────┤
│              docscan-api (L3 Consumer Traits)               │
│                   DocumentationService                       │
├─────────────────────────────────────────────────────────────┤
│              docscan-spi (L2 Provider Traits)               │
│      DocumentationScanner, ContentValidator, FileChecker    │
├─────────────────────────────────────────────────────────────┤
│              docscan-core (L4 Implementation)               │
│     FileSystemScanner, MarkdownValidator, ScanCache         │
├─────────────────────────────────────────────────────────────┤
│              docscan-common (L1 Types)                      │
│     DocumentationConfig, DocumentationReport, FileValidation │
└─────────────────────────────────────────────────────────────┘
```

### Layer Responsibilities

| Layer | Crate | Purpose |
|-------|-------|---------|
| L1 | `docscan-common` | Shared types, config, report structures |
| L2 | `docscan-spi` | Provider traits for scanner implementations |
| L3 | `docscan-api` | Consumer-facing service trait |
| L4 | `docscan-core` | FileSystem scanner, validator, cache |
| L5 | `docscan` | Facade with convenience functions |

### Scan Flow

```
1. DocscanService.scan_project(path)
           │
           ▼
2. Check cache for existing report
           │
           ▼ (cache miss)
3. Validate project path exists
           │
           ▼
4. Scan root compulsory files
   ├── Check file existence
   └── Validate content (TLDR/TOC)
           │
           ▼
5. Detect modules (find Cargo.toml in crates/)
           │
           ▼
6. For each module:
   ├── Scan compulsory files
   └── Validate content
           │
           ▼
7. Build DocumentationReport
   ├── Calculate compliance %
   └── Collect missing TLDR/TOC lists
           │
           ▼
8. Cache result (30s TTL)
           │
           ▼
9. Return report
```

### Content Validation

**TLDR Detection:**
- Looks for `tldr`, `tl;dr`, `**tldr`, `> **tldr` in first 30 lines
- Must appear after the H1 title

**TOC Detection:**
- Explicit: `## Table of Contents`, `## Contents`, `## TOC`
- Implicit: 3+ markdown links like `- [Section](#section)`

**Section Count:**
- Counts lines starting with `## ` (H2 headers)
- TOC required only if 3+ sections

## Why

### Why This Module?

1. **Enforce Documentation Standards** - Compulsory files ensure consistent documentation across all modules
2. **Catch Gaps Early** - Surface missing docs during development, not after deployment
3. **Integration with Workflow** - Scan triggers on perspective switch, making docs visible

### Why SEA Architecture?

1. **Testability** - Mock scanner at SPI layer for unit tests
2. **Extensibility** - Add new validators (e.g., JSDoc, TypeDoc) without changing core
3. **Separation** - Types, contracts, implementation clearly separated

### Why Caching?

- Perspective switches can be rapid (multiple per minute)
- File system scans are I/O bound
- 30-second TTL balances freshness vs performance

### Configuration Over Convention

The `DocumentationConfig` struct allows customization:
- Different compulsory files per project
- Different module directories (`crates/`, `packages/`, `modules/`)
- Different module markers (`Cargo.toml`, `package.json`)
