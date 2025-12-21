# Rustratify - Test Document

This is a **test** markdown file for the fullstack example.

## Features

- Provider pattern demonstration
- Dynamic registry management
- File processing capabilities  
- REST API integration

## Code Example

```rust
let registry: Registry<dyn Provider> = Registry::new();
registry.register(Box::new(JsonProcessor::new()));
```

Check out the [documentation](https://docs.rs/rustratify) for more info.
