# SWE TestGen

> "From code to coverage, automatically"

AI-powered test generation using the **Stratified Encapsulation Architecture (SEA)** pattern.

## Quick Start

```rust
use swe_testgen::*;

#[tokio::main]
async fn main() -> Result<(), TestGenError> {
    // Simple usage
    let tests = TestGen::generate("src/lib.rs").await?;

    // With configuration
    let tests = TestGen::builder("src/lib.rs")
        .test_type(TestType::Unit)
        .coverage_target(80)
        .include_edge_cases(true)
        .generate()
        .await?;

    for test in tests.tests {
        println!("Generated: {}", test.name);
        println!("{}", test.code);
    }

    Ok(())
}
```

## Structure

```
swe-testgen/
├── swe-testgen-common/   # L1: Types, config, errors
├── swe-testgen-spi/      # L2: Parser/generator traits
├── swe-testgen-api/      # L3: TestGenerationService trait
├── swe-testgen-core/     # L4: Implementation
└── swe-testgen/          # L5: Facade (public API)
```

## Supported Languages

| Language | Feature Flag | Status |
|----------|--------------|--------|
| TypeScript | `typescript` | Default |
| Python | `python` | Default |
| Rust | `rust` | Optional |
| Java | `java` | Optional |
| Go | `go` | Optional |

## Build

```bash
cargo build -p swe-testgen
cargo build -p swe-testgen --features all-languages
cargo test -p swe-testgen-core --features all-languages
```

## Documentation

- [Overview](./doc/overview.md) - What, How, Why
- [Architecture](./doc/3-design/architecture.md) - Full SEA design, diagrams, data flow
- [Toolchain](./doc/3-design/toolchain.md) - Dependencies, feature flags
- [Testing Workflow](./doc/5-testing/workflow.md) - Test pipeline, fixtures
- [Quality Centre](./doc/3-design/quality-centre/) - Review process, tools
