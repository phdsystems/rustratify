//! Local PTY execution environment

use async_trait::async_trait;
use futures::stream::{BoxStream, StreamExt};
use portable_pty::{native_pty_system, CommandBuilder, PtyPair, PtySize};
use rustratify::Provider;
use std::any::Any;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use terminal_common::{
    EnvironmentConfig, EnvironmentError, LocalPtyConfig, OutputEvent, SessionId, ShellConfig,
    TerminalEvent, TerminalSize,
};
use terminal_spi::{ExecutionEnvironment, SessionHandle};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;

use crate::shell::ShellDiscovery;

/// Internal session state for PTY
struct PtySession {
    _pair: PtyPair,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    /// Channel receiver for output events from the reader thread
    event_rx: Arc<Mutex<Option<mpsc::Receiver<TerminalEvent>>>>,
    active: Arc<std::sync::atomic::AtomicBool>,
}

/// Local PTY execution environment
///
/// Uses `portable-pty` to create pseudo-terminals for running shells locally.
pub struct LocalPtyEnvironment {
    config: LocalPtyConfig,
    sessions: Arc<Mutex<HashMap<u64, PtySession>>>,
    next_handle: AtomicU64,
}

// Manual Debug implementation since PtySession contains non-Debug types
impl std::fmt::Debug for LocalPtyEnvironment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LocalPtyEnvironment")
            .field("config", &self.config)
            .field("session_count", &self.sessions.lock().map(|s| s.len()).unwrap_or(0))
            .field("next_handle", &self.next_handle)
            .finish()
    }
}

impl LocalPtyEnvironment {
    pub fn new() -> Self {
        Self::with_config(LocalPtyConfig::default())
    }

    pub fn with_config(config: LocalPtyConfig) -> Self {
        Self {
            config,
            sessions: Arc::new(Mutex::new(HashMap::new())),
            next_handle: AtomicU64::new(1),
        }
    }

    fn create_pty_session(
        &self,
        shell: &ShellConfig,
        size: TerminalSize,
    ) -> Result<(u64, PtySession), EnvironmentError> {
        let pty_system = native_pty_system();

        let pair = pty_system
            .openpty(PtySize {
                rows: size.rows,
                cols: size.cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| EnvironmentError::Pty(format!("Failed to open PTY: {}", e)))?;

        // Find Nushell binary
        let nushell_path =
            ShellDiscovery::find_nushell(shell).map_err(EnvironmentError::Pty)?;

        let mut cmd = CommandBuilder::new(&nushell_path);
        for arg in ShellDiscovery::get_args(shell) {
            cmd.arg(arg);
        }

        // Set working directory
        if let Some(ref cwd) = self.config.cwd {
            let clean_cwd = cwd
                .to_str()
                .map(|s| s.strip_prefix(r"\\?\").unwrap_or(s))
                .unwrap_or("");
            cmd.cwd(clean_cwd);
        }

        pair.slave
            .spawn_command(cmd)
            .map_err(|e| EnvironmentError::Pty(format!("Failed to spawn shell: {}", e)))?;

        // Get reader before taking writer
        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| EnvironmentError::Pty(format!("Failed to get reader: {}", e)))?;

        let writer = pair
            .master
            .take_writer()
            .map_err(|e| EnvironmentError::Pty(format!("Failed to get writer: {}", e)))?;

        let handle_id = self.next_handle.fetch_add(1, Ordering::SeqCst);
        let session_id = SessionId::new(handle_id as u32);

        // Create event channel with larger buffer for high throughput
        let (event_tx, event_rx) = mpsc::channel::<TerminalEvent>(1024);
        let active = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let active_clone = active.clone();

        // Spawn dedicated reader thread that reads continuously
        // This prevents blocking the async runtime and mutex contention
        std::thread::spawn(move || {
            let mut buf = vec![0u8; 16384]; // Larger buffer for better throughput

            while active_clone.load(Ordering::SeqCst) {
                match reader.read(&mut buf) {
                    Ok(0) => {
                        // EOF - shell exited
                        break;
                    }
                    Ok(n) => {
                        let data = buf[..n].to_vec();
                        let event = TerminalEvent::Output(OutputEvent::new(session_id, data));

                        // Try to send, if channel is full or closed, stop
                        if event_tx.blocking_send(event).is_err() {
                            break;
                        }
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        // No data available, sleep briefly and retry
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => {
                        // Interrupted, just retry
                        continue;
                    }
                    Err(_) => {
                        // Other error, stop reading
                        break;
                    }
                }
            }
        });

        let session = PtySession {
            _pair: pair,
            writer: Arc::new(Mutex::new(writer)),
            event_rx: Arc::new(Mutex::new(Some(event_rx))),
            active,
        };

        // Send initial newline to trigger prompt
        if let Ok(mut w) = session.writer.lock() {
            let _ = w.write_all(b"\r");
            let _ = w.flush();
        }

        Ok((handle_id, session))
    }
}

impl Default for LocalPtyEnvironment {
    fn default() -> Self {
        Self::new()
    }
}

// Implement rustratify::Provider for registry integration
impl Provider for LocalPtyEnvironment {
    fn name(&self) -> &str {
        "local-pty"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[async_trait]
impl ExecutionEnvironment for LocalPtyEnvironment {
    fn config(&self) -> &EnvironmentConfig {
        // Note: This returns a reference to a config variant
        // We use OnceLock to store the wrapped config
        static DEFAULT_CONFIG: std::sync::OnceLock<EnvironmentConfig> = std::sync::OnceLock::new();
        DEFAULT_CONFIG.get_or_init(|| EnvironmentConfig::LocalPty(LocalPtyConfig::default()))
    }

    async fn spawn(
        &self,
        shell: &ShellConfig,
        size: TerminalSize,
    ) -> Result<SessionHandle, EnvironmentError> {
        let (handle_id, session) = self.create_pty_session(shell, size)?;

        let mut sessions = self
            .sessions
            .lock()
            .map_err(|_| EnvironmentError::Pty("Failed to lock sessions".to_string()))?;

        sessions.insert(handle_id, session);

        Ok(SessionHandle::new(handle_id))
    }

    async fn write(&self, handle: SessionHandle, data: &[u8]) -> Result<(), EnvironmentError> {
        let sessions = self
            .sessions
            .lock()
            .map_err(|_| EnvironmentError::Pty("Failed to lock sessions".to_string()))?;

        let session = sessions
            .get(&handle.0)
            .ok_or_else(|| EnvironmentError::Pty(format!("Session not found: {}", handle.0)))?;

        let mut writer = session
            .writer
            .lock()
            .map_err(|_| EnvironmentError::Pty("Failed to lock writer".to_string()))?;

        writer
            .write_all(data)
            .map_err(|e| EnvironmentError::Pty(format!("Write failed: {}", e)))?;

        writer
            .flush()
            .map_err(|e| EnvironmentError::Pty(format!("Flush failed: {}", e)))?;

        Ok(())
    }

    fn event_stream(&self, handle: SessionHandle) -> BoxStream<'static, TerminalEvent> {
        let mut sessions = match self.sessions.lock() {
            Ok(s) => s,
            Err(_) => return futures::stream::empty().boxed(),
        };

        let session = match sessions.get_mut(&handle.0) {
            Some(s) => s,
            None => return futures::stream::empty().boxed(),
        };

        // Take the receiver from the session (can only get one stream per session)
        let event_rx = match session.event_rx.lock() {
            Ok(mut rx_guard) => rx_guard.take(),
            Err(_) => None,
        };

        match event_rx {
            Some(rx) => {
                // Convert the mpsc receiver to a stream
                ReceiverStream::new(rx).boxed()
            }
            None => {
                // Stream already taken or error
                futures::stream::empty().boxed()
            }
        }
    }

    async fn resize(
        &self,
        handle: SessionHandle,
        size: TerminalSize,
    ) -> Result<(), EnvironmentError> {
        let sessions = self
            .sessions
            .lock()
            .map_err(|_| EnvironmentError::Pty("Failed to lock sessions".to_string()))?;

        let session = sessions
            .get(&handle.0)
            .ok_or_else(|| EnvironmentError::Pty(format!("Session not found: {}", handle.0)))?;

        session
            ._pair
            .master
            .resize(PtySize {
                rows: size.rows,
                cols: size.cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| EnvironmentError::Pty(format!("Resize failed: {}", e)))?;

        Ok(())
    }

    async fn close(&self, handle: SessionHandle) -> Result<(), EnvironmentError> {
        let mut sessions = self
            .sessions
            .lock()
            .map_err(|_| EnvironmentError::Pty("Failed to lock sessions".to_string()))?;

        if let Some(session) = sessions.remove(&handle.0) {
            session.active.store(false, Ordering::SeqCst);
        }

        Ok(())
    }

    async fn is_active(&self, handle: SessionHandle) -> bool {
        let sessions = match self.sessions.lock() {
            Ok(s) => s,
            Err(_) => return false,
        };

        sessions
            .get(&handle.0)
            .map(|s| s.active.load(Ordering::SeqCst))
            .unwrap_or(false)
    }
}
