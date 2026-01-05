//! Rustratify Macros - Proc macros for SEA framework
//!
//! Provides derive macros to reduce boilerplate when building SEA-compliant modules.
//!
//! # Macros
//!
//! - `#[derive(Provider)]` - Implements the Provider trait
//! - `#[derive(AgentService)]` - Generates session management boilerplate
//! - `session_id!()` - Generates typed session ID struct

extern crate proc_macro;

mod provider;
mod service;
mod session_id;

use proc_macro::TokenStream;

/// Derive macro for implementing the Provider trait.
///
/// # Attributes
///
/// - `#[provider(name = "...")]` - Sets the provider name (optional, defaults to lowercase struct name)
///
/// # Example
///
/// ```ignore
/// use rustratify::Provider;
///
/// #[derive(Provider)]
/// #[provider(name = "playwright")]
/// pub struct PlaywrightBackend;
///
/// assert_eq!(backend.name(), "playwright");
/// ```
#[proc_macro_derive(Provider, attributes(provider))]
pub fn derive_provider(input: TokenStream) -> TokenStream {
    provider::derive_provider_impl(input)
}

/// Derive macro for implementing AgentService boilerplate.
///
/// Generates session management methods for the service struct.
///
/// # Attributes
///
/// - `#[sessions]` - Marks the SessionManager field
///
/// # Example
///
/// ```ignore
/// use rustratify::AgentService;
/// use rustboot_session::SessionManager;
///
/// #[derive(AgentService)]
/// pub struct MyService {
///     #[sessions]
///     sessions: SessionManager<MemorySessionStore>,
/// }
/// ```
#[proc_macro_derive(AgentService, attributes(sessions))]
pub fn derive_agent_service(input: TokenStream) -> TokenStream {
    service::derive_agent_service_impl(input)
}

/// Macro to generate a typed session ID struct.
///
/// # Example
///
/// ```ignore
/// use rustratify::session_id;
///
/// session_id!(MySessionId);
///
/// // Generates:
/// // #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// // pub struct MySessionId(u64);
/// // impl MySessionId { pub fn new(id: u64) -> Self { ... } ... }
/// ```
#[proc_macro]
pub fn session_id(input: TokenStream) -> TokenStream {
    session_id::session_id_impl(input)
}
