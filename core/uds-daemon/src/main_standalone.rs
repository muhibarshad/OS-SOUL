//! UDS API Test Server - Simple Working Version

use axum::{
    extract::{Path, State, ws::{WebSocket, Message}},
    http::StatusCode,
    response::IntoResponse,
    Json,
    routing::{delete, get, post},
    Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::broadcast;
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::info;

/// API state
#[derive(Clone)]
pub struct ApiState {
    event_sender: broadcast::Sender<ApiEvent>,
}

/// API events
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ApiEvent {
    SyncStarted,
    SyncProgress { stage: String, percent: u8 },
    SyncCompleted { snapshot_id: String },
    SnapshotCreated { snapshot_id: String },
    SnapshotDeleted { snapshot_id: String },
    RestoreStarted { snapshot_id: String },
    FileChanged { path: String },
    Error { message: String },
}

/// Generic API response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
    pub timestamp: DateTime<Utc>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            timestamp: Utc::now(),
        }
    }

    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message),
            timestamp: Utc::now(),
        }
    }
}

/// Status response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusResponse {
    pub version: String,
    pub uptime_seconds: u64,
    pub sync_in_progress: bool,
    pub total_snapshots: u64,
    pub total_files: u64,
}

/// Snapshot model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub description: String,
    pub ubuntu_version: Option<String>,
    pub total_packages: Option<u64>,
    pub total_files: Option<u64>,
    pub size_bytes: Option<u64>,
    pub encrypted: bool,
    pub tags: Vec<String>,
}

/// Create snapshot request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSnapshotRequest {
    pub description: String,
    pub capture_packages: bool,
    pub capture_dotfiles: bool,
    pub capture_desktop: bool,
    pub capture_vault: bool,
    pub tags: Vec<String>,
    pub encrypt: bool,
}

/// Create API router
pub fn create_router() -> Router {
    let (event_sender, _) = broadcast::channel(1000);
    let state = ApiState { event_sender };

    Router::new()
        // API routes
        .route("/api/v1/status", get(get_status))
        .route("/api/v1/snapshots", get(list_snapshots).post(create_snapshot))
        .route("/api/v1/snapshots/:id", get(get_snapshot).delete(delete_snapshot))
        .route("/api/v1/sync/trigger", post(trigger_sync))
        .route("/api/v1/restore", post(trigger_restore))
        
        // WebSocket endpoint
        .route("/ws", get(websocket_handler))
        
        // Health check
        .route("/health", get(health_check))
        
        // Middleware
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::new()
                    .allow_origin(Any)
                    .allow_methods(Any)
                    .allow_headers(Any))
        )
        
        // State
        .with_state(state)
}

/// Health check
pub async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "timestamp": Utc::now(),
        "version": "0.1.0-test"
    }))
}

/// Get system status
pub async fn get_status(State(_state): State<ApiState>) -> impl IntoResponse {
    let status = StatusResponse {
        version: "0.1.0-test".to_string(),
        uptime_seconds: 3600,
        sync_in_progress: false,
        total_snapshots: 5,
        total_files: 1250,
    };
    (StatusCode::OK, Json(ApiResponse::success(status)))
}

/// List snapshots
pub async fn list_snapshots(State(_state): State<ApiState>) -> impl IntoResponse {
    let snapshots = vec![
        Snapshot {
            id: "snap-001".to_string(),
            created_at: Utc::now(),
            description: "Development environment snapshot".to_string(),
            ubuntu_version: Some("22.04".to_string()),
            total_packages: Some(1250),
            total_files: Some(5000),
            size_bytes: Some(1024 * 1024 * 250),
            encrypted: false,
            tags: vec!["development".to_string(), "backup".to_string()],
        },
        Snapshot {
            id: "snap-002".to_string(),
            created_at: Utc::now(),
            description: "Production configuration".to_string(),
            ubuntu_version: Some("22.04".to_string()),
            total_packages: Some(800),
            total_files: Some(3000),
            size_bytes: Some(1024 * 1024 * 150),
            encrypted: true,
            tags: vec!["production".to_string(), "encrypted".to_string()],
        },
    ];
    (StatusCode::OK, Json(ApiResponse::success(snapshots)))
}

/// Create snapshot
pub async fn create_snapshot(
    State(state): State<ApiState>,
    Json(request): Json<CreateSnapshotRequest>,
) -> impl IntoResponse {
    let snapshot = Snapshot {
        id: format!("snap-{:03}", rand::random::<u16>()),
        created_at: Utc::now(),
        description: request.description,
        ubuntu_version: Some("22.04".to_string()),
        total_packages: Some(1000),
        total_files: Some(4000),
        size_bytes: Some(1024 * 1024 * 200),
        encrypted: request.encrypt,
        tags: request.tags,
    };
    
    // Send event
    let _ = state.event_sender.send(ApiEvent::SnapshotCreated {
        snapshot_id: snapshot.id.clone(),
    });
    
    (StatusCode::CREATED, Json(ApiResponse::success(snapshot)))
}

/// Get snapshot details
pub async fn get_snapshot(
    State(_state): State<ApiState>,
    Path(snapshot_id): Path<String>,
) -> impl IntoResponse {
    if snapshot_id == "snap-001" {
        let snapshot = Snapshot {
            id: snapshot_id,
            created_at: Utc::now(),
            description: "Development environment snapshot".to_string(),
            ubuntu_version: Some("22.04".to_string()),
            total_packages: Some(1250),
            total_files: Some(5000),
            size_bytes: Some(1024 * 1024 * 250),
            encrypted: false,
            tags: vec!["development".to_string(), "backup".to_string()],
        };
        (StatusCode::OK, Json(ApiResponse::success(snapshot)))
    } else {
        (StatusCode::NOT_FOUND, Json(ApiResponse::error("Snapshot not found".to_string())))
    }
}

/// Delete snapshot
pub async fn delete_snapshot(
    State(state): State<ApiState>,
    Path(snapshot_id): Path<String>,
) -> impl IntoResponse {
    let _ = state.event_sender.send(ApiEvent::SnapshotDeleted {
        snapshot_id,
    });
    (StatusCode::OK, Json(ApiResponse::success("Snapshot deleted successfully".to_string())))
}

/// Trigger sync
pub async fn trigger_sync(
    State(state): State<ApiState>,
    Json(_request): Json<serde_json::Value>,
) -> impl IntoResponse {
    let _ = state.event_sender.send(ApiEvent::SyncStarted);
    (StatusCode::OK, Json(ApiResponse::success("Sync triggered successfully".to_string())))
}

/// Trigger restore
pub async fn trigger_restore(
    State(state): State<ApiState>,
    Json(request): Json<serde_json::Value>,
) -> impl IntoResponse {
    if let Some(snapshot_id) = request.get("snapshot_id").and_then(|v| v.as_str()) {
        let _ = state.event_sender.send(ApiEvent::RestoreStarted {
            snapshot_id: snapshot_id.to_string(),
        });
        (StatusCode::OK, Json(ApiResponse::success("Restore triggered successfully".to_string())))
    } else {
        (StatusCode::BAD_REQUEST, Json(ApiResponse::error("Missing snapshot_id in request".to_string())))
    }
}

/// WebSocket handler for real-time events
pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<ApiState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_websocket(socket, state))
}

async fn handle_websocket(socket: WebSocket, state: ApiState) {
    let (mut sender, mut receiver) = socket.split();
    let mut event_rx = state.event_sender.subscribe();

    // Send events to WebSocket client
    let send_task = tokio::spawn(async move {
        while let Ok(event) = event_rx.recv().await {
            if let Ok(msg) = serde_json::to_string(&event) {
                if sender.send(Message::Text(msg)).await.is_err() {
                    break;
                }
            }
        }
    });

    // Handle incoming messages (if needed)
    let recv_task = tokio::spawn(async move {
        while let Some(msg) = receiver.next().await {
            if let Ok(Message::Text(_)) = msg {
                // Handle incoming WebSocket messages if needed
            }
        }
    });

    // Wait for either task to complete
    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter("uds_api_test=debug,tower_http=debug,axum=debug")
        .init();
    
    // Create the application
    let app = create_router();
    
    // Bind to port 8888 (matching frontend expectation)
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], 8888));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("🚀 UDS API Server listening on {}", addr);
    info!("🔗 Health check: http://localhost:8888/health");
    info!("📊 Status endpoint: http://localhost:8888/api/v1/status");
    info!("📸 Snapshots: http://localhost:8888/api/v1/snapshots");
    
    // Start the server
    axum::serve(listener, app).await?;
    
    Ok(())
}
