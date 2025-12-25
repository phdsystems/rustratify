# Code Quality Tools

This document covers the tools available for ensuring code quality in swe-testrunner.

## Standard Rust Tooling

### Compiler (`rustc`)

**What it catches:**
- Type errors
- Lifetime violations
- Ownership issues
- Unused variables/imports

**What it misses:**
- Runtime process management issues
- Channel deadlocks
- Resource leaks

### Clippy

```bash
cargo clippy -p testrunner-core --all-targets -- -D warnings
```

**What it catches:**
- Common mistakes and idioms
- Some async issues
- Code style violations

**Relevant lints:**
- `clippy::await_holding_lock` - Lock held across await
- `clippy::large_futures` - Large future size

### Testing

```bash
cargo test -p testrunner-core --all-targets
```

## Async-Specific Considerations

### Channel Usage

swe-testrunner uses bounded channels for event streaming:

```rust
let (tx, rx) = mpsc::channel::<TestEvent>(100);
```

**Key patterns:**
- Buffer size of 100 prevents unbounded memory growth
- Handle send errors (consumer dropped)
- Cancel flag checked in read loops

### Process Management

```rust
// Proper cancellation pattern
running.cancelled.store(true, Ordering::SeqCst);
if let Some(ref mut child) = running.child {
    let _ = child.kill().await;
}
```

**Checklist:**
- Always kill child process on cancel
- Set cancelled flag before kill
- Handle zombie processes

## Tool Configuration

### Cargo.toml

```toml
[lints.clippy]
await_holding_lock = "warn"
```

### CI Pipeline

```yaml
- name: Check
  run: cargo check -p testrunner-core --all-targets

- name: Clippy
  run: cargo clippy -p testrunner-core -- -D warnings

- name: Test
  run: cargo test -p testrunner-core

- name: Doc
  run: cargo doc -p testrunner-core --no-deps
```

## Detection Gaps

| Issue | Static Analysis | Runtime | Code Review |
|-------|-----------------|---------|-------------|
| Type errors | ✅ | ✅ | ✅ |
| Process leaks | ❌ | ⚠️ | ✅ |
| Channel deadlock | ❌ | ⚠️ | ✅ |
| Resource exhaustion | ❌ | ✅ | ✅ |

## Debugging

### Process Issues

```bash
# Check for orphan processes
ps aux | grep playwright

# Monitor process tree
pstree -p $$
```

### Async Issues

For complex async debugging, consider adding tokio-console:

```toml
[dependencies]
console-subscriber = { version = "0.4", optional = true }

[features]
console = ["console-subscriber"]
```
