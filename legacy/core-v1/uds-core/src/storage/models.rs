//! Data models for UDS storage
//! 
//! This module contains the Rust structs that represent the database
//! entities and their serialization/deserialization logic.

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Machine information
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Machine {
    /// Unique machine identifier
    pub machine_id: String,
    
    /// Machine hostname
    pub hostname: String,
    
    /// When this machine was first seen
    pub first_seen: DateTime<Utc>,
    
    /// Last sync timestamp
    pub last_sync: Option<DateTime<Utc>>,
    
    /// Ubuntu version
    pub ubuntu_version: Option<String>,
    
    /// Kernel version
    pub kernel_version: Option<String>,
    
    /// System architecture
    pub architecture: Option<String>,
    
    /// Number of CPU cores
    pub cpu_cores: Option<i32>,
    
    /// Memory in MB
    pub memory_mb: Option<i32>,
    
    /// Disk size in GB
    pub disk_gb: Option<i32>,
    
    /// When this record was created
    pub created_at: DateTime<Utc>,
    
    /// When this record was last updated
    pub updated_at: DateTime<Utc>,
}

/// System snapshot
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Snapshot {
    /// Unique snapshot identifier
    pub id: String,
    
    /// Machine ID this snapshot belongs to
    pub machine_id: String,
    
    /// When snapshot was created
    pub created_at: DateTime<Utc>,
    
    /// Ubuntu version at time of snapshot
    pub ubuntu_version: Option<String>,
    
    /// Kernel version at time of snapshot
    pub kernel_version: Option<String>,
    
    /// Total number of packages
    pub total_packages: Option<i32>,
    
    /// Size of snapshot in bytes
    pub snapshot_size_bytes: Option<i64>,
    
    /// Git commit hash for this snapshot
    pub git_commit_hash: Option<String>,
    
    /// Tags (JSON array)
    pub tags: Option<String>,
    
    /// Snapshot description
    pub description: Option<String>,
    
    /// Whether snapshot is encrypted
    pub is_encrypted: Option<bool>,
    
    /// Compression type used
    pub compression_type: Option<String>,
}

/// Tracked file information
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TrackedFile {
    /// Unique file identifier
    pub id: Option<i64>,
    
    /// Snapshot ID this file belongs to
    pub snapshot_id: String,
    
    /// File path (relative to home directory)
    pub file_path: String,
    
    /// File type ('file', 'directory', 'symlink')
    pub file_type: String,
    
    /// SHA-256 hash of file content
    pub sha256_hash: Option<String>,
    
    /// File size in bytes
    pub size_bytes: Option<i64>,
    
    /// Last modification timestamp
    pub last_modified: Option<DateTime<Utc>>,
    
    /// File permissions (octal string)
    pub permissions: Option<String>,
    
    /// Whether this is a symbolic link
    pub is_symlink: Option<bool>,
    
    /// Symlink target path
    pub symlink_target: Option<String>,
    
    /// Whether file is binary
    pub is_binary: Option<bool>,
    
    /// MIME type
    pub mime_type: Option<String>,
    
    /// Whether file is encrypted
    pub is_encrypted: Option<bool>,
    
    /// Priority for restoration
    pub priority: Option<i32>,
    
    /// Tags (JSON array)
    pub tags: Option<String>,
    
    /// When this record was created
    pub created_at: DateTime<Utc>,
}

/// Package information
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Package {
    /// Unique package identifier
    pub id: Option<i64>,
    
    /// Snapshot ID this package belongs to
    pub snapshot_id: String,
    
    /// Package name
    pub package_name: String,
    
    /// Package manager ('apt', 'snap', 'flatpak', etc.)
    pub package_manager: String,
    
    /// Package version
    pub version: Option<String>,
    
    /// Package architecture
    pub architecture: Option<String>,
    
    /// Whether manually installed
    pub is_manual: Option<bool>,
    
    /// Whether auto-installed
    pub is_auto_installed: Option<bool>,
    
    /// Package size in bytes
    pub size_bytes: Option<i64>,
    
    /// Package description
    pub description: Option<String>,
    
    /// Package maintainer
    pub maintainer: Option<String>,
    
    /// Package homepage
    pub homepage: Option<String>,
    
    /// Dependencies (JSON array)
    pub dependencies: Option<String>,
    
    /// Provides (JSON array)
    pub provides: Option<String>,
    
    /// Package category
    pub category: Option<String>,
    
    /// Package source
    pub source: Option<String>,
    
    /// When this record was created
    pub created_at: DateTime<Utc>,
}

/// Sync log entry
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SyncLog {
    /// Unique log identifier
    pub id: Option<i64>,
    
    /// Machine ID
    pub machine_id: Option<String>,
    
    /// Snapshot ID (if applicable)
    pub snapshot_id: Option<String>,
    
    /// When this action occurred
    pub timestamp: DateTime<Utc>,
    
    /// Action performed
    pub action: String,
    
    /// Action status
    pub status: String,
    
    /// Additional details (JSON object)
    pub details: Option<String>,
    
    /// Duration in milliseconds
    pub duration_ms: Option<i32>,
    
    /// Error message (if failed)
    pub error_message: Option<String>,
    
    /// Number of files processed
    pub files_processed: Option<i32>,
    
    /// Number of bytes transferred
    pub bytes_transferred: Option<i64>,
}

/// Input structs for database operations

/// New machine creation input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewMachine {
    pub machine_id: String,
    pub hostname: String,
    pub ubuntu_version: Option<String>,
    pub kernel_version: Option<String>,
    pub architecture: Option<String>,
    pub cpu_cores: Option<i32>,
    pub memory_mb: Option<i32>,
    pub disk_gb: Option<i32>,
}

/// New snapshot creation input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewSnapshot {
    pub id: String,
    pub machine_id: String,
    pub ubuntu_version: Option<String>,
    pub kernel_version: Option<String>,
    pub total_packages: Option<i32>,
    pub snapshot_size_bytes: Option<i64>,
    pub git_commit_hash: Option<String>,
    pub tags: Option<Vec<String>>,
    pub description: Option<String>,
    pub is_encrypted: Option<bool>,
    pub compression_type: Option<String>,
}

/// New tracked file input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewTrackedFile {
    pub snapshot_id: String,
    pub file_path: String,
    pub file_type: String,
    pub sha256_hash: Option<String>,
    pub size_bytes: Option<i64>,
    pub last_modified: Option<DateTime<Utc>>,
    pub permissions: Option<String>,
    pub is_symlink: Option<bool>,
    pub symlink_target: Option<String>,
    pub is_binary: Option<bool>,
    pub mime_type: Option<String>,
    pub is_encrypted: Option<bool>,
    pub priority: Option<i32>,
    pub tags: Option<Vec<String>>,
}

/// New package input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewPackage {
    pub snapshot_id: String,
    pub package_name: String,
    pub package_manager: String,
    pub version: Option<String>,
    pub architecture: Option<String>,
    pub is_manual: Option<bool>,
    pub is_auto_installed: Option<bool>,
    pub size_bytes: Option<i64>,
    pub description: Option<String>,
    pub maintainer: Option<String>,
    pub homepage: Option<String>,
    pub dependencies: Option<Vec<String>>,
    pub provides: Option<Vec<String>>,
    pub category: Option<String>,
    pub source: Option<String>,
}

/// New sync log entry input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewSyncLog {
    pub machine_id: Option<String>,
    pub snapshot_id: Option<String>,
    pub action: String,
    pub status: String,
    pub details: Option<serde_json::Value>,
    pub duration_ms: Option<i32>,
    pub error_message: Option<String>,
    pub files_processed: Option<i32>,
    pub bytes_transferred: Option<i64>,
}

/// Query filters and options

/// Snapshot query filters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotFilters {
    pub machine_id: Option<String>,
    pub tags: Option<Vec<String>>,
    pub date_from: Option<DateTime<Utc>>,
    pub date_to: Option<DateTime<Utc>>,
    pub min_size: Option<i64>,
    pub max_size: Option<i64>,
    pub is_encrypted: Option<bool>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Sync log query filters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncLogFilters {
    pub machine_id: Option<String>,
    pub snapshot_id: Option<String>,
    pub action: Option<String>,
    pub status: Option<String>,
    pub date_from: Option<DateTime<Utc>>,
    pub date_to: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Database statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseStats {
    pub total_machines: i64,
    pub total_snapshots: i64,
    pub total_files: i64,
    pub total_packages: i64,
    pub total_sync_logs: i64,
    pub total_storage_bytes: i64,
    pub oldest_snapshot: Option<DateTime<Utc>>,
    pub newest_snapshot: Option<DateTime<Utc>>,
    pub most_active_machine: Option<String>,
}

impl Default for NewMachine {
    fn default() -> Self {
        Self {
            machine_id: uuid::Uuid::new_v4().to_string(),
            hostname: "unknown".to_string(),
            ubuntu_version: None,
            kernel_version: None,
            architecture: Some(std::env::consts::ARCH.to_string()),
            cpu_cores: None,
            memory_mb: None,
            disk_gb: None,
        }
    }
}

impl Default for NewSnapshot {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            machine_id: uuid::Uuid::new_v4().to_string(),
            ubuntu_version: None,
            kernel_version: None,
            total_packages: Some(0),
            snapshot_size_bytes: Some(0),
            git_commit_hash: None,
            tags: None,
            description: None,
            is_encrypted: Some(false),
            compression_type: Some("none".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_machine_serialization() {
        let machine = Machine {
            machine_id: "test-machine".to_string(),
            hostname: "test-host".to_string(),
            first_seen: Utc::now(),
            last_sync: Some(Utc::now()),
            ubuntu_version: Some("22.04".to_string()),
            kernel_version: Some("5.15.0".to_string()),
            architecture: Some("x86_64".to_string()),
            cpu_cores: Some(4),
            memory_mb: Some(8192),
            disk_gb: Some(500),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let json = serde_json::to_string(&machine).unwrap();
        let parsed: Machine = serde_json::from_str(&json).unwrap();
        assert_eq!(machine.machine_id, parsed.machine_id);
        assert_eq!(machine.hostname, parsed.hostname);
    }

    #[test]
    fn test_snapshot_serialization() {
        let snapshot = Snapshot {
            id: "test-snapshot".to_string(),
            machine_id: "test-machine".to_string(),
            created_at: Utc::now(),
            ubuntu_version: Some("22.04".to_string()),
            kernel_version: Some("5.15.0".to_string()),
            total_packages: Some(100),
            snapshot_size_bytes: Some(1024 * 1024),
            git_commit_hash: Some("abc123".to_string()),
            tags: Some("[\"backup\", \"system\"]".to_string()),
            description: Some("Test snapshot".to_string()),
            is_encrypted: Some(false),
            compression_type: Some("gzip".to_string()),
        };

        let json = serde_json::to_string(&snapshot).unwrap();
        let parsed: Snapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(snapshot.id, parsed.id);
        assert_eq!(snapshot.machine_id, parsed.machine_id);
    }

    #[test]
    fn test_new_machine_default() {
        let machine = NewMachine::default();
        assert!(!machine.machine_id.is_empty());
        assert_eq!(machine.hostname, "unknown");
        assert_eq!(machine.architecture, Some(std::env::consts::ARCH.to_string()));
    }

    #[test]
    fn test_new_snapshot_default() {
        let snapshot = NewSnapshot::default();
        assert!(!snapshot.id.is_empty());
        assert!(!snapshot.machine_id.is_empty());
        assert_eq!(snapshot.total_packages, Some(0));
        assert_eq!(snapshot.snapshot_size_bytes, Some(0));
        assert_eq!(snapshot.is_encrypted, Some(false));
        assert_eq!(snapshot.compression_type, Some("none".to_string()));
    }
}
