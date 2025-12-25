# swe-terminal Data Flow Architecture

> **TLDR:** Terminal I/O flows bidirectionally from Frontend through Tauri Backend to SEA-layered core managing PTY processes. User input flows through React → Tauri → Service → Environment → PTY stdin. Terminal output streams from PTY stdout → Environment → Event Stream → Tauri Events → React, with platform-specific polling on Windows and async streams on Unix.

## Table of Contents
- [Overview](#overview)
- [Data Flow Diagram](#data-flow-diagram)
- [Layer-by-Layer Flow](#layer-by-layer-flow)
- [Bidirectional Data Flow](#bidirectional-data-flow)
- [Terminal Creation Example](#terminal-creation-example)
- [Data Transformations](#data-transformations)
- [File References](#file-references)

## Overview

The `swe-terminal` module implements terminal emulation with pluggable execution environments using the SEA pattern. It manages PTY (pseudo-terminal) processes with bidirectional data flow: user input flows down through layers to PTY stdin, while terminal output streams up through event channels to the frontend. The current implementation uses Nushell as the default integrated shell and supports local PTY execution, with SSH, containers, and pipe execution planned.

## Data Flow Diagram

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              FRONTEND                                        │
│                         gui/frontend/src/                                    │
│  ┌──────────────────┐  ┌──────────────────┐  ┌──────────────────┐           │
│  │  Terminal.tsx    │  │ useTerminal()    │  │ terminalStore    │           │
│  │  - XTerm.js UI   │  │ - React Hook     │  │ - State Mgmt     │           │
│  │  - Renders term  │  │ - invoke/listen  │  │ - Session list   │           │
│  └────┬─────────────┘  └────┬─────────────┘  └────┬─────────────┘           │
│       │ onData (input)      │                     │                          │
│       └─────────────────────┼─────────────────────┘                          │
│                             │                                                │
│   ┌─────────────────────────┼─────────────────────────────────┐             │
│   │ INPUT FLOW              │                   OUTPUT FLOW   │             │
│   │                         ▼                                 │             │
│   │  invoke("write_terminal",        listen("terminal-output-123",         │
│   │    {id, data})                      (event) => { ... })   │             │
│   │  JSON over Tauri IPC                Tauri Event Stream   │             │
└───┼─────────────────────────┼─────────────────────────────────┼─────────────┘
    │                         │                                 │
    │ USER INPUT              │                      TERMINAL OUTPUT
    ▼                         │                                 ▲
┌───┼─────────────────────────┼─────────────────────────────────┼─────────────┐
│   │          BACKEND        │                                 │             │
│   │   gui/backend/src/commands/                               │             │
│   │                         │                                 │             │
│   │  ┌──────────────────────▼──────────────────────┐          │             │
│   │  │     runtime/terminal.rs                     │          │             │
│   │  │                                              │          │             │
│   │  │  #[tauri::command]                           │          │             │
│   │  │  async fn create_terminal(app, cwd, rows, cols)         │             │
│   │  │    -> Result<u32, String> {                 │          │             │
│   │  │    let manager = TERMINAL_MANAGER.lock();   │          │             │
│   │  │    let id = manager.create_session(...)?;   │          │             │
│   │  │                                              │          │             │
│   │  │    // Platform-specific output reading      │          │             │
│   │  │    #[cfg(windows)]                           │          │             │
│   │  │    thread::spawn(move || {                   │          │             │
│   │  │        loop {                                 │          │             │
│   │  │            let bytes = manager.read(id)?;    │          │             │
│   │  │            app.emit("terminal-output-{id}", output)────────┘         │
│   │  │        }                                      │                       │
│   │  │    });                                        │                       │
│   │  │                                              │                       │
│   │  │    #[cfg(not(windows))]                      │                       │
│   │  │    tokio::spawn(async move {                 │                       │
│   │  │        loop {                                 │                       │
│   │  │            let bytes = manager.read(id)?;    │                       │
│   │  │            app.emit("terminal-output-{id}", output)────────┘         │
│   │  │        }                                      │                       │
│   │  │    });                                        │                       │
│   │  │                                              │                       │
│   │  │    Ok(id)                                    │                       │
│   │  │  }                                            │                       │
│   │  │                                              │                       │
│   │  │  #[tauri::command]                           │                       │
│   │  │  async fn write_terminal(id, data)           │                       │
│   │  │    -> Result<(), String> {                  │                       │
│   │  │    let manager = TERMINAL_MANAGER.lock();   │                       │
│   │  │    manager.write(id, data.as_bytes())?;    │                       │
│   │  │  }                                            │                       │
│   │  └─────────────────────┬────────────────────────┘                       │
│   │                        │                                                │
└───┼────────────────────────┼────────────────────────────────────────────────┘
    │                        │ use terminal_core::TerminalManager
    │                        │     (legacy, not SEA-compliant)
    ▼                        │
┌───┼────────────────────────┼────────────────────────────────────────────────┐
│   │    CORE - SEA LAYERS   │                                                │
│   │    crates/swe-terminal/│                                                │
│   │                        │                                                │
│   │  ┌─────────────────────▼─────────────────────────────────────┐         │
│   │  │  L5: FACADE (terminal/src/lib.rs)                         │         │
│   │  │                                                             │         │
│   │  │  pub fn create_service() -> DefaultTerminalService {       │         │
│   │  │      DefaultTerminalService::new()                         │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  Re-exports: TerminalService, TerminalConfig, SessionId,  │         │
│   │  │              TerminalSize, TerminalEvent, etc.             │         │
│   │  └─────────────────────┬───────────────────────────────────────┘         │
│   │                        │                                                │
│   │  ┌─────────────────────▼───────────────────────────────────────┐         │
│   │  │  L4: CORE (terminal-core/src/service.rs)                   │         │
│   │  │                                                             │         │
│   │  │  pub struct DefaultTerminalService {                       │         │
│   │  │      environments: EnvironmentRegistry,                    │         │
│   │  │      sessions: RwLock<HashMap<SessionId, SessionMapping>>,│         │
│   │  │      next_id: AtomicU32,                                   │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  struct SessionMapping {                                   │         │
│   │  │      env_name: String,         // "local-pty"              │         │
│   │  │      handle: SessionHandle,    // Internal handle          │         │
│   │  │      info: TerminalInfo,       // Metadata                 │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  #[async_trait]                                            │         │
│   │  │  impl TerminalService for DefaultTerminalService {         │         │
│   │  │      async fn create_session(&self, config, size)          │         │
│   │  │          -> Result<SessionId, TerminalError> {             │         │
│   │  │          // 1. Get environment from config                 │         │
│   │  │          let env_name = match config.environment {         │         │
│   │  │              EnvironmentConfig::LocalPty(_) => "local-pty",│         │
│   │  │          };                                                 │         │
│   │  │                                                             │         │
│   │  │          // 2. Get environment from registry               │         │
│   │  │          let env = self.environments.get(env_name)?;       │         │
│   │  │                                                             │         │
│   │  │          // 3. Spawn session in environment                │         │
│   │  │          let handle = env.spawn(&config.shell, size).await?;│         │
│   │  │                                                             │         │
│   │  │          // 4. Generate public session ID                  │         │
│   │  │          let session_id = SessionId::new(self.next_id++);  │         │
│   │  │                                                             │         │
│   │  │          // 5. Store mapping                               │         │
│   │  │          self.sessions.insert(session_id, SessionMapping {│         │
│   │  │              env_name, handle, info                        │         │
│   │  │          });                                                │         │
│   │  │                                                             │         │
│   │  │          Ok(session_id)                                    │         │
│   │  │      }                                                      │         │
│   │  │                                                             │         │
│   │  │      async fn write(&self, id: SessionId, data: &[u8])    │         │
│   │  │          -> Result<(), TerminalError> {                    │         │
│   │  │          // Get environment and handle from mapping        │         │
│   │  │          let mapping = self.sessions.get(&id)?;            │         │
│   │  │          let env = self.environments.get(&mapping.env_name)?;│        │
│   │  │                                                             │         │
│   │  │          // Delegate to environment                        │         │
│   │  │          env.write(mapping.handle, data).await             │         │
│   │  │      }                                                      │         │
│   │  │                                                             │         │
│   │  │      fn event_stream(&self, id: SessionId)                 │         │
│   │  │          -> Result<TerminalEventStream, TerminalError> {   │         │
│   │  │          let mapping = self.sessions.get(&id)?;            │         │
│   │  │          let env = self.environments.get(&mapping.env_name)?;│        │
│   │  │          Ok(env.event_stream(mapping.handle))              │         │
│   │  │      }                                                      │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  // Manages session ID → (environment, handle) mappings    │         │
│   │  │  // Routes operations to correct execution environment     │         │
│   │  └─────────────────────┬───────────────────────────────────────┘         │
│   │                        │                                                │
│   │  ┌─────────────────────▼───────────────────────────────────────┐         │
│   │  │  L3: API (terminal-api/src/lib.rs)                         │         │
│   │  │                                                             │         │
│   │  │  #[async_trait]                                            │         │
│   │  │  pub trait TerminalService: Send + Sync {                  │         │
│   │  │      async fn create_session(&self,                        │         │
│   │  │          config: TerminalConfig,                           │         │
│   │  │          size: TerminalSize) -> Result<SessionId, ...>;   │         │
│   │  │                                                             │         │
│   │  │      async fn write(&self, id: SessionId, data: &[u8])    │         │
│   │  │          -> Result<(), ...>;                               │         │
│   │  │                                                             │         │
│   │  │      fn event_stream(&self, id: SessionId)                 │         │
│   │  │          -> Result<TerminalEventStream, ...>;              │         │
│   │  │                                                             │         │
│   │  │      async fn resize(&self, id: SessionId, size: TerminalSize)│       │
│   │  │          -> Result<(), ...>;                               │         │
│   │  │                                                             │         │
│   │  │      async fn close(&self, id: SessionId) -> Result<(), ...>;│        │
│   │  │                                                             │         │
│   │  │      fn list(&self) -> Vec<TerminalInfo>;                  │         │
│   │  │      fn is_active(&self, id: SessionId) -> bool;           │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  pub type TerminalEventStream =                            │         │
│   │  │      Pin<Box<dyn Stream<Item = TerminalEvent> + Send>>;   │         │
│   │  │                                                             │         │
│   │  │  // Consumer-facing async API                              │         │
│   │  └─────────────────────┬───────────────────────────────────────┘         │
│   │                        │                                                │
│   │  ┌─────────────────────▼───────────────────────────────────────┐         │
│   │  │  L2: SPI (terminal-spi/src/lib.rs)                         │         │
│   │  │                                                             │         │
│   │  │  pub struct SessionHandle(pub u64);                        │         │
│   │  │                                                             │         │
│   │  │  #[async_trait]                                            │         │
│   │  │  pub trait ExecutionEnvironment: Provider + Send + Sync {  │         │
│   │  │      fn config(&self) -> &EnvironmentConfig;               │         │
│   │  │                                                             │         │
│   │  │      async fn spawn(&self,                                 │         │
│   │  │          shell: &ShellConfig,                              │         │
│   │  │          size: TerminalSize) -> Result<SessionHandle, ...>;│         │
│   │  │                                                             │         │
│   │  │      async fn write(&self, handle: SessionHandle,         │         │
│   │  │          data: &[u8]) -> Result<(), ...>;                  │         │
│   │  │                                                             │         │
│   │  │      fn event_stream(&self, handle: SessionHandle)         │         │
│   │  │          -> BoxStream<'static, TerminalEvent>;             │         │
│   │  │                                                             │         │
│   │  │      async fn resize(&self, handle: SessionHandle,        │         │
│   │  │          size: TerminalSize) -> Result<(), ...>;           │         │
│   │  │                                                             │         │
│   │  │      async fn close(&self, handle: SessionHandle)         │         │
│   │  │          -> Result<(), ...>;                               │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  // Provider trait for execution environments              │         │
│   │  └─────────────────────┬───────────────────────────────────────┘         │
│   │                        │                                                │
│   │  ┌─────────────────────▼───────────────────────────────────────┐         │
│   │  │  L4: CORE IMPL (terminal-core/src/environments/local_pty.rs)│        │
│   │  │                                                             │         │
│   │  │  pub struct LocalPtyEnvironment {                           │         │
│   │  │      sessions: RwLock<HashMap<SessionHandle, PtySession>>, │         │
│   │  │      next_handle: AtomicU64,                                │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  struct PtySession {                                        │         │
│   │  │      pty: Box<dyn PtyMaster>,     // portable-pty          │         │
│   │  │      writer: Box<dyn Write>,       // PTY stdin            │         │
│   │  │      reader: Box<dyn Read>,        // PTY stdout           │         │
│   │  │      event_tx: mpsc::Sender<TerminalEvent>,                │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  #[async_trait]                                            │         │
│   │  │  impl ExecutionEnvironment for LocalPtyEnvironment {       │         │
│   │  │      async fn spawn(&self, shell: &ShellConfig,           │         │
│   │  │          size: TerminalSize) -> Result<SessionHandle, ...> {│        │
│   │  │          // 1. Create PTY with portable-pty                │         │
│   │  │          let pty_system = native_pty_system();             │         │
│   │  │          let pty_pair = pty_system.openpty(PtySize {      │         │
│   │  │              rows: size.rows,                               │         │
│   │  │              cols: size.cols,                               │         │
│   │  │          })?;                                               │         │
│   │  │                                                             │         │
│   │  │          // 2. Spawn shell process                         │         │
│   │  │          let cmd = CommandBuilder::new(&shell.binary);     │         │
│   │  │          let child = pty_pair.slave.spawn_command(cmd)?;   │         │
│   │  │                                                             │         │
│   │  │          // 3. Get PTY I/O handles                         │         │
│   │  │          let writer = pty_pair.master.take_writer()?;      │         │
│   │  │          let reader = pty_pair.master.try_clone_reader()?; │         │
│   │  │                                                             │         │
│   │  │          // 4. Create event channel                        │         │
│   │  │          let (event_tx, event_rx) = mpsc::channel(100);   │         │
│   │  │                                                             │         │
│   │  │          // 5. Spawn reader thread                         │         │
│   │  │          tokio::spawn(async move {                          │         │
│   │  │              let mut buffer = [0u8; 8192];                  │         │
│   │  │              loop {                                         │         │
│   │  │                  match reader.read(&mut buffer) {           │         │
│   │  │                      Ok(n) if n > 0 => {                   │         │
│   │  │                          event_tx.send(TerminalEvent::Output(│       │
│   │  │                              OutputEvent {                   │         │
│   │  │                                  data: buffer[..n].to_vec() │         │
│   │  │                              }                               │         │
│   │  │                          )).await;                           │         │
│   │  │                      }                                       │         │
│   │  │                      Ok(0) | Err(_) => {                   │         │
│   │  │                          event_tx.send(TerminalEvent::Exited(..)).await;│
│   │  │                          break;                              │         │
│   │  │                      }                                       │         │
│   │  │                  }                                           │         │
│   │  │              }                                               │         │
│   │  │          });                                                │         │
│   │  │                                                             │         │
│   │  │          // 6. Store session                               │         │
│   │  │          let handle = SessionHandle::new(self.next_handle++);│        │
│   │  │          self.sessions.insert(handle, PtySession {         │         │
│   │  │              pty: pty_pair.master,                          │         │
│   │  │              writer, reader, event_tx,                      │         │
│   │  │          });                                                │         │
│   │  │                                                             │         │
│   │  │          Ok(handle)                                         │         │
│   │  │      }                                                      │         │
│   │  │                                                             │         │
│   │  │      async fn write(&self, handle: SessionHandle,         │         │
│   │  │          data: &[u8]) -> Result<(), ...> {                 │         │
│   │  │          let sessions = self.sessions.read().await;        │         │
│   │  │          let session = sessions.get(&handle)?;             │         │
│   │  │          session.writer.write_all(data)?;                  │         │
│   │  │          session.writer.flush()?;                           │         │
│   │  │          Ok(())                                             │         │
│   │  │      }                                                      │         │
│   │  │                                                             │         │
│   │  │      fn event_stream(&self, handle: SessionHandle)         │         │
│   │  │          -> BoxStream<'static, TerminalEvent> {            │         │
│   │  │          let sessions = self.sessions.read();              │         │
│   │  │          let session = sessions.get(&handle)?;             │         │
│   │  │          // Return clone of event receiver as stream       │         │
│   │  │          Box::pin(ReceiverStream::new(session.event_rx))  │         │
│   │  │      }                                                      │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  // PTY management via portable-pty                        │         │
│   │  └─────────────────────┬───────────────────────────────────────┘         │
│   │                        │                                                │
│   │  ┌─────────────────────▼───────────────────────────────────────┐         │
│   │  │  L1: COMMON (terminal-common/src/)                          │         │
│   │  │                                                             │         │
│   │  │  #[derive(Debug, Clone, Copy, Serialize, Deserialize)]     │         │
│   │  │  pub struct SessionId(pub u32);                            │         │
│   │  │                                                             │         │
│   │  │  #[derive(Debug, Clone, Serialize, Deserialize)]           │         │
│   │  │  pub struct TerminalSize {                                 │         │
│   │  │      pub rows: u16,                                        │         │
│   │  │      pub cols: u16,                                        │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  #[derive(Debug, Clone, Serialize, Deserialize)]           │         │
│   │  │  pub enum TerminalEvent {                                  │         │
│   │  │      Output(OutputEvent),                                  │         │
│   │  │      Exited(ExitedEvent),                                  │         │
│   │  │      Resized(ResizedEvent),                                │         │
│   │  │      Error(ErrorEvent),                                    │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  #[derive(Debug, Clone, Serialize, Deserialize)]           │         │
│   │  │  pub struct OutputEvent {                                  │         │
│   │  │      pub data: Vec<u8>,                                    │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  pub struct TerminalConfig {                               │         │
│   │  │      pub shell: ShellConfig,                               │         │
│   │  │      pub environment: EnvironmentConfig,                   │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  pub enum EnvironmentConfig {                              │         │
│   │  │      LocalPty(LocalPtyConfig),                             │         │
│   │  │      Ssh(SshConfig),        // Future                      │         │
│   │  │      Container(ContainerConfig),  // Future                │         │
│   │  │      Pipe(PipeConfig),      // Future                      │         │
│   │  │  }                                                          │         │
│   │  │                                                             │         │
│   │  │  // Shared types, events, errors                           │         │
│   │  └─────────────────────────────────────────────────────────────┘         │
│   │                                                                          │
└───┼──────────────────────────────────────────────────────────────────────────┘
    │
    ▼
┌────────────────────────────────┐
│     PTY Process (Nushell)      │
│  - stdin: receives user input  │
│  - stdout: emits terminal output│
│  - managed by portable-pty     │
└────────────────────────────────┘
```

## Layer-by-Layer Flow

### Frontend → Backend (User Input)

**Data In:** User keystrokes in XTerm.js
```typescript
// XTerm.js onData callback
terminal.onData((data) => {
  invoke("write_terminal", { id: sessionId, data })
});

// Example: user presses Enter
data = "\r"  // Carriage return
```

**Transform:** JavaScript string → JSON → Rust String → bytes

### Backend → Core (Write Command)

**Location:** `gui/backend/src/commands/runtime/terminal.rs`

```rust
#[tauri::command]
pub async fn write_terminal(id: u32, data: String) -> Result<(), String> {
    let manager = TERMINAL_MANAGER.lock().unwrap();
    manager.write(id, data.as_bytes()).map_err(|e| e.to_string())
}
```

**Note:** Current backend uses legacy `terminal-core::TerminalManager` directly, not the SEA service. Expected migration:

```rust
// Expected SEA-compliant implementation
lazy_static! {
    static ref TERMINAL_SERVICE: Mutex<DefaultTerminalService> =
        Mutex::new(create_service());
}

#[tauri::command]
pub async fn write_terminal(id: u32, data: String) -> Result<(), String> {
    let service = TERMINAL_SERVICE.lock().await;
    let session_id = SessionId::new(id);
    service.write(session_id, data.as_bytes())
        .await
        .map_err(|e| e.to_string())
}
```

### L3 API → L4 Core (Service Implementation)

**Location:** `crates/swe-terminal/terminal-core/src/service.rs`

```rust
#[async_trait]
impl TerminalService for DefaultTerminalService {
    async fn write(&self, id: SessionId, data: &[u8])
        -> TerminalResult<()> {
        // 1. Lookup session mapping
        let sessions = self.sessions.read()
            .map_err(|_| TerminalError::Lock("..."))?;

        let mapping = sessions.get(&id)
            .ok_or(TerminalError::SessionNotFound(id))?;

        // 2. Get environment from registry
        let env = self.environments.get(&mapping.env_name)
            .ok_or_else(|| TerminalError::Config(...))?;

        // 3. Delegate to environment
        env.write(mapping.handle, data)
            .await
            .map_err(TerminalError::Environment)
    }
}
```

**Key responsibilities:**
- Translate public SessionId → internal (env_name, SessionHandle)
- Route to correct execution environment
- Convert errors to TerminalError

### L2 SPI → L4 Implementation (PTY Write)

**Location:** `crates/swe-terminal/terminal-core/src/environments/local_pty.rs`

```rust
#[async_trait]
impl ExecutionEnvironment for LocalPtyEnvironment {
    async fn write(&self, handle: SessionHandle, data: &[u8])
        -> Result<(), EnvironmentError> {
        // 1. Get session from internal HashMap
        let sessions = self.sessions.read().await;
        let session = sessions.get(&handle)
            .ok_or(EnvironmentError::SessionNotFound)?;

        // 2. Write to PTY stdin
        task::spawn_blocking(move || {
            session.writer.write_all(data)?;
            session.writer.flush()?;
            Ok(())
        }).await
    }
}
```

**Transform:** &[u8] → PTY stdin pipe

### PTY Output → Event Stream (Background Reader)

**Location:** `crates/swe-terminal/terminal-core/src/environments/local_pty.rs`

```rust
// Spawned during session creation
tokio::spawn(async move {
    let mut buffer = [0u8; 8192];
    loop {
        match reader.read(&mut buffer) {
            Ok(n) if n > 0 => {
                // Send output event
                event_tx.send(TerminalEvent::Output(OutputEvent {
                    data: buffer[..n].to_vec(),
                })).await;
            }
            Ok(0) => {
                // EOF - process exited
                event_tx.send(TerminalEvent::Exited(ExitedEvent {
                    exit_code: None,
                })).await;
                break;
            }
            Err(e) => {
                // Error reading
                event_tx.send(TerminalEvent::Error(ErrorEvent {
                    message: e.to_string(),
                })).await;
                break;
            }
        }
    }
});
```

**Transform:** PTY stdout → Vec<u8> → OutputEvent → TerminalEvent

### Backend Output Polling (Platform-Specific)

**Location:** `gui/backend/src/commands/runtime/terminal.rs`

**Windows (Dedicated Thread):**
```rust
#[cfg(windows)]
{
    let terminal_id = id;
    let app_handle = app.clone();

    thread::spawn(move || {
        loop {
            thread::sleep(Duration::from_millis(10));

            let result = {
                let manager = TERMINAL_MANAGER.lock().unwrap();
                manager.read(terminal_id)
            };

            match result {
                Ok(Some(bytes)) => {
                    let output = String::from_utf8_lossy(&bytes).to_string();
                    app_handle.emit(
                        &format!("terminal-output-{}", terminal_id),
                        &output
                    );
                }
                Ok(None) => { /* No data */ }
                Err(e) => { /* Handle error */ }
            }
        }
    });
}
```

**Unix (Async Task):**
```rust
#[cfg(not(windows))]
{
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(10)).await;

            let result = {
                let manager = TERMINAL_MANAGER.lock().unwrap();
                manager.read(terminal_id)
            };

            match result {
                Ok(Some(bytes)) => {
                    let output = String::from_utf8_lossy(&bytes).to_string();
                    app.emit(
                        &format!("terminal-output-{}", terminal_id),
                        &output
                    );
                }
                Ok(None) => { /* No data */ }
                Err(e) => { /* Handle error */ }
            }
        }
    });
}
```

**Note:** This polling approach will be replaced with the SEA event stream:

```rust
// Expected SEA-compliant implementation
#[tauri::command]
pub async fn create_terminal(...) -> Result<u32, String> {
    let service = TERMINAL_SERVICE.lock().await;
    let session_id = service.create_session(config, size).await?;

    // Get event stream
    let mut stream = service.event_stream(session_id)?;

    // Forward events to frontend
    tokio::spawn(async move {
        while let Some(event) = stream.next().await {
            match event {
                TerminalEvent::Output(output) => {
                    let text = String::from_utf8_lossy(&output.data);
                    app.emit(&format!("terminal-output-{}", session_id.0), &text);
                }
                TerminalEvent::Exited(_) => {
                    app.emit(&format!("terminal-exited-{}", session_id.0), ());
                    break;
                }
                _ => {}
            }
        }
    });

    Ok(session_id.0)
}
```

### Backend → Frontend (Tauri Events)

**Tauri Event Emission:**
```rust
app.emit("terminal-output-123", "Hello from Nushell\n");
```

**Frontend Event Listener:**
```typescript
// Subscribe to terminal output
const unlisten = await listen<string>(
  `terminal-output-${sessionId}`,
  (event) => {
    terminal.write(event.payload);
  }
);

// Cleanup on unmount
return () => { unlisten(); };
```

## Bidirectional Data Flow

### Complete Round-Trip Example

```
USER TYPES "ls" + ENTER
  │
  ▼
XTerm.js onData("ls\r")
  │
  ▼
invoke("write_terminal", {id: 1, data: "ls\r"})
  │
  ▼
Tauri IPC (JSON)
  │
  ▼
Backend write_terminal(1, "ls\r")
  │
  ▼
TERMINAL_MANAGER.write(1, b"ls\r")
  │
  ▼
[SEA Service Layer]
DefaultTerminalService.write(SessionId(1), b"ls\r")
  │
  ▼
LocalPtyEnvironment.write(SessionHandle(123), b"ls\r")
  │
  ▼
PTY stdin.write_all(b"ls\r")
  │
  ▼
┌─────────────────────────┐
│  Nushell Process        │
│  - Receives "ls\r"      │
│  - Executes ls command  │
│  - Writes to stdout     │
└───────────┬─────────────┘
            │
            ▼
PTY stdout (raw bytes)
  │
  ▼
Reader thread: read(&mut buffer)
  │
  ▼
event_tx.send(TerminalEvent::Output(OutputEvent {
    data: b"file1.txt\nfile2.txt\n..."
}))
  │
  ▼
[SEA Event Stream]
ExecutionEnvironment.event_stream() → Stream<TerminalEvent>
  │
  ▼
Backend polling loop reads events
  │
  ▼
app.emit("terminal-output-1", "file1.txt\nfile2.txt\n...")
  │
  ▼
Tauri Event Bus
  │
  ▼
Frontend listen() callback
  │
  ▼
terminal.write("file1.txt\nfile2.txt\n...")
  │
  ▼
XTerm.js renders output
  │
  ▼
USER SEES OUTPUT
```

## Terminal Creation Example

```
1. USER ACTION
   └─> User clicks "New Terminal" button

2. FRONTEND (React)
   └─> Terminal.tsx calls useTerminal hook
       └─> Hook invokes: invoke("create_terminal", {
             cwd: "/workspace",
             rows: 24,
             cols: 80
           })

3. TAURI IPC LAYER
   └─> Serializes to JSON, sends over IPC channel

4. BACKEND (Tauri Command)
   └─> gui/backend/src/commands/runtime/terminal.rs::create_terminal()
       ├─> Gets: TERMINAL_MANAGER.lock()
       ├─> Calls: manager.create_session(cwd, rows, cols)
       └─> Spawns: Output polling loop (platform-specific)

5. CORE LAYER (SEA Pattern - Expected)
   └─> crates/swe-terminal/terminal-core/src/service.rs
       ├─> DefaultTerminalService::create_session()
       ├─> Determines environment: "local-pty"
       ├─> Gets: self.environments.get("local-pty")
       └─> Calls: env.spawn(shell_config, size)

6. ENVIRONMENT LAYER
   └─> crates/swe-terminal/terminal-core/src/environments/local_pty.rs
       ├─> Creates PTY: pty_system.openpty(PtySize { rows, cols })
       ├─> Spawns shell: pty_pair.slave.spawn_command(nushell)
       ├─> Gets I/O: writer (stdin), reader (stdout)
       ├─> Creates event channel: mpsc::channel(100)
       ├─> Spawns reader thread: reads stdout → sends events
       └─> Returns: SessionHandle(123)

7. SESSION STORAGE
   └─> Service stores mapping:
       SessionId(1) → SessionMapping {
           env_name: "local-pty",
           handle: SessionHandle(123),
           info: TerminalInfo { ... }
       }

8. RETURN PATH
   └─> SessionId(1) → u32
       └─> Result<u32, String> to backend
           └─> Serde serializes to JSON
               └─> Tauri IPC sends to frontend
                   └─> React stores session ID
                       └─> XTerm.js renders empty terminal

9. OUTPUT STARTS FLOWING
   └─> PTY stdout → Reader thread → Events → Backend polling → Tauri events → Frontend → XTerm.js
```

## Data Transformations

### 1. User Input → PTY Stdin

```typescript
// XTerm.js (Frontend)
terminal.onData((data) => {
  // data = "ls\r" (user typed ls + Enter)
  invoke("write_terminal", { id: sessionId, data });
});

// ↓ Tauri IPC (JSON)
{
  "cmd": "write_terminal",
  "id": 1,
  "data": "ls\r"
}

// ↓ Backend (Rust)
fn write_terminal(id: u32, data: String) {
  // id = 1, data = "ls\r"
  manager.write(id, data.as_bytes())
  // data.as_bytes() = [108, 115, 13] (b"ls\r")
}

// ↓ Core Service
SessionId(1) → SessionHandle(123)
env.write(handle, &[108, 115, 13])

// ↓ PTY Environment
session.writer.write_all(&[108, 115, 13])

// ↓ PTY stdin pipe
raw bytes: [108, 115, 13]

// ↓ Shell process receives
Nushell stdin: "ls\r"
```

### 2. PTY Stdout → Frontend Display

```
// PTY stdout (raw bytes)
[102, 105, 108, 101, 49, 46, 116, 120, 116, 10]  // "file1.txt\n"

// ↓ Reader thread
buffer[..n].to_vec() → Vec<u8>

// ↓ Event channel
TerminalEvent::Output(OutputEvent {
    data: vec![102, 105, 108, 101, 49, 46, 116, 120, 116, 10]
})

// ↓ Backend polling (legacy) or event stream (SEA)
String::from_utf8_lossy(&bytes) → "file1.txt\n"

// ↓ Tauri event emission
app.emit("terminal-output-1", "file1.txt\n")

// ↓ Tauri Event Bus (JSON)
{
  "event": "terminal-output-1",
  "payload": "file1.txt\n"
}

// ↓ Frontend listener
listen<string>("terminal-output-1", (event) => {
  terminal.write(event.payload);  // "file1.txt\n"
})

// ↓ XTerm.js
Renders "file1.txt\n" with ANSI escape code processing
```

### 3. Terminal Size Changes

```typescript
// Frontend resize
terminal.onResize(({ cols, rows }) => {
  invoke("resize_terminal", { id: sessionId, rows, cols });
});

// ↓ Backend
fn resize_terminal(id: u32, rows: u16, cols: u16) {
  manager.resize(id, rows, cols)
}

// ↓ Core Service
let size = TerminalSize::new(rows, cols);
env.resize(handle, size)

// ↓ PTY Environment
pty.resize(PtySize { rows, cols })

// ↓ PTY system call
ioctl(pty_fd, TIOCSWINSZ, &winsize)

// ↓ Shell process receives SIGWINCH signal
Nushell adjusts prompt width
```

## File References

### Frontend (GUI)
- **Components:** `gui/frontend/src/components/Terminal.tsx` (expected)
- **Hooks:** `gui/frontend/src/hooks/useTerminal.ts` (expected)
- **XTerm.js:** Terminal emulator library

### Backend (Tauri)
- **Commands:** `gui/backend/src/commands/runtime/terminal.rs`
- **Command Entry:** `gui/backend/src/commands/runtime/mod.rs`
- **Legacy Usage:** Uses `terminal-core::TerminalManager` directly

### Core (SEA Pattern)
- **L5 Facade:** `crates/swe-terminal/terminal/src/lib.rs`
- **L4 Core Service:** `crates/swe-terminal/terminal-core/src/service.rs`
- **L4 Core Environment:** `crates/swe-terminal/terminal-core/src/environments/local_pty.rs`
- **L4 Core Registry:** `crates/swe-terminal/terminal-core/src/environments/mod.rs`
- **L3 API Trait:** `crates/swe-terminal/terminal-api/src/lib.rs`
- **L2 SPI Trait:** `crates/swe-terminal/terminal-spi/src/lib.rs`
- **L1 Common Types:** `crates/swe-terminal/terminal-common/src/types.rs`
- **L1 Common Config:** `crates/swe-terminal/terminal-common/src/config.rs`
- **L1 Common Events:** `crates/swe-terminal/terminal-common/src/event.rs`
- **L1 Common Errors:** `crates/swe-terminal/terminal-common/src/error.rs`

### Legacy (Pre-SEA)
- **Old Manager:** `crates/terminal-core/src/manager.rs` (to be phased out)

### External Dependencies
- **portable-pty:** PTY abstraction for Windows/Unix/macOS
- **tokio:** Async runtime for I/O
- **futures:** Stream trait for events
- **Nushell:** Default integrated shell
