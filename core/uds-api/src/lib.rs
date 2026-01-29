//! UDS API Library
//! 
//! This library provides HTTP API functionality for the UDS project.

use axum::{Router, routing::get, Json};
use uds_core::UdsResult;

pub fn create_router() -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/api/v1/status", get(get_status))
}

async fn health_check() -> &'static str {
    "OK"
}

async fn get_status() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "running",
        "version": "0.1.0"
    }))
}

pub async fn start_api_server(port: u16) -> UdsResult<()> {
    let app = create_router();
    
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    tracing::info!("API server listening on port {}", port);
    
    axum::serve(listener, app).await?;
    
    Ok(())
}
