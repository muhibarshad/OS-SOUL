//! UDS API Library
//! 
//! This library provides a comprehensive HTTP API for the UDS project,
//! including REST endpoints, WebSocket support, and OpenAPI documentation.

use axum::{
    extract::{Path, Query, State, WebSocketUpgrade},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Json, Response},
    routing::{delete, get, post, put},
    Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::Arc,
    time::Duration,
};
use tokio::sync::{broadcast, RwLock};
use tower::ServiceBuilder;
use tower_governor::{
    governor::GovernorConfigBuilder,
    key_extractor::SmartIpKeyExtractor,
    GovernorLayer,
};
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::{error, info, warn};
use utoipa::{
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    Modify, OpenApi,
};
use utoipa_swagger_ui::SwaggerUi;
use validator::Validate;

use uds_core::{
    config::UdsConfig,
    storage::Database,
    sync::{SyncManager, SyncOptions},
    capture::{PackageCapture, DotfileCapture, DesktopCapture, VaultCapture},
    restore::{RestoreManager, RestoreOptions},
};

mod handlers;
mod middleware;
mod models;
mod websocket;

pub use handlers::*;
pub use middleware::*;
pub use models::*;
pub use websocket::*;

/// API state shared across handlers
#[derive(Clone)]
pub struct ApiState {
    pub config: Arc<RwLock<UdsConfig>>,
    pub database: Arc<Database>,
    pub sync_manager: Arc<SyncManager>,
    pub restore_manager: Arc<RestoreManager>,
    pub event_sender: broadcast::Sender<ApiEvent>,
}

/// API events for WebSocket broadcasting
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ApiEvent {
    SyncStarted,
    SyncProgress { stage: String, percent: u8 },
    SyncCompleted { snapshot_id: String },
    SyncFailed { error: String },
    SnapshotCreated { snapshot_id: String },
    SnapshotDeleted { snapshot_id: String },
    RestoreStarted { snapshot_id: String },
    RestoreCompleted { snapshot_id: String },
    FileChanged { path: String },
    Error { message: String },
}

/// Create the main API router with all routes and middleware
pub fn create_router(state: ApiState) -> Router {
    // Rate limiting configuration
    let governor_conf = GovernorConfigBuilder::default()
        .per_second(10)
        .burst_size(30)
        .finish()
        .unwrap();

    let governor_limiter = governor_conf.limiter().clone();
    let governor_interval = governor_conf.interval().clone();

    // Create OpenAPI documentation
    #[derive(OpenApi)]
    #[openapi(
        paths(
            get_status,
            list_snapshots,
            get_snapshot,
            create_snapshot,
            delete_snapshot,
            compare_snapshots,
            list_packages,
            get_package_stats,
            list_files,
            get_file_content,
            update_file_content,
            list_machines,
            get_sync_history,
            trigger_sync,
            trigger_restore,
            get_config,
            update_config,
            list_vault_items,
            unlock_vault,
        ),
        components(
            schemas(
                ApiResponse<String>,
                StatusResponse,
                Snapshot,
                CreateSnapshotRequest,
                Package,
                PackageStats,
                TrackedFile,
                FileContentRequest,
                FileContentResponse,
                Machine,
                SyncHistoryItem,
                SyncRequest,
                RestoreRequest,
                ConfigResponse,
                UpdateConfigRequest,
                VaultItem,
                UnlockVaultRequest,
            )
        ),
        security(
            ("bearer_auth" = [])
        ),
        tags(
            (name = "uds", description = "UDS API v1")
        )
    )]
    struct ApiDoc;

    let openapi = ApiDoc::openapi();

    // Security scheme for API documentation
    let security_scheme = HttpBuilder::new()
        .scheme(HttpAuthScheme::Bearer)
        .bearer_format("JWT")
        .name("Authorization")
        .description("Bearer token for authentication")
        .build();

    let openapi = openapi.with_security(security_scheme);

    Router::new()
        // API routes
        .route("/api/v1/status", get(get_status))
        .route("/api/v1/snapshots", get(list_snapshots).post(create_snapshot))
        .route("/api/v1/snapshots/:id", get(get_snapshot).delete(delete_snapshot))
        .route("/api/v1/snapshots/:id/diff/:other_id", get(compare_snapshots))
        .route("/api/v1/packages", get(list_packages))
        .route("/api/v1/packages/stats", get(get_package_stats))
        .route("/api/v1/files", get(list_files))
        .route("/api/v1/files/content", get(get_file_content).put(update_file_content))
        .route("/api/v1/machines", get(list_machines))
        .route("/api/v1/sync/history", get(get_sync_history))
        .route("/api/v1/sync/trigger", post(trigger_sync))
        .route("/api/v1/restore", post(trigger_restore))
        .route("/api/v1/config", get(get_config).put(update_config))
        .route("/api/v1/vault/list", get(list_vault_items))
        .route("/api/v1/vault/unlock", post(unlock_vault))
        
        // WebSocket endpoint
        .route("/ws", get(websocket_handler))
        
        // Health check
        .route("/health", get(health_check))
        
        // Swagger UI
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", openapi))
        
        // Middleware
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::new()
                    .allow_origin(Any)
                    .allow_methods(Any)
                    .allow_headers(Any))
                .layer(GovernorLayer {
                    config: Box::new(governor_conf),
                })
                .layer(middleware::from_fn(request_logging_middleware))
                .layer(middleware::from_fn(error_handling_middleware))
        )
        
        // State
        .with_state(state)
}

/// Start the API server
pub async fn start_api_server(
    state: ApiState,
    port: u16,
) -> anyhow::Result<()> {
    let app = create_router(state);
    
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("🚀 UDS API server listening on {}", addr);
    info!("📚 Swagger UI available at http://{}:{}/swagger-ui/", addr.ip(), port);
    
    axum::serve(listener, app).await?;
    
    Ok(())
}

/// Health check endpoint
#[utoipa::path(
    get,
    path = "/health",
    tag = "uds",
    summary = "Health check",
    responses(
        (status = 200, description = "Service is healthy")
    )
)]
pub async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "timestamp": Utc::now(),
        "version": env!("CARGO_PKG_VERSION")
    }))
}

/// Request logging middleware
async fn request_logging_middleware(
    req: axum::extract::Request,
    next: Next,
) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let start = std::time::Instant::now();
    
    let response = next.run(req).await;
    
    let duration = start.elapsed();
    let status = response.status();
    
    info!(
        method = %method,
        uri = %uri,
        status = %status,
        duration_ms = duration.as_millis(),
        "HTTP request completed"
    );
    
    response
}

/// Error handling middleware
async fn error_handling_middleware(
    req: axum::extract::Request,
    next: Next,
) -> Response {
    let uri = req.uri().clone();
    
    let response = next.run(req).await;
    
    if response.status().is_server_error() {
        error!(
            uri = %uri,
            status = %response.status(),
            "Server error occurred"
        );
    } else if response.status().is_client_error() {
        warn!(
            uri = %uri,
            status = %response.status(),
            "Client error occurred"
        );
    }
    
    response
}

/// Create API state
pub async fn create_api_state(
    config: UdsConfig,
    database: Database,
) -> anyhow::Result<ApiState> {
    let sync_manager = Arc::new(SyncManager::new(config.clone(), database.clone())?);
    let restore_manager = Arc::new(RestoreManager::new(config.clone(), database.clone())?);
    let (event_sender, _) = broadcast::channel(1000);
    
    Ok(ApiState {
        config: Arc::new(RwLock::new(config)),
        database: Arc::new(database),
        sync_manager,
        restore_manager,
        event_sender,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_health_check() {
        let response = health_check().await;
        let (status, _) = response.into_response();
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_api_state_creation() {
        let config = UdsConfig::default();
        let database = Database::new_in_memory().await.unwrap();
        
        let state = create_api_state(config, database).await.unwrap();
        
        // Test that state is properly created
        let config_read = state.config.read().await;
        assert_eq!(config_read.data_directory, std::path::PathBuf::from("./uds_data"));
    }

    #[tokio::test]
    async fn test_cors_middleware() {
        let config = UdsConfig::default();
        let database = Database::new_in_memory().await.unwrap();
        let state = create_api_state(config, database).await.unwrap();
        
        let app = create_router(state);
        
        // Test CORS preflight request
        let request = axum::http::Request::builder()
            .method(axum::http::Method::OPTIONS)
            .uri("/api/v1/status")
            .header("Origin", "http://localhost:3000")
            .header("Access-Control-Request-Method", "GET")
            .body(axum::body::Empty::new())
            .unwrap();
        
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        
        // Check CORS headers
        let headers = response.headers();
        assert!(headers.contains_key("access-control-allow-origin"));
        assert!(headers.contains_key("access-control-allow-methods"));
    }
}
