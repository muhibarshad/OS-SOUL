//! Git operations and change synchronization for UDS
//! 
//! This module provides Git repository management and change detection
//! functionality for synchronizing system configurations.

pub mod git;
pub mod changes;

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use chrono::{DateTime, Utc};

pub use git::{GitSync, GitRepository, GitCommit, GitStatus};
pub use changes::{ChangeDetector, FileChange, ChangeType, ChangeSummary};

/// Sync options for Git operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncOptions {
    /// Whether to commit changes automatically
    pub auto_commit: bool,
    
    /// Whether to push to remote automatically
    pub auto_push: bool,
    
    /// Whether to pull from remote before committing
    pub auto_pull: bool,
    
    /// Commit message template
    pub commit_message_template: String,
    
    /// Branch to sync to
    pub branch: String,
    
    /// Remote repository URL
    pub remote_url: Option<String>,
    
    /// Remote name (default: origin)
    pub remote_name: String,
    
    /// Whether to include untracked files
    pub include_untracked: bool,
    
    /// File patterns to include
    pub include_patterns: Vec<String>,
    
    /// File patterns to exclude
    pub exclude_patterns: Vec<String>,
    
    /// Maximum file size to sync (bytes)
    pub max_file_size: u64,
    
    /// Whether to encrypt sensitive files
    pub encrypt_sensitive: bool,
    
    /// Dry run mode (don't actually make changes)
    pub dry_run: bool,
    
    /// Force operations (skip safety checks)
    pub force: bool,
    
    /// Custom sync directory (overrides config)
    pub sync_directory: Option<PathBuf>,
}

impl Default for SyncOptions {
    fn default() -> Self {
        Self {
            auto_commit: true,
            auto_push: false,
            auto_pull: true,
            commit_message_template: "UDS sync: {timestamp} - {changes_count} changes".to_string(),
            branch: "main".to_string(),
            remote_url: None,
            remote_name: "origin".to_string(),
            include_untracked: true,
            include_patterns: vec![],
            exclude_patterns: vec![
                "*.log".to_string(),
                "*.tmp".to_string(),
                "*.cache".to_string(),
                ".DS_Store".to_string(),
                "Thumbs.db".to_string(),
            ],
            max_file_size: 10 * 1024 * 1024, // 10MB
            encrypt_sensitive: true,
            dry_run: false,
            force: false,
            sync_directory: None,
        }
    }
}

/// Sync result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    /// Sync operation ID
    pub sync_id: String,
    
    /// When the sync was started
    pub started_at: DateTime<Utc>,
    
    /// When the sync was completed
    pub completed_at: DateTime<Utc>,
    
    /// Total duration in seconds
    pub duration_seconds: u64,
    
    /// Git sync results
    pub git: Option<GitSyncResult>,
    
    /// Change detection results
    pub changes: Option<ChangeDetectionResult>,
    
    /// Summary statistics
    pub summary: SyncSummary,
    
    /// Any warnings or errors that occurred
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
    
    /// Files that were synced
    pub synced_files: Vec<PathBuf>,
    
    /// Files that were skipped
    pub skipped_files: Vec<PathBuf>,
}

/// Git sync result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitSyncResult {
    /// Whether Git operations were successful
    pub success: bool,
    
    /// Number of commits pulled
    pub commits_pulled: usize,
    
    /// Number of commits pushed
    pub commits_pushed: usize,
    
    /// Commit hash created (if any)
    pub commit_hash: Option<String>,
    
    /// Branch synced to
    pub branch: String,
    
    /// Remote synced to
    pub remote: String,
    
    /// Git operation duration in milliseconds
    pub duration_ms: u64,
    
    /// Git status before sync
    pub status_before: Option<GitStatus>,
    
    /// Git status after sync
    pub status_after: Option<GitStatus>,
}

/// Change detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeDetectionResult {
    /// Number of changes detected
    pub change_count: usize,
    
    /// Changes by type
    pub changes_by_type: HashMap<String, usize>,
    
    /// Total size of changed files (bytes)
    pub total_size_bytes: u64,
    
    /// List of detected changes
    pub changes: Vec<FileChange>,
    
    /// Change detection duration in milliseconds
    pub duration_ms: u64,
    
    /// Whether changes are ready to sync
    pub ready_to_sync: bool,
}

/// Sync summary statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncSummary {
    /// Total number of files processed
    pub total_files: usize,
    
    /// Number of files synced
    pub synced_files: usize,
    
    /// Number of files skipped
    pub skipped_files: usize,
    
    /// Number of errors encountered
    pub error_count: usize,
    
    /// Overall sync status
    pub status: SyncStatus,
    
    /// Estimated time remaining (for long syncs)
    pub estimated_time_remaining: Option<u64>,
}

/// Sync status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SyncStatus {
    /// Sync completed successfully
    Success,
    /// Sync completed with warnings
    SuccessWithWarnings,
    /// Sync failed
    Failed,
    /// Sync was cancelled
    Cancelled,
    /// Sync is in progress
    InProgress,
    /// Sync is paused
    Paused,
    /// No changes to sync
    NoChanges,
}

/// Main synchronization interface
pub struct SyncManager {
    config: UdsConfig,
    git_sync: GitSync,
    change_detector: ChangeDetector,
}

impl SyncManager {
    /// Create a new sync manager instance
    pub fn new(config: UdsConfig) -> UdsResult<Self> {
        let sync_dir = config.sync_directory.clone();
        let git_sync = GitSync::new(sync_dir)?;
        let change_detector = ChangeDetector::new(config.clone());

        Ok(Self {
            config,
            git_sync,
            change_detector,
        })
    }

    /// Perform a complete sync operation
    pub async fn sync(&self, options: SyncOptions) -> UdsResult<SyncResult> {
        let start_time = Utc::now();
        let sync_id = uuid::Uuid::new_v4().to_string();
        
        tracing::info!("Starting sync operation: {}", sync_id);

        let mut result = SyncResult {
            sync_id: sync_id.clone(),
            started_at: start_time,
            completed_at: start_time,
            duration_seconds: 0,
            git: None,
            changes: None,
            summary: SyncSummary {
                total_files: 0,
                synced_files: 0,
                skipped_files: 0,
                error_count: 0,
                status: SyncStatus::InProgress,
                estimated_time_remaining: None,
            },
            warnings: vec![],
            errors: vec![],
            synced_files: vec![],
            skipped_files: vec![],
        };

        // Detect changes
        match self.detect_changes(&options).await {
            Ok(changes) => {
                result.changes = Some(changes.clone());
                
                if changes.change_count == 0 {
                    result.summary.status = SyncStatus::NoChanges;
                    result.completed_at = Utc::now();
                    result.duration_seconds = (result.completed_at - result.started_at).num_seconds() as u64;
                    return Ok(result);
                }
            }
            Err(e) => {
                result.errors.push(format!("Change detection failed: {}", e));
                result.summary.error_count += 1;
                result.summary.status = SyncStatus::Failed;
                result.completed_at = Utc::now();
                result.duration_seconds = (result.completed_at - result.started_at).num_seconds() as u64;
                return Ok(result);
            }
        }

        // Perform Git sync
        match self.sync_git(&options).await {
            Ok(git_result) => {
                result.git = Some(git_result.clone());
                if git_result.success {
                    result.summary.synced_files = result.changes.as_ref()
                        .map(|c| c.change_count)
                        .unwrap_or(0);
                    result.summary.status = SyncStatus::Success;
                } else {
                    result.summary.status = SyncStatus::Failed;
                    result.summary.error_count += 1;
                }
            }
            Err(e) => {
                result.errors.push(format!("Git sync failed: {}", e));
                result.summary.error_count += 1;
                result.summary.status = SyncStatus::Failed;
            }
        }

        // Update summary
        result.completed_at = Utc::now();
        result.duration_seconds = (result.completed_at - result.started_at).num_seconds() as u64;

        if let Some(ref changes) = result.changes {
            result.summary.total_files = changes.change_count;
        }

        if !result.warnings.is_empty() && result.summary.status == SyncStatus::Success {
            result.summary.status = SyncStatus::SuccessWithWarnings;
        }

        tracing::info!("Sync operation completed: {} files in {} seconds", 
                      result.summary.synced_files, result.duration_seconds);

        Ok(result)
    }

    /// Detect changes in the system
    async fn detect_changes(&self, options: &SyncOptions) -> UdsResult<ChangeDetectionResult> {
        tracing::info!("Detecting system changes");

        let sync_dir = options.sync_directory.as_ref()
            .unwrap_or(&self.config.sync_directory);

        let changes = self.change_detector.detect_changes(
            sync_dir,
            &options.include_patterns,
            &options.exclude_patterns,
            options.max_file_size,
        ).await?;

        Ok(ChangeDetectionResult {
            change_count: changes.len(),
            changes_by_type: self.categorize_changes(&changes),
            total_size_bytes: self.calculate_total_size(&changes),
            changes,
            duration_ms: 0, // TODO: Track actual duration
            ready_to_sync: true,
        })
    }

    /// Perform Git synchronization
    async fn sync_git(&self, options: &SyncOptions) -> UdsResult<GitSyncResult> {
        tracing::info!("Performing Git synchronization");

        let start_time = std::time::Instant::now();

        // Initialize repository if needed
        if !self.git_sync.is_initialized()? {
            self.git_sync.init().await?;
        }

        // Pull changes if requested
        let mut commits_pulled = 0;
        if options.auto_pull && !options.dry_run {
            match self.git_sync.pull(&options.remote_name, &options.branch).await {
                Ok(pulled) => commits_pulled = pulled,
                Err(e) => {
                    tracing::warn!("Failed to pull changes: {}", e);
                }
            }
        }

        // Add files
        let status_before = self.git_sync.get_status().await?;
        self.git_sync.add_files(&options.include_patterns, &options.exclude_patterns).await?;

        // Commit changes if requested
        let mut commit_hash = None;
        if options.auto_commit && !options.dry_run {
            let commit_message = self.generate_commit_message(options).await?;
            commit_hash = self.git_sync.commit(&commit_message).await?;
        }

        // Push changes if requested
        let mut commits_pushed = 0;
        if options.auto_push && !options.dry_run {
            match self.git_sync.push(&options.remote_name, &options.branch).await {
                Ok(pushed) => commits_pushed = pushed,
                Err(e) => {
                    tracing::warn!("Failed to push changes: {}", e);
                }
            }
        }

        let status_after = self.git_sync.get_status().await?;
        let duration = start_time.elapsed().as_millis() as u64;

        Ok(GitSyncResult {
            success: true,
            commits_pulled,
            commits_pushed,
            commit_hash,
            branch: options.branch.clone(),
            remote: options.remote_name.clone(),
            duration_ms: duration,
            status_before: Some(status_before),
            status_after: Some(status_after),
        })
    }

    /// Categorize changes by type
    fn categorize_changes(&self, changes: &[FileChange]) -> HashMap<String, usize> {
        let mut categories = HashMap::new();
        
        for change in changes {
            let category = match change.change_type {
                crate::sync::changes::ChangeType::Added => "added",
                crate::sync::changes::ChangeType::Modified => "modified",
                crate::sync::changes::ChangeType::Deleted => "deleted",
                crate::sync::changes::ChangeType::Renamed => "renamed",
                crate::sync::changes::ChangeType::Copied => "copied",
                crate::sync::changes::ChangeType::Untracked => "untracked",
            };
            
            *categories.entry(category.to_string()).or_insert(0) += 1;
        }
        
        categories
    }

    /// Calculate total size of changed files
    fn calculate_total_size(&self, changes: &[FileChange]) -> u64 {
        changes.iter()
            .map(|change| change.file_size_bytes.unwrap_or(0))
            .sum()
    }

    /// Generate commit message
    async fn generate_commit_message(&self, options: &SyncOptions) -> UdsResult<String> {
        let timestamp = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S");
        let changes_count = self.change_detector.get_change_count().await?;
        
        let message = options.commit_message_template
            .replace("{timestamp}", &timestamp.to_string())
            .replace("{changes_count}", &changes_count.to_string())
            .replace("{branch}", &options.branch);
        
        Ok(message)
    }

    /// Get current Git status
    pub async fn get_status(&self) -> UdsResult<GitStatus> {
        self.git_sync.get_status().await
    }

    /// Get sync history
    pub async fn get_history(&self, limit: Option<usize>) -> UdsResult<Vec<GitCommit>> {
        self.git_sync.get_history(limit).await
    }

    #[test]
    fn test_sync_options_default() {
        let options = SyncOptions::default();
        assert!(options.auto_commit);
        assert!(!options.auto_push);
        assert!(options.auto_pull);
        assert!(options.include_untracked);
        assert!(!options.dry_run);
    }

    #[test]
    fn test_sync_status() {
        assert_eq!(SyncStatus::Success, SyncStatus::Success);
        assert_ne!(SyncStatus::Success, SyncStatus::Failed);
        assert_eq!(SyncStatus::NoChanges, SyncStatus::NoChanges);
    }

    #[test]
    fn test_sync_result_serialization() {
        let result = SyncResult {
            sync_id: "test-sync".to_string(),
            started_at: chrono::Utc::now(),
            completed_at: chrono::Utc::now(),
            duration_seconds: 60,
            git: None,
            changes: None,
            summary: SyncSummary {
                total_files: 10,
                synced_files: 8,
                skipped_files: 2,
                error_count: 0,
                status: SyncStatus::Success,
                estimated_time_remaining: None,
            },
            warnings: vec![],
            errors: vec![],
            synced_files: vec![],
            skipped_files: vec![],
        };

        let json = serde_json::to_string(&result).unwrap();
        let parsed: SyncResult = serde_json::from_str(&json).unwrap();
        assert_eq!(result.sync_id, parsed.sync_id);
        assert_eq!(result.summary.status, parsed.summary.status);
    }
}
