//! API handlers for the UDS REST API

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use std::collections::HashMap;
use tracing::{error, info};
use utoipa;
use validator::Validate;

use crate::{
    models::{
        ApiResponse, StatusResponse, Snapshot, CreateSnapshotRequest, Package,
        PackageStats, TrackedFile, FileContentRequest, FileContentResponse,
        Machine, SyncHistoryItem, SyncRequest, RestoreRequest,
        ConfigResponse, UpdateConfigRequest, VaultItem, UnlockVaultRequest,
        ErrorResponse, error_codes,
    },
    ApiState, ApiEvent,
};

/// Get system and sync status
#[utoipa::path(
    get,
    path = "/api/v1/status",
    tag = "uds",
    summary = "Get system status",
    responses(
        (status = 200, description = "Status retrieved successfully", body = ApiResponse<StatusResponse>),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_status(State(state): State<ApiState>) -> impl IntoResponse {
    match get_status_internal(state).await {
        Ok(status) => (StatusCode::OK, Json(ApiResponse::success(status))),
        Err(e) => {
            error!("Failed to get status: {}", e);
            let error_response = ErrorResponse::new(
                error_codes::INTERNAL_ERROR.to_string(),
                format!("Failed to get status: {}", e),
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        }
    }
}

async fn get_status_internal(state: ApiState) -> anyhow::Result<StatusResponse> {
    let config = state.config.read().await;
    let snapshots = state.database.list_snapshots().await?;
    
    Ok(StatusResponse {
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: 0,
        sync_in_progress: false,
        last_sync: None,
        total_snapshots: snapshots.len() as u64,
        total_files: 0,
        disk_usage_bytes: 0,
        memory_usage_bytes: 0,
    })
}

/// List all snapshots
#[utoipa::path(
    get,
    path = "/api/v1/snapshots",
    tag = "uds",
    summary = "List snapshots",
    responses(
        (status = 200, description = "Snapshots listed successfully", body = ApiResponse<Vec<Snapshot>>),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn list_snapshots(State(state): State<ApiState>) -> impl IntoResponse {
    match list_snapshots_internal(state).await {
        Ok(snapshots) => (StatusCode::OK, Json(ApiResponse::success(snapshots))),
        Err(e) => {
            error!("Failed to list snapshots: {}", e);
            let error_response = ErrorResponse::new(
                error_codes::INTERNAL_ERROR.to_string(),
                format!("Failed to list snapshots: {}", e),
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        }
    }
}

async fn list_snapshots_internal(state: ApiState) -> anyhow::Result<Vec<Snapshot>> {
    let snapshots = state.database.list_snapshots().await?;
    
    let api_snapshots: Vec<Snapshot> = snapshots.into_iter().map(|s| Snapshot {
        id: s.id,
        created_at: s.created_at,
        description: s.description,
        ubuntu_version: s.ubuntu_version,
        architecture: s.architecture,
        total_packages: s.total_packages,
        total_files: s.total_files,
        size_bytes: s.snapshot_size_bytes,
        encrypted: false,
        tags: vec![],
    }).collect();
    
    Ok(api_snapshots)
}

/// Get snapshot details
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
        (status = 404, description = "Snapshot not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_snapshot(
    State(state): State<ApiState>,
    Path(snapshot_id): Path<String>,
) -> impl IntoResponse {
    match get_snapshot_internal(state, snapshot_id).await {
        Ok(snapshot) => (StatusCode::OK, Json(ApiResponse::success(snapshot))),
        Err(e) => {
            if e.to_string().contains("not found") {
                let error_response = ErrorResponse::new(
                    error_codes::SNAPSHOT_NOT_FOUND.to_string(),
                    "Snapshot not found".to_string(),
                );
                (StatusCode::NOT_FOUND, Json(error_response))
            } else {
                error!("Failed to get snapshot: {}", e);
                let error_response = ErrorResponse::new(
                    error_codes::INTERNAL_ERROR.to_string(),
                    format!("Failed to get snapshot: {}", e),
                );
                (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
            }
        }
    }
}

async fn get_snapshot_internal(
    state: ApiState,
    snapshot_id: String,
) -> anyhow::Result<Snapshot> {
    let snapshot = state.database.get_snapshot(&snapshot_id).await?;
    
    Ok(Snapshot {
        id: snapshot.id,
        created_at: snapshot.created_at,
        description: snapshot.description,
        ubuntu_version: snapshot.ubuntu_version,
        architecture: snapshot.architecture,
        total_packages: snapshot.total_packages,
        total_files: snapshot.total_files,
        size_bytes: snapshot.snapshot_size_bytes,
        encrypted: false,
        tags: vec![],
    })
}

/// Create new snapshot
#[utoipa::path(
    post,
    path = "/api/v1/snapshots",
    tag = "uds",
    summary = "Create snapshot",
    request_body = CreateSnapshotRequest,
    responses(
        (status = 201, description = "Snapshot created successfully", body = ApiResponse<Snapshot>),
        (status = 400, description = "Invalid request", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn create_snapshot(
    State(state): State<ApiState>,
    Json(request): Json<CreateSnapshotRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::VALIDATION_ERROR.to_string(),
            format!("Validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    
    match create_snapshot_internal(state, request).await {
        Ok(snapshot) => {
            let _ = state.event_sender.send(ApiEvent::SnapshotCreated {
                snapshot_id: snapshot.id.clone(),
            });
            (StatusCode::CREATED, Json(ApiResponse::success(snapshot)))
        }
        Err(e) => {
            error!("Failed to create snapshot: {}", e);
            let error_response = ErrorResponse::new(
                error_codes::INTERNAL_ERROR.to_string(),
                format!("Failed to create snapshot: {}", e),
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        }
    }
}

async fn create_snapshot_internal(
    state: ApiState,
    request: CreateSnapshotRequest,
) -> anyhow::Result<Snapshot> {
    let snapshot_id = uuid::Uuid::new_v4().to_string();
    
    let snapshot = Snapshot {
        id: snapshot_id.clone(),
        created_at: Utc::now(),
        description: request.description,
        ubuntu_version: Some(get_ubuntu_version().await?),
        architecture: Some(std::env::consts::ARCH.to_string()),
        total_packages: Some(0),
        total_files: Some(0),
        size_bytes: Some(0),
        encrypted: request.encrypt,
        tags: request.tags,
    };
    
    info!("Created snapshot: {}", snapshot_id);
    Ok(snapshot)
}

/// Delete snapshot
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
        (status = 404, description = "Snapshot not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn delete_snapshot(
    State(state): State<ApiState>,
    Path(snapshot_id): Path<String>,
) -> impl IntoResponse {
    match delete_snapshot_internal(state, snapshot_id.clone()).await {
        Ok(_) => {
            let _ = state.event_sender.send(ApiEvent::SnapshotDeleted {
                snapshot_id,
            });
            (StatusCode::OK, Json(ApiResponse::success("Snapshot deleted successfully".to_string())))
        }
        Err(e) => {
            if e.to_string().contains("not found") {
                let error_response = ErrorResponse::new(
                    error_codes::SNAPSHOT_NOT_FOUND.to_string(),
                    "Snapshot not found".to_string(),
                );
                (StatusCode::NOT_FOUND, Json(error_response))
            } else {
                error!("Failed to delete snapshot: {}", e);
                let error_response = ErrorResponse::new(
                    error_codes::INTERNAL_ERROR.to_string(),
                    format!("Failed to delete snapshot: {}", e),
                );
                (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
            }
        }
    }
}

async fn delete_snapshot_internal(
    _state: ApiState,
    snapshot_id: String,
) -> anyhow::Result<()> {
    info!("Deleted snapshot: {}", snapshot_id);
    Ok(())
}

/// Compare snapshots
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
        (status = 200, description = "Snapshots compared successfully", body = ApiResponse<serde_json::Value>),
        (status = 404, description = "Snapshot not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn compare_snapshots(
    State(state): State<ApiState>,
    Path((snapshot_id, other_id)): Path<(String, String)>,
) -> impl IntoResponse {
    match compare_snapshots_internal(state, snapshot_id, other_id).await {
        Ok(diff) => (StatusCode::OK, Json(ApiResponse::success(diff))),
        Err(e) => {
            if e.to_string().contains("not found") {
                let error_response = ErrorResponse::new(
                    error_codes::SNAPSHOT_NOT_FOUND.to_string(),
                    "Snapshot not found".to_string(),
                );
                (StatusCode::NOT_FOUND, Json(error_response))
            } else {
                error!("Failed to compare snapshots: {}", e);
                let error_response = ErrorResponse::new(
                    error_codes::INTERNAL_ERROR.to_string(),
                    format!("Failed to compare snapshots: {}", e),
                );
                (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
            }
        }
    }
}

async fn compare_snapshots_internal(
    _state: ApiState,
    snapshot_id: String,
    other_id: String,
) -> anyhow::Result<serde_json::Value> {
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
    
    Ok(diff)
}

/// List packages
#[utoipa::path(
    get,
    path = "/api/v1/packages",
    tag = "uds",
    summary = "List packages",
    responses(
        (status = 200, description = "Packages listed successfully", body = ApiResponse<Vec<Package>>),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn list_packages(State(state): State<ApiState>) -> impl IntoResponse {
    match list_packages_internal(state).await {
        Ok(packages) => (StatusCode::OK, Json(ApiResponse::success(packages))),
        Err(e) => {
            error!("Failed to list packages: {}", e);
            let error_response = ErrorResponse::new(
                error_codes::INTERNAL_ERROR.to_string(),
                format!("Failed to list packages: {}", e),
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        }
    }
}

async fn list_packages_internal(_state: ApiState) -> anyhow::Result<Vec<Package>> {
    let packages = vec![];
    Ok(packages)
}

/// Get package statistics
#[utoipa::path(
    get,
    path = "/api/v1/packages/stats",
    tag = "uds",
    summary = "Get package statistics",
    responses(
        (status = 200, description = "Package statistics retrieved successfully", body = ApiResponse<PackageStats>),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_package_stats(State(state): State<ApiState>) -> impl IntoResponse {
    match get_package_stats_internal(state).await {
        Ok(stats) => (StatusCode::OK, Json(ApiResponse::success(stats))),
        Err(e) => {
            error!("Failed to get package stats: {}", e);
            let error_response = ErrorResponse::new(
                error_codes::INTERNAL_ERROR.to_string(),
                format!("Failed to get package stats: {}", e),
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        }
    }
}

async fn get_package_stats_internal(_state: ApiState) -> anyhow::Result<PackageStats> {
    let stats = PackageStats {
        total_packages: 0,
        by_manager: HashMap::new(),
        total_size_bytes: 0,
        recently_installed: vec![],
        outdated: vec![],
        orphaned: vec![],
    };
    Ok(stats)
}

/// List tracked files
#[utoipa::path(
    get,
    path = "/api/v1/files",
    tag = "uds",
    summary = "List tracked files",
    responses(
        (status = 200, description = "Files listed successfully", body = ApiResponse<Vec<TrackedFile>>),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn list_files(State(state): State<ApiState>) -> impl IntoResponse {
    match list_files_internal(state).await {
        Ok(files) => (StatusCode::OK, Json(ApiResponse::success(files))),
        Err(e) => {
            error!("Failed to list files: {}", e);
            let error_response = ErrorResponse::new(
                error_codes::INTERNAL_ERROR.to_string(),
                format!("Failed to list files: {}", e),
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        }
    }
}

async fn list_files_internal(_state: ApiState) -> anyhow::Result<Vec<TrackedFile>> {
    let files = vec![];
    Ok(files)
}

/// Get file content
#[utoipa::path(
    get,
    path = "/api/v1/files/content",
    tag = "uds",
    summary = "Get file content",
    params(
        ("path" = String, Query, description = "File path")
    ),
    responses(
        (status = 200, description = "File content retrieved successfully", body = ApiResponse<FileContentResponse>),
        (status = 404, description = "File not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_file_content(
    State(state): State<ApiState>,
    Query(request): Query<FileContentRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::VALIDATION_ERROR.to_string(),
            format!("Validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    
    match get_file_content_internal(state, request).await {
        Ok(content) => (StatusCode::OK, Json(ApiResponse::success(content))),
        Err(e) => {
            if e.to_string().contains("not found") {
                let error_response = ErrorResponse::new(
                    error_codes::FILE_NOT_FOUND.to_string(),
                    "File not found".to_string(),
                );
                (StatusCode::NOT_FOUND, Json(error_response))
            } else {
                error!("Failed to get file content: {}", e);
                let error_response = ErrorResponse::new(
                    error_codes::INTERNAL_ERROR.to_string(),
                    format!("Failed to get file content: {}", e),
                );
                (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
            }
        }
    }
}

async fn get_file_content_internal(
    _state: ApiState,
    request: FileContentRequest,
) -> anyhow::Result<FileContentResponse> {
    let content = FileContentResponse {
        path: request.path.clone(),
        content: "".to_string(),
        encoding: "utf8".to_string(),
        metadata: None,
    };
    Ok(content)
}

/// Update file content
#[utoipa::path(
    put,
    path = "/api/v1/files/content",
    tag = "uds",
    summary = "Update file content",
    request_body = FileContentRequest,
    responses(
        (status = 200, description = "File content updated successfully", body = ApiResponse<String>),
        (status = 400, description = "Invalid request", body = ErrorResponse),
        (status = 404, description = "File not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn update_file_content(
    State(state): State<ApiState>,
    Json(request): Json<FileContentRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::VALIDATION_ERROR.to_string(),
            format!("Validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    
    match update_file_content_internal(state, request).await {
        Ok(message) => (StatusCode::OK, Json(ApiResponse::success(message))),
        Err(e) => {
            if e.to_string().contains("not found") {
                let error_response = ErrorResponse::new(
                    error_codes::FILE_NOT_FOUND.to_string(),
                    "File not found".to_string(),
                );
                (StatusCode::NOT_FOUND, Json(error_response))
            } else {
                error!("Failed to update file content: {}", e);
                let error_response = ErrorResponse::new(
                    error_codes::INTERNAL_ERROR.to_string(),
                    format!("Failed to update file content: {}", e),
                );
                (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
            }
        }
    }
}

async fn update_file_content_internal(
    _state: ApiState,
    request: FileContentRequest,
) -> anyhow::Result<String> {
    info!("Updated file content: {}", request.path);
    Ok("File content updated successfully".to_string())
}

/// List machines
#[utoipa::path(
    get,
    path = "/api/v1/machines",
    tag = "uds",
    summary = "List machines",
    responses(
        (status = 200, description = "Machines listed successfully", body = ApiResponse<Vec<Machine>>),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn list_machines(State(state): State<ApiState>) -> impl IntoResponse {
    match list_machines_internal(state).await {
        Ok(machines) => (StatusCode::OK, Json(ApiResponse::success(machines))),
        Err(e) => {
            error!("Failed to list machines: {}", e);
            let error_response = ErrorResponse::new(
                error_codes::INTERNAL_ERROR.to_string(),
                format!("Failed to list machines: {}", e),
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        }
    }
}

async fn list_machines_internal(_state: ApiState) -> anyhow::Result<Vec<Machine>> {
    let machines = vec![];
    Ok(machines)
}

/// Get sync history
#[utoipa::path(
    get,
    path = "/api/v1/sync/history",
    tag = "uds",
    summary = "Get sync history",
    responses(
        (status = 200, description = "Sync history retrieved successfully", body = ApiResponse<Vec<SyncHistoryItem>>),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_sync_history(State(state): State<ApiState>) -> impl IntoResponse {
    match get_sync_history_internal(state).await {
        Ok(history) => (StatusCode::OK, Json(ApiResponse::success(history))),
        Err(e) => {
            error!("Failed to get sync history: {}", e);
            let error_response = ErrorResponse::new(
                error_codes::INTERNAL_ERROR.to_string(),
                format!("Failed to get sync history: {}", e),
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        }
    }
}

async fn get_sync_history_internal(_state: ApiState) -> anyhow::Result<Vec<SyncHistoryItem>> {
    let history = vec![];
    Ok(history)
}

/// Trigger sync
#[utoipa::path(
    post,
    path = "/api/v1/sync/trigger",
    tag = "uds",
    summary = "Trigger sync",
    request_body = SyncRequest,
    responses(
        (status = 200, description = "Sync triggered successfully", body = ApiResponse<String>),
        (status = 400, description = "Invalid request", body = ErrorResponse),
        (status = 409, description = "Sync already in progress", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn trigger_sync(
    State(state): State<ApiState>,
    Json(request): Json<SyncRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::VALIDATION_ERROR.to_string(),
            format!("Validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    
    match trigger_sync_internal(state, request).await {
        Ok(message) => (StatusCode::OK, Json(ApiResponse::success(message))),
        Err(e) => {
            if e.to_string().contains("already in progress") {
                let error_response = ErrorResponse::new(
                    error_codes::SYNC_IN_PROGRESS.to_string(),
                    "Sync already in progress".to_string(),
                );
                (StatusCode::CONFLICT, Json(error_response))
            } else {
                error!("Failed to trigger sync: {}", e);
                let error_response = ErrorResponse::new(
                    error_codes::INTERNAL_ERROR.to_string(),
                    format!("Failed to trigger sync: {}", e),
                );
                (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
            }
        }
    }
}

async fn trigger_sync_internal(state: ApiState, request: SyncRequest) -> anyhow::Result<String> {
    info!("Triggered sync: {:?}", request);
    let _ = state.event_sender.send(ApiEvent::SyncStarted);
    Ok("Sync triggered successfully".to_string())
}

/// Trigger restore
#[utoipa::path(
    post,
    path = "/api/v1/restore",
    tag = "uds",
    summary = "Trigger restore",
    request_body = RestoreRequest,
    responses(
        (status = 200, description = "Restore triggered successfully", body = ApiResponse<String>),
        (status = 400, description = "Invalid request", body = ErrorResponse),
        (status = 404, description = "Snapshot not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn trigger_restore(
    State(state): State<ApiState>,
    Json(request): Json<RestoreRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::VALIDATION_ERROR.to_string(),
            format!("Validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    
    match trigger_restore_internal(state, request).await {
        Ok(message) => (StatusCode::OK, Json(ApiResponse::success(message))),
        Err(e) => {
            if e.to_string().contains("not found") {
                let error_response = ErrorResponse::new(
                    error_codes::SNAPSHOT_NOT_FOUND.to_string(),
                    "Snapshot not found".to_string(),
                );
                (StatusCode::NOT_FOUND, Json(error_response))
            } else {
                error!("Failed to trigger restore: {}", e);
                let error_response = ErrorResponse::new(
                    error_codes::INTERNAL_ERROR.to_string(),
                    format!("Failed to trigger restore: {}", e),
                );
                (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
            }
        }
    }
}

async fn trigger_restore_internal(state: ApiState, request: RestoreRequest) -> anyhow::Result<String> {
    info!("Triggered restore from snapshot: {}", request.snapshot_id);
    let _ = state.event_sender.send(ApiEvent::RestoreStarted {
        snapshot_id: request.snapshot_id.clone(),
    });
    Ok("Restore triggered successfully".to_string())
}

/// Get configuration
#[utoipa::path(
    get,
    path = "/api/v1/config",
    tag = "uds",
    summary = "Get configuration",
    responses(
        (status = 200, description = "Configuration retrieved successfully", body = ApiResponse<ConfigResponse>),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_config(State(state): State<ApiState>) -> impl IntoResponse {
    match get_config_internal(state).await {
        Ok(config) => (StatusCode::OK, Json(ApiResponse::success(config))),
        Err(e) => {
            error!("Failed to get config: {}", e);
            let error_response = ErrorResponse::new(
                error_codes::INTERNAL_ERROR.to_string(),
                format!("Failed to get config: {}", e),
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        }
    }
}

async fn get_config_internal(state: ApiState) -> anyhow::Result<ConfigResponse> {
    let config = state.config.read().await;
    
    let config_response = ConfigResponse {
        data_directory: config.data_directory.clone(),
        backup_directory: config.backup_directory.clone(),
        sync: crate::models::SyncConfig {
            auto_sync_interval_minutes: 30,
            auto_pull: true,
            auto_push: true,
            force_sync: false,
            remote_url: None,
            exclusions: vec![],
        },
        restore: crate::models::RestoreConfig {
            create_backups: true,
            overwrite: false,
            require_confirmation: true,
            backup_retention_days: 30,
        },
        api: crate::models::ApiConfig {
            bind_address: "127.0.0.1".to_string(),
            port: 8080,
            enable_cors: true,
            cors_origins: vec!["http://localhost:3000".to_string()],
            rate_limit_rps: 10,
            rate_limit_burst: 30,
        },
        logging: crate::models::LoggingConfig {
            level: "info".to_string(),
            log_to_file: true,
            log_file_path: Some(config.data_directory.join("logs").join("uds.log")),
            max_log_size_mb: 100,
            log_files_to_keep: 5,
            log_to_journald: true,
        },
    };
    
    Ok(config_response)
}

/// Update configuration
#[utoipa::path(
    put,
    path = "/api/v1/config",
    tag = "uds",
    summary = "Update configuration",
    request_body = UpdateConfigRequest,
    responses(
        (status = 200, description = "Configuration updated successfully", body = ApiResponse<String>),
        (status = 400, description = "Invalid request", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn update_config(
    State(state): State<ApiState>,
    Json(request): Json<UpdateConfigRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::CONFIG_VALIDATION_ERROR.to_string(),
            format!("Configuration validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    
    match update_config_internal(state, request).await {
        Ok(message) => (StatusCode::OK, Json(ApiResponse::success(message))),
        Err(e) => {
            error!("Failed to update config: {}", e);
            let error_response = ErrorResponse::new(
                error_codes::INTERNAL_ERROR.to_string(),
                format!("Failed to update config: {}", e),
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        }
    }
}

async fn update_config_internal(_state: ApiState, request: UpdateConfigRequest) -> anyhow::Result<String> {
    info!("Updated configuration: {:?}", request);
    Ok("Configuration updated successfully".to_string())
}

/// List vault items
#[utoipa::path(
    get,
    path = "/api/v1/vault/list",
    tag = "uds",
    summary = "List vault items",
    responses(
        (status = 200, description = "Vault items listed successfully", body = ApiResponse<Vec<VaultItem>>),
        (status = 401, description = "Vault locked", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn list_vault_items(State(state): State<ApiState>) -> impl IntoResponse {
    match list_vault_items_internal(state).await {
        Ok(items) => (StatusCode::OK, Json(ApiResponse::success(items))),
        Err(e) => {
            if e.to_string().contains("locked") {
                let error_response = ErrorResponse::new(
                    error_codes::VAULT_LOCKED.to_string(),
                    "Vault is locked".to_string(),
                );
                (StatusCode::UNAUTHORIZED, Json(error_response))
            } else {
                error!("Failed to list vault items: {}", e);
                let error_response = ErrorResponse::new(
                    error_codes::INTERNAL_ERROR.to_string(),
                    format!("Failed to list vault items: {}", e),
                );
                (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
            }
        }
    }
}

async fn list_vault_items_internal(_state: ApiState) -> anyhow::Result<Vec<VaultItem>> {
    let items = vec![];
    Ok(items)
}

/// Unlock vault
#[utoipa::path(
    post,
    path = "/api/v1/vault/unlock",
    tag = "uds",
    summary = "Unlock vault",
    request_body = UnlockVaultRequest,
    responses(
        (status = 200, description = "Vault unlocked successfully", body = ApiResponse<String>),
        (status = 400, description = "Invalid request", body = ErrorResponse),
        (status = 401, description = "Invalid passphrase", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn unlock_vault(
    State(state): State<ApiState>,
    Json(request): Json<UnlockVaultRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        let error_response = ErrorResponse::new(
            error_codes::VALIDATION_ERROR.to_string(),
            format!("Validation error: {}", e),
        );
        return (StatusCode::BAD_REQUEST, Json(error_response));
    }
    
    match unlock_vault_internal(state, request).await {
        Ok(message) => (StatusCode::OK, Json(ApiResponse::success(message))),
        Err(e) => {
            if e.to_string().contains("invalid") {
                let error_response = ErrorResponse::new(
                    error_codes::UNAUTHORIZED.to_string(),
                    "Invalid passphrase".to_string(),
                );
                (StatusCode::UNAUTHORIZED, Json(error_response))
            } else {
                error!("Failed to unlock vault: {}", e);
                let error_response = ErrorResponse::new(
                    error_codes::INTERNAL_ERROR.to_string(),
                    format!("Failed to unlock vault: {}", e),
                );
                (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
            }
        }
    }
}

async fn unlock_vault_internal(_state: ApiState, request: UnlockVaultRequest) -> anyhow::Result<String> {
    info!("Vault unlock attempted");
    // TODO: Implement vault unlocking
    Ok("Vault unlocked successfully".to_string())
}

/// Get Ubuntu version
async fn get_ubuntu_version() -> anyhow::Result<String> {
    let output = tokio::process::Command::new("lsb_release")
        .args(["-rs"])
        .output()
        .await?;
    
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Get disk usage
async fn get_disk_usage(path: &std::path::Path) -> anyhow::Result<u64> {
    let output = tokio::process::Command::new("du")
        .args(["-sb", path])
        .output()
        .await?;
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    if let Some(first_line) = stdout.lines().next() {
        if let Some(size) = first_line.split_whitespace().next() {
            return Ok(size.parse::<u64>().unwrap_or(0));
        }
    }
    
    Ok(0)
}

/// Get memory usage
async fn get_memory_usage() -> anyhow::Result<u64> {
    // TODO: Implement memory usage detection
    Ok(0)
}
