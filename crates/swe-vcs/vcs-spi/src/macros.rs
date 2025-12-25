//! VCS SPI macros for reducing boilerplate

/// Macro for wrapping synchronous VCS provider methods as async operations.
///
/// This macro reduces boilerplate when implementing async VCS service methods
/// that delegate to synchronous provider methods. It handles:
/// - Acquiring the mutex lock on the provider
/// - Running the synchronous operation in a blocking task pool
/// - Cloning string arguments to avoid lifetime issues
///
/// # Variants
///
/// ## Immutable provider access (no arguments)
/// ```ignore
/// wrap_sync_method!(self.provider => status())
/// ```
/// Expands to:
/// ```ignore
/// {
///     let provider = self.provider.lock().await;
///     tokio::task::block_in_place(|| provider.status())
/// }
/// ```
///
/// ## Immutable provider access with single argument
/// ```ignore
/// wrap_sync_method!(self.provider => log(limit))
/// ```
/// Expands to:
/// ```ignore
/// {
///     let provider = self.provider.lock().await;
///     tokio::task::block_in_place(|| provider.log(limit))
/// }
/// ```
///
/// ## Immutable provider with cloned string argument
/// ```ignore
/// wrap_sync_method!(self.provider => commit(message: clone))
/// ```
/// Expands to:
/// ```ignore
/// {
///     let message = message.to_string();
///     let provider = self.provider.lock().await;
///     tokio::task::block_in_place(|| provider.commit(&message))
/// }
/// ```
///
/// ## Immutable provider with cloned Vec<String> argument
/// ```ignore
/// wrap_sync_method!(self.provider => stage(paths: clone_vec))
/// ```
/// Expands to:
/// ```ignore
/// {
///     let paths = paths.to_vec();
///     let provider = self.provider.lock().await;
///     tokio::task::block_in_place(|| provider.stage(&paths))
/// }
/// ```
///
/// ## Immutable provider with Option<&str> argument
/// ```ignore
/// wrap_sync_method!(self.provider => diff(path: clone_option))
/// ```
/// Expands to:
/// ```ignore
/// {
///     let path = path.map(|s| s.to_string());
///     let provider = self.provider.lock().await;
///     tokio::task::block_in_place(|| provider.diff(path.as_deref()))
/// }
/// ```
///
/// ## Mutable provider access with cloned string argument
/// ```ignore
/// wrap_sync_method!(mut self.provider => open(path: clone))
/// ```
/// Expands to:
/// ```ignore
/// {
///     let path = path.to_string();
///     let mut provider = self.provider.lock().await;
///     tokio::task::block_in_place(|| provider.open(&path))
/// }
/// ```
#[macro_export]
macro_rules! wrap_sync_method {
    // Mutable provider, single cloned string argument
    (mut $provider:expr => $method:ident($arg:ident: clone)) => {{
        let $arg = $arg.to_string();
        let mut provider = $provider.lock().await;
        tokio::task::block_in_place(|| provider.$method(&$arg))
    }};

    // Immutable provider, no arguments
    ($provider:expr => $method:ident()) => {{
        let provider = $provider.lock().await;
        tokio::task::block_in_place(|| provider.$method())
    }};

    // Immutable provider, single pass-through argument (no cloning)
    ($provider:expr => $method:ident($arg:ident)) => {{
        let provider = $provider.lock().await;
        tokio::task::block_in_place(|| provider.$method($arg))
    }};

    // Immutable provider, single cloned string argument
    ($provider:expr => $method:ident($arg:ident: clone)) => {{
        let $arg = $arg.to_string();
        let provider = $provider.lock().await;
        tokio::task::block_in_place(|| provider.$method(&$arg))
    }};

    // Immutable provider, cloned Vec<String> argument
    ($provider:expr => $method:ident($arg:ident: clone_vec)) => {{
        let $arg = $arg.to_vec();
        let provider = $provider.lock().await;
        tokio::task::block_in_place(|| provider.$method(&$arg))
    }};

    // Immutable provider, Option<&str> argument
    ($provider:expr => $method:ident($arg:ident: clone_option)) => {{
        let $arg = $arg.map(|s| s.to_string());
        let provider = $provider.lock().await;
        tokio::task::block_in_place(|| provider.$method($arg.as_deref()))
    }};
}
