# Code Review Process

This document defines the code review process for swe-testrunner, with emphasis on async patterns and process management.

## Review Checklist

### 1. Async/Await Patterns

#### Process I/O

**Checklist:**
- [ ] Process stdout/stderr read using tokio's `AsyncBufReadExt`
- [ ] No blocking reads on process output
- [ ] Proper cancellation handling with `AtomicBool`

**Good Pattern:**
```rust
// swe-testrunner uses tokio async I/O for process output
let reader = BufReader::new(stdout);
let mut lines = reader.lines();
while let Ok(Some(line)) = lines.next_line().await {
    if cancelled.load(Ordering::SeqCst) {
        break;
    }
    tx.send(TestEvent::Output(output)).await?;
}
```

#### Channel Usage

**Checklist:**
- [ ] Bounded channels with appropriate buffer size
- [ ] Handle send errors (consumer dropped)
- [ ] Proper cleanup on cancellation

**Good Pattern:**
```rust
let (tx, rx) = mpsc::channel::<TestEvent>(100);

// Handle send failure gracefully
if tx.send(event).await.is_err() {
    break; // Consumer dropped, stop reading
}
```

### 2. Process Management

#### Spawning

**Checklist:**
- [ ] Proper error handling for spawn failures
- [ ] Child process stored for cleanup
- [ ] Working directory set correctly

**Good Pattern:**
```rust
let mut child = Command::new("npx")
    .args(&args)
    .current_dir(project_path)
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .map_err(|e| TestRunnerError::ProcessSpawnFailed(e.to_string()))?;
```

#### Cancellation

**Checklist:**
- [ ] Kill child process on cancel
- [ ] Set cancelled flag before kill
- [ ] Update status to "cancelled"

**Good Pattern:**
```rust
async fn cancel(&self, run_id: u32) -> Result<(), TestRunnerError> {
    let mut tests = self.running_tests.write().await;
    if let Some(running) = tests.get_mut(&run_id) {
        running.cancelled.store(true, Ordering::SeqCst);
        if let Some(ref mut child) = running.child {
            let _ = child.kill().await;
        }
        running.status.status = "cancelled".to_string();
    }
    Ok(())
}
```

### 3. Provider Implementation

#### Detection

**Checklist:**
- [ ] Check package.json dependencies
- [ ] Look for config files
- [ ] Handle missing files gracefully

#### File Discovery

**Checklist:**
- [ ] Use `walkdir` for recursive search
- [ ] Filter by correct extensions
- [ ] Handle symlinks appropriately
- [ ] Exclude node_modules

### 4. Error Handling

**Checklist:**
- [ ] Use `TestRunnerError` enum
- [ ] Propagate errors with context
- [ ] Log errors before returning

### 5. Concurrency

#### State Access

**Checklist:**
- [ ] Use `RwLock` for running_tests map
- [ ] Minimize lock duration
- [ ] Don't hold locks across await points

**Good Pattern:**
```rust
// Release lock before waiting on child
let mut tests = running_tests.write().await;
if let Some(running) = tests.get_mut(&run_id) {
    if let Some(mut child) = running.child.take() {
        drop(tests); // Release lock before blocking wait
        let exit_status = child.wait().await;
        // ...
    }
}
```

## Common Issues

| Issue | Detection | Prevention |
|-------|-----------|------------|
| Zombie processes | Tests leave processes running | Always kill on cancel/drop |
| Channel deadlock | Sender blocks indefinitely | Use bounded channels, handle errors |
| Lock contention | Slow test status updates | Minimize lock scope |
| File handle leaks | Process output not consumed | Complete stream consumption |

## Pre-Review Self-Check

Before submitting PR:

1. [ ] Run `cargo clippy -p testrunner-core`
2. [ ] Run `cargo test -p testrunner-core`
3. [ ] Check for proper cancellation handling
4. [ ] Verify error types are appropriate
5. [ ] Test with real Playwright project
