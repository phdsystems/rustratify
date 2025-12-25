# SWE Terminal - Architecture

> "From local PTY to remote execution environments"

## Overview

**SWE Terminal** is a terminal execution framework built on the Rustratify SEA (Separation of Extension from API) pattern. It migrates the legacy `terminal-core` synchronous PTY implementation to a fully async, extensible architecture that supports multiple execution environments (local PTY, SSH, containers, pipes) while maintaining Nushell as the consistent shell across all environments.

This document describes the architecture, data flow, and component interactions.

For the overall SWE Studio architecture, see: [SWE Studio Architecture](../../../../../doc/3-design/architecture.md)

## High-Level Architecture

```mermaid
flowchart TB
    subgraph Consumers["Consumer Layer"]
        GUI[GUI Backend<br/>Tauri Commands]
        TUI[TUI Application<br/>Ratatui]
        CLI[CLI Tools]
    end

    subgraph Facade["L5: Facade (swe-terminal/terminal)"]
        CreateService[create_service<br/>Factory Function]
        Exports[Re-exports:<br/>Types, Traits, Events]
    end

    subgraph API["L3: API Layer (terminal-api)"]
        TerminalService[TerminalService<br/>Async Trait]
        TSMethods[create_session<br/>write<br/>output_stream<br/>resize<br/>close<br/>list]
    end

    subgraph SPI["L2: SPI Layer (terminal-spi)"]
        ExecEnv[ExecutionEnvironment<br/>Async Trait]
        EEMethods[spawn<br/>write<br/>read_stream<br/>resize<br/>close]
    end

    subgraph Common["L1: Common Layer (terminal-common)"]
        Types[Types:<br/>SessionId<br/>TerminalInfo]
        Config[Config:<br/>TerminalConfig<br/>ShellConfig<br/>EnvironmentConfig]
        Settings[Settings:<br/>TerminalSettings<br/>Appearance/Theme/Behavior]
        Events[Events:<br/>TerminalEvent<br/>Output/Resize/Exit]
        Errors[Errors:<br/>TerminalError]
    end

    subgraph Core["L4: Core Layer (terminal-core)"]
        DefaultService[DefaultTerminalService]
        LocalPty[LocalPtyEnvironment<br/>portable-pty]
        SshEnv[SshEnvironment<br/>Future]
        ContainerEnv[ContainerEnvironment<br/>Future]
        Registry[EnvironmentRegistry]
    end

    GUI --> Facade
    TUI --> Facade
    CLI --> Facade

    Facade --> API
    Facade --> Common

    API --> SPI
    API --> Common

    SPI --> Common

    Core --> SPI
    Core --> Common
    DefaultService --> LocalPty
    DefaultService --> Registry
    Registry --> LocalPty
    Registry --> SshEnv
    Registry --> ContainerEnv
```

## Design Philosophy

### Key Architectural Decisions

1. **Core Abstraction**: `ExecutionEnvironment` trait defines WHERE commands execute
   - LocalPty: Native PTY using portable-pty
   - SSH: Remote execution via SSH
   - Container: Docker/Podman containers
   - Pipe: Direct process stdin/stdout

2. **Shell Consistency**: Nushell remains constant across ALL environments
   - Same shell experience everywhere
   - Consistent command syntax
   - Predictable behavior

3. **Async-First Design**: All traits are async from day one
   - PTY operations use `spawn_blocking` internally
   - Non-blocking I/O throughout
   - Efficient resource utilization

4. **Event Streaming**: Push-based event model using `rustratify::EventStream`
   - Real-time terminal output streaming
   - No polling required
   - Backpressure handling

5. **Configuration Hierarchy**: Clear separation of concerns
   - `TerminalConfig`: What to run (shell + where)
   - `ShellConfig`: Shell-specific settings (binary, args)
   - `EnvironmentConfig`: Environment-specific settings (PTY, SSH, Container)

## Five-Layer Architecture

Following the Rustratify SEA pattern, swe-terminal is organized into five distinct layers:

```
swe-terminal/
├── terminal-common/     # L1: Shared types, config, errors, events
├── terminal-spi/        # L2: ExecutionEnvironment trait (provider interface)
├── terminal-api/        # L3: TerminalService trait (consumer interface)
├── terminal-core/       # L4: Implementation (providers + default service)
└── terminal/            # L5: Facade (re-exports + factory functions)
```

### L1: Common Layer (terminal-common)

**Purpose:** Shared data structures and types used across all layers

**Key Types:**

```rust
// Configuration
pub struct TerminalConfig {
    pub shell: ShellConfig,
    pub environment: EnvironmentConfig,
}

pub struct ShellConfig {
    pub binary_path: Option<PathBuf>,
    pub args: Vec<String>,
}

pub enum EnvironmentConfig {
    LocalPty { rows: u16, cols: u16 },
    Ssh { host: String, port: u16, user: String },
    Container { name: String, image: Option<String> },
    Pipe { command: String },
}

// Identifiers
pub struct SessionId(pub u32);

pub struct TerminalInfo {
    pub id: SessionId,
    pub title: String,
    pub environment: String,
    pub created_at: SystemTime,
}

// Events
pub enum TerminalEvent {
    Output { data: Vec<u8> },
    Resize { rows: u16, cols: u16 },
    Exit { code: i32 },
}

// Errors
#[derive(Error, Debug)]
pub enum TerminalError {
    #[error("Failed to spawn shell: {0}")]
    SpawnError(String),

    #[error("Session not found: {0}")]
    SessionNotFound(SessionId),

    #[error("Environment not supported: {0}")]
    UnsupportedEnvironment(String),

    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),
}
```

**Dependencies:** Standard library, serde, thiserror

### L2: SPI Layer (terminal-spi)

**Purpose:** Service Provider Interface - trait that environment implementations provide

**Key Trait:**

```rust
use async_trait::async_trait;
use rustratify::EventStream;

/// Represents an execution environment where commands run
#[async_trait]
pub trait ExecutionEnvironment: Send + Sync {
    /// Returns the environment name (e.g., "local-pty", "ssh", "container")
    fn name(&self) -> &str;

    /// Spawn a shell in this environment
    async fn spawn(
        &self,
        shell_config: &ShellConfig,
        cwd: Option<&Path>,
    ) -> Result<SessionId, TerminalError>;

    /// Write data to a session
    async fn write(
        &self,
        session_id: SessionId,
        data: &[u8],
    ) -> Result<(), TerminalError>;

    /// Get a stream of terminal events (output, resize, exit)
    async fn read_stream(
        &self,
        session_id: SessionId,
    ) -> Result<EventStream<TerminalEvent>, TerminalError>;

    /// Resize the terminal
    async fn resize(
        &self,
        session_id: SessionId,
        rows: u16,
        cols: u16,
    ) -> Result<(), TerminalError>;

    /// Close a session
    async fn close(
        &self,
        session_id: SessionId,
    ) -> Result<(), TerminalError>;
}
```

**Dependencies:** terminal-common, async-trait, rustratify

**Implementors:** Providers in terminal-core (LocalPtyEnvironment, SshEnvironment, etc.)

### L3: API Layer (terminal-api)

**Purpose:** Consumer-facing async API for terminal operations

**Key Trait:**

```rust
use async_trait::async_trait;
use rustratify::EventStream;

/// Stream of terminal events (using rustratify::EventStream)
pub type TerminalEventStream = EventStream<TerminalEvent>;

/// Main consumer API for terminal operations
///
/// This trait provides the high-level interface for creating and managing
/// terminal sessions across different execution environments.
#[async_trait]
pub trait TerminalService: Send + Sync {
    /// Create a new terminal session
    ///
    /// # Arguments
    /// * `config` - Terminal configuration (shell + environment)
    /// * `cwd` - Optional working directory
    ///
    /// # Returns
    /// * Session ID and event stream for real-time updates
    async fn create_session(
        &self,
        config: TerminalConfig,
        cwd: Option<&Path>,
    ) -> Result<(SessionId, TerminalEventStream), TerminalError>;

    /// Write data to a terminal session
    async fn write(
        &self,
        session_id: SessionId,
        data: &[u8],
    ) -> Result<(), TerminalError>;

    /// Get the output stream for an existing session
    async fn output_stream(
        &self,
        session_id: SessionId,
    ) -> Result<TerminalEventStream, TerminalError>;

    /// Resize a terminal session
    async fn resize(
        &self,
        session_id: SessionId,
        rows: u16,
        cols: u16,
    ) -> Result<(), TerminalError>;

    /// Close a terminal session
    async fn close(
        &self,
        session_id: SessionId,
    ) -> Result<(), TerminalError>;

    /// List all active sessions
    async fn list(&self) -> Vec<TerminalInfo>;
}
```

**Dependencies:** terminal-common, terminal-spi, async-trait, rustratify

### L4: Core Layer (terminal-core)

**Purpose:** Default implementations of environments and service

**Key Components:**

#### DefaultTerminalService

Implements `TerminalService` by delegating to environment providers via registry.

```rust
pub struct DefaultTerminalService {
    registry: Arc<RwLock<EnvironmentRegistry>>,
    sessions: Arc<RwLock<HashMap<SessionId, SessionInfo>>>,
    next_id: AtomicU32,
}

struct SessionInfo {
    environment: String,
    config: TerminalConfig,
    created_at: SystemTime,
}
```

#### LocalPtyEnvironment

Implements `ExecutionEnvironment` for local PTY using `portable-pty`.

```rust
pub struct LocalPtyEnvironment {
    sessions: Arc<RwLock<HashMap<SessionId, PtySession>>>,
    next_id: AtomicU32,
}

struct PtySession {
    id: SessionId,
    pair: PtyPair,
    writer: Box<dyn Write + Send>,
    reader: Box<dyn Read + Send>,
}

#[async_trait]
impl ExecutionEnvironment for LocalPtyEnvironment {
    fn name(&self) -> &str { "local-pty" }

    async fn spawn(&self, shell_config: &ShellConfig, cwd: Option<&Path>)
        -> Result<SessionId, TerminalError>
    {
        // Use spawn_blocking for PTY operations
        tokio::task::spawn_blocking(move || {
            let pty_system = native_pty_system();
            let pair = pty_system.openpty(PtySize { ... })?;

            let mut cmd = CommandBuilder::new(shell_binary);
            cmd.args(shell_config.args);
            if let Some(dir) = cwd { cmd.cwd(dir); }

            pair.slave.spawn_command(cmd)?;

            // Store session and return ID
            // ...
        }).await?
    }

    async fn read_stream(&self, session_id: SessionId)
        -> Result<EventStream<TerminalEvent>, TerminalError>
    {
        // Create tokio channel for events
        let (tx, rx) = mpsc::channel(100);

        // Spawn task to read PTY output
        tokio::spawn(async move {
            loop {
                // Read from PTY in spawn_blocking
                let data = spawn_blocking(|| {
                    // Non-blocking read
                }).await?;

                if let Some(bytes) = data {
                    tx.send(TerminalEvent::Output { data: bytes }).await?;
                } else {
                    break;
                }
            }
        });

        // Convert channel to EventStream
        Ok(Box::pin(ReceiverStream::new(rx)))
    }

    // ... other methods
}
```

#### EnvironmentRegistry

Registry for managing environment providers.

```rust
use rustratify::Registry;

pub struct EnvironmentRegistry {
    providers: HashMap<String, Arc<dyn ExecutionEnvironment>>,
}

impl EnvironmentRegistry {
    pub fn new() -> Self {
        let mut registry = Self { providers: HashMap::new() };

        // Register default environments
        registry.register(Arc::new(LocalPtyEnvironment::new()));

        registry
    }

    pub fn register(&mut self, env: Arc<dyn ExecutionEnvironment>) {
        self.providers.insert(env.name().to_string(), env);
    }

    pub fn get(&self, name: &str) -> Option<Arc<dyn ExecutionEnvironment>> {
        self.providers.get(name).cloned()
    }

    pub fn resolve_config(&self, config: &EnvironmentConfig)
        -> Result<Arc<dyn ExecutionEnvironment>, TerminalError>
    {
        let name = match config {
            EnvironmentConfig::LocalPty { .. } => "local-pty",
            EnvironmentConfig::Ssh { .. } => "ssh",
            EnvironmentConfig::Container { .. } => "container",
            EnvironmentConfig::Pipe { .. } => "pipe",
        };

        self.get(name).ok_or_else(||
            TerminalError::UnsupportedEnvironment(name.to_string())
        )
    }
}
```

**Dependencies:** terminal-common, terminal-spi, terminal-api, portable-pty, tokio, rustratify

**Future Environments:**
- `SshEnvironment`: SSH remote execution
- `ContainerEnvironment`: Docker/Podman containers
- `PipeEnvironment`: Direct process pipes

### L5: Facade Layer (terminal)

**Purpose:** Single entry point for consumers with convenience functions

```rust
// Re-export everything from lower layers
pub use terminal_common::*;
pub use terminal_spi::ExecutionEnvironment;
pub use terminal_api::{TerminalService, TerminalEventStream};

// Re-export core implementations for extensibility
pub use terminal_core::{
    DefaultTerminalService,
    LocalPtyEnvironment,
    EnvironmentRegistry,
};

/// Create a new terminal service with default configuration
///
/// # Example
/// ```rust
/// use swe_terminal::*;
///
/// #[tokio::main]
/// async fn main() {
///     let service = create_service();
///
///     let config = TerminalConfig {
///         shell: ShellConfig::default_nushell(),
///         environment: EnvironmentConfig::LocalPty { rows: 24, cols: 80 },
///     };
///
///     let (session_id, mut stream) = service
///         .create_session(config, None)
///         .await
///         .unwrap();
///
///     // Read terminal output
///     while let Some(event) = stream.next().await {
///         match event {
///             TerminalEvent::Output { data } => {
///                 print!("{}", String::from_utf8_lossy(&data));
///             }
///             TerminalEvent::Exit { code } => break,
///             _ => {}
///         }
///     }
/// }
/// ```
pub fn create_service() -> Arc<dyn TerminalService> {
    Arc::new(DefaultTerminalService::new())
}

/// Create a service with custom environment registry
pub fn create_service_with_registry(
    registry: EnvironmentRegistry
) -> Arc<dyn TerminalService> {
    Arc::new(DefaultTerminalService::with_registry(registry))
}
```

**Dependencies:** All lower layers

## Data Flow

### Session Creation Flow

```mermaid
sequenceDiagram
    participant Consumer
    participant Facade as terminal (L5)
    participant Service as TerminalService (L3)
    participant Core as DefaultTerminalService (L4)
    participant Registry as EnvironmentRegistry (L4)
    participant Env as ExecutionEnvironment (L2)
    participant PTY as LocalPtyEnvironment (L4)

    Consumer->>Facade: create_service()
    Facade->>Core: DefaultTerminalService::new()
    Core->>Registry: EnvironmentRegistry::new()
    Registry->>PTY: register(LocalPtyEnvironment)
    Registry-->>Core: registry
    Core-->>Facade: service
    Facade-->>Consumer: Arc<dyn TerminalService>

    Consumer->>Service: create_session(config, cwd)
    Service->>Core: create_session(config, cwd)
    Core->>Registry: resolve_config(&config.environment)
    Registry-->>Core: Arc<dyn ExecutionEnvironment>

    Core->>Env: spawn(shell_config, cwd)
    Env->>PTY: spawn via spawn_blocking

    Note over PTY: Open PTY<br/>Spawn shell<br/>Set non-blocking

    PTY-->>Env: SessionId

    Core->>Env: read_stream(session_id)
    Env->>PTY: create event channel

    Note over PTY: Spawn read task<br/>Stream output

    PTY-->>Env: EventStream<TerminalEvent>
    Env-->>Core: EventStream
    Core-->>Service: (SessionId, EventStream)
    Service-->>Consumer: (SessionId, EventStream)
```

### Terminal I/O Flow

```mermaid
sequenceDiagram
    participant Consumer
    participant Service as TerminalService
    participant Core as DefaultTerminalService
    participant Env as ExecutionEnvironment
    participant PTY as LocalPtyEnvironment
    participant Shell as Nushell Process

    %% Write Flow
    Consumer->>Service: write(session_id, "ls\n")
    Service->>Core: write(session_id, data)
    Core->>Env: write(session_id, data)
    Env->>PTY: write via spawn_blocking
    PTY->>Shell: write to stdin

    %% Read Flow (async stream)
    loop Event Stream
        Shell->>PTY: output data
        PTY->>PTY: spawn_blocking read
        PTY->>Env: TerminalEvent::Output
        Env->>Core: stream event
        Core->>Service: stream event
        Service->>Consumer: TerminalEvent::Output
    end

    %% Exit
    Shell->>PTY: process exit
    PTY->>Env: TerminalEvent::Exit
    Env->>Core: stream event
    Core->>Service: stream event
    Service->>Consumer: TerminalEvent::Exit
```

### Event Streaming Architecture

```mermaid
flowchart LR
    subgraph PTY["PTY Session"]
        Shell[Nushell<br/>Process]
        Master[PTY Master<br/>Reader]
    end

    subgraph Async["Async Runtime"]
        ReadTask[Tokio Task<br/>spawn_blocking reads]
        Channel[mpsc::channel<br/>Buffer: 100]
        Stream[EventStream<br/>ReceiverStream]
    end

    subgraph Consumer["Consumer"]
        Handler[Event Handler<br/>while let Some]
    end

    Shell -->|stdout/stderr| Master
    Master -->|spawn_blocking| ReadTask
    ReadTask -->|TerminalEvent| Channel
    Channel -->|stream| Stream
    Stream -->|async next| Handler

    style PTY fill:#2d2d2d
    style Async fill:#1e3a5f
    style Consumer fill:#1a472a
```

## Configuration Architecture

```mermaid
classDiagram
    class TerminalConfig {
        +ShellConfig shell
        +EnvironmentConfig environment
    }

    class ShellConfig {
        +Option~PathBuf~ binary_path
        +Vec~String~ args
        +default_nushell() ShellConfig
    }

    class EnvironmentConfig {
        <<enumeration>>
        LocalPty(rows, cols)
        Ssh(host, port, user)
        Container(name, image)
        Pipe(command)
    }

    class SessionId {
        +u32 id
    }

    class TerminalInfo {
        +SessionId id
        +String title
        +String environment
        +SystemTime created_at
    }

    class TerminalEvent {
        <<enumeration>>
        Output(data: Vec~u8~)
        Resize(rows, cols)
        Exit(code: i32)
    }

    TerminalConfig *-- ShellConfig
    TerminalConfig *-- EnvironmentConfig
    TerminalInfo *-- SessionId
```

## State Management

```mermaid
stateDiagram-v2
    [*] --> Created: create_service()

    Created --> Spawning: create_session(config)
    Spawning --> Active: spawn success
    Spawning --> Error: spawn failed

    Active --> Active: write(data)
    Active --> Active: resize(rows, cols)
    Active --> Active: output events

    Active --> Closing: close()
    Active --> Exited: shell exit

    Closing --> Closed: cleanup complete
    Exited --> Closed: cleanup

    Error --> [*]
    Closed --> [*]

    note right of Active
        Event stream active
        Reading output
        Accepting writes
    end note

    note right of Spawning
        PTY creation
        Shell spawn
        Stream setup
    end note
```

## Extension Points

### Adding New Execution Environments

To add a new execution environment (e.g., Kubernetes pods):

1. **Define config in L1 (terminal-common)**:
```rust
pub enum EnvironmentConfig {
    LocalPty { rows: u16, cols: u16 },
    Ssh { host: String, port: u16, user: String },
    Container { name: String, image: Option<String> },
    Kubernetes { pod: String, namespace: String }, // NEW
}
```

2. **Implement ExecutionEnvironment in L4 (terminal-core)**:
```rust
pub struct KubernetesEnvironment {
    // kubectl client, session tracking
}

#[async_trait]
impl ExecutionEnvironment for KubernetesEnvironment {
    fn name(&self) -> &str { "kubernetes" }

    async fn spawn(&self, shell_config: &ShellConfig, cwd: Option<&Path>)
        -> Result<SessionId, TerminalError>
    {
        // kubectl exec -it pod -- /path/to/nu
    }

    // ... implement other methods
}
```

3. **Register in EnvironmentRegistry**:
```rust
impl EnvironmentRegistry {
    pub fn new() -> Self {
        let mut registry = Self { providers: HashMap::new() };
        registry.register(Arc::new(LocalPtyEnvironment::new()));
        registry.register(Arc::new(KubernetesEnvironment::new())); // NEW
        registry
    }
}
```

### Custom Shell Support

While Nushell is the default and recommended shell, custom shells can be configured:

```rust
let config = TerminalConfig {
    shell: ShellConfig {
        binary_path: Some("/bin/bash".into()),
        args: vec!["--login".to_string()],
    },
    environment: EnvironmentConfig::LocalPty { rows: 24, cols: 80 },
};
```

## Migration from terminal-core

### Legacy (terminal-core)

```rust
// Synchronous API
let mut manager = TerminalManager::new();
let id = manager.create_session(Some("/home/user"), 24, 80)?;

manager.write(id, b"ls\n")?;

loop {
    if let Some(output) = manager.read(id)? {
        print!("{}", String::from_utf8_lossy(&output));
    }
    thread::sleep(Duration::from_millis(10)); // Polling!
}

manager.close(id)?;
```

### Modern (swe-terminal)

```rust
// Async API with event streaming
let service = create_service();

let config = TerminalConfig {
    shell: ShellConfig::default_nushell(),
    environment: EnvironmentConfig::LocalPty { rows: 24, cols: 80 },
};

let (session_id, mut stream) = service
    .create_session(config, Some("/home/user"))
    .await?;

service.write(session_id, b"ls\n").await?;

// Event stream (no polling!)
while let Some(event) = stream.next().await {
    match event {
        TerminalEvent::Output { data } => {
            print!("{}", String::from_utf8_lossy(&data));
        }
        TerminalEvent::Exit { code } => break,
        _ => {}
    }
}

service.close(session_id).await?;
```

### Key Improvements

| Aspect | Legacy | Modern |
|--------|--------|--------|
| API Style | Synchronous | Fully async |
| I/O Pattern | Polling (read loop) | Event streaming (push) |
| Extensibility | Hardcoded PTY | Pluggable environments |
| Type Safety | Result<T, String> | Result<T, TerminalError> |
| Configuration | Args only | Hierarchical config |
| Architecture | Monolithic | 5-layer SEA |

## Performance Considerations

### PTY Operations

All blocking PTY I/O is wrapped in `tokio::task::spawn_blocking` to prevent thread starvation:

| Operation | Strategy | Rationale |
|-----------|----------|-----------|
| PTY open | spawn_blocking | Blocking system call |
| Shell spawn | spawn_blocking | Process creation |
| Read | spawn_blocking in stream | Prevents tokio thread starvation |
| Write | spawn_blocking | Write + flush atomic |

**Critical Fix:** The `event_stream` method uses `spawn_blocking` for PTY reads to prevent tokio worker thread exhaustion under heavy load (many concurrent sessions). See `local_pty.rs:240-258`.

### Event Stream Buffering

```rust
// Channel buffer size: 100 events
let (tx, rx) = mpsc::channel(100);

// Backpressure handling
if tx.send(event).await.is_err() {
    // Consumer dropped stream
    break;
}
```

### Memory Management

- Sessions stored in `Arc<RwLock<HashMap>>` for concurrent access
- PTY pairs kept alive to prevent premature closure
- Event streams automatically clean up on drop

## Error Handling

```mermaid
flowchart TD
    A[Operation] --> B{Error?}
    B -->|No| C[Success]
    B -->|Yes| D{Error Type}

    D -->|Spawn Failed| E[TerminalError::SpawnError]
    D -->|Session Not Found| F[TerminalError::SessionNotFound]
    D -->|Unsupported Env| G[TerminalError::UnsupportedEnvironment]
    D -->|I/O Error| H[TerminalError::IoError]

    E --> I[Log & Return]
    F --> I
    G --> I
    H --> I

    I --> J[Consumer Handles]

    style E fill:#cc0000
    style F fill:#cc6600
    style G fill:#cc6600
    style H fill:#cc0000
```

### Error Types

```rust
#[derive(Error, Debug)]
pub enum TerminalError {
    #[error("Failed to spawn shell: {0}")]
    SpawnError(String),

    #[error("Session not found: {0}")]
    SessionNotFound(SessionId),

    #[error("Environment not supported: {0}")]
    UnsupportedEnvironment(String),

    #[error("Failed to write: {0}")]
    WriteError(String),

    #[error("Failed to read: {0}")]
    ReadError(String),

    #[error("Failed to resize: {0}")]
    ResizeError(String),

    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),
}
```

## Integration with SWE Studio

```mermaid
flowchart TB
    subgraph GUI["Tauri Backend"]
        CMD[terminal_create<br/>Command]
        Handler[Event Handler]
    end

    subgraph Core["swe-terminal"]
        Service[TerminalService]
        Stream[EventStream]
    end

    subgraph Frontend["React UI"]
        Terminal[XTerm.js<br/>Component]
        Input[User Input]
    end

    Frontend -->|IPC: create| CMD
    CMD -->|create_session| Service
    Service -->|events| Stream
    Stream -->|emit| Handler
    Handler -->|IPC: output| Terminal

    Input -->|IPC: write| CMD
    CMD -->|write| Service

    style GUI fill:#2d2d2d
    style Core fill:#1e3a5f
    style Frontend fill:#1a472a
```

### Tauri Commands

```rust
use swe_terminal::*;

#[tauri::command]
async fn terminal_create(
    state: State<'_, Arc<dyn TerminalService>>,
    config: TerminalConfig,
    cwd: Option<String>,
) -> Result<(u32, TerminalInfo), String> {
    let (session_id, mut stream) = state
        .create_session(config, cwd.as_deref())
        .await
        .map_err(|e| e.to_string())?;

    // Spawn task to forward events to frontend
    tokio::spawn(async move {
        while let Some(event) = stream.next().await {
            // Emit to frontend via Tauri event system
            app.emit_all("terminal-event", event).ok();
        }
    });

    let info = state.list().await
        .into_iter()
        .find(|i| i.id == session_id)
        .unwrap();

    Ok((session_id.0, info))
}

#[tauri::command]
async fn terminal_write(
    state: State<'_, Arc<dyn TerminalService>>,
    session_id: u32,
    data: Vec<u8>,
) -> Result<(), String> {
    state.write(SessionId(session_id), &data)
        .await
        .map_err(|e| e.to_string())
}
```

## Testing Strategy

### Unit Tests (L4 Core)

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_local_pty_spawn() {
        let env = LocalPtyEnvironment::new();
        let config = ShellConfig::default_nushell();

        let session_id = env.spawn(&config, None).await.unwrap();
        assert!(session_id.0 > 0);

        env.close(session_id).await.unwrap();
    }

    #[tokio::test]
    async fn test_event_stream() {
        let env = LocalPtyEnvironment::new();
        let config = ShellConfig::default_nushell();

        let session_id = env.spawn(&config, None).await.unwrap();
        let mut stream = env.read_stream(session_id).await.unwrap();

        env.write(session_id, b"echo hello\n").await.unwrap();

        let mut found_output = false;
        while let Some(event) = stream.next().await {
            if let TerminalEvent::Output { data } = event {
                if String::from_utf8_lossy(&data).contains("hello") {
                    found_output = true;
                    break;
                }
            }
        }

        assert!(found_output);
    }
}
```

### Integration Tests

```rust
#[tokio::test]
async fn test_full_session_lifecycle() {
    let service = create_service();

    let config = TerminalConfig {
        shell: ShellConfig::default_nushell(),
        environment: EnvironmentConfig::LocalPty { rows: 24, cols: 80 },
    };

    // Create session
    let (session_id, mut stream) = service
        .create_session(config, None)
        .await
        .unwrap();

    // Write command
    service.write(session_id, b"echo test\n").await.unwrap();

    // Read output
    let mut found = false;
    tokio::time::timeout(Duration::from_secs(5), async {
        while let Some(event) = stream.next().await {
            if let TerminalEvent::Output { data } = event {
                if String::from_utf8_lossy(&data).contains("test") {
                    found = true;
                    break;
                }
            }
        }
    }).await.unwrap();

    assert!(found);

    // Close session
    service.close(session_id).await.unwrap();
}
```

## Future Enhancements

### Phase 1 - Core Environments (Complete)
- [x] LocalPtyEnvironment (PTY using portable-pty)
- [x] Async-safe I/O with `spawn_blocking`
- [x] Basic error handling and recovery
- [x] Session management and lifecycle
- [x] Integration tests (63 Playwright tests passing)

### Phase 2 - Remote Execution
- [ ] SshEnvironment (SSH via ssh2 crate)
- [ ] Connection pooling and reuse
- [ ] SSH key authentication

### Phase 3 - Containerization
- [ ] ContainerEnvironment (Docker/Podman)
- [ ] Image management
- [ ] Volume mounting

### Phase 4 - Advanced Features
- [ ] PipeEnvironment (direct process pipes)
- [ ] Session recording and playback
- [ ] Terminal multiplexing (tmux-like)
- [ ] WebSocket terminal server

### Phase 5 - Cloud Integration
- [ ] KubernetesEnvironment (kubectl exec)
- [ ] AWS ECS/Fargate execution
- [ ] Cloud shell integration

## Security Considerations

### Input Validation
- Sanitize shell commands to prevent injection
- Validate file paths to prevent traversal
- Limit environment variable passing

### Resource Limits
```rust
pub struct ResourceLimits {
    pub max_sessions: usize,           // Max concurrent sessions
    pub max_buffer_size: usize,        // Max event buffer
    pub session_timeout: Duration,     // Idle timeout
    pub max_output_rate: usize,        // Bytes/sec
}
```

### Authentication (Future)
- SSH key management
- Container registry authentication
- Cloud provider credentials

## ASCII Art Diagrams

### Layer Dependencies

```
┌─────────────────────────────────────────────────────────┐
│                    L5: Facade (terminal)                │
│  ┌─────────────────────────────────────────────────┐   │
│  │ create_service(), create_service_with_registry()│   │
│  │ Re-exports: All types, traits, implementations  │   │
│  └─────────────────────────────────────────────────┘   │
└────────────────────┬────────────────────────────────────┘
                     │
        ┌────────────┴────────────┐
        ↓                         ↓
┌──────────────────┐      ┌──────────────────┐
│ L3: API Layer    │      │ L4: Core Layer   │
│ (terminal-api)   │      │ (terminal-core)  │
│                  │      │                  │
│ TerminalService  │←─────┤ DefaultService   │
│ (trait)          │      │ LocalPtyEnv      │
│                  │      │ Registry         │
└────────┬─────────┘      └────────┬─────────┘
         │                         │
         ↓                         ↓
┌─────────────────────────────────────────┐
│        L2: SPI Layer (terminal-spi)     │
│                                         │
│      ExecutionEnvironment (trait)       │
│  spawn, write, read_stream, resize      │
└────────────────┬────────────────────────┘
                 │
                 ↓
┌─────────────────────────────────────────┐
│    L1: Common Layer (terminal-common)   │
│                                         │
│  Config, Events, Errors, Types          │
│  TerminalConfig, TerminalEvent, etc.    │
└─────────────────────────────────────────┘
```

### Event Flow

```
┌──────────┐         ┌──────────┐         ┌──────────┐
│ Consumer │         │ Service  │         │ PTY Env  │
└────┬─────┘         └────┬─────┘         └────┬─────┘
     │                    │                    │
     │ create_session()   │                    │
     │───────────────────>│                    │
     │                    │ spawn()            │
     │                    │───────────────────>│
     │                    │                    │ PTY open
     │                    │                    │ Shell spawn
     │                    │                    │
     │                    │ SessionId          │
     │                    │<───────────────────│
     │ (SessionId,        │                    │
     │  EventStream)      │                    │
     │<───────────────────│                    │
     │                    │                    │
     │                    │                    │ ┌───────┐
     │                    │                    │ │ Async │
     │                    │                    │ │ Read  │
     │                    │                    │ │ Task  │
     │                    │                    │ └───┬───┘
     │ TerminalEvent      │ Event              │     │
     │<───────────────────│<───────────────────│<────│
     │ ::Output           │                    │
     │                    │                    │
     │ write(data)        │                    │
     │───────────────────>│ write(data)        │
     │                    │───────────────────>│
     │                    │                    │ Write to PTY
     │                    │                    │
```

---

## References

- [SWE Studio Architecture](../../../../../doc/3-design/architecture.md) - Overall system architecture
- [Rustratify Framework](../../../../../doc/4-development/developer-guide.md#rustratify-framework) - SEA pattern documentation
- [swe-testrunner Architecture](../../../../../crates/swe-testrunner/doc/3-design/architecture.md) - Similar SEA implementation
- [portable-pty Documentation](https://docs.rs/portable-pty/) - PTY abstraction library
- [tokio Documentation](https://tokio.rs/) - Async runtime

---

## Document History

| Date | Version | Author | Changes |
|------|---------|--------|---------|
| 2025-12-16 | 1.0 | Development Team | Initial architecture document for SEA migration |
| 2025-12-17 | 1.1 | Development Team | Phase 1 complete, spawn_blocking fix, 63 tests passing |
