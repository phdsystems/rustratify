//! Fullstack File Processing Web Service Example
//!
//! This example demonstrates rustratify's Stratified Encapsulation Architecture (SEA)
//! in a complete fullstack application.
//!
//! ## Architecture
//!
//! The application is organized into 5 distinct layers:
//!
//! - **L1 (common)**: Foundation layer with DTOs and shared types
//! - **L2 (spi)**: Service Provider Interface with file processor implementations
//! - **L3 (api)**: Public contracts and API types
//! - **L4 (core)**: Business logic and registry management (not exported)
//! - **L5 (facade)**: REST API handlers and public entry point
//!
//! ## Running
//!
//! ```bash
//! cargo run --example fullstack_server
//! ```
//!
//! Then open your browser to: http://localhost:3000

use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;

mod common;
mod spi;
mod api;
mod core;
mod facade;

use core::AppState;

#[tokio::main]
async fn main() {
    println!("🚀 Rustratify Fullstack Example (SEA Architecture)");
    println!("==================================================\n");

    let state = AppState::new();

    println!("✓ Initialized provider registry (Core Layer)");
    let registry = state.read_registry();
    println!("  Processors: {:?}\n", registry.names());
    drop(registry);

    // Build the router (Facade Layer)
    let app = Router::new()
        .route("/", get(facade::serve_index))
        .route("/style.css", get(facade::serve_css))
        .route("/app.js", get(facade::serve_js))
        .route("/api/processors", get(facade::get_processors))
        .route("/api/process", post(facade::process_file))
        .layer(CorsLayer::permissive())
        .layer(DefaultBodyLimit::max(10 * 1024 * 1024)) // 10MB
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("✓ Server ready!");
    println!("\n🌐 Open your browser to: http://localhost:3000\n");

    axum::serve(listener, app).await.unwrap();
}
