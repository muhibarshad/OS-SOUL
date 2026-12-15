//! SQLite database operations for UDS
//! 
//! This module provides database functionality for storing and retrieving
//! machine information, snapshots, tracked files, packages, and sync logs.

pub mod models;

use crate::error::{UdsError, UdsResult};
use crate::storage::models::*;
use sqlx::{Pool, Sqlite, SqlitePool, Row, migrate::MigrateDatabase, sqlite::SqliteConnectOptions};
use std::path::Path;
use chrono::Utc;

pub use models::*;

/// Main database interface for UDS
pub struct Database {
    pool: SqlitePool,
    database_url: String,
}

impl Database {
    /// Create a new database instance
    pub async fn new(database_url: &str) -> UdsResult<Self> {
        // Ensure database directory exists
        if let Some(parent) = Path::new(database_url).parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| UdsError::Io(format!("Failed to create database directory: {}", e)))?;
        }

        // Create database if it doesn't exist
        if !Path::new(database_url).exists() {
            Sqlite::create_database(database_url)
                .await
                .map_err(|e| UdsError::Storage(format!("Failed to create database: {}", e)))?;
        }

        let connect_options = SqliteConnectOptions::new()
            .filename(database_url)
            .create_if_missing(true);

        let pool = SqlitePool::connect_with(connect_options)
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to connect to database: {}", e)))?;

        Ok(Self {
            pool,
            database_url: database_url.to_string(),
        })
    }

    /// Initialize database with migrations
    pub async fn init(&self) -> UdsResult<()> {
        tracing::info!("Running database migrations");

        // Run migrations using sqlx migrate
        sqlx::migrate!("./migrations")
            .run(&self.pool)
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to run migrations: {}", e)))?;

        tracing::info!("Database migrations completed successfully");
        Ok(())
    }

    /// Register a new machine
    pub async fn register_machine(&self, machine: &NewMachine) -> UdsResult<Machine> {
        let now = Utc::now();

        let result = sqlx::query_as!(
            Machine,
            r#"
            INSERT INTO machines (
                machine_id, hostname, first_seen, ubuntu_version, kernel_version,
                architecture, cpu_cores, memory_mb, disk_gb, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            RETURNING *
            "#,
            machine.machine_id,
            machine.hostname,
            now,
            machine.ubuntu_version,
            machine.kernel_version,
            machine.architecture,
            machine.cpu_cores,
            machine.memory_mb,
            machine.disk_gb,
            now,
            now
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to register machine: {}", e)))?;

        tracing::info!("Registered machine: {} ({})", result.hostname, result.machine_id);
        Ok(result)
    }

    /// Get machine by ID
    pub async fn get_machine(&self, machine_id: &str) -> UdsResult<Option<Machine>> {
        let machine = sqlx::query_as!(
            Machine,
            "SELECT * FROM machines WHERE machine_id = ?",
            machine_id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to get machine: {}", e)))?;

        Ok(machine)
    }

    /// Update machine last sync timestamp
    pub async fn update_machine_sync(&self, machine_id: &str) -> UdsResult<()> {
        let now = Utc::now();
        
        sqlx::query!(
            "UPDATE machines SET last_sync = ?, updated_at = ? WHERE machine_id = ?",
            now,
            now,
            machine_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to update machine sync: {}", e)))?;

        Ok(())
    }

    /// Create a new snapshot
    pub async fn create_snapshot(&self, snapshot: &NewSnapshot) -> UdsResult<Snapshot> {
        let now = Utc::now();
        let tags_json = snapshot.tags.as_ref().map(|tags| serde_json::to_string(tags).unwrap());

        let result = sqlx::query_as!(
            Snapshot,
            r#"
            INSERT INTO snapshots (
                id, machine_id, created_at, ubuntu_version, kernel_version,
                total_packages, snapshot_size_bytes, git_commit_hash, tags,
                description, is_encrypted, compression_type
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            RETURNING *
            "#,
            snapshot.id,
            snapshot.machine_id,
            now,
            snapshot.ubuntu_version,
            snapshot.kernel_version,
            snapshot.total_packages,
            snapshot.snapshot_size_bytes,
            snapshot.git_commit_hash,
            tags_json,
            snapshot.description,
            snapshot.is_encrypted,
            snapshot.compression_type
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to create snapshot: {}", e)))?;

        tracing::info!("Created snapshot: {} for machine: {}", result.id, result.machine_id);
        Ok(result)
    }

    /// Get snapshot by ID
    pub async fn get_snapshot(&self, snapshot_id: &str) -> UdsResult<Option<Snapshot>> {
        let snapshot = sqlx::query_as!(
            Snapshot,
            "SELECT * FROM snapshots WHERE id = ?",
            snapshot_id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to get snapshot: {}", e)))?;

        Ok(snapshot)
    }

    /// List snapshots with optional filters
    pub async fn list_snapshots(&self, filters: Option<SnapshotFilters>) -> UdsResult<Vec<Snapshot>> {
        let filters = filters.unwrap_or_default();
        
        let mut query = "SELECT * FROM snapshots WHERE 1=1".to_string();
        let mut bind_values: Vec<Box<dyn sqlx::database::HasArguments<sqlx::database::Database> + Send>> = Vec::new();
        
        if let Some(machine_id) = &filters.machine_id {
            query.push_str(" AND machine_id = ?");
        }
        
        if let Some(date_from) = filters.date_from {
            query.push_str(" AND created_at >= ?");
        }
        
        if let Some(date_to) = filters.date_to {
            query.push_str(" AND created_at <= ?");
        }
        
        if let Some(min_size) = filters.min_size {
            query.push_str(" AND snapshot_size_bytes >= ?");
        }
        
        if let Some(max_size) = filters.max_size {
            query.push_str(" AND snapshot_size_bytes <= ?");
        }
        
        if let Some(is_encrypted) = filters.is_encrypted {
            query.push_str(" AND is_encrypted = ?");
        }
        
        query.push_str(" ORDER BY created_at DESC");
        
        if let Some(limit) = filters.limit {
            query.push_str(&format!(" LIMIT {}", limit));
        }
        
        if let Some(offset) = filters.offset {
            query.push_str(&format!(" OFFSET {}", offset));
        }

        // For simplicity, we'll use a basic query builder approach
        let snapshots = if let Some(machine_id) = &filters.machine_id {
            sqlx::query_as!(
                Snapshot,
                &query,
                machine_id
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to list snapshots: {}", e)))?
        } else {
            sqlx::query_as!(
                Snapshot,
                "SELECT * FROM snapshots ORDER BY created_at DESC"
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to list snapshots: {}", e)))?
        };

        Ok(snapshots)
    }

    /// Add a tracked file to a snapshot
    pub async fn add_tracked_file(&self, file: &NewTrackedFile) -> UdsResult<TrackedFile> {
        let now = Utc::now();
        let tags_json = file.tags.as_ref().map(|tags| serde_json::to_string(tags).unwrap());

        let result = sqlx::query_as!(
            TrackedFile,
            r#"
            INSERT INTO tracked_files (
                snapshot_id, file_path, file_type, sha256_hash, size_bytes,
                last_modified, permissions, is_symlink, symlink_target,
                is_binary, mime_type, is_encrypted, priority, tags, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            RETURNING *
            "#,
            file.snapshot_id,
            file.file_path,
            file.file_type,
            file.sha256_hash,
            file.size_bytes,
            file.last_modified,
            file.permissions,
            file.is_symlink,
            file.symlink_target,
            file.is_binary,
            file.mime_type,
            file.is_encrypted,
            file.priority,
            tags_json,
            now
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to add tracked file: {}", e)))?;

        Ok(result)
    }

    /// Get tracked files for a snapshot
    pub async fn get_tracked_files(&self, snapshot_id: &str) -> UdsResult<Vec<TrackedFile>> {
        let files = sqlx::query_as!(
            TrackedFile,
            "SELECT * FROM tracked_files WHERE snapshot_id = ? ORDER BY priority DESC, file_path",
            snapshot_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to get tracked files: {}", e)))?;

        Ok(files)
    }

    /// Add a package to a snapshot
    pub async fn add_package(&self, package: &NewPackage) -> UdsResult<Package> {
        let now = Utc::now();
        let dependencies_json = package.dependencies.as_ref().map(|deps| serde_json::to_string(deps).unwrap());
        let provides_json = package.provides.as_ref().map(|provides| serde_json::to_string(provides).unwrap());

        let result = sqlx::query_as!(
            Package,
            r#"
            INSERT INTO packages (
                snapshot_id, package_name, package_manager, version, architecture,
                is_manual, is_auto_installed, size_bytes, description,
                maintainer, homepage, dependencies, provides, category, source, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            RETURNING *
            "#,
            package.snapshot_id,
            package.package_name,
            package.package_manager,
            package.version,
            package.architecture,
            package.is_manual,
            package.is_auto_installed,
            package.size_bytes,
            package.description,
            package.maintainer,
            package.homepage,
            dependencies_json,
            provides_json,
            package.category,
            package.source,
            now
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to add package: {}", e)))?;

        Ok(result)
    }

    /// Get packages for a snapshot
    pub async fn get_packages(&self, snapshot_id: &str) -> UdsResult<Vec<Package>> {
        let packages = sqlx::query_as!(
            Package,
            "SELECT * FROM packages WHERE snapshot_id = ? ORDER BY package_manager, package_name",
            snapshot_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to get packages: {}", e)))?;

        Ok(packages)
    }

    /// Log a sync action
    pub async fn log_sync_action(&self, log: &NewSyncLog) -> UdsResult<SyncLog> {
        let now = Utc::now();
        let details_json = log.details.as_ref().map(|details| serde_json::to_string(details).unwrap());

        let result = sqlx::query_as!(
            SyncLog,
            r#"
            INSERT INTO sync_log (
                machine_id, snapshot_id, timestamp, action, status, details,
                duration_ms, error_message, files_processed, bytes_transferred
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            RETURNING *
            "#,
            log.machine_id,
            log.snapshot_id,
            now,
            log.action,
            log.status,
            details_json,
            log.duration_ms,
            log.error_message,
            log.files_processed,
            log.bytes_transferred
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to log sync action: {}", e)))?;

        tracing::debug!("Logged sync action: {} - {}", result.action, result.status);
        Ok(result)
    }

    /// Get sync logs with optional filters
    pub async fn get_sync_logs(&self, filters: Option<SyncLogFilters>) -> UdsResult<Vec<SyncLog>> {
        let filters = filters.unwrap_or_default();
        
        let logs = if let Some(machine_id) = &filters.machine_id {
            sqlx::query_as!(
                SyncLog,
                "SELECT * FROM sync_log WHERE machine_id = ? ORDER BY timestamp DESC",
                machine_id
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to get sync logs: {}", e)))?
        } else {
            sqlx::query_as!(
                SyncLog,
                "SELECT * FROM sync_log ORDER BY timestamp DESC LIMIT 100"
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to get sync logs: {}", e)))?
        };

        Ok(logs)
    }

    /// Get database statistics
    pub async fn get_stats(&self) -> UdsResult<DatabaseStats> {
        let machines_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM machines")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to get machines count: {}", e)))?;

        let snapshots_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM snapshots")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to get snapshots count: {}", e)))?;

        let files_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tracked_files")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to get files count: {}", e)))?;

        let packages_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM packages")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to get packages count: {}", e)))?;

        let sync_logs_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sync_log")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to get sync logs count: {}", e)))?;

        let total_storage: i64 = sqlx::query_scalar("SELECT COALESCE(SUM(snapshot_size_bytes), 0) FROM snapshots")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to get total storage: {}", e)))?;

        let oldest_snapshot: Option<chrono::DateTime<Utc>> = sqlx::query_scalar(
            "SELECT MIN(created_at) FROM snapshots"
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to get oldest snapshot: {}", e)))?;

        let newest_snapshot: Option<chrono::DateTime<Utc>> = sqlx::query_scalar(
            "SELECT MAX(created_at) FROM snapshots"
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to get newest snapshot: {}", e)))?;

        let most_active_machine: Option<String> = sqlx::query_scalar(
            "SELECT machine_id FROM sync_log GROUP BY machine_id ORDER BY COUNT(*) DESC LIMIT 1"
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| UdsError::Storage(format!("Failed to get most active machine: {}", e)))?;

        Ok(DatabaseStats {
            total_machines: machines_count,
            total_snapshots: snapshots_count,
            total_files: files_count,
            total_packages: packages_count,
            total_sync_logs: sync_logs_count,
            total_storage_bytes: total_storage,
            oldest_snapshot,
            newest_snapshot,
            most_active_machine,
        })
    }

    /// Delete a snapshot and all associated data
    pub async fn delete_snapshot(&self, snapshot_id: &str) -> UdsResult<()> {
        let mut tx = self.pool.begin()
            .await
            .map_err(|e| UdsError::Storage(format!("Failed to begin transaction: {}", e)))?;

        // Delete in order due to foreign key constraints
        let result = sqlx::query!("DELETE FROM tracked_files WHERE snapshot_id = ?", snapshot_id)
            .execute(&*tx)
            .await;

        match result {
            Ok(_) => {
                let result = sqlx::query!("DELETE FROM packages WHERE snapshot_id = ?", snapshot_id)
                    .execute(&*tx)
                    .await;
                
                match result {
                    Ok(_) => {
                        let result = sqlx::query!("DELETE FROM snapshots WHERE id = ?", snapshot_id)
                            .execute(&*tx)
                            .await;
                        
                        match result {
                            Ok(_) => {
                                tx.commit()
                                    .await
                                    .map_err(|e| UdsError::Storage(format!("Failed to commit transaction: {}", e)))?;
                            }
                            Err(e) => {
                                return Err(UdsError::Storage(format!("Failed to delete snapshot: {}", e)));
                            }
                        }
                    }
                    Err(e) => {
                        return Err(UdsError::Storage(format!("Failed to delete packages: {}", e)));
                    }
                }
            }
            Err(e) => {
                return Err(UdsError::Storage(format!("Failed to delete tracked files: {}", e)));
            }
        }

        tracing::info!("Deleted snapshot: {}", snapshot_id);
        Ok(())
    }

    /// Get the database connection pool
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Close the database connection
    pub async fn close(&self) -> UdsResult<()> {
        self.pool.close().await;
        tracing::info!("Database connection closed");
        Ok(())
    }
}

impl Default for SnapshotFilters {
    fn default() -> Self {
        Self {
            machine_id: None,
            tags: None,
            date_from: None,
            date_to: None,
            min_size: None,
            max_size: None,
            is_encrypted: None,
            limit: None,
            offset: None,
        }
    }
}

impl Default for SyncLogFilters {
    fn default() -> Self {
        Self {
            machine_id: None,
            snapshot_id: None,
            action: None,
            status: None,
            date_from: None,
            date_to: None,
            limit: None,
            offset: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_database_creation() {
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        let db_url = db_path.to_string_lossy().to_string();

        let db = Database::new(&db_url).await.unwrap();
        db.init().await.unwrap();

        // Test that database was created
        assert!(db_path.exists());
    }

    #[tokio::test]
    async fn test_machine_registration() {
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        let db_url = db_path.to_string_lossy().to_string();

        let db = Database::new(&db_url).await.unwrap();
        db.init().await.unwrap();

        let machine = NewMachine {
            machine_id: "test-machine".to_string(),
            hostname: "test-host".to_string(),
            ubuntu_version: Some("22.04".to_string()),
            kernel_version: Some("5.15.0".to_string()),
            architecture: Some("x86_64".to_string()),
            cpu_cores: Some(4),
            memory_mb: Some(8192),
            disk_gb: Some(500),
        };

        let registered = db.register_machine(&machine).await.unwrap();
        assert_eq!(registered.machine_id, machine.machine_id);
        assert_eq!(registered.hostname, machine.hostname);
    }

    #[tokio::test]
    async fn test_snapshot_creation() {
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        let db_url = db_path.to_string_lossy().to_string();

        let db = Database::new(&db_url).await.unwrap();
        db.init().await.unwrap();

        // First register a machine
        let machine = NewMachine {
            machine_id: "test-machine".to_string(),
            hostname: "test-host".to_string(),
            ..Default::default()
        };
        db.register_machine(&machine).await.unwrap();

        let snapshot = NewSnapshot {
            id: "test-snapshot".to_string(),
            machine_id: "test-machine".to_string(),
            ubuntu_version: Some("22.04".to_string()),
            kernel_version: Some("5.15.0".to_string()),
            total_packages: Some(100),
            snapshot_size_bytes: Some(1024 * 1024),
            ..Default::default()
        };

        let created = db.create_snapshot(&snapshot).await.unwrap();
        assert_eq!(created.id, snapshot.id);
        assert_eq!(created.machine_id, snapshot.machine_id);
    }
}
