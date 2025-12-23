//! Facade Layer (L5) - Public Interface
//!
//! This layer provides the public entry point for the application.
//! It contains the REST API handlers and main function.
//!
//! Dependencies: core (and transitively all other layers)

mod handlers;

pub use handlers::{get_processors, process_file, serve_css,serve_index, serve_js};

/// Main entry point for the fullstack server example
#[allow(dead_code)]
pub fn main() {
    // Delegate to the actual main in main.rs
    // This is just for module structure
}
