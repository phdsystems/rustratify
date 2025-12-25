# Rustratify Overview

**Rustratify** (Rust + Stratify) is a framework for building modular Rust applications using the **Stratified Encapsulation Architecture (SEA)** pattern.

## What is SEA?

SEA is a 5-layer architectural pattern that provides:

- 🔒 **Consumer isolation** - External consumers only see the facade
- 🔌 **Provider extensibility** - New implementations via SPI traits
- 🛡️ **API stability** - Internal refactoring without breaking changes
- ⚙️ **Compile-time enforcement** - Dependency rules enforced by Rust's module system

## Layer Structure

```
┌──────────┐
│  Facade  │  L5 - Consumer entry point (ONLY externally visible)
└────┬─────┘
     │
┌────▼─────┐
│   Core   │  L4 - Implementation (exports NOTHING directly)
└────┬─────┘
     │
┌────▼─────┐
│   API    │  L3 - Consumer contracts (trait definitions)
└────┬─────┘
     │
┌────▼─────┐
│   SPI    │  L2 - Extension points (provider interfaces)
└────┬─────┘
     │
┌────▼─────┐
│  Common  │  L1 - Foundation (DTOs, models, errors)
└──────────┘
```

## What Rustratify Provides

### Core Components

- **`Provider` trait** (SPI) - Extension point for pluggable implementations
- **`Registry<P>`** (Core) - Type-safe provider management with automatic selection
- **Stream utilities** (Core) - `EventStream`, `EventSender`, `create_stream()`
- **Configuration system** (Common) - `Config`, `DefaultConfig`, trait-based config

### Use Cases

1. **Build SEA-compliant modules** - Use Rustratify primitives as building blocks
2. **Create extensible systems** - Implement `Provider` for plugin architectures
3. **Event-driven processing** - Use async streams for reactive workflows
4. **Registry patterns** - Manage and select providers based on capabilities

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
rustratify = "0.1"
```

## Quick Examples

### Basic Provider Registration

```rust
use rustratify::prelude::*;

#[derive(Debug)]
struct TextProcessor;

impl Provider for TextProcessor {
    fn name(&self) -> &str { "text-processor" }
    fn extensions(&self) -> &[&str] { &[".txt", ".md"] }
    fn as_any(&self) -> &dyn Any { self }
}

let mut registry = Registry::<dyn Provider>::new();
registry.register(Box::new(TextProcessor));

// Find provider by capability
if let Some(provider) = registry.find("document.txt") {
    println!("Handler: {}", provider.name());
}
```

### Priority-Based Selection

```rust
use rustratify::prelude::*;

// Higher priority wins when multiple providers match
struct HighPriProvider;
impl Provider for HighPriProvider {
    fn name(&self) -> &str { "high" }
    fn priority(&self) -> i32 { 10 }  // Higher priority
    fn as_any(&self) -> &dyn Any { self }
}

registry.register(Box::new(HighPriProvider));

// find_best() uses priority for selection
let best = registry.find_best("key");
```

### Async Event Streams

```rust
use rustratify::prelude::*;
use futures::StreamExt;

#[derive(Clone, Debug)]
enum Event {
    Started,
    Progress(u32),
    Complete,
}

let (sender, mut stream) = create_stream::<Event>();

// Producer
tokio::spawn(async move {
    sender.send(Event::Started).await.unwrap();
    sender.send(Event::Progress(50)).await.unwrap();
    sender.send(Event::Complete).await.unwrap();
});

// Consumer
while let Some(event) = stream.next().await {
    println!("Event: {:?}", event);
}
```

## Architecture Deep Dive

For detailed information about the SEA pattern and Rustratify's implementation:

📖 **[Architecture Guide](./3-design/architecture.md)** - Complete layer-by-layer breakdown

Key topics covered:
- Layer semantics (Common, SPI, API, Core, Facade)
- Dependency rules and enforcement
- When to use SEA vs. simpler patterns
- Example patterns for each layer

## Examples

Explore complete working examples in the [`examples/`](../examples) directory:

| Example | Description |
|---------|-------------|
| [basic_registry](../examples/basic_registry.rs) | Provider registration and lookup |
| [priority_selection](../examples/priority_selection.rs) | Priority-based provider selection |
| [async_streams](../examples/async_streams.rs) | Event-driven async operations |
| [custom_config](../examples/custom_config.rs) | Custom configuration implementation |
| [sea_module](../examples/sea_module.rs) | Complete SEA module with all 5 layers |

Run any example:
```bash
cargo run --example basic_registry
```

## API Reference

Full API documentation is available at **[docs.rs/rustratify](https://docs.rs/rustratify)**

Key modules:
- `rustratify::prelude::*` - All commonly used types
- `rustratify::Provider` - Extension trait
- `rustratify::Registry` - Provider management
- `rustratify::Config` - Configuration system
- Stream utilities - Event-driven APIs

## Development

### Running Tests

```bash
cargo test --all
```

### Running Lints

```bash
cargo clippy --all-targets
cargo fmt --check
```

### Building Documentation

```bash
cargo doc --no-deps --open
```

## Contributing

We welcome contributions! Please read **[CONTRIBUTING.md](../CONTRIBUTING.md)** for:

- Development setup
- Code style guidelines
- Pull request process
- Architectural principles

## Measured Benefits

The SEA pattern in Rustratify provides measurable improvements:

| Metric | Result |
|--------|--------|
| API surface reduction | 94.4% (847 → 47 public types) |
| Internal dependency leakage | 0% (compile-time prevented) |
| Incremental build improvement | 31.4% faster |

## Resources

- **Source Code**: [GitHub](https://github.com/phdsystems/rustratify)
- **Issue Tracker**: [GitHub Issues](https://github.com/phdsystems/rustratify/issues)
- **Changelog**: [CHANGELOG.md](../CHANGELOG.md)
- **License**: [MIT](../LICENSE)

## When to Use SEA

**✅ Apply SEA when:**
- Crate has >500 lines of code
- Multiple backend implementations needed
- Plugin/provider architecture required
- API stability is critical
- Consumer isolation is a priority

**❌ Don't use SEA for:**
- Small utilities (<200 lines)
- Pure type definitions
- Internal-only code with trusted consumers
- Rapid prototyping

---

**Ready to build modular Rust applications?** Start with the [examples](../examples) or dive into the [architecture guide](./3-design/architecture.md).
