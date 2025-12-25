# Rustratify

> *Isolate consumers. Extend freely. Break nothing.*

[![Crates.io](https://img.shields.io/crates/v/rustratify.svg)](https://crates.io/crates/rustratify)
[![Documentation](https://docs.rs/rustratify/badge.svg)](https://docs.rs/rustratify)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

**Rustratify** is a Rust framework for building modular applications using the **Stratified Encapsulation Architecture (SEA)** pattern.

## Quick Start

```toml
[dependencies]
rustratify = "2.0"
```

```rust
use rustratify::prelude::*;

// Use the built-in file processor implementations
let mut registry = Registry::<dyn FileProcessor>::new();
registry.register(Box::new(JsonProcessor::new()));
registry.register(Box::new(CsvProcessor::new()));
registry.register(Box::new(YamlProcessor::new()));

// Find processor by file extension
if let Some(processor) = registry.find("data.json") {
    let content = r#"{"name": "example", "value": 42}"#;
    match processor.process(content) {
        Ok(result) => println!("Processed: {}", result.output),
        Err(e) => eprintln!("Error: {}", e),
    }
}
```

## Features

- **Provider trait** for pluggable extensions
- **Type-safe Registry** for provider management
- **Async stream utilities** for event-driven APIs
- **SEA 5-layer architecture** enforcement
- **Built-in file processors** (JSON, CSV, YAML, Markdown)

## Documentation

- [Architecture Guide](./doc/3-design/architecture.md)
- [Provider Pattern](./docs/provider.md)
- [SEA Layers](./docs/layers.md)

## Provider Implementations

Rustratify includes production-ready provider implementations that demonstrate the SPI pattern:

- **`JsonProcessor`** - Parse and validate JSON files
- **`CsvProcessor`** - Process CSV data with headers
- **`YamlProcessor`** - Handle YAML configuration files
- **`MarkdownProcessor`** - Analyze Markdown documents

See [`src/spi/providers/`](./src/spi/providers/) for implementation details.

## License

MIT License - see [LICENSE](./LICENSE) for details.
