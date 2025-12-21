# Rustratify

> *Isolate consumers. Extend freely. Break nothing.*

[![Crates.io](https://img.shields.io/crates/v/rustratify.svg)](https://crates.io/crates/rustratify)
[![Documentation](https://docs.rs/rustratify/badge.svg)](https://docs.rs/rustratify)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

**Rustratify** is a Rust framework for building modular applications using the **Stratified Encapsulation Architecture (SEA)** pattern.

## Quick Start

```toml
[dependencies]
rustratify = "0.1"
```

```rust
use rustratify::prelude::*;

// Implement the Provider trait
#[derive(Debug)]
struct MyProvider {
    name: String,
}

impl Provider for MyProvider {
    fn name(&self) -> &str {
        &self.name
    }
    fn extensions(&self) -> &[&str] {
        &[".txt", ".md"]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

// Use the Registry
let mut registry = Registry::<dyn Provider>::new();
registry.register(Box::new(MyProvider { name: "text".into() }));

if let Some(provider) = registry.find("document.txt") {
    println!("Found: {}", provider.name());
}
```

## Features

- **Provider trait** for pluggable extensions
- **Type-safe Registry** for provider management
- **Async stream utilities** for event-driven APIs
- **SEA 5-layer architecture** enforcement

## Documentation

📚 **[Overview](./doc/overview.md)** - Start here for detailed information

- [Architecture Guide](./doc/architecture.md) - SEA layer structure and semantics
- [Examples](./examples) - Complete working examples
- [API Reference](https://docs.rs/rustratify) - Full API documentation
- [Contributing](./CONTRIBUTING.md) - Development guidelines

## Examples

Run examples to see Rustratify in action:

```bash
cargo run --example basic_registry
cargo run --example priority_selection
cargo run --example async_streams
cargo run --example fullstack_server  # Fullstack web application demo
```

See the [examples directory](./examples) for more details.

## License

MIT License - see [LICENSE](./LICENSE) for details.
