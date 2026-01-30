//! Minimal UDS API Library - Standalone version for testing

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
    routing::{delete, get, post, put},
    Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::{broadcast, RwLock};
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::{error, info, warn};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use validator::Validate;

/// API state
#[derive(Clone)]
pub struct MinimalApiState {
    event_sender: broadcast::Sender<ApiEvent>,
}

/// API events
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

/// Generic API response
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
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
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct StatusResponse {
    pub version: String,
    pub uptime_seconds: u64,
    pub sync_in_progress: bool,
    pub last_sync: Option<DateTime<Utc>>,
    pub total_snapshots: u64,
    pub total_files: u64,
    pub disk_usage_bytes: u64,
    pub memory_usage_bytes: u64,
}

/// Snapshot model
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Snapshot {
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub description: String,
    pub ubuntu_version: Option<String>,
    pub architecture: Option<String>,
    pub total_packages: Option<u64>,
    pub total_files: Option<u64>,
    pub size_bytes: Option<u64>,
    pub encrypted: bool,
    pub tags: Vec<String>,
}

/// Create snapshot request
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, Validate)]
pub struct CreateSnapshotRequest {
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_true")]
    pub capture_packages: bool,
    #[serde(default = "default_true")]
    pub capture_dotfiles: bool,
    #[serde(default = "default_true")]
    pub capture_desktop: bool,
    #[serde(default = "default_true")]
    pub capture_vault: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub encrypt: bool,
}

fn default_true() -> bool {
    true
}

/// Package model
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Package {
    pub name: String,
    pub version: Option<String>,
    pub manager: String,
    pub description: Option<String>,
    pub size_bytes: Option<u64>,
    pub source: Option<String>,
    pub required: bool,
    pub installed_at: Option<DateTime<Utc>>,
}

/// Package stats
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PackageStats {
    pub total_packages: u64,
    pub by_manager: HashMap<String, u64>,
    pub total_size_bytes: u64,
    pub recently_installed: Vec<Package>,
    pub outdated: Vec<Package>,
    pub orphaned: Vec<Package>,
}

/// Tracked file model
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct TrackedFile {
    pub id: String,
    pub relative_path: String,
    pub absolute_path: String,
    pub file_size: u64,
    pub file_hash: Option<String>,
    pub mime_type: Option<String>,
    pub is_symlink: bool,
    pub permissions: String,
    pub modified_time: DateTime<Utc>,
    pub captured_at: DateTime<Utc>,
    pub tags: Vec<String>,
}

/// File content request
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, Validate)]
pub struct FileContentRequest {
    #[validate(regex(path = "^[a-zA-Z0-9/_.-]+$"))]
    pub path: String,
    #[serde(default)]
    pub include_metadata: bool,
}

/// File content response
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct FileContentResponse {
    pub path: String,
    pub content: String,
    pub encoding: String,
    pub metadata: Option<FileMetadata>,
}

/// File metadata
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct FileMetadata {
    pub size: u64,
    pub mime_type: Option<String>,
    pub modified_time: DateTime<Utc>,
    pub permissions: String,
    pub executable: bool,
    pub readable: bool,
    pub writable: bool,
}

/// Machine model
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Machine {
    pub id: String,
    pub name: String,
    pub os: String,
    pub os_version: String,
    pub architecture: String,
    pub hostname: String,
    pub ip_addresses: Vec<String>,
    pub last_seen: DateTime<Utc>,
    pub online: bool,
    pub tags: Vec<String>,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Sync history item
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct SyncHistoryItem {
    pub id: String,
    pub sync_type: String,
    pub status: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration_seconds: Option<u64>,
    pub files_synced: u64,
    pub bytes_transferred: u64,
    pub source_machine: Option<String>,
    pub target_machine: Option<String>,
    pub error_message: Option<String>,
    pub details: HashMap<String, serde_json::Value>,
}

/// Sync request
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, Validate)]
pub struct SyncRequest {
    #[serde(default = "default_sync_type")]
    pub sync_type: String,
    pub target_machine: Option<String>,
    pub source_machine: Option<String>,
    #[serde(default)]
    pub force: bool,
    #[serde(default)]
    pub components: Vec<String>,
    #[serde(default)]
    pub skip_packages: bool,
    #[serde(default)]
    pub dry_run: bool,
}

fn default_sync_type() -> String {
    "bidirectional".to_string()
}

/// Restore request
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, Validate)]
pub struct RestoreRequest {
    #[validate(length(min = 1))]
    pub snapshot_id: String,
    #[serde(default = "default_true")]
    pub restore_packages: bool,
    #[serde(default = "default_true")]
    pub restore_dotfiles: bool,
    #[serde(default = "default_true")]
    pub restore_desktop: bool,
    #[serde(default = "default_true")]
    pub restore_vault: bool,
    #[serde(default)]
    pub overwrite: bool,
    #[serde(default = "default_true")]
    pub create_backups: bool,
    #[serde(default)]
    pub selective_items: Vec<String>,
    #[serde(default = "default_true")]
    pub require_confirmation: bool,
}

/// Config response
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ConfigResponse {
    pub data_directory: std::path::PathBuf,
    pub backup_directory: std::path::PathBuf,
    pub sync: SyncConfig,
    pub restore: RestoreConfig,
    pub api: ApiConfig,
    pub logging: LoggingConfig,
}

/// Sync config
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct SyncConfig {
    pub auto_sync_interval_minutes: u64,
    pub auto_pull: bool,
    pub auto_push: bool,
    pub force_sync: bool,
    pub remote_url: Option<String>,
    pub exclusions: Vec<String>,
}

/// Restore config
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct RestoreConfig {
    pub create_backups: bool,
    pub overwrite: bool,
    pub require_confirmation: bool,
    pub backup_retention_days: u64,
}

/// API config
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ApiConfig {
    pub bind_address: String,
    pub port: u16,
    pub enable_cors: bool,
    pub cors_origins: Vec<String>,
    pub rate_limit_rps: u64,
    pub rate_limit_burst: u64,
}

/// Logging config
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct LoggingConfig {
    pub level: String,
    pub log_to_file: bool,
    pub log_file_path: Option<std::path::PathBuf>,
    pub max_log_size_mb: u64,
    pub log_files_to_keep: u64,
    pub log_to_journald: bool,
}

/// Update config request
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, Validate)]
pub struct UpdateConfigRequest {
    #[serde(default)]
    pub sync: Option<SyncConfig>,
    #[serde(default)]
    pub restore: Option<RestoreConfig>,
    #[serde(default)]
    pub api: Option<ApiConfig>,
    #[serde(default)]
    pub logging: Option<LoggingConfig>,
}

/// Vault item
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct VaultItem {
    pub name: String,
    pub item_type: String,
    pub created_at: DateTime<Utc>,
    pub last_accessed: Option<DateTime<Utc>>,
    pub tags: Vec<String>,
    pub encrypted: bool,
}

/// Unlock vault request
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, Validate)]
pub struct UnlockVaultRequest {
    #[validate(length(min = 8))]
    pub passphrase: String,
    #[serde(default)]
    pub keep_unlocked: bool,
    #[serde(default = "default_unlock_duration")]
    pub unlock_duration_minutes: u64,
}

fn default_unlock_duration() -> u64 {
    30
}

/// Error response
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ErrorResponse {
    pub code: String,
    pub message: String,
    pub details: Option<HashMap<String, serde_json::Value>>,
    pub timestamp: DateTime<Utc>,
}

impl ErrorResponse {
    pub fn new(code: String, message: String) -> Self {
        Self {
            code,
            message,
            details: None,
            timestamp: Utc::now(),
        }
    }
}

/// Error codes
pub mod error_codes {
    pub const VALIDATION_ERROR: &str = "VALIDATION_ERROR";
    pub const NOT_FOUND: &str = "NOT_FOUND";
    pub const UNAUTHORIZED: &str = "UNAUTHORIZED";
    pub const FORBIDDEN: &str = "FORBIDDEN";
    pub const CONFLICT: &str = "CONFLICT";
    pub const INTERNAL_ERROR: &str = "INTERNAL_ERROR";
    pub const SERVICE_UNAVAILABLE: &str = "SERVICE_UNAVAILABLE";
    pub const RATE_LIMITED: &str = "RATE_LIMITED";
    pub const VAULT_LOCKED: &str = "VAULT_LOCKED";
    pub const SYNC_IN_PROGRESS: &str = "SYNC_IN_PROGRESS";
    pub const SNAPSHOT_NOT_FOUND: &str = "SNAPSHOT_NOT_FOUND";
    pub const FILE_NOT_FOUND: &str = "FILE_NOT_FOUND";
    pub const MACHINE_NOT_FOUND: &str = "MACHINE_NOT_FOUND";
    pub const CONFIG_VALIDATION_ERROR: &str = "CONFIG_VALIDATION_ERROR";
}

/// Create minimal API router
pub fn create_minimal_router() -> Router {
    let (event_sender, _) = broadcast::channel(1000);
    let state = MinimalApiState { event_sender };

    // Create OpenAPI documentation
    #[derive(OpenApi)]
    #[openapi(
        paths(
            get_status,
            list_snapshots,
            create_snapshot,
            get_snapshot,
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
                ErrorResponse,
            )
        ),
        tags(
            (name = "uds", description = "UDS API v1")
        )
    )]
    struct ApiDoc;

    let openapi = ApiDoc::openapi();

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
        )
        
        // State
        .with_state(state)
}

/// Health check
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

// API Handlers (minimal implementations for testing)

#[utoipa::path(
    get,
    path = "/api/v1/status",
    tag = "uds",
    summary = "Get system status",
    responses(
        (status = 200, description = "Status retrieved successfully", body = ApiResponse<StatusResponse>)
    )
)]
pub async fn get_status(State(_state): State<MinimalApiState>) -> impl IntoResponse {
    let status = StatusResponse {
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: 0,
        sync_in_progress: false,
        last_sync: None,
        total_snapshots: 0,
        total_files: 0,
        disk_usage_bytes: 0,
        memory_usage_bytes: 0,
    };
    (StatusCode::OK, Json(ApiResponse::success(status)))
}

#[utoipa::path(
    get,
    path = "/api/v1/snapshots",
    tag = "uds",
    summary = "List snapshots",
    responses(
        (status = 200, description = "Snapshots listed successfully", body = ApiResponse<Vec<Snapshot>>)
    )
)]
pub async fn list_snapshots(State(_state): State<MinimalApiState>) -> impl IntoResponse {
    let snapshots: Vec<Snapshot> = vec![];
    (StatusCode::OK, Json(ApiResponse::success(snapshots)))
}

#[utoipa::path(
    post,
    path = "/api/v1/snapshots",
    tag = "uds",
    summary = "Create snapshot",
    request_body = CreateSnapshotRequest,
    responses(
        (status = 201, description = "Snapshot created successfully", body = ApiResponse<Snapshot>)
    )
)]
pub async fn create_snapshot(
    State(state): State<MinimalApiState>,
    Json(request): Json<CreateSnapshotRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::VALIDATION_ERROR.to_string(),
            format!("Validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    
    let snapshot = Snapshot {
        id: uuid::Uuid::new_v4().to_string(),
        created_at: Utc::now(),
        description: request.description,
        ubuntu_version: Some("22.04".to_string()),
        architecture: Some(std::env::consts::ARCH.to_string()),
        total_packages: Some(0),
        total_files: Some(0),
        size_bytes: Some(0),
        encrypted: request.encrypt,
        tags: request.tags,
    };
    
    let _ = state.event_sender.send(ApiEvent::SnapshotCreated {
        snapshot_id: snapshot.id.clone(),
    });
    
    (StatusCode::CREATED, Json(ApiResponse::success(snapshot)))
}

#[utoipa::path(
    get,
    path = "/api/v1/snapshots/{id}",
    tag = "uds",
    summary = "Get snapshot details",
    params(
        ("id" = String, Path, description = "Snapshot ID")
    ),
    responses(
        (status = 200, description = "Snapshot details retrieved successfully", body = ApiResponse<Snapshot>),
        (status = 404, description = "Snapshot not found", body = ErrorResponse)
    )
)]
pub async fn get_snapshot(
    State(_state): State<MinimalApiState>,
    Path(_snapshot_id): Path<String>,
) -> impl IntoResponse {
    let error_response = ErrorResponse::new(
        error_codes::SNAPSHOT_NOT_FOUND.to_string(),
        "Snapshot not found".to_string(),
    );
    (StatusCode::NOT_FOUND, Json(error_response))
}

#[utoipa::path(
    delete,
    path = "/api/v1/snapshots/{id}",
    tag = "uds",
    summary = "Delete snapshot",
    params(
        ("id" = String, Path, description = "Snapshot ID")
    ),
    responses(
        (status = 200, description = "Snapshot deleted successfully", body = ApiResponse<String>),
        (status = 404, description = "Snapshot not found", body = ErrorResponse)
    )
)]
pub async fn delete_snapshot(
    State(state): State<MinimalApiState>,
    Path(snapshot_id): Path<String>,
) -> impl IntoResponse {
    let _ = state.event_sender.send(ApiEvent::SnapshotDeleted {
        snapshot_id,
    });
    (StatusCode::OK, Json(ApiResponse::success("Snapshot deleted successfully".to_string())))
}

#[utoipa::path(
    get,
    path = "/api/v1/snapshots/{id}/diff/{other_id}",
    tag = "uds",
    summary = "Compare snapshots",
    params(
        ("id" = String, Path, description = "First snapshot ID"),
        ("other_id" = String, Path, description = "Second snapshot ID")
    ),
    responses(
        (status = 200, description = "Snapshots compared successfully", body = ApiResponse<serde_json::Value>)
    )
)]
pub async fn compare_snapshots(
    State(_state): State<MinimalApiState>,
    Path((snapshot_id, other_id)): Path<(String, String)>,
) -> impl IntoResponse {
    let diff = serde_json::json!({
        "snapshot1": snapshot_id,
        "snapshot2": other_id,
        "added_files": [],
        "modified_files": [],
        "deleted_files": [],
        "added_packages": [],
        "removed_packages": [],
        "upgraded_packages": [],
        "downgraded_packages": []
    });
    (StatusCode::OK, Json(ApiResponse::success(diff)))
}

// Add placeholder implementations for all other endpoints...
pub async fn list_packages(State(_state): State<MinimalApiState>) -> impl IntoResponse {
    let packages: Vec<Package> = vec![];
    (StatusCode::OK, Json(ApiResponse::success(packages)))
}

pub async fn get_package_stats(State(_state): State<MinimalApiState>) -> impl IntoResponse {
    let stats = PackageStats {
        total_packages: 0,
        by_manager: HashMap::new(),
        total_size_bytes: 0,
        recently_installed: vec![],
        outdated: vec![],
        orphaned: vec![],
    };
    (StatusCode::OK, Json(ApiResponse::success(stats)))
}

pub async fn list_files(State(_state): State<MinimalApiState>) -> impl IntoResponse {
    let files: Vec<TrackedFile> = vec![];
    (StatusCode::OK, Json(ApiResponse::success(files)))
}

pub async fn get_file_content(
    State(_state): State<MinimalApiState>,
    Query(request): Query<FileContentRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::VALIDATION_ERROR.to_string(),
            format!("Validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    
    let content = FileContentResponse {
        path: request.path.clone(),
        content: "".to_string(),
        encoding: "utf8".to_string(),
        metadata: None,
    };
    (StatusCode::OK, Json(ApiResponse::success(content)))
}

pub async fn update_file_content(
    State(_state): State<MinimalApiState>,
    Json(request): Json<FileContentRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::VALIDATION_ERROR.to_string(),
            format!("Validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    (StatusCode::OK, Json(ApiResponse::success("File content updated successfully".to_string())))
}

pub async fn list_machines(State(_state): State<MinimalApiState>) -> impl IntoResponse {
    let machines: Vec<Machine> = vec![];
    (StatusCode::OK, Json(ApiResponse::success(machines)))
}

pub async fn get_sync_history(State(_state): State<MinimalApiState>) -> impl IntoResponse {
    let history: Vec<SyncHistoryItem> = vec![];
    (StatusCode::OK, Json(ApiResponse::success(history)))
}

pub async fn trigger_sync(
    State(state): State<MinimalApiState>,
    Json(request): Json<SyncRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::VALIDATION_ERROR.to_string(),
            format!("Validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    
    let _ = state.event_sender.send(ApiEvent::SyncStarted);
    (StatusCode::OK, Json(ApiResponse::success("Sync triggered successfully".to_string())))
}

pub async fn trigger_restore(
    State(state): State<MinimalApiState>,
    Json(request): Json<RestoreRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::VALIDATION_ERROR.to_string(),
            format!("Validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    
    let _ = state.event_sender.send(ApiEvent::RestoreStarted {
        snapshot_id: request.snapshot_id.clone(),
    });
    (StatusCode::OK, Json(ApiResponse::success("Restore triggered successfully".to_string())))
}

pub async fn get_config(State(_state): State<MinimalApiState>) -> impl IntoResponse {
    let config = ConfigResponse {
        data_directory: std::path::PathBuf::from("./uds_data"),
        backup_directory: std::path::PathBuf::from("./uds_backups"),
        sync: SyncConfig {
            auto_sync_interval_minutes: 30,
            auto_pull: true,
            auto_push: true,
            force_sync: false,
            remote_url: None,
            exclusions: vec![],
        },
        restore: RestoreConfig {
            create_backups: true,
            overwrite: false,
            require_confirmation: true,
            backup_retention_days: 30,
        },
        api: ApiConfig {
            bind_address: "127.0.0.1".to_string(),
            port: 8080,
            enable_cors: true,
            cors_origins: vec!["http://localhost:3000".to_string()],
            rate_limit_rps: 10,
            rate_limit_burst: 30,
        },
        logging: LoggingConfig {
            level: "info".to_string(),
            log_to_file: true,
            log_file_path: Some(std::path::PathBuf::from("./logs/api.log")),
            max_log_size_mb: 100,
            log_files_to_keep: 5,
            log_to_journald: true,
        },
    };
    (StatusCode::OK, Json(ApiResponse::success(config)))
}

pub async fn update_config(
    State(_state): State<MinimalApiState>,
    Json(request): Json<UpdateConfigRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::CONFIG_VALIDATION_ERROR.to_string(),
            format!("Configuration validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    (StatusCode::OK, Json(ApiResponse::success("Configuration updated successfully".to_string())))
}

pub async fn list_vault_items(State(_state): State<MinimalApiState>) -> impl IntoResponse {
    let items: Vec<VaultItem> = vec![];
    (StatusCode::OK, Json(ApiResponse::success(items)))
}

pub async fn unlock_vault(
    State(_state): State<MinimalApiState>,
    Json(request): Json<UnlockVaultRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::VALIDATION_ERROR.to_string(),
            format!("Validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    (StatusCode::OK, Json(ApiResponse::success("Vault unlocked successfully".to_string())))
}

/// Start minimal API server
pub async fn start_minimal_api_server(port: u16) -> anyhow::Result<()> {
    let app = create_minimal_router();
    
    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("🚀 UDS API server listening on {}", addr);
    info!("📚 Swagger UI available at http://{}:{}/swagger-ui/", addr.ip(), port);
    
    axum::serve(listener, app).await?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_health_check() {
        let app = create_minimal_router();
        
        let request = axum::http::Request::builder()
            .method(axum::http::Method::GET)
            .uri("/health")
            .body(axum::body::Empty::new())
            .unwrap();
        
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_status_endpoint() {
        let app = create_minimal_router();
        
        let request = axum::http::Request::builder()
            .method(axum::http::Method::GET)
            .uri("/api/v1/status")
            .body(axum::body::Empty::new())
            .unwrap();
        
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_create_snapshot() {
        let app = create_minimal_router();
        
        let snapshot_request = serde_json::json!({
            "description": "Test snapshot",
            "capture_packages": true,
            "capture_dotfiles": true,
            "capture_desktop": false,
            "capture_vault": false,
            "tags": ["test"],
            "encrypt": false
        });
        
        let request = axum::http::Request::builder()
            .method(axum::http::Method::POST)
            .uri("/api/v1/snapshots")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(snapshot_request.to_string()))
            .unwrap();
        
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
    }
}
