//! Data models for the UDS API
//! 
//! This module contains all the request/response models used by the API endpoints.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use utoipa::ToSchema;
use validator::Validate;

/// Generic API response wrapper
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiResponse<T> {
    /// Whether the request was successful
    pub success: bool,
    /// Response data (if successful)
    pub data: Option<T>,
    /// Error message (if failed)
    pub error: Option<String>,
    /// Response timestamp
    pub timestamp: DateTime<Utc>,
}

impl<T> ApiResponse<T> {
    /// Create a successful response
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            timestamp: Utc::now(),
        }
    }

    /// Create an error response
    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message),
            timestamp: Utc::now(),
        }
    }
}

/// System status response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct StatusResponse {
    /// UDS version
    pub version: String,
    /// System uptime in seconds
    pub uptime_seconds: u64,
    /// Whether sync is currently in progress
    pub sync_in_progress: bool,
    /// Last sync timestamp
    pub last_sync: Option<DateTime<Utc>>,
    /// Total number of snapshots
    pub total_snapshots: u64,
    /// Total tracked files
    pub total_files: u64,
    /// Disk usage in bytes
    pub disk_usage_bytes: u64,
    /// Memory usage in bytes
    pub memory_usage_bytes: u64,
}

/// Snapshot information
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Snapshot {
    /// Unique snapshot identifier
    pub id: String,
    /// Snapshot creation timestamp
    pub created_at: DateTime<Utc>,
    /// Snapshot description
    pub description: String,
    /// Ubuntu version
    pub ubuntu_version: Option<String>,
    /// System architecture
    pub architecture: Option<String>,
    /// Number of packages
    pub total_packages: Option<u64>,
    /// Number of files
    pub total_files: Option<u64>,
    /// Snapshot size in bytes
    pub size_bytes: Option<u64>,
    /// Whether snapshot is encrypted
    pub encrypted: bool,
    /// Snapshot tags
    pub tags: Vec<String>,
}

/// Request to create a new snapshot
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Validate)]
pub struct CreateSnapshotRequest {
    /// Snapshot description
    #[serde(default)]
    pub description: String,
    /// Whether to capture packages
    #[serde(default = "default_true")]
    pub capture_packages: bool,
    /// Whether to capture dotfiles
    #[serde(default = "default_true")]
    pub capture_dotfiles: bool,
    /// Whether to capture desktop settings
    #[serde(default = "default_true")]
    pub capture_desktop: bool,
    /// Whether to capture vault
    #[serde(default = "default_true")]
    pub capture_vault: bool,
    /// Snapshot tags
    #[serde(default)]
    pub tags: Vec<String>,
    /// Whether to encrypt the snapshot
    #[serde(default)]
    pub encrypt: bool,
}

fn default_true() -> bool {
    true
}

/// Package information
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Package {
    /// Package name
    pub name: String,
    /// Package version
    pub version: Option<String>,
    /// Package manager (apt, snap, flatpak, etc.)
    pub manager: String,
    /// Package description
    pub description: Option<String>,
    /// Package size in bytes
    pub size_bytes: Option<u64>,
    /// Installation source
    pub source: Option<String>,
    /// Whether package is required
    pub required: bool,
    /// Installation timestamp
    pub installed_at: Option<DateTime<Utc>>,
}

/// Package statistics
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PackageStats {
    /// Total number of packages
    pub total_packages: u64,
    /// Packages by manager
    pub by_manager: std::collections::HashMap<String, u64>,
    /// Total size in bytes
    pub total_size_bytes: u64,
    /// Recently installed packages (last 7 days)
    pub recently_installed: Vec<Package>,
    /// Outdated packages
    pub outdated: Vec<Package>,
    /// Orphaned packages
    pub orphaned: Vec<Package>,
}

/// Tracked file information
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TrackedFile {
    /// File ID
    pub id: String,
    /// Relative path from home directory
    pub relative_path: String,
    /// Absolute file path
    pub absolute_path: String,
    /// File size in bytes
    pub file_size: u64,
    /// File hash (SHA-256)
    pub file_hash: Option<String>,
    /// MIME type
    pub mime_type: Option<String>,
    /// Whether file is a symbolic link
    pub is_symlink: bool,
    /// File permissions (octal)
    pub permissions: String,
    /// Last modification time
    pub modified_time: DateTime<Utc>,
    /// Capture timestamp
    pub captured_at: DateTime<Utc>,
    /// File tags
    pub tags: Vec<String>,
}

/// Request to get/update file content
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Validate)]
pub struct FileContentRequest {
    /// File path
    #[validate(regex(path = "^[a-zA-Z0-9/_.-]+$"))]
    pub path: String,
    /// Whether to include metadata
    #[serde(default)]
    pub include_metadata: bool,
}

/// File content response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FileContentResponse {
    /// File path
    pub path: String,
    /// File content (base64 encoded for binary files)
    pub content: String,
    /// Content encoding (base64, utf8, etc.)
    pub encoding: String,
    /// File metadata
    pub metadata: Option<FileMetadata>,
}

/// File metadata
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FileMetadata {
    /// File size in bytes
    pub size: u64,
    /// MIME type
    pub mime_type: Option<String>,
    /// Last modification time
    pub modified_time: DateTime<Utc>,
    /// File permissions
    pub permissions: String,
    /// Whether file is executable
    pub executable: bool,
    /// Whether file is readable
    pub readable: bool,
    /// Whether file is writable
    pub writable: bool,
}

/// Machine information
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Machine {
    /// Machine ID
    pub id: String,
    /// Machine name
    pub name: String,
    /// Operating system
    pub os: String,
    /// OS version
    pub os_version: String,
    /// Architecture
    pub architecture: String,
    /// Hostname
    pub hostname: String,
    /// IP addresses
    pub ip_addresses: Vec<String>,
    /// Last seen timestamp
    pub last_seen: DateTime<Utc>,
    /// Whether machine is online
    pub online: bool,
    /// Machine tags
    pub tags: Vec<String>,
    /// Custom metadata
    pub metadata: std::collections::HashMap<String, serde_json::Value>,
}

/// Sync history item
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SyncHistoryItem {
    /// Sync ID
    pub id: String,
    /// Sync type (push, pull, bidirectional)
    pub sync_type: String,
    /// Sync status
    pub status: String,
    /// Start timestamp
    pub started_at: DateTime<Utc>,
    /// End timestamp (if completed)
    pub completed_at: Option<DateTime<Utc>>,
    /// Duration in seconds
    pub duration_seconds: Option<u64>,
    /// Number of files synced
    pub files_synced: u64,
    /// Number of bytes transferred
    pub bytes_transferred: u64,
    /// Source machine
    pub source_machine: Option<String>,
    /// Target machine
    pub target_machine: Option<String>,
    /// Error message (if failed)
    pub error_message: Option<String>,
    /// Sync details
    pub details: std::collections::HashMap<String, serde_json::Value>,
}

/// Request to trigger sync
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Validate)]
pub struct SyncRequest {
    /// Sync type (push, pull, bidirectional)
    #[serde(default = "default_sync_type")]
    pub sync_type: String,
    /// Target machine ID (for push)
    pub target_machine: Option<String>,
    /// Source machine ID (for pull)
    pub source_machine: Option<String>,
    /// Whether to force sync
    #[serde(default)]
    pub force: bool,
    /// Components to sync
    #[serde(default)]
    pub components: Vec<String>,
    /// Whether to skip package sync
    #[serde(default)]
    pub skip_packages: bool,
    /// Whether to dry run
    #[serde(default)]
    pub dry_run: bool,
}

fn default_sync_type() -> String {
    "bidirectional".to_string()
}

/// Request to trigger restore
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Validate)]
pub struct RestoreRequest {
    /// Snapshot ID to restore from
    #[validate(length(min = 1))]
    pub snapshot_id: String,
    /// Whether to restore packages
    #[serde(default = "default_true")]
    pub restore_packages: bool,
    /// Whether to restore dotfiles
    #[serde(default = "default_true")]
    pub restore_dotfiles: bool,
    /// Whether to restore desktop settings
    #[serde(default = "default_true")]
    pub restore_desktop: bool,
    /// Whether to restore vault
    #[serde(default = "default_true")]
    pub restore_vault: bool,
    /// Whether to overwrite existing files
    #[serde(default)]
    pub overwrite: bool,
    /// Whether to create backups
    #[serde(default = "default_true")]
    pub create_backups: bool,
    /// Selective restore items
    #[serde(default)]
    pub selective_items: Vec<String>,
    /// Whether to require confirmation
    #[serde(default = "default_true")]
    pub require_confirmation: bool,
}

/// Configuration response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ConfigResponse {
    /// Data directory path
    pub data_directory: PathBuf,
    /// Backup directory path
    pub backup_directory: PathBuf,
    /// Sync configuration
    pub sync: SyncConfig,
    /// Restore configuration
    pub restore: RestoreConfig,
    /// API configuration
    pub api: ApiConfig,
    /// Logging configuration
    pub logging: LoggingConfig,
}

/// Sync configuration
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SyncConfig {
    /// Auto-sync interval in minutes
    pub auto_sync_interval_minutes: u64,
    /// Whether to auto-pull changes
    pub auto_pull: bool,
    /// Whether to auto-push changes
    pub auto_push: bool,
    /// Whether to force sync on conflicts
    pub force_sync: bool,
    /// Remote repository URL
    pub remote_url: Option<String>,
    /// Sync exclusions
    pub exclusions: Vec<String>,
}

/// Restore configuration
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RestoreConfig {
    /// Whether to create backups by default
    pub create_backups: bool,
    /// Whether to overwrite files by default
    pub overwrite: bool,
    /// Whether to require confirmation by default
    pub require_confirmation: bool,
    /// Backup retention days
    pub backup_retention_days: u64,
}

/// API configuration
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiConfig {
    /// API bind address
    pub bind_address: String,
    /// API port
    pub port: u16,
    /// Whether to enable CORS
    pub enable_cors: bool,
    /// CORS allowed origins
    pub cors_origins: Vec<String>,
    /// Rate limiting requests per second
    pub rate_limit_rps: u64,
    /// Rate limiting burst size
    pub rate_limit_burst: u64,
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LoggingConfig {
    /// Log level
    pub level: String,
    /// Whether to log to file
    pub log_to_file: bool,
    /// Log file path
    pub log_file_path: Option<PathBuf>,
    /// Maximum log file size in MB
    pub max_log_size_mb: u64,
    /// Number of log files to keep
    pub log_files_to_keep: u64,
    /// Whether to log to journald
    pub log_to_journald: bool,
}

/// Request to update configuration
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Validate)]
pub struct UpdateConfigRequest {
    /// Sync configuration updates
    #[serde(default)]
    pub sync: Option<SyncConfig>,
    /// Restore configuration updates
    #[serde(default)]
    pub restore: Option<RestoreConfig>,
    /// API configuration updates
    #[serde(default)]
    pub api: Option<ApiConfig>,
    /// Logging configuration updates
    #[serde(default)]
    pub logging: Option<LoggingConfig>,
}

/// Vault item (name only for security)
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct VaultItem {
    /// Item name/identifier
    pub name: String,
    /// Item type (ssh_key, gpg_key, password, etc.)
    pub item_type: String,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last accessed timestamp
    pub last_accessed: Option<DateTime<Utc>>,
    /// Item tags
    pub tags: Vec<String>,
    /// Whether item is encrypted
    pub encrypted: bool,
}

/// Request to unlock vault
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Validate)]
pub struct UnlockVaultRequest {
    /// Vault passphrase
    #[validate(length(min = 8))]
    pub passphrase: String,
    /// Whether to keep vault unlocked
    #[serde(default)]
    pub keep_unlocked: bool,
    /// Unlock duration in minutes
    #[serde(default = "default_unlock_duration")]
    pub unlock_duration_minutes: u64,
}

fn default_unlock_duration() -> u64 {
    30
}

/// Query parameters for listing resources
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct ListQueryParams {
    /// Limit number of results
    #[serde(default = "default_limit")]
    pub limit: Option<usize>,
    /// Offset for pagination
    #[serde(default)]
    pub offset: Option<usize>,
    /// Sort field
    #[serde(default)]
    pub sort: Option<String>,
    /// Sort direction (asc, desc)
    #[serde(default = "default_sort_direction")]
    pub sort_direction: Option<String>,
    /// Filter by field
    #[serde(default)]
    pub filter: Option<String>,
    /// Search query
    #[serde(default)]
    pub search: Option<String>,
}

fn default_limit() -> Option<usize> {
    Some(50)
}

fn default_sort_direction() -> Option<String> {
    Some("desc".to_string())
}

/// Query parameters for date filtering
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct DateQueryParams {
    /// Filter by date from (YYYY-MM-DD)
    #[serde(default)]
    pub from: Option<String>,
    /// Filter by date to (YYYY-MM-DD)
    #[serde(default)]
    pub to: Option<String>,
    /// Include detailed information
    #[serde(default)]
    pub detailed: Option<bool>,
}

/// Error response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    /// Error code
    pub code: String,
    /// Error message
    pub message: String,
    /// Error details
    pub details: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Error timestamp
    pub timestamp: DateTime<Utc>,
}

impl ErrorResponse {
    /// Create a new error response
    pub fn new(code: String, message: String) -> Self {
        Self {
            code,
            message,
            details: None,
            timestamp: Utc::now(),
        }
    }

    /// Create error with details
    pub fn with_details(
        code: String,
        message: String,
        details: std::collections::HashMap<String, serde_json::Value>,
    ) -> Self {
        Self {
            code,
            message,
            details: Some(details),
            timestamp: Utc::now(),
        }
    }
}

/// Common error codes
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
