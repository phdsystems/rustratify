//! Test harness for Playwright integration tests
//!
//! This binary creates an HTTP server that exposes the terminal API,
//! allowing Playwright tests to interact with the terminal service.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{sse::Event, IntoResponse, Sse},
    routing::{delete, get, post, put},
    Json, Router,
};
use futures::{Stream, StreamExt};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    convert::Infallible,
    net::SocketAddr,
    sync::Arc,
    time::Duration,
};
use swe_terminal::{
    create_service, SessionId, TerminalConfig, TerminalEvent, TerminalService, TerminalSize,
};
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;
use tracing::{error, info};

#[derive(Clone)]
struct AppState {
    service: Arc<dyn TerminalService>,
}

// Request/Response types

#[derive(Debug, Deserialize)]
struct CreateSessionRequest {
    #[serde(default)]
    config: Option<serde_json::Value>,
    #[serde(default = "default_rows")]
    rows: u16,
    #[serde(default = "default_cols")]
    cols: u16,
}

fn default_rows() -> u16 {
    24
}

fn default_cols() -> u16 {
    80
}

#[derive(Debug, Serialize)]
struct CreateSessionResponse {
    session_id: u32,
}

#[derive(Debug, Deserialize)]
struct WriteRequest {
    data: String, // base64 encoded
}

#[derive(Debug, Deserialize)]
struct ResizeRequest {
    rows: u16,
    cols: u16,
}

#[derive(Debug, Serialize)]
struct SessionInfo {
    id: u32,
    title: String,
    cwd: Option<String>,
    active: bool,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    #[serde(skip)]
    status: StatusCode,
}

impl ErrorResponse {
    fn not_found(msg: impl Into<String>) -> Self {
        Self {
            error: msg.into(),
            status: StatusCode::NOT_FOUND,
        }
    }

    fn bad_request(msg: impl Into<String>) -> Self {
        Self {
            error: msg.into(),
            status: StatusCode::BAD_REQUEST,
        }
    }

    fn internal(msg: impl Into<String>) -> Self {
        Self {
            error: msg.into(),
            status: StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn from_terminal_error(e: impl std::fmt::Display) -> Self {
        let msg = e.to_string();
        if msg.contains("not found") {
            Self::not_found(msg)
        } else {
            Self::internal(msg)
        }
    }
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> axum::response::Response {
        (self.status, Json(ErrorResponse { error: self.error, status: StatusCode::OK })).into_response()
    }
}

// Handlers

async fn health_check() -> &'static str {
    "OK"
}

async fn create_session(
    State(state): State<AppState>,
    Json(req): Json<CreateSessionRequest>,
) -> Result<Json<CreateSessionResponse>, ErrorResponse> {
    info!("Creating terminal session: {:?}", req);

    let config = TerminalConfig::default();
    let size = TerminalSize::new(req.rows, req.cols);

    match state.service.create_session(config, size).await {
        Ok(session_id) => {
            info!("Created session: {}", session_id);
            Ok(Json(CreateSessionResponse {
                session_id: session_id.as_u32(),
            }))
        }
        Err(e) => {
            error!("Failed to create session: {}", e);
            Err(ErrorResponse::from_terminal_error(e))
        }
    }
}

async fn write_to_session(
    State(state): State<AppState>,
    Path(session_id): Path<u32>,
    Json(req): Json<WriteRequest>,
) -> Result<StatusCode, ErrorResponse> {
    info!("Writing to session {}: {} bytes", session_id, req.data.len());

    // Decode base64 data
    let data = match base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        &req.data,
    ) {
        Ok(d) => d,
        Err(e) => {
            return Err(ErrorResponse::bad_request(format!("Invalid base64: {}", e)))
        }
    };

    let session_id = SessionId::new(session_id);

    match state.service.write(session_id, &data).await {
        Ok(_) => Ok(StatusCode::OK),
        Err(e) => {
            error!("Failed to write to session: {}", e);
            Err(ErrorResponse::from_terminal_error(e))
        }
    }
}

async fn resize_session(
    State(state): State<AppState>,
    Path(session_id): Path<u32>,
    Json(req): Json<ResizeRequest>,
) -> Result<StatusCode, ErrorResponse> {
    info!("Resizing session {} to {}x{}", session_id, req.rows, req.cols);

    let session_id = SessionId::new(session_id);
    let size = TerminalSize::new(req.rows, req.cols);

    match state.service.resize(session_id, size).await {
        Ok(_) => Ok(StatusCode::OK),
        Err(e) => {
            error!("Failed to resize session: {}", e);
            Err(ErrorResponse::from_terminal_error(e))
        }
    }
}

async fn close_session(
    State(state): State<AppState>,
    Path(session_id): Path<u32>,
) -> Result<StatusCode, ErrorResponse> {
    info!("Closing session {}", session_id);

    let session_id = SessionId::new(session_id);

    match state.service.close(session_id).await {
        Ok(_) => Ok(StatusCode::OK),
        Err(e) => {
            error!("Failed to close session: {}", e);
            Err(ErrorResponse::from_terminal_error(e))
        }
    }
}

async fn list_sessions(State(state): State<AppState>) -> Json<Vec<SessionInfo>> {
    let sessions = state.service.list();
    let infos: Vec<SessionInfo> = sessions
        .into_iter()
        .map(|s| SessionInfo {
            id: s.id.as_u32(),
            title: s.title,
            cwd: s.cwd,
            active: s.active,
        })
        .collect();
    Json(infos)
}

async fn get_session(
    State(state): State<AppState>,
    Path(session_id): Path<u32>,
) -> Result<Json<SessionInfo>, StatusCode> {
    let session_id = SessionId::new(session_id);

    match state.service.get(session_id) {
        Some(info) => Ok(Json(SessionInfo {
            id: info.id.as_u32(),
            title: info.title,
            cwd: info.cwd,
            active: info.active,
        })),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn session_events(
    State(state): State<AppState>,
    Path(session_id): Path<u32>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ErrorResponse> {
    info!("Subscribing to events for session {}", session_id);

    let session_id = SessionId::new(session_id);

    let stream = match state.service.event_stream(session_id) {
        Ok(s) => s,
        Err(e) => {
            error!("Failed to get event stream: {}", e);
            return Err(ErrorResponse::from_terminal_error(e));
        }
    };

    // Convert terminal events to SSE events
    let sse_stream = stream.map(|event| {
        let json = serde_json::to_string(&event).unwrap_or_else(|e| {
            format!("{{\"error\": \"Failed to serialize event: {}\"}}", e)
        });

        Ok(Event::default().data(json))
    });

    Ok(Sse::new(sse_stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(Duration::from_secs(1))
            .text("keep-alive"),
    ))
}

#[tokio::main]
async fn main() {
    // Initialize tracing (with optional tokio-console support)
    #[cfg(feature = "console")]
    {
        use tracing_subscriber::prelude::*;
        tracing_subscriber::registry()
            .with(console_subscriber::spawn())
            .with(tracing_subscriber::fmt::layer())
            .with(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| "info".into()),
            )
            .init();
        info!("tokio-console enabled - run 'tokio-console' to view blocked tasks");
    }

    #[cfg(not(feature = "console"))]
    {
        tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| "info".into()),
            )
            .init();
    }

    info!("Starting terminal test harness");

    // Create terminal service
    let service = Arc::new(create_service()) as Arc<dyn TerminalService>;

    let state = AppState { service };

    // Build router
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/sessions", post(create_session))
        .route("/sessions", get(list_sessions))
        .route("/sessions/:id", get(get_session))
        .route("/sessions/:id", delete(close_session))
        .route("/sessions/:id/write", post(write_to_session))
        .route("/sessions/:id/resize", put(resize_session))
        .route("/sessions/:id/events", get(session_events))
        .layer(CorsLayer::permissive())
        .with_state(state);

    // Start server
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
