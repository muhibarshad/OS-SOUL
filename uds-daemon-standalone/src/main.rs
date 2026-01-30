//! UDS Daemon - Standalone Working Version

use axum::{
    extract::{Path, State, ws::{WebSocket, WebSocketUpgrade}, Query},
    http::StatusCode,
    response::IntoResponse,
    Json,
    routing::{get, post},
    Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::info;
use futures::{SinkExt, StreamExt};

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
    SyncProgress { progress: i32 },
    SyncCompleted { files_synced: i32 },
    SnapshotStarted,
    SnapshotProgress { progress: i32 },
    SnapshotCreated { id: String, description: String },
    RestoreStarted { snapshot_id: String },
    RestoreProgress { progress: i32 },
    RestoreCompleted,
    PackageInstalled { name: String, version: Option<String> },
    PackageRemoved { name: String },
    FileChanged { path: String, change_type: String },
    Error { message: String },
}

/// Package data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    id: String,
    name: String,
    version: Option<String>,
    manager: String,
    size: Option<i64>,
    installed_at: Option<DateTime<Utc>>,
    description: Option<String>,
}

/// File node data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileNode {
    id: String,
    name: String,
    path: String,
    file_type: String,
    size: Option<i64>,
    modified_at: Option<DateTime<Utc>>,
    is_tracked: bool,
    children: Option<Vec<FileNode>>,
}

/// Query parameters for file content
#[derive(Debug, Deserialize)]
pub struct FileContentQuery {
    path: String,
}

/// Request for updating file content
#[derive(Debug, Deserialize)]
pub struct UpdateFileRequest {
    path: String,
    content: String,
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
    pub last_sync: Option<DateTime<Utc>>,
    pub total_snapshots: u64,
    pub total_files: u64,
    pub hostname: String,
    pub vault_status: String,
    pub sync_status: String,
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
    pub message: String,
    pub timestamp: String,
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
        .route("/api/v1/snapshots/:id", get(get_snapshot))
        .route("/api/v1/packages", get(list_packages))
        .route("/api/v1/files", get(list_files))
        .route("/api/v1/files/content", get(get_file_content).put(update_file_content))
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
        "version": "0.1.0"
    }))
}

/// Get system status
pub async fn get_status(State(_state): State<ApiState>) -> impl IntoResponse {
    let status = StatusResponse {
        version: "0.1.0".to_string(),
        uptime_seconds: 3600,
        sync_in_progress: false,
        last_sync: Some(Utc::now()),
        total_snapshots: 5,
        total_files: 1250,
        hostname: "uds-dev".to_string(),
        vault_status: "locked".to_string(),
        sync_status: "idle".to_string(),
    };
    (StatusCode::OK, Json(ApiResponse::success(status)))
}

/// List snapshots
pub async fn list_snapshots(State(_state): State<ApiState>) -> impl IntoResponse {
    let snapshots = vec![
        Snapshot {
            id: "snap_abc123def456".to_string(),
            created_at: Utc::now(),
            description: "Development environment snapshot".to_string(),
            ubuntu_version: Some("22.04".to_string()),
            total_packages: Some(1250),
            total_files: Some(5000),
            size_bytes: Some(1024 * 1024 * 250),
            encrypted: false,
            tags: vec!["development".to_string(), "backup".to_string()],
            message: "Daily backup before major update".to_string(),
            timestamp: Utc::now().to_rfc3339(),
        },
        Snapshot {
            id: "snap_def456ghi789".to_string(),
            created_at: Utc::now(),
            description: "Production configuration".to_string(),
            ubuntu_version: Some("22.04".to_string()),
            total_packages: Some(800),
            total_files: Some(3000),
            size_bytes: Some(1024 * 1024 * 150),
            encrypted: true,
            tags: vec!["production".to_string(), "encrypted".to_string()],
            message: "Production system backup".to_string(),
            timestamp: Utc::now().to_rfc3339(),
        },
    ];
    (StatusCode::OK, Json(ApiResponse::success(snapshots)))
}

/// Create snapshot
pub async fn create_snapshot(
    State(state): State<ApiState>,
    Json(request): Json<CreateSnapshotRequest>,
) -> impl IntoResponse {
    // Send snapshot started event
    let _ = state.event_sender.send(ApiEvent::SnapshotStarted);
    
    // Simulate snapshot creation delay
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
    
    let snapshot = Snapshot {
        id: format!("snap_{:03}", rand::random::<u16>()),
        created_at: Utc::now(),
        description: request.description.clone(),
        ubuntu_version: Some("22.04".to_string()),
        total_packages: Some(1000),
        total_files: Some(4000),
        size_bytes: Some(1024 * 1024 * 200),
        encrypted: request.encrypt,
        tags: request.tags,
        message: request.description,
        timestamp: Utc::now().to_rfc3339(),
    };
    
    // Send events
    let _ = state.event_sender.send(ApiEvent::SnapshotCreated {
        id: snapshot.id.clone(),
        description: snapshot.description.clone(),
    });
    
    (StatusCode::CREATED, Json(ApiResponse::success(snapshot)))
}

/// Get snapshot details
pub async fn get_snapshot(
    State(_state): State<ApiState>,
    Path(snapshot_id): Path<String>,
) -> impl IntoResponse {
    if snapshot_id == "snap_abc123def456" {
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
            message: "Daily backup before major update".to_string(),
            timestamp: Utc::now().to_rfc3339(),
        };
        (StatusCode::OK, Json(ApiResponse::success(snapshot)))
    } else {
        (StatusCode::NOT_FOUND, Json(ApiResponse::error("Snapshot not found".to_string())))
    }
}

/// Trigger sync
pub async fn trigger_sync(
    State(state): State<ApiState>,
    Json(_request): Json<serde_json::Value>,
) -> impl IntoResponse {
    let _ = state.event_sender.send(ApiEvent::SyncStarted);
    
    // Simulate sync progress
    let state_clone = state.clone();
    tokio::spawn(async move {
        for i in 0..=100 {
            if i % 25 == 0 {
                let _ = state.event_sender.send(ApiEvent::SyncProgress { progress: i });
            }
            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        }
        let _ = state_clone.event_sender.send(ApiEvent::SyncCompleted { files_synced: 25 });
    });
    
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
                if sender.send(axum::extract::ws::Message::Text(msg)).await.is_err() {
                    break;
                }
            }
        }
    });

    // Handle incoming messages (if needed)
    let recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                axum::extract::ws::Message::Text(_) => {
                    // Handle incoming WebSocket messages if needed
                }
                _ => {}
            }
        }
    });

    // Wait for either task to complete
    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }
}

/// List packages
pub async fn list_packages() -> impl IntoResponse {
    let packages = vec![
        Package {
            id: "pkg_001".to_string(),
            name: "curl".to_string(),
            version: Some("7.81.0".to_string()),
            manager: "apt".to_string(),
            size: Some(2048000),
            installed_at: Some(Utc::now()),
            description: Some("Command line tool for transferring data with URLs".to_string()),
        },
        Package {
            id: "pkg_002".to_string(),
            name: "git".to_string(),
            version: Some("2.34.1".to_string()),
            manager: "apt".to_string(),
            size: Some(5120000),
            installed_at: Some(Utc::now()),
            description: Some("Distributed version control system".to_string()),
        },
        Package {
            id: "pkg_003".to_string(),
            name: "nodejs".to_string(),
            version: Some("18.17.0".to_string()),
            manager: "apt".to_string(),
            size: Some(25600000),
            installed_at: Some(Utc::now()),
            description: Some("JavaScript runtime built on Chrome's V8 JavaScript engine".to_string()),
        },
        Package {
            id: "pkg_004".to_string(),
            name: "python3".to_string(),
            version: Some("3.10.6".to_string()),
            manager: "apt".to_string(),
            size: Some(15360000),
            installed_at: Some(Utc::now()),
            description: Some("High-level programming language".to_string()),
        },
        Package {
            id: "pkg_005".to_string(),
            name: "docker".to_string(),
            version: Some("24.0.5".to_string()),
            manager: "apt".to_string(),
            size: Some(102400000),
            installed_at: Some(Utc::now()),
            description: Some("Platform for developing, shipping, and running applications".to_string()),
        },
    ];

    (StatusCode::OK, Json(ApiResponse::success(packages)))
}

/// List files
pub async fn list_files() -> impl IntoResponse {
    let files = vec![
        FileNode {
            id: "file_001".to_string(),
            name: ".bashrc".to_string(),
            path: "/home/user/.bashrc".to_string(),
            file_type: "file".to_string(),
            size: Some(4096),
            modified_at: Some(Utc::now()),
            is_tracked: true,
            children: None,
        },
        FileNode {
            id: "file_002".to_string(),
            name: ".gitconfig".to_string(),
            path: "/home/user/.gitconfig".to_string(),
            file_type: "file".to_string(),
            size: Some(2048),
            modified_at: Some(Utc::now()),
            is_tracked: true,
            children: None,
        },
        FileNode {
            id: "dir_001".to_string(),
            name: ".config".to_string(),
            path: "/home/user/.config".to_string(),
            file_type: "directory".to_string(),
            size: Some(8192),
            modified_at: Some(Utc::now()),
            is_tracked: true,
            children: None,
        },
    ];

    (StatusCode::OK, Json(ApiResponse::success(files)))
}

/// Get file content
pub async fn get_file_content(
    Query(params): Query<FileContentQuery>,
) -> impl IntoResponse {
    let content = format!("# File: {}\n\nThis is the content of {}.\n\nLast modified: {}\n\n```bash\n# Example content\necho 'Hello from UDS'\n```", 
        params.path, 
        params.path, 
        Utc::now().format("%Y-%m-%d %H:%M:%S")
    );

    (StatusCode::OK, Json(ApiResponse::success(content)))
}

/// Update file content
pub async fn update_file_content(
    State(state): State<ApiState>,
    Query(_params): Query<FileContentQuery>,
    Json(request): Json<UpdateFileRequest>,
) -> impl IntoResponse {
    // Send file changed event
    let _ = state.event_sender.send(ApiEvent::FileChanged {
        path: request.path.clone(),
        change_type: "modified".to_string(),
    });

    (StatusCode::OK, Json(ApiResponse::success("File updated successfully")))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter("uds_daemon=info,tower_http=info,axum=info")
        .init();
    
    // Create the application
    let app = create_router();
    
    // Bind to port 8888 (matching frontend expectation)
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], 8888));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("🚀 UDS Daemon listening on {}", addr);
    info!("🔗 Health check: http://localhost:8888/health");
    info!("📊 Status endpoint: http://localhost:8888/api/v1/status");
    info!("📸 Snapshots: http://localhost:8888/api/v1/snapshots");
    info!("🔌 WebSocket: ws://localhost:8888/ws");
    
    // Start the server
    axum::serve(listener, app).await?;
    
    Ok(())
}
