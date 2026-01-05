//! Scaffolding logic for creating SEA-compliant modules

use heck::{ToKebabCase, ToPascalCase, ToSnakeCase};
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ScaffoldError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Directory already exists: {0}")]
    AlreadyExists(String),
}

pub type Result<T> = std::result::Result<T, ScaffoldError>;

/// Which layers to create
#[derive(Debug, Clone)]
pub struct Layers {
    /// Simple library (no layers, just {name}/)
    pub lib: bool,
    /// L2: Provider interface ({name}-spi/)
    pub spi: bool,
    /// L3: Consumer API ({name}-api/)
    pub api: bool,
    /// L4: Implementation ({name}-core/)
    pub core: bool,
    /// L5: Public entry ({name}-facade/)
    pub facade: bool,
}


/// Optional features to generate
#[derive(Debug, Clone, Default)]
pub struct Features {
    pub sessions: bool,
    pub events: bool,
}

/// Create a new SEA-compliant module
pub fn create_module(name: &str, output_dir: &Path, layers: Layers, features: Features) -> Result<()> {
    let kebab_name = name.to_kebab_case();
    let module_dir = output_dir.join(&kebab_name);

    if module_dir.exists() {
        return Err(ScaffoldError::AlreadyExists(module_dir.display().to_string()));
    }

    println!("Creating module: {kebab_name}");

    // Three patterns:
    // 1. Simple library (lib=true): just {name}/
    // 2. Library with service contract (api+core): {name}-api/ + {name}-core/
    // 3. Full provider pattern (all layers): {name}-spi/ + {name}-api/ + {name}-core/ + {name}-facade/

    if layers.lib {
        // Simple library: just create the library crate directly
        create_simple_lib(&module_dir, &kebab_name)?;
    } else {
        // Layered module structure
        if layers.spi {
            create_spi_layer(&module_dir, &kebab_name)?;
        }
        if layers.api {
            create_api_layer(&module_dir, &kebab_name, layers.spi, &features)?;
        }
        if layers.core {
            create_core_layer(&module_dir, &kebab_name, layers.api, layers.spi, &features)?;
        }
        if layers.facade {
            create_facade_layer(&module_dir, &kebab_name)?;
        }
    }

    println!("\nModule created at: {}", module_dir.display());
    println!("\nStructure:");

    if layers.lib {
        println!("  {kebab_name}/        Library");
    } else {
        if layers.spi {
            println!("  {kebab_name}-spi/    L2: Provider traits");
        }
        if layers.api {
            println!("  {kebab_name}-api/    L3: Consumer contracts");
        }
        if layers.core {
            println!("  {kebab_name}-core/   L4: Implementation");
        }
        if layers.facade {
            println!("  {kebab_name}-facade/ L5: Public entry point");
        }
    }

    println!("\nNext steps:");
    println!("  1. Add to workspace Cargo.toml");

    if layers.lib {
        println!("  2. Implement in {kebab_name}/src/lib.rs");
    } else {
        let mut step = 2;
        if layers.spi {
            println!("  {step}. Define provider traits in {kebab_name}-spi/src/contract/");
            step += 1;
        }
        if layers.api {
            println!("  {step}. Define service contract in {kebab_name}-api/src/contract/");
            step += 1;
        }
        if layers.core {
            println!("  {step}. Implement in {kebab_name}-core/src/");
        }
    }

    Ok(())
}

fn create_spi_layer(base_dir: &Path, name: &str) -> Result<()> {
    let spi_dir = base_dir.join(format!("{name}-spi"));
    let src_dir = spi_dir.join("src");

    fs::create_dir_all(&src_dir)?;
    fs::create_dir_all(src_dir.join("contract"))?;
    fs::create_dir_all(src_dir.join("model"))?;
    fs::create_dir_all(src_dir.join("error"))?;

    let pascal_name = name.to_pascal_case();

    // Cargo.toml
    fs::write(
        spi_dir.join("Cargo.toml"),
        format!(
            r#"[package]
name = "{name}-spi"
version = "0.1.0"
edition = "2021"

[dependencies]
rustratify.workspace = true
async-trait.workspace = true
thiserror.workspace = true
serde.workspace = true
"#
        ),
    )?;

    // lib.rs
    fs::write(
        src_dir.join("lib.rs"),
        format!(
            r#"//! {pascal_name} SPI - Service Provider Interface
//!
//! Layer 2 (L2) of the SEA pattern. Defines extension points for providers.

pub mod contract;
pub mod error;
pub mod model;

pub use contract::*;
pub use error::*;
pub use model::*;
"#
        ),
    )?;

    // contract/mod.rs
    fs::write(
        src_dir.join("contract/mod.rs"),
        format!(
            r#"//! Provider contract (trait definition)

use async_trait::async_trait;
use rustratify::Provider;

use crate::{{ProviderError, {pascal_name}Config}};

/// {pascal_name} provider trait
///
/// Implement this trait to provide a new backend/implementation.
#[async_trait]
pub trait {pascal_name}Provider: Provider + Send + Sync {{
    /// Initialize the provider with configuration
    async fn init(&mut self, config: &{pascal_name}Config) -> Result<(), ProviderError>;

    /// Check if the provider is ready
    async fn is_ready(&self) -> bool;

    /// Shutdown the provider
    async fn shutdown(&mut self) -> Result<(), ProviderError>;
}}
"#
        ),
    )?;

    // model/mod.rs
    fs::write(
        src_dir.join("model/mod.rs"),
        format!(
            r#"//! SPI models and configuration

use serde::{{Deserialize, Serialize}};

/// Configuration for {pascal_name}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct {pascal_name}Config {{
    /// Enable debug mode
    pub debug: bool,
}}
"#
        ),
    )?;

    // error/mod.rs
    fs::write(
        src_dir.join("error/mod.rs"),
        r#"//! Provider error types

use thiserror::Error;

/// Provider-level errors
#[derive(Error, Debug)]
pub enum ProviderError {
    #[error("Initialization failed: {0}")]
    InitFailed(String),

    #[error("Not ready")]
    NotReady,

    #[error("Operation failed: {0}")]
    OperationFailed(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
"#,
    )?;

    println!("  Created: {name}-spi/");
    Ok(())
}

fn create_api_layer(base_dir: &Path, name: &str, has_spi: bool, features: &Features) -> Result<()> {
    let api_dir = base_dir.join(format!("{name}-api"));
    let src_dir = api_dir.join("src");

    fs::create_dir_all(&src_dir)?;
    fs::create_dir_all(src_dir.join("contract"))?;
    fs::create_dir_all(src_dir.join("model"))?;
    fs::create_dir_all(src_dir.join("error"))?;
    if features.events {
        fs::create_dir_all(src_dir.join("event"))?;
    }

    let pascal_name = name.to_pascal_case();
    let snake_name = name.to_snake_case();

    // Cargo.toml
    let spi_dep = if has_spi {
        format!("{name}-spi = {{ path = \"../{name}-spi\" }}\n")
    } else {
        String::new()
    };

    fs::write(
        api_dir.join("Cargo.toml"),
        format!(
            r#"[package]
name = "{name}-api"
version = "0.1.0"
edition = "2021"

[dependencies]
{spi_dep}rustratify.workspace = true
async-trait.workspace = true
thiserror.workspace = true
serde.workspace = true
"#
        ),
    )?;

    // lib.rs
    let event_mod = if features.events { "pub mod event;\n" } else { "" };
    let event_use = if features.events { "pub use event::*;\n" } else { "" };
    let spi_reexport = if has_spi {
        format!("\n// Re-export all SPI types - API extends SPI\npub use {snake_name}_spi::*;\n")
    } else {
        String::new()
    };

    fs::write(
        src_dir.join("lib.rs"),
        format!(
            r#"//! {pascal_name} API - Consumer-facing service contract
//!
//! Layer 3 (L3) of the SEA pattern. Provides the service contract for consumers.

pub mod contract;
pub mod error;
{event_mod}pub mod model;

pub use contract::*;
pub use error::*;
{event_use}pub use model::*;
{spi_reexport}"#
        ),
    )?;

    // contract/mod.rs - with or without sessions
    if features.sessions {
        let event_import = if features.events {
            format!(", {pascal_name}Event")
        } else {
            String::new()
        };
        let event_stream = if features.events {
            format!("\nuse rustratify::EventStream;\n")
        } else {
            String::new()
        };
        let events_method = if features.events {
            format!(r#"

    /// Get event stream for a session
    fn events(&self, session_id: SessionId) -> Option<EventStream<{pascal_name}Event>>;"#)
        } else {
            String::new()
        };

        fs::write(
            src_dir.join("contract/mod.rs"),
            format!(
                r#"//! Service contract (trait definition)

use async_trait::async_trait;

use crate::{{SessionId, {pascal_name}Error{event_import}}};{event_stream}
/// {pascal_name} service trait
///
/// This is the main interface consumers use.
#[async_trait]
pub trait {pascal_name}Service: Send + Sync {{
    /// Start a new session
    async fn start_session(&self) -> Result<SessionId, {pascal_name}Error>;

    /// Stop a session
    async fn stop_session(&self, session_id: SessionId) -> Result<(), {pascal_name}Error>;{events_method}
}}
"#
            ),
        )?;
    } else {
        fs::write(
            src_dir.join("contract/mod.rs"),
            format!(
                r#"//! Service contract (trait definition)

use async_trait::async_trait;

use crate::{pascal_name}Error;

/// {pascal_name} service trait
///
/// This is the main interface consumers use.
#[async_trait]
pub trait {pascal_name}Service: Send + Sync {{
    // Define your service methods here
}}
"#
            ),
        )?;
    }

    // model/mod.rs
    if features.sessions {
        fs::write(
            src_dir.join("model/mod.rs"),
            format!(
                r#"//! API models

use serde::{{Deserialize, Serialize}};

rustratify::session_id!({pascal_name}SessionId);

/// Session ID type alias
pub type SessionId = {pascal_name}SessionId;
"#
            ),
        )?;
    } else {
        fs::write(
            src_dir.join("model/mod.rs"),
            r#"//! API models

use serde::{Deserialize, Serialize};

// Define your consumer-facing models here
"#,
        )?;
    }

    // error/mod.rs
    let provider_import = if has_spi { ", ProviderError" } else { "" };
    let provider_variant = if has_spi {
        format!(r#"
    #[error(transparent)]
    Provider(#[from] ProviderError),
"#)
    } else {
        String::new()
    };

    if features.sessions {
        fs::write(
            src_dir.join("error/mod.rs"),
            format!(
                r#"//! Service error types

use thiserror::Error;
use crate::SessionId;{provider_import}

/// Service-level errors
#[derive(Error, Debug)]
pub enum {pascal_name}Error {{
    #[error("Session not found: {{0}}")]
    SessionNotFound(SessionId),

    #[error("Session already exists: {{0}}")]
    SessionExists(SessionId),
{provider_variant}
    #[error("{{0}}")]
    Other(String),
}}
"#
            ),
        )?;
    } else {
        let imports = if has_spi {
            "use crate::ProviderError;\n"
        } else {
            ""
        };
        fs::write(
            src_dir.join("error/mod.rs"),
            format!(
                r#"//! Service error types

use thiserror::Error;
{imports}
/// Service-level errors
#[derive(Error, Debug)]
pub enum {pascal_name}Error {{
{provider_variant}
    #[error("{{0}}")]
    Other(String),
}}
"#
            ),
        )?;
    }

    // event/mod.rs (only if events enabled)
    if features.events {
        let session_field = if features.sessions {
            "session_id: SessionId, "
        } else {
            ""
        };
        let session_import = if features.sessions {
            "\nuse crate::SessionId;"
        } else {
            ""
        };

        fs::write(
            src_dir.join("event/mod.rs"),
            format!(
                r#"//! Event types for streaming

use serde::{{Deserialize, Serialize}};{session_import}

/// Events emitted by the service
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum {pascal_name}Event {{
    /// Operation started
    Started {{ {session_field}message: String }},

    /// Progress update
    Progress {{ {session_field}percent: u8 }},

    /// Operation completed
    Completed {{ {session_field}message: String }},

    /// Error occurred
    Error {{ {session_field}message: String }},
}}
"#
            ),
        )?;
    }

    println!("  Created: {name}-api/");
    Ok(())
}

fn create_core_layer(base_dir: &Path, name: &str, has_api: bool, has_spi: bool, features: &Features) -> Result<()> {
    let core_dir = base_dir.join(format!("{name}-core"));
    let src_dir = core_dir.join("src");

    fs::create_dir_all(&src_dir)?;

    let pascal_name = name.to_pascal_case();
    let snake_name = name.to_snake_case();

    // Cargo.toml - add parking_lot if sessions enabled
    let extra_deps = if features.sessions { "parking_lot.workspace = true\n" } else { "" };

    let deps = if has_api {
        format!(
            r#"{name}-api = {{ path = "../{name}-api" }}
rustratify.workspace = true
async-trait.workspace = true
thiserror.workspace = true
{extra_deps}"#
        )
    } else if has_spi {
        format!(
            r#"{name}-spi = {{ path = "../{name}-spi" }}
rustratify.workspace = true
async-trait.workspace = true
thiserror.workspace = true
"#
        )
    } else {
        format!(
            r#"rustratify.workspace = true
async-trait.workspace = true
thiserror.workspace = true
"#
        )
    };

    fs::write(
        core_dir.join("Cargo.toml"),
        format!(
            r#"[package]
name = "{name}-core"
version = "0.1.0"
edition = "2021"

[dependencies]
{deps}"#
        ),
    )?;

    // lib.rs
    if has_api {
        fs::write(
            src_dir.join("lib.rs"),
            format!(
                r#"//! {pascal_name} Core - Implementation
//!
//! Layer 4 (L4) of the SEA pattern. Contains the actual implementation.

mod service;

pub use service::Default{pascal_name}Service;

// Re-export all API types
pub use {snake_name}_api::*;
"#
            ),
        )?;

        // service.rs - depends on whether we have SPI (provider) and/or sessions
        if has_spi {
            // Full provider pattern - service wraps a provider
            if features.sessions {
                let event_import = if features.events {
                    format!(", {pascal_name}Event")
                } else {
                    String::new()
                };
                let event_stream_import = if features.events {
                    "\nuse rustratify::EventStream;"
                } else {
                    ""
                };
                let events_method = if features.events {
                    format!(r#"

    fn events(&self, _session_id: SessionId) -> Option<EventStream<{pascal_name}Event>> {{
        // TODO: Implement event streaming
        None
    }}"#)
                } else {
                    String::new()
                };

                fs::write(
                    src_dir.join("service.rs"),
                    format!(
                        r#"//! Default service implementation

use async_trait::async_trait;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;

use {snake_name}_api::{{
    {pascal_name}Service, {pascal_name}Error{event_import},
    {pascal_name}Provider, SessionId,
}};{event_stream_import}

/// Default implementation of {pascal_name}Service
pub struct Default{pascal_name}Service<P: {pascal_name}Provider> {{
    provider: Arc<RwLock<P>>,
    sessions: Arc<RwLock<HashMap<SessionId, SessionState>>>,
    next_id: std::sync::atomic::AtomicU64,
}}

struct SessionState {{
    // Add session state fields here
}}

impl<P: {pascal_name}Provider> Default{pascal_name}Service<P> {{
    /// Create a new service with the given provider
    pub fn new(provider: P) -> Self {{
        Self {{
            provider: Arc::new(RwLock::new(provider)),
            sessions: Arc::new(RwLock::new(HashMap::new())),
            next_id: std::sync::atomic::AtomicU64::new(1),
        }}
    }}

    fn next_session_id(&self) -> SessionId {{
        let id = self.next_id.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        SessionId::new(id)
    }}
}}

#[async_trait]
impl<P: {pascal_name}Provider + 'static> {pascal_name}Service for Default{pascal_name}Service<P> {{
    async fn start_session(&self) -> Result<SessionId, {pascal_name}Error> {{
        let session_id = self.next_session_id();
        self.sessions.write().insert(session_id, SessionState {{}});
        Ok(session_id)
    }}

    async fn stop_session(&self, session_id: SessionId) -> Result<(), {pascal_name}Error> {{
        self.sessions
            .write()
            .remove(&session_id)
            .ok_or({pascal_name}Error::SessionNotFound(session_id))?;
        Ok(())
    }}{events_method}
}}
"#
                    ),
                )?;
            } else {
                fs::write(
                    src_dir.join("service.rs"),
                    format!(
                        r#"//! Default service implementation

use async_trait::async_trait;
use std::sync::Arc;

use {snake_name}_api::{{{pascal_name}Service, {pascal_name}Provider}};

/// Default implementation of {pascal_name}Service
pub struct Default{pascal_name}Service<P: {pascal_name}Provider> {{
    provider: Arc<P>,
}}

impl<P: {pascal_name}Provider> Default{pascal_name}Service<P> {{
    /// Create a new service with the given provider
    pub fn new(provider: P) -> Self {{
        Self {{
            provider: Arc::new(provider),
        }}
    }}
}}

#[async_trait]
impl<P: {pascal_name}Provider + 'static> {pascal_name}Service for Default{pascal_name}Service<P> {{
    // Implement your service methods here
}}
"#
                    ),
                )?;
            }
        } else {
            // Library with service contract (no provider) - simpler service
            fs::write(
                src_dir.join("service.rs"),
                format!(
                    r#"//! Default service implementation

use async_trait::async_trait;

use {snake_name}_api::{{{pascal_name}Service, {pascal_name}Error}};

/// Default implementation of {pascal_name}Service
pub struct Default{pascal_name}Service {{
    // Add fields as needed
}}

impl Default{pascal_name}Service {{
    /// Create a new service
    pub fn new() -> Self {{
        Self {{}}
    }}
}}

impl Default for Default{pascal_name}Service {{
    fn default() -> Self {{
        Self::new()
    }}
}}

#[async_trait]
impl {pascal_name}Service for Default{pascal_name}Service {{
    // Implement your service methods here
}}
"#
                ),
            )?;
        }
    } else if has_spi {
        // Library without API layer (core only with SPI)
        fs::write(
            src_dir.join("lib.rs"),
            format!(
                r#"//! {pascal_name} Core - Implementation
//!
//! Contains the actual implementation.

// Re-export all SPI types
pub use {snake_name}_spi::*;

// Add your implementations here
"#
            ),
        )?;
    } else {
        // Core without API or SPI (shouldn't normally happen, but handle it)
        fs::write(
            src_dir.join("lib.rs"),
            format!(
                r#"//! {pascal_name} Core - Implementation
//!
//! Contains the actual implementation.

// Add your implementations here
"#
            ),
        )?;
    }

    println!("  Created: {name}-core/");
    Ok(())
}

fn create_facade_layer(base_dir: &Path, name: &str) -> Result<()> {
    let facade_dir = base_dir.join(format!("{name}-facade"));
    let src_dir = facade_dir.join("src");

    fs::create_dir_all(&src_dir)?;

    let pascal_name = name.to_pascal_case();
    let snake_name = name.to_snake_case();

    // Cargo.toml
    fs::write(
        facade_dir.join("Cargo.toml"),
        format!(
            r#"[package]
name = "{name}-facade"
version = "0.1.0"
edition = "2021"

[dependencies]
{name}-core = {{ path = "../{name}-core" }}
"#
        ),
    )?;

    // lib.rs
    fs::write(
        src_dir.join("lib.rs"),
        format!(
            r#"//! {pascal_name} Facade - Public Entry Point
//!
//! Layer 5 (L5) of the SEA pattern. This is the ONLY externally visible layer.
//!
//! # Usage
//!
//! ```rust,ignore
//! use {snake_name}_facade::prelude::*;
//! ```

// Re-export everything from core (which re-exports API and SPI)
pub use {snake_name}_core::*;

/// Prelude for convenient imports
pub mod prelude {{
    pub use crate::*;
}}
"#
        ),
    )?;

    println!("  Created: {name}-facade/");
    Ok(())
}

/// Create a simple library crate (no layers)
fn create_simple_lib(base_dir: &Path, name: &str) -> Result<()> {
    // Simple library: create {name}/ directly under base_dir
    // base_dir is already the module directory (e.g., my-lib/)
    let src_dir = base_dir.join("src");

    fs::create_dir_all(&src_dir)?;

    let pascal_name = name.to_pascal_case();

    // Cargo.toml
    fs::write(
        base_dir.join("Cargo.toml"),
        format!(
            r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2021"

[dependencies]
thiserror.workspace = true
serde.workspace = true
"#
        ),
    )?;

    // lib.rs
    fs::write(
        src_dir.join("lib.rs"),
        format!(
            r#"//! {pascal_name} Library

// Add your implementation here
"#
        ),
    )?;

    println!("  Created: {name}/");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn default_features() -> Features {
        Features::default()
    }

    #[test]
    fn test_simple_library() {
        let temp_dir = TempDir::new().unwrap();
        let layers = Layers {
            lib: true,
            spi: false,
            api: false,
            core: false,
            facade: false,
        };

        create_module("my-lib", temp_dir.path(), layers, default_features()).unwrap();

        // Check structure
        let lib_dir = temp_dir.path().join("my-lib");
        assert!(lib_dir.exists(), "my-lib/ should exist");
        assert!(lib_dir.join("Cargo.toml").exists(), "Cargo.toml should exist");
        assert!(lib_dir.join("src/lib.rs").exists(), "src/lib.rs should exist");

        // Verify no extra directories
        assert!(!lib_dir.join("my-lib-api").exists());
        assert!(!lib_dir.join("my-lib-core").exists());
        assert!(!lib_dir.join("my-lib-spi").exists());
    }

    #[test]
    fn test_with_lib_pattern() {
        let temp_dir = TempDir::new().unwrap();
        let layers = Layers {
            lib: false,
            spi: false,
            api: true,
            core: true,
            facade: false,
        };

        create_module("my-service", temp_dir.path(), layers, default_features()).unwrap();

        let module_dir = temp_dir.path().join("my-service");

        // Check API layer
        let api_dir = module_dir.join("my-service-api");
        assert!(api_dir.exists(), "my-service-api/ should exist");
        assert!(api_dir.join("src/lib.rs").exists());
        assert!(api_dir.join("src/contract/mod.rs").exists());
        assert!(api_dir.join("src/model/mod.rs").exists());
        assert!(api_dir.join("src/error/mod.rs").exists());

        // Check Core layer
        let core_dir = module_dir.join("my-service-core");
        assert!(core_dir.exists(), "my-service-core/ should exist");
        assert!(core_dir.join("src/lib.rs").exists());
        assert!(core_dir.join("src/service.rs").exists());

        // Verify no SPI or Facade
        assert!(!module_dir.join("my-service-spi").exists());
        assert!(!module_dir.join("my-service-facade").exists());

        // Verify API doesn't reference SPI
        let api_cargo = fs::read_to_string(api_dir.join("Cargo.toml")).unwrap();
        assert!(!api_cargo.contains("spi"), "API should not depend on SPI");

        // Verify Core service doesn't use Provider
        let service_rs = fs::read_to_string(core_dir.join("src/service.rs")).unwrap();
        assert!(!service_rs.contains("Provider"), "Service should not reference Provider");
    }

    #[test]
    fn test_with_provider_pattern() {
        let temp_dir = TempDir::new().unwrap();
        let layers = Layers {
            lib: false,
            spi: true,
            api: true,
            core: true,
            facade: true,
        };

        create_module("my-agent", temp_dir.path(), layers, default_features()).unwrap();

        let module_dir = temp_dir.path().join("my-agent");

        // Check all layers exist
        assert!(module_dir.join("my-agent-spi").exists(), "SPI should exist");
        assert!(module_dir.join("my-agent-api").exists(), "API should exist");
        assert!(module_dir.join("my-agent-core").exists(), "Core should exist");
        assert!(module_dir.join("my-agent-facade").exists(), "Facade should exist");

        // Check SPI structure
        let spi_dir = module_dir.join("my-agent-spi");
        assert!(spi_dir.join("src/contract/mod.rs").exists());
        assert!(spi_dir.join("src/model/mod.rs").exists());
        assert!(spi_dir.join("src/error/mod.rs").exists());

        // Check API depends on SPI
        let api_cargo = fs::read_to_string(module_dir.join("my-agent-api/Cargo.toml")).unwrap();
        assert!(api_cargo.contains("my-agent-spi"), "API should depend on SPI");

        // Check Core service uses Provider
        let service_rs = fs::read_to_string(module_dir.join("my-agent-core/src/service.rs")).unwrap();
        assert!(service_rs.contains("Provider"), "Service should reference Provider");
    }

    #[test]
    fn test_with_sessions() {
        let temp_dir = TempDir::new().unwrap();
        let layers = Layers {
            lib: false,
            spi: true,
            api: true,
            core: true,
            facade: true,
        };
        let features = Features {
            sessions: true,
            events: false,
        };

        create_module("session-agent", temp_dir.path(), layers, features).unwrap();

        let module_dir = temp_dir.path().join("session-agent");

        // Check session ID is generated
        let model_rs = fs::read_to_string(module_dir.join("session-agent-api/src/model/mod.rs")).unwrap();
        assert!(model_rs.contains("session_id!"), "Should generate session ID");
        assert!(model_rs.contains("SessionId"), "Should have SessionId type");

        // Check contract has session methods
        let contract_rs = fs::read_to_string(module_dir.join("session-agent-api/src/contract/mod.rs")).unwrap();
        assert!(contract_rs.contains("start_session"), "Should have start_session");
        assert!(contract_rs.contains("stop_session"), "Should have stop_session");

        // Check Core has session management
        let service_rs = fs::read_to_string(module_dir.join("session-agent-core/src/service.rs")).unwrap();
        assert!(service_rs.contains("sessions:"), "Should have sessions field");
        assert!(service_rs.contains("next_session_id"), "Should have next_session_id");
    }

    #[test]
    fn test_with_events() {
        let temp_dir = TempDir::new().unwrap();
        let layers = Layers {
            lib: false,
            spi: true,
            api: true,
            core: true,
            facade: true,
        };
        let features = Features {
            sessions: false,
            events: true,
        };

        create_module("event-agent", temp_dir.path(), layers, features).unwrap();

        let module_dir = temp_dir.path().join("event-agent");

        // Check event module exists
        let event_rs = module_dir.join("event-agent-api/src/event/mod.rs");
        assert!(event_rs.exists(), "Event module should exist");

        let event_content = fs::read_to_string(&event_rs).unwrap();
        assert!(event_content.contains("EventAgentEvent"), "Should have Event enum");
        assert!(event_content.contains("Started"), "Should have Started variant");
        assert!(event_content.contains("Progress"), "Should have Progress variant");
        assert!(event_content.contains("Completed"), "Should have Completed variant");

        // Check lib.rs exports events
        let lib_rs = fs::read_to_string(module_dir.join("event-agent-api/src/lib.rs")).unwrap();
        assert!(lib_rs.contains("pub mod event"), "Should export event module");
    }

    #[test]
    fn test_with_sessions_and_events() {
        let temp_dir = TempDir::new().unwrap();
        let layers = Layers {
            lib: false,
            spi: true,
            api: true,
            core: true,
            facade: true,
        };
        let features = Features {
            sessions: true,
            events: true,
        };

        create_module("full-agent", temp_dir.path(), layers, features).unwrap();

        let module_dir = temp_dir.path().join("full-agent");

        // Check events include session_id
        let event_rs = fs::read_to_string(module_dir.join("full-agent-api/src/event/mod.rs")).unwrap();
        assert!(event_rs.contains("session_id: SessionId"), "Events should include session_id");

        // Check contract has events method
        let contract_rs = fs::read_to_string(module_dir.join("full-agent-api/src/contract/mod.rs")).unwrap();
        assert!(contract_rs.contains("fn events"), "Should have events method");
        assert!(contract_rs.contains("EventStream"), "Should use EventStream");
    }

    #[test]
    fn test_already_exists_error() {
        let temp_dir = TempDir::new().unwrap();
        let layers = Layers {
            lib: true,
            spi: false,
            api: false,
            core: false,
            facade: false,
        };

        // Create first time - should succeed
        create_module("my-lib", temp_dir.path(), layers.clone(), default_features()).unwrap();

        // Create second time - should fail
        let result = create_module("my-lib", temp_dir.path(), layers, default_features());
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ScaffoldError::AlreadyExists(_)));
    }

    #[test]
    fn test_name_normalization() {
        let temp_dir = TempDir::new().unwrap();
        let layers = Layers {
            lib: true,
            spi: false,
            api: false,
            core: false,
            facade: false,
        };

        // Use PascalCase name - should be normalized to kebab-case
        create_module("MyLibrary", temp_dir.path(), layers, default_features()).unwrap();

        // Directory should be kebab-case
        assert!(temp_dir.path().join("my-library").exists());

        // Package name in Cargo.toml should be kebab-case
        let cargo = fs::read_to_string(temp_dir.path().join("my-library/Cargo.toml")).unwrap();
        assert!(cargo.contains("name = \"my-library\""));

        // Doc comment should be PascalCase
        let lib_rs = fs::read_to_string(temp_dir.path().join("my-library/src/lib.rs")).unwrap();
        assert!(lib_rs.contains("MyLibrary Library"));
    }
}
