# SWE TestGen Documentation

> "From code to coverage, automatically"

This directory contains all documentation for **SWE TestGen**, the AI-powered test generation engine built into SWE Studio.

## Overview

SWE TestGen analyzes code structure through advanced AST parsing and automatically generates comprehensive, framework-specific tests to help developers ship with confidence.

## Documentation Index

### Design Documentation

Located in `3-design/`:

#### Core Design Documents

- **[architecture.md](3-design/architecture.md)** - Complete system architecture including component interactions, data flow, and technical stack
- **[branding.md](3-design/branding.md)** - Brand identity, visual guidelines, and positioning for SWE TestGen
- **[research-report.md](3-design/research-report.md)** - Research findings on AST parsing libraries, test frameworks, and coverage analysis tools
- **[sea-pattern-rust.md](3-design/sea-pattern-rust.md)** - Implementation of the Stratified Encapsulation Architecture (SEA) pattern in Rust for SWE TestGen

#### Architecture Decision Records (ADRs)

Located in `3-design/adr/`:

- **[0001-ast-parser-selection.md](3-design/adr/0001-ast-parser-selection.md)** - Decision to use tree-sitter for multi-language AST parsing

## Quick Links

### Key Concepts

- **AST Parsing**: Uses tree-sitter to analyze code structure across 50+ programming languages
- **Test Generation**: AI-powered generation with framework-specific templates
- **Coverage Analysis**: Identifies untested code and measures generation quality
- **SEA Architecture**: Five-layer structure (common, spi, api, core, facade) for clean separation of concerns

### Technology Stack

- **Parser**: tree-sitter (multi-language AST parsing)
- **Backend**: Rust (Tauri)
- **Frontend**: React (integrated into SWE Studio QA module)
- **AI Integration**: SWE Studio Agent

## Document Organization

```
doc/
├── README.md (this file)
└── 3-design/
    ├── architecture.md
    ├── branding.md
    ├── research-report.md
    ├── sea-pattern-rust.md
    └── adr/
        └── 0001-ast-parser-selection.md
```

## Getting Started

1. Start with [architecture.md](3-design/architecture.md) for system overview
2. Review [research-report.md](3-design/research-report.md) for technology choices
3. Check ADRs in `3-design/adr/` for key technical decisions
4. Refer to [sea-pattern-rust.md](3-design/sea-pattern-rust.md) for implementation patterns

## Contributing

When adding new documentation:

- Place design documents in `3-design/`
- Add ADRs to `3-design/adr/` with sequential numbering
- Update this README with links to new documents
- Follow the established documentation format and style

## Related Documentation

- [SWE Framework Documentation](../../../swe-framework/)
- [SWE Studio Main Documentation](../../../doc/)
- [Java to Rust Migration Guide](../../../doc/3-design/java-to-rust-migration.md) - Comprehensive guide mapping Java/Maven concepts to Rust/Cargo equivalents
