# Contributing to swe-testspy

## Development Setup

```bash
# Clone the repository
git clone <repo-url>
cd swe-studio

# Build the crate
cargo build -p swe-testspy

# Run tests
cargo test -p swe-testspy

# Run the CLI
cargo run -p swe-testspy -- scan
```

## Code Organization

| Module | Purpose |
|--------|---------|
| `types.rs` | Core data structures (TestType, MockViolation, etc.) |
| `classifier.rs` | Test file classification logic |
| `detector.rs` | Mock pattern detection with regex |
| `scanner.rs` | File walking and orchestration |
| `reporter.rs` | Output formatting |
| `main.rs` | CLI entry point |
| `lib.rs` | Public API exports |

## Adding New Mock Patterns

1. **Add regex pattern** in `detector.rs`:
```rust
impl MockDetector {
    pub fn new() -> Self {
        Self {
            // Add your pattern here
            new_pattern: Regex::new(r"your_pattern").unwrap(),
            // ...
        }
    }
}
```

2. **Add detection logic**:
```rust
fn detect_rust(&self, content: &str) -> Vec<LineMatch> {
    // Add pattern check
    if let Some(m) = self.new_pattern.find(line) {
        matches.push(LineMatch { ... });
    }
}
```

3. **Add tests**:
```rust
#[test]
fn test_detect_new_pattern() {
    let detector = MockDetector::new();
    let content = "...your test content...";
    let matches = detector.detect_rust(content);
    assert_eq!(matches.len(), 1);
}
```

## Adding New Languages

1. **Add to Language enum** in `types.rs`:
```rust
pub enum Language {
    Rust,
    TypeScript,
    JavaScript,
    Python,  // New
}
```

2. **Add extension mapping**:
```rust
pub fn from_extension(ext: &str) -> Option<Self> {
    match ext {
        "py" => Some(Language::Python),
        // ...
    }
}
```

3. **Add detection method** in `detector.rs`:
```rust
fn detect_python(&self, content: &str) -> Vec<LineMatch> {
    // ...
}
```

4. **Update detect_in_file**:
```rust
pub fn detect_in_file(...) -> Vec<MockViolation> {
    let matches = match language {
        Language::Python => self.detect_python(content),
        // ...
    };
}
```

## Testing

### Unit Tests
Each module has inline unit tests. Run with:
```bash
cargo test -p swe-testspy
```

### Integration Tests
Located in `tests/detection_test.rs`. Uses tempfile for fixture creation:
```rust
#[test]
fn test_full_scan() {
    let temp = TempDir::new().unwrap();
    // Create test files
    // Run scan
    // Assert results
}
```

## Code Style

- Follow Rust standard formatting (`cargo fmt`)
- Use `cargo clippy` for linting
- Document public APIs with doc comments
- Keep functions focused and small

## Pull Request Process

1. Create a feature branch
2. Make changes with tests
3. Run `cargo fmt && cargo clippy && cargo test`
4. Submit PR with description of changes
