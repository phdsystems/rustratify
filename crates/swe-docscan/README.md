# swe-docscan

> **TLDR:** SEA module for scanning and validating project documentation against compulsory file requirements.

## Table of Contents
- [Quick Start](#quick-start)
- [Structure](#structure)
- [Documentation](#documentation)

## Quick Start

```rust
use docscan::{DocscanService, DocumentationService};

#[tokio::main]
async fn main() {
    let service = DocscanService::new();
    let report = service.scan_project("/path/to/project").await.unwrap();

    println!("Compliance: {:.1}%", report.overall_compliance);
    println!("Missing files: {}", report.total_missing);
}
```

## Structure

```
swe-docscan/
├── docscan-common/   # L1: Types (DocumentationReport, FileValidation)
├── docscan-spi/      # L2: Provider traits (DocumentationScanner)
├── docscan-api/      # L3: Consumer traits (DocumentationService)
├── docscan-core/     # L4: Implementation (FileSystemScanner)
└── docscan/          # L5: Facade (re-exports)
```

## Documentation

- [Overview](./doc/overview.md) - What, How, Why
