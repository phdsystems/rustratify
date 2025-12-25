# Terminal Call Sequences

> **TLDR:** Documents the actual call sequences through the swe-terminal layers - from Tauri backend commands to PTY operations. Shows how terminal operations flow through the SEA architecture: Backend → terminal-core → LocalPtyEnvironment → portable-pty. Includes event streaming for terminal output.

## Table of Contents
- [Overview](#overview)
- [Session Management](#session-management)
  - [create_terminal Sequence](#create_terminal-sequence)
  - [list_terminals Sequence](#list_terminals-sequence)
  - [close_terminal Sequence](#close_terminal-sequence)
- [I/O Operations](#io-operations)
  - [write_terminal Sequence](#write_terminal-sequence)
  - [read_terminal Sequence](#read_terminal-sequence)
  - [Terminal Output Event Loop](#terminal-output-event-loop)
- [Configuration](#configuration)
  - [get_nushell_config Sequence](#get_nushell_config-sequence)
  - [resize_terminal Sequence](#resize_terminal-sequence)
- [Architecture Layers](#architecture-layers)

## Overview

The swe-terminal module follows the SEA (Separation of Extension from API) pattern with these layers:

- **L1 (Common)**: terminal-common - Types, configuration, events, errors
- **L2 (SPI)**: terminal-spi - ExecutionEnvironment trait for backend implementors
- **L3 (API)**: terminal-api - TerminalService trait for consumers
- **L4 (Core)**: terminal-core - DefaultTerminalService, LocalPtyEnvironment, ShellDiscovery
- **L5 (Facade)**: terminal (swe-terminal) - Public re-exports

The backend in `gui/backend/src/commands/runtime/terminal.rs` uses a wrapper around terminal-core that manages a global TerminalManager instance and handles event streaming via Tauri events.

**Key Architectural Detail:** The backend uses a synchronous wrapper with a global Mutex-protected TerminalManager, while the core service is async. This is because the backend needs to manage long-lived sessions across multiple command invocations.

## Session Management

### create_terminal Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-terminal/
                            commands/runtime/               terminal-core/src/
                            terminal.rs

                            create_terminal(app, cwd, rows, cols)
                                │
                                │ TERMINAL_MANAGER.lock()
                                │   Static global instance
                                │
                                │ manager.create_session(cwd, rows, cols)
                                ├──────────────────────────> TerminalManager::create_session()
                                │                              │
                                │                              │ service.rs
                                │                              │
                                │                              │ DefaultTerminalService::create_session()
                                │                              │   config = LocalPtyConfig { cwd }
                                │                              │   size = TerminalSize { rows, cols }
                                │                              │
                                │                              │ get_environment_name(config)
                                │                              │   → "local-pty"
                                │                              │
                                │                              │ environments.get("local-pty")
                                │                              │   │
                                │                              │   │ environments/local_pty.rs
                                │                              │   │
                                │                              │   │ LocalPtyEnvironment::spawn()
                                │                              │   │   │
                                │                              │   │   │ shell.rs
                                │                              │   │   │ ShellDiscovery::find_nushell()
                                │                              │   │   │   1. Check config.binary_path
                                │                              │   │   │   2. Check NUSHELL_BUNDLED_PATH env
                                │                              │   │   │   3. Search system PATH
                                │                              │   │   │   4. Check common locations
                                │                              │   │   │   → PathBuf to nu binary
                                │                              │   │   │
                                │                              │   │   │ portable_pty::native_pty_system()
                                │                              │   │   │ pty_system.openpty(size)
                                │                              │   │   │   → PtyPair { master, slave }
                                │                              │   │   │
                                │                              │   │   │ CommandBuilder::new(nushell_path)
                                │                              │   │   │ cmd.cwd(cwd)
                                │                              │   │   │ pair.slave.spawn_command(cmd)
                                │                              │   │   │   Spawns Nushell process
                                │                              │   │   │
                                │                              │   │   │ Generate SessionHandle
                                │                              │   │   │ Store PtySession {
                                │                              │   │   │   pair, writer, reader, event_tx
                                │                              │   │   │ }
                                │                              │   │   │
                                │                              │   │   └─> SessionHandle (u64)
                                │                              │   │
                                │                              │   └─> handle
                                │                              │
                                │                              │ generate_session_id()
                                │                              │   AtomicU32::fetch_add()
                                │                              │   → SessionId
                                │                              │
                                │                              │ Create SessionMapping {
                                │                              │   env_name: "local-pty",
                                │                              │   handle,
                                │                              │   info: TerminalInfo {
                                │                              │     id, title, cwd, active
                                │                              │   }
                                │                              │ }
                                │                              │
                                │                              │ sessions.insert(session_id, mapping)
                                │                              │
                                │<─────────────────────────── SessionId (u32)
                                │
                                │ Spawn background reader task:
                                │   Windows: thread::spawn()
                                │   Unix: tokio::spawn()
                                │
                                │   Loop:
                                │     manager.read(terminal_id)
                                │       └─> env.read(handle)
                                │             Read from PTY master
                                │             → Some(bytes)
                                │
                                │     app.emit("terminal-output-{id}", output)
                                │       Tauri event to frontend
                                │
                                │ Return
                                ├──────────────────────────> terminal_id (u32)
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/runtime/terminal.rs:48-151` - `create_terminal()` command with event loop
- `/home/adentic/swe-studio/crates/swe-terminal/terminal-core/src/service.rs:84-134` - `DefaultTerminalService::create_session()`
- `/home/adentic/swe-studio/crates/swe-terminal/terminal-core/src/environments/local_pty.rs:64-140` - `LocalPtyEnvironment::spawn()`
- `/home/adentic/swe-studio/crates/swe-terminal/terminal-core/src/shell.rs:16-46` - `ShellDiscovery::find_nushell()`

**Flow:**
1. Backend locks global TerminalManager
2. Service creates session with LocalPtyConfig
3. Service gets LocalPtyEnvironment from registry
4. Environment discovers Nushell binary (bundled or system)
5. Environment creates PTY pair using portable-pty
6. Environment spawns Nushell process on slave PTY
7. Environment stores session with reader/writer handles
8. Service generates SessionId and stores mapping
9. Backend spawns background task to read PTY and emit events
10. Returns session ID to frontend

**Platform Differences:**
- **Windows**: Uses dedicated thread (blocking I/O)
- **Unix**: Uses async task with tokio

### list_terminals Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-terminal/
                            commands/runtime/               terminal-core/src/
                            terminal.rs

                            list_terminals()
                                │
                                │ TERMINAL_MANAGER.lock()
                                │
                                │ manager.list()
                                ├──────────────────────────> TerminalManager::list()
                                │                              │
                                │                              │ service.rs
                                │                              │
                                │                              │ DefaultTerminalService::list()
                                │                              │   sessions.read()
                                │                              │   Collect TerminalInfo from all mappings
                                │                              │
                                │<─────────────────────────── Vec<TerminalInfo>
                                │
                                │ Map to TerminalSession
                                │
                                │ Return
                                ├──────────────────────────> Vec<TerminalSession>
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/runtime/terminal.rs:192-195` - `list_terminals()` command
- `/home/adentic/swe-studio/crates/swe-terminal/terminal-core/src/service.rs:222-229` - `DefaultTerminalService::list()`

### close_terminal Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-terminal/
                            commands/runtime/               terminal-core/src/
                            terminal.rs

                            close_terminal(id)
                                │
                                │ TERMINAL_MANAGER.lock()
                                │
                                │ manager.close(id)
                                ├──────────────────────────> TerminalManager::close()
                                │                              │
                                │                              │ service.rs
                                │                              │
                                │                              │ DefaultTerminalService::close()
                                │                              │   sessions.write()
                                │                              │   Remove session mapping
                                │                              │   Get environment and handle
                                │                              │
                                │                              │   env.close(handle)
                                │                              │     │
                                │                              │     │ environments/local_pty.rs
                                │                              │     │
                                │                              │     │ sessions.lock().remove(handle)
                                │                              │     │   Drops PtySession
                                │                              │     │     - Drops PTY pair (closes PTY)
                                │                              │     │     - Shell process receives EOF
                                │                              │     │     - Process exits
                                │                              │     │
                                │                              │     └─> Ok(())
                                │                              │
                                │<─────────────────────────── Ok(())
                                │
                                │ Return
                                ├──────────────────────────> Ok(())
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/runtime/terminal.rs:186-189` - `close_terminal()` command
- `/home/adentic/swe-studio/crates/swe-terminal/terminal-core/src/service.rs:199-220` - `DefaultTerminalService::close()`

**Note:** Closing the PTY automatically terminates the shell process.

## I/O Operations

### write_terminal Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
User types in terminal      gui/backend/src/                crates/swe-terminal/
"ls\n"                      commands/runtime/               terminal-core/src/
    │                       terminal.rs
    │
    │                       write_terminal(id, data)
    │                           │
    │                           │ TERMINAL_MANAGER.lock()
    │                           │
    │                           │ manager.write(id, data.as_bytes())
    │                           ├──────────────────────────> TerminalManager::write()
    │                           │                              │
    │                           │                              │ service.rs
    │                           │                              │
    │                           │                              │ DefaultTerminalService::write()
    │                           │                              │   sessions.read()
    │                           │                              │   Get mapping for session_id
    │                           │                              │   Get environment and handle
    │                           │                              │
    │                           │                              │   env.write(handle, data)
    │                           │                              │     │
    │                           │                              │     │ environments/local_pty.rs
    │                           │                              │     │
    │                           │                              │     │ sessions.lock().get(handle)
    │                           │                              │     │ writer.lock()
    │                           │                              │     │ writer.write_all(data)
    │                           │                              │     │   Writes to PTY master
    │                           │                              │     │   → Nushell reads from slave
    │                           │                              │     │   → Nushell processes input
    │                           │                              │     │
    │                           │                              │     └─> Ok(())
    │                           │                              │
    │                           │<─────────────────────────── Ok(())
    │                           │
    │                           │ Return
    │                           ├──────────────────────────> Ok(())
    │
    │ (Background reader emits output via events)
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/runtime/terminal.rs:154-162` - `write_terminal()` command
- `/home/adentic/swe-studio/crates/swe-terminal/terminal-core/src/service.rs:136-157` - `DefaultTerminalService::write()`

**Flow:**
1. Frontend sends user input to backend
2. Backend writes to TerminalManager
3. Service routes to correct environment by session ID
4. Environment writes to PTY master
5. Nushell reads from PTY slave
6. Nushell executes command
7. Output flows back through PTY (read by background task)

### read_terminal Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
Polling for output          gui/backend/src/                crates/swe-terminal/
(deprecated - use events)   commands/runtime/               terminal-core/src/
                            terminal.rs

                            read_terminal(id)
                                │
                                │ TERMINAL_MANAGER.lock()
                                │
                                │ manager.read(id)
                                ├──────────────────────────> TerminalManager::read()
                                │                              │
                                │                              │ sessions.lock().get(id)
                                │                              │ reader.lock()
                                │                              │ reader.read_to_end(&mut buf)
                                │                              │   Read from PTY master
                                │                              │   Non-blocking
                                │                              │
                                │<─────────────────────────── Option<Vec<u8>>
                                │
                                │ Convert to String
                                │
                                │ Return
                                ├──────────────────────────> Option<String>
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/runtime/terminal.rs:165-177` - `read_terminal()` command (polling)

**Note:** Direct polling is deprecated. Use event-driven approach via Tauri events instead.

### Terminal Output Event Loop

```
Backend                         Core                            Frontend
───────                         ────                            ────────
gui/backend/src/                crates/swe-terminal/
commands/runtime/terminal.rs    terminal-core/src/

create_terminal() spawns:

┌─ Background Task (per terminal) ─────────────────────────────────────┐
│                                                                       │
│  Loop forever:                                                        │
│    sleep(10ms)                                                        │
│                                                                       │
│    manager.read(terminal_id)                                          │
│      └──────────────────────> env.read(handle)                       │
│                                  sessions.get(handle)                 │
│                                  reader.read(buf)                     │
│                                    Read from PTY master               │
│      <────────────────────── Some(bytes) or None                     │
│                                                                       │
│    If Some(bytes):                                                    │
│      output = String::from_utf8_lossy(bytes)                          │
│      app.emit("terminal-output-{id}", output) ────────────────────> Listen for:
│        Tauri event system                                             "terminal-output-{id}"
│                                                                       │
│                                                                       Update terminal UI
│                                                                       with new output
│  End Loop                                                             │
│                                                                       │
└───────────────────────────────────────────────────────────────────────┘
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/runtime/terminal.rs:64-148` - Background reader implementation

**Event Flow:**
1. When terminal is created, backend spawns background task
2. Task continuously polls PTY for output
3. When output arrives, converts bytes to string
4. Emits Tauri event `terminal-output-{id}` with output
5. Frontend listens for this event
6. Frontend updates terminal display

**Platform Implementation:**
- **Windows (lines 64-108)**: Uses `thread::spawn()` with blocking I/O
- **Unix (lines 111-148)**: Uses `tokio::spawn()` with async I/O

## Configuration

### get_nushell_config Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-terminal/
                            commands/runtime/               terminal-core/src/
                            terminal.rs

                            get_nushell_config()
                                │
                                │ TERMINAL_MANAGER.lock()
                                │
                                │ manager.get_config()
                                ├──────────────────────────> TerminalManager::get_config()
                                │                              │
                                │                              │ Return ShellConfig clone
                                │                              │
                                │<─────────────────────────── ShellConfig {
                                │                               binary_path,
                                │                               args
                                │                             }
                                │
                                │ Return
                                ├──────────────────────────> NushellConfig
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/runtime/terminal.rs:198-201` - `get_nushell_config()` command
- `/home/adentic/swe-studio/gui/backend/src/commands/runtime/terminal.rs:15-31` - TerminalManager creation with config

**Note:** Config includes bundled Nushell path from `NUSHELL_BUNDLED_PATH` environment variable.

### resize_terminal Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
Window resize event         gui/backend/src/                crates/swe-terminal/
                            commands/runtime/               terminal-core/src/
                            terminal.rs

                            resize_terminal(id, rows, cols)
                                │
                                │ TERMINAL_MANAGER.lock()
                                │
                                │ manager.resize(id, rows, cols)
                                ├──────────────────────────> TerminalManager::resize()
                                │                              │
                                │                              │ service.rs
                                │                              │
                                │                              │ DefaultTerminalService::resize()
                                │                              │   sessions.read()
                                │                              │   Get environment and handle
                                │                              │
                                │                              │   env.resize(handle, size)
                                │                              │     │
                                │                              │     │ environments/local_pty.rs
                                │                              │     │
                                │                              │     │ sessions.lock().get(handle)
                                │                              │     │ pair.master.resize(pty_size)
                                │                              │     │   Sends SIGWINCH to process
                                │                              │     │   Updates PTY dimensions
                                │                              │     │
                                │                              │     └─> Ok(())
                                │                              │
                                │<─────────────────────────── Ok(())
                                │
                                │ Return
                                ├──────────────────────────> Ok(())
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/runtime/terminal.rs:180-183` - `resize_terminal()` command
- `/home/adentic/swe-studio/crates/swe-terminal/terminal-core/src/service.rs:176-197` - `DefaultTerminalService::resize()`

**Flow:**
1. Frontend detects terminal size change
2. Backend calls resize with new dimensions
3. Service routes to correct environment
4. Environment resizes PTY master
5. PTY sends SIGWINCH signal to shell
6. Shell adapts to new terminal size

## Architecture Layers

### Layer Responsibilities

**terminal-common (L1):**
- `SessionId`: newtype wrapper around u32
- `TerminalSize`: { rows: u16, cols: u16 }
- `TerminalInfo`: { id, title, cwd, active }
- `TerminalConfig`: { shell, environment }
- `ShellConfig`: { binary_path, args }
- `EnvironmentConfig`: enum (LocalPty, Ssh, Container, Pipe)
- `TerminalEvent`: enum (Output, Exited, Resized, Error)
- `TerminalError`: error types

**terminal-spi (L2):**
- `ExecutionEnvironment` trait: Defines interface for terminal backends
  - `spawn(shell, size) -> SessionHandle` - Create PTY session
  - `write(handle, data)` - Write input
  - `event_stream(handle)` - Get event stream
  - `resize(handle, size)` - Resize PTY
  - `close(handle)` - Terminate session
- `SessionHandle`: opaque handle (u64)

**terminal-api (L3):**
- `TerminalService` trait: Async service interface for consumers
  - `create_session(config, size) -> SessionId`
  - `write(id, data)`
  - `event_stream(id)`
  - `resize(id, size)`
  - `close(id)`
  - `list() -> Vec<TerminalInfo>`

**terminal-core (L4):**
- `DefaultTerminalService`: Implements TerminalService
  - Maps SessionId to (environment, SessionHandle)
  - Routes operations to correct environment
  - Manages session lifecycle
- `LocalPtyEnvironment`: Implements ExecutionEnvironment
  - Uses portable-pty for cross-platform PTY
  - Spawns Nushell processes
  - Manages I/O streams
- `ShellDiscovery`: Finds Nushell binary
  - Checks config, env var, system PATH

**Backend Wrapper:**
- `TerminalManager` (conceptual - wraps DefaultTerminalService)
  - Provides synchronous API for Tauri commands
  - Global Mutex-protected instance
  - Synchronous read/write methods
- Event streaming via Tauri `app.emit()`

### Data Flow Pattern

All terminal operations follow this pattern:

1. **Backend**: Lock global TerminalManager
2. **Backend**: Call manager method (synchronous)
3. **Service**: Route to correct ExecutionEnvironment by SessionId
4. **Environment**: Perform PTY operation via portable-pty
5. **PTY**: Interact with shell process
6. **Environment**: Return result
7. **Service**: Return to backend
8. **Backend**: Return to frontend

**Event Streaming:**
1. **Background Task**: Continuously poll PTY for output
2. **Environment**: Read from PTY master
3. **Task**: Emit Tauri event with output
4. **Frontend**: Listen for events, update UI

This ensures:
- Core is UI-agnostic (can be used by CLI, TUI, GUI)
- Multiple terminal sessions managed independently
- Cross-platform PTY support
- Efficient event-driven output handling
- Pluggable execution environments (SSH, containers planned)

### Shell Discovery Algorithm

**ShellDiscovery::find_nushell() priority:**

1. **Explicit config** (`ShellConfig.binary_path`)
   - If set and exists → use it
   - If set and missing → error

2. **Bundled binary** (`NUSHELL_BUNDLED_PATH` env var)
   - Set by Tauri main.rs on startup
   - Points to bundled nu binary in app resources
   - If exists → use it

3. **System PATH**
   - Search each PATH directory for `nu` (or `nu.exe` on Windows)

4. **Common locations**
   - Unix: `/usr/bin/nu`, `/usr/local/bin/nu`, `/opt/homebrew/bin/nu`, `~/.cargo/bin/nu`
   - Windows: `C:\Program Files\nu\bin\nu.exe`, `%USERPROFILE%\.cargo\bin\nu.exe`

5. **Error** if not found

Implemented in `/home/adentic/swe-studio/crates/swe-terminal/terminal-core/src/shell.rs:16-46`
