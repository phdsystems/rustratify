//! Default terminal service implementation

use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, RwLock};
use terminal_api::{TerminalEventStream, TerminalService};
use terminal_common::{
    EnvironmentConfig, SessionId, TerminalConfig, TerminalError, TerminalInfo, TerminalResult,
    TerminalSize,
};
use terminal_spi::SessionHandle;

use crate::environments::local_pty::LocalPtyEnvironment;
use crate::environments::EnvironmentRegistry;

/// Session mapping: public SessionId -> (environment name, SessionHandle)
struct SessionMapping {
    env_name: String,
    handle: SessionHandle,
    info: TerminalInfo,
}

/// Default implementation of the TerminalService
pub struct DefaultTerminalService {
    environments: EnvironmentRegistry,
    sessions: RwLock<HashMap<SessionId, SessionMapping>>,
    next_id: AtomicU32,
}

impl DefaultTerminalService {
    /// Create a new terminal service with the default LocalPty environment
    pub fn new() -> Self {
        let mut environments = EnvironmentRegistry::new();
        environments.register(Arc::new(LocalPtyEnvironment::new()));

        Self {
            environments,
            sessions: RwLock::new(HashMap::new()),
            next_id: AtomicU32::new(1),
        }
    }

    /// Create a terminal service with a custom environment registry
    pub fn with_registry(environments: EnvironmentRegistry) -> Self {
        Self {
            environments,
            sessions: RwLock::new(HashMap::new()),
            next_id: AtomicU32::new(1),
        }
    }

    /// Register an additional execution environment
    pub fn register_environment(
        &mut self,
        env: Arc<dyn terminal_spi::ExecutionEnvironment>,
    ) {
        self.environments.register(env);
    }

    /// Get the environment for a given config
    fn get_environment_name(config: &EnvironmentConfig) -> &'static str {
        match config {
            EnvironmentConfig::LocalPty(_) => "local-pty",
            EnvironmentConfig::Ssh(_) => "ssh",
            EnvironmentConfig::Container(_) => "container",
            EnvironmentConfig::Pipe(_) => "pipe",
        }
    }

    fn generate_session_id(&self) -> SessionId {
        SessionId::new(self.next_id.fetch_add(1, Ordering::SeqCst))
    }
}

impl Default for DefaultTerminalService {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl TerminalService for DefaultTerminalService {
    async fn create_session(
        &self,
        config: TerminalConfig,
        size: TerminalSize,
    ) -> TerminalResult<SessionId> {
        let env_name = Self::get_environment_name(&config.environment);

        let env = self.environments.get(env_name).ok_or_else(|| {
            TerminalError::Config(format!(
                "No environment registered for: {}",
                env_name
            ))
        })?;

        let handle = env
            .spawn(&config.shell, size)
            .await
            .map_err(TerminalError::Environment)?;

        let session_id = self.generate_session_id();

        let cwd = match &config.environment {
            EnvironmentConfig::LocalPty(c) => c.cwd.as_ref().map(|p| p.display().to_string()),
            EnvironmentConfig::Ssh(c) => c.cwd.as_ref().map(|p| p.display().to_string()),
            EnvironmentConfig::Container(c) => c.cwd.as_ref().map(|p| p.display().to_string()),
            EnvironmentConfig::Pipe(c) => c.cwd.as_ref().map(|p| p.display().to_string()),
        };

        let info = TerminalInfo {
            id: session_id,
            title: format!("Terminal {}", session_id),
            cwd,
            active: true,
        };

        let mapping = SessionMapping {
            env_name: env_name.to_string(),
            handle,
            info,
        };

        {
            let mut sessions = self
                .sessions
                .write()
                .map_err(|_| TerminalError::Lock("Failed to lock sessions".to_string()))?;
            sessions.insert(session_id, mapping);
        }

        Ok(session_id)
    }

    async fn write(&self, id: SessionId, data: &[u8]) -> TerminalResult<()> {
        let (env, handle) = {
            let sessions = self
                .sessions
                .read()
                .map_err(|_| TerminalError::Lock("Failed to lock sessions".to_string()))?;

            let mapping = sessions
                .get(&id)
                .ok_or(TerminalError::SessionNotFound(id))?;

            let env = self.environments.get(&mapping.env_name).ok_or_else(|| {
                TerminalError::Config(format!("Environment not found: {}", mapping.env_name))
            })?;

            (env, mapping.handle)
        };

        env.write(handle, data)
            .await
            .map_err(TerminalError::Environment)
    }

    fn event_stream(&self, id: SessionId) -> TerminalResult<TerminalEventStream> {
        let sessions = self
            .sessions
            .read()
            .map_err(|_| TerminalError::Lock("Failed to lock sessions".to_string()))?;

        let mapping = sessions
            .get(&id)
            .ok_or(TerminalError::SessionNotFound(id))?;

        let env = self.environments.get(&mapping.env_name).ok_or_else(|| {
            TerminalError::Config(format!("Environment not found: {}", mapping.env_name))
        })?;

        Ok(env.event_stream(mapping.handle))
    }

    async fn resize(&self, id: SessionId, size: TerminalSize) -> TerminalResult<()> {
        let (env, handle) = {
            let sessions = self
                .sessions
                .read()
                .map_err(|_| TerminalError::Lock("Failed to lock sessions".to_string()))?;

            let mapping = sessions
                .get(&id)
                .ok_or(TerminalError::SessionNotFound(id))?;

            let env = self.environments.get(&mapping.env_name).ok_or_else(|| {
                TerminalError::Config(format!("Environment not found: {}", mapping.env_name))
            })?;

            (env, mapping.handle)
        };

        env.resize(handle, size)
            .await
            .map_err(TerminalError::Environment)
    }

    async fn close(&self, id: SessionId) -> TerminalResult<()> {
        let (env, handle) = {
            let mut sessions = self
                .sessions
                .write()
                .map_err(|_| TerminalError::Lock("Failed to lock sessions".to_string()))?;

            let mapping = sessions
                .remove(&id)
                .ok_or(TerminalError::SessionNotFound(id))?;

            let env = self.environments.get(&mapping.env_name).ok_or_else(|| {
                TerminalError::Config(format!("Environment not found: {}", mapping.env_name))
            })?;

            (env, mapping.handle)
        };

        env.close(handle)
            .await
            .map_err(TerminalError::Environment)
    }

    fn list(&self) -> Vec<TerminalInfo> {
        let sessions = match self.sessions.read() {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };

        sessions.values().map(|m| m.info.clone()).collect()
    }

    fn get(&self, id: SessionId) -> Option<TerminalInfo> {
        let sessions = self.sessions.read().ok()?;
        sessions.get(&id).map(|m| m.info.clone())
    }

    fn is_active(&self, id: SessionId) -> bool {
        let sessions = match self.sessions.read() {
            Ok(s) => s,
            Err(_) => return false,
        };

        sessions.get(&id).map(|m| m.info.active).unwrap_or(false)
    }
}
