//! REST API handlers

use crate::api::{ApiResponse, ProcessingResult, ProcessorInfo};
use crate::core::AppState;
use crate::spi::{CsvProcessor, FileProcessor, JsonProcessor, MarkdownProcessor, YamlProcessor};
use axum::{
    extract::{Multipart, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Json},
};

/// Get list of all registered processors
pub async fn get_processors(State(state): State<AppState>) -> impl IntoResponse {
    let registry = state.read_registry();
    let processors: Vec<ProcessorInfo> = registry
        .names()
        .iter()
        .filter_map(|name| {
            registry.get(name).map(|p| ProcessorInfo {
                name: name.to_string(),
                extensions: p.extensions().iter().map(|s| s.to_string()).collect(),
            })
        })
        .collect();

    Json(ApiResponse::success(processors))
}

/// Process uploaded file
pub async fn process_file(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    while let Some(field) = multipart.next_field().await.unwrap() {
        let file_name = field.file_name().unwrap_or("unknown").to_string();
        let data = field.bytes().await.unwrap();
        let content = String::from_utf8_lossy(&data).to_string();

        // Find appropriate processor
        let registry = state.read_registry();
        if let Some(provider) = registry.find(&file_name) {
            // Downcast to specific processor type and process
            let result = if let Some(json_proc) = provider.as_any().downcast_ref::<JsonProcessor>()
            {
                json_proc.process(&content)
            } else if let Some(yaml_proc) = provider.as_any().downcast_ref::<YamlProcessor>() {
                yaml_proc.process(&content)
            } else if let Some(csv_proc) = provider.as_any().downcast_ref::<CsvProcessor>() {
                csv_proc.process(&content)
            } else if let Some(md_proc) = provider.as_any().downcast_ref::<MarkdownProcessor>() {
                md_proc.process(&content)
            } else {
                Err("Unknown processor type".to_string())
            };

            return match result {
                Ok(processing_result) => {
                    (StatusCode::OK, Json(ApiResponse::success(processing_result))).into_response()
                }
                Err(e) => (
                    StatusCode::BAD_REQUEST,
                    Json(ApiResponse::<ProcessingResult>::error(e)),
                )
                    .into_response(),
            };
        } else {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse::<ProcessingResult>::error(format!(
                    "No processor found for file: {}",
                    file_name
                ))),
            )
                .into_response();
        }
    }

    (
        StatusCode::BAD_REQUEST,
        Json(ApiResponse::<ProcessingResult>::error(
            "No file uploaded",
        )),
    )
        .into_response()
}

/// Serve the main HTML page
pub async fn serve_index() -> impl IntoResponse {
    let html = include_str!("../../fullstack_web/index.html");
    Html(html)
}

/// Serve CSS
pub async fn serve_css() -> impl IntoResponse {
    let css = include_str!("../../fullstack_web/style.css");
    (StatusCode::OK, [(header::CONTENT_TYPE, "text/css")], css)
}

/// Serve JavaScript
pub async fn serve_js() -> impl IntoResponse {
    let js = include_str!("../../fullstack_web/app.js");
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/javascript")],
        js,
    )
}
