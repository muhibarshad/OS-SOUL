//! Intelligent change detection for UDS
//! 
//! This module provides change detection functionality for tracking file modifications,
//! comparing snapshots, and generating diffs. It integrates with Git for version control
//! and provides smart sync strategies to optimize performance.

use crate::error::{UdsError, UdsResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokio::fs;
use sha2::{Sha256, Digest};
use chrono::{DateTime, Utc};

/// Change type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ChangeType {
    /// File was added
    Added,
    /// File was modified
    Modified,
    /// File was deleted
    Deleted,
    /// File was renamed
    Renamed,
    /// File was copied
    Copied,
    /// File permissions changed
    PermissionsChanged,
    /// File content changed (detected by hash)
    ContentChanged,
}

/// File change information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChange {
    /// Change type
    pub change_type: ChangeType,
    
    /// Relative path from soul directory
    pub relative_path: String,
    
    /// Absolute path
    pub absolute_path: PathBuf,
    
    /// Previous SHA-256 hash (for modified files)
    pub previous_hash: Option<String>,
    
    /// Current SHA-256 hash
    pub current_hash: String,
    
    /// File size in bytes
    pub size_bytes: u64,
    
    /// Last modification time
    pub modified_time: DateTime<Utc>,
    
    /// File permissions (octal string)
    pub permissions: String,
    
    /// MIME type (if detectable)
    pub mime_type: Option<String>,
    
    /// Whether file is binary
    pub is_binary: bool,
    
    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

/// Change set containing all detected changes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeSet {
    /// Added files
    pub added: Vec<FileChange>,
    
    /// Modified files
    pub modified: Vec<FileChange>,
    
    /// Deleted files
    pub deleted: Vec<FileChange>,
    
    /// Packages that were added
    pub packages_added: Vec<String>,
    
    /// Packages that were removed
    pub packages_removed: ChangeSet,
    
    /// Total size of changes in bytes
    pub total_size_bytes: u64,
    
    /// When these changes were detected
    pub detected_at: DateTime<Udt>,
    
    /// Snapshot ID these changes belong to (if applicable)
    pub snapshot_id: Option<String>,
    
    /// Change detection duration in milliseconds
    pub duration_ms: u64,
    
    /// Any warnings or errors
    pub warnings: Vec<String>,
}

/// Diff information between two snapshots
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diff {
    /// Files added
    pub added: Vec<FileChange>,
    
    /// Files modified
    pub modified: Vec<FileChange>,
    
    /// Files deleted
    pub deleted: Vec<FileChange>,
    
    /// Package changes
    pub packages_added: Vec<String>,
    pub packages_removed: Vec<String>,
    
    /// Configuration changes
    pub config_changes: Vec<FileChange>,
    
    /// Total lines added/removed
    pub lines_added: u64,
    pub lines_removed: u64,
    
    /// Diff duration in milliseconds
    pub duration_ms: u64,
}

/// Change detection interface
pub struct ChangeDetector {
    soul_dir: PathBuf,
    hash_cache: HashMap<PathBuf, String>,
    cache_file: PathBuf,
}

impl ChangeDetector {
    /// Create a new change detector
    pub fn new(soul_dir: PathBuf) -> Self {
        let cache_file = soul_dir.join(".uds_hash_cache.json");
        
        Self {
            soul_dir,
            hash_cache: HashMap::new(),
            cache_file,
        }
    }

    /// Calculate SHA-256 hash of a file
    pub async fn calculate_hash(&mut self, file_path: &Path) -> UdsResult<String> {
        let content = fs::read(file_path).await
            .map_err(|e| UdsError::Io(format!("Failed to read file {}: {}", file_path.display(), e)))?;
        
        let mut hasher = Sha256::new();
        hasher.update(&content);
        let hash = format!("{:x}", hasher.finalize());
        
        // Cache the hash
        self.hash_cache.insert(file_path.to_path_buf(), hash.clone());
        
        Ok(hash)
    }

    /// Detect changes between current state and stored hashes
    pub async fn detect_changes(&mut self, snapshot_id: &str) -> UdsResult<ChangeSet> {
        let start_time = std::time::Instant::now();
        let mut changes = ChangeSet {
            added: Vec::new(),
            modified: Vec::new(),
            deleted: Vec::new(),
            packages_added: Vec::new(),
            packages_removed: Vec::new(),
            total_size_bytes: 0,
            detected_at: Utc::now(),
            snapshot_id: Some(snapshot_id.to_string()),
            duration_ms: 0,
            warnings: Vec::new(),
        };

        // Load previous hashes from cache or database
        let previous_hashes = self.load_previous_hashes(snapshot_id).await?;

        // Scan soul directory for changes
        let mut current_hashes = HashMap::new();
        
        if self.soul_dir.exists() {
            let mut entries = fs::read_dir(&self.soul_dir).await
                .map_err(|e| UdsError::Io(format!("Failed to read soul directory: {}", e)))?;

            while let Some(entry) = entries.next_entry().await
                .map_err(|e| Uds::Error::Io(format!("Failed to read directory entry: {}", e)))? {
                let entry_path = entry.path();
                
                if entry_path.is_file() {
                    match self.calculate_hash(&entry_path).await {
                        Ok(hash) => {
                            current_hashes.insert(entry_path, hash);
                        }
                        Err(e) => {
                            tracing::warn!("Failed to calculate hash for {}: {}", entry_path.display(), e);
                        }
                    }
                }
            }
        }

        // Compare hashes to detect changes
        for (path, current_hash) in &current_hashes {
            match previous_hashes.get(path) {
                Some(previous_hash) => {
                    if previous_hash != current_hash {
                        let metadata = fs::metadata(path).await
                            .map_err(|e| UdsError::Io(format!("Failed to get metadata: {}", e)))?;
                        
                        let file_change = FileChange {
                            change_type: if metadata.len() == 0 {
                                ChangeType::ContentChanged
                            } else {
                                ChangeType::Modified
                            },
                            relative_path: path.strip_prefix(&self.soul_dir)
                                .unwrap_or(path)
                                .to_string_lossy()
                                .to_string(),
                            absolute_path: path.clone(),
                            previous_hash: Some(previous_hash.clone()),
                            current_hash: current_hash.clone(),
                            size_bytes: metadata.len(),
                            modified_time: metadata.modified()
                                .map_err(|_| Utc::now()),
                            permissions: self.get_file_permissions(&metadata).await?,
                            mime_type: self.detect_mime_type(path).await.ok(),
                            is_binary: self.is_binary_file(path).await.ok(),
                            metadata: HashMap::new(),
                        };
                        
                        changes.modified.push(file_change);
                        changes.total_size_bytes += file_change.size_bytes;
                    }
                }
                None => {
                    // File was added
                    let metadata = fs::metadata(path).await
                        .map_err(|_| UdsError::Io(format!("Failed to get metadata: {}", e)))?;
                    
                    let file_change = FileChange {
                        change_type: ChangeType::Added,
                        relative_path: path.strip_prefix(&self.soul_dir)
                            .unwrap_or(path)
                            .to_string_lossy()
                            .to_string(),
                        absolute_path: path.clone(),
                        previous_hash: None,
                        current_hash: current_hash.clone(),
                        size_bytes: metadata.len(),
                        modified_time: metadata.modified()
                            .map_err(|_| Utc::now()),
                        permissions: self.get_file_permissions(&metadata).await?,
                        mime_type: self.detect_mime_type(path).await.ok(),
                        is_binary: self.is_binary_file(path).await.ok(),
                        metadata: HashMap::new(),
                    };
                    
                    changes.added.push(file_change);
                    changes.total_size_bytes += file_change.size_bytes;
                }
            }
        }

        // Find deleted files
        for (path, previous_hash) in &previous_hashes {
            if !current_hashes.contains_key(path) {
                let file_change = FileChange {
                    change_type: ChangeType::Deleted,
                    relative_path: path.strip_prefix(&self.soul_dir)
                        .unwrap_or(path)
                        .to_string_lossy()
                        .to_string(),
                    absolute_path: path.clone(),
                    previous_hash: Some(previous_hash.clone()),
                    current_hash: String::new(),
                    size_bytes: 0,
                    modified_time: Utc::now(),
                    permissions: "000".to_string(),
                    mime_type: None,
                    is_binary: false,
                    metadata: HashMap::new(),
                };
                
                changes.deleted.push(file_change);
            }
        }

        changes.duration_ms = start_time.elapsed().as_millis() as u64;

        // Save current hashes for next comparison
        self.save_current_hashes(&current_hashes, snapshot_id).await?;

        tracing::info!("Change detection completed: {} added, {} modified, {} deleted in {} ms", 
                      changes.added.len(), changes.modified.len(), changes.deleted.len(), changes.duration_ms);

        Ok(changes)
    }

    /// Generate diff between two snapshots
    pub async fn generate_diff(&self, snapshot1_id: &str, snapshot2_id: &str) -> UdsResult<Diff> {
        let start_time = std::time::Instant::now();
        
        tracing::info!("Generating diff between {} and {}", snapshot1_id, snapshot2_id);

        let changes1 = self.detect_changes(snapshot1_id).await?;
        let changes2 = self.detect_changes(snapshot2_id).await?;

        // Create diff
        let mut diff = Diff {
            added: Vec::new(),
            modified: Vec::new(),
            deleted: Vec::new(),
            packages_added: Vec::new(),
            packages_removed: Vec::new(),
            config_changes: Vec::new(),
            lines_added: 0,
            lines_removed: 0,
            duration_ms: start_time.elapsed().as_millis() as u64,
        };

        // Process changes
        let mut added_files = std::collections::HashSet::new();
        let mut deleted_files = std::collections::HashSet::new();

        // Find added files
        for change in &changes1.added {
            added_files.insert(&change.relative_path);
            diff.added.push(change.clone());
        }

        // Find deleted files
        for change in &changes1.deleted {
            deleted_files.insert(&change.relative_path);
            diff.deleted.push(change.clone());
        }

        // Find modified files
        for change in &changes1.modified {
            if !added_files.contains(&change.relative_path) {
                diff.modified.push(change.clone());
            }
        }

        // Find files that were added in snapshot2 but not in snapshot1
        for change in &changes2.added {
            if !added_files.contains(&change.relative_path) {
                diff.added.push(change.clone());
            }
        }

        // Find files that were deleted in snapshot2 but exist in snapshot1
        for change in &changes2.deleted {
            if !deleted_files.contains(&change.relative_path) {
                diff.deleted.push(change.clone());
            }
        }

        // Calculate line changes (simplified)
        for change in &diff.modified {
            if let Some(previous_hash) = &change.previous_hash {
                if let (Some(content)) = self.get_file_content(&change.absolute_path).await.ok() {
                    let lines_added = content.lines().count();
                    let old_content = self.get_file_content_from_hash(previous_hash).await.ok();
                    let old_lines = old_content.lines().count();
                    diff.lines_added += (lines_added.saturating_sub(old_lines) as i64).max(0) as u64;
                }
            }
        }

        diff.duration_ms = start_time.elapsed().as_millis() as u64;

        tracing::debug!("Diff generated: {} added, {} modified, {} deleted in {} ms", 
                      diff.added.len(), diff.modified.len(), diff.deleted.len(), diff.duration_ms);

        Ok(diff)
    }

    /// Get file content from hash
    async fn get_file_content_from_hash(&self, hash: &str) -> UdsResult<String> {
        // This would typically query a database for the content
        // For now, return an error
        Err(UdsError::Capture("File content from hash not implemented".to_string()))
    }

    /// Get file content
    async fn get_file_content(&self, file_path: &Path) -> UdsResult<String> {
        fs::read(file_path).await
            .map_err(|e| UdsError::FileAccess(format!("Failed to read file: {}", e)))
            .map(|content| String::from_utf8_lossy(&content))
    }

    /// Load previous hashes from storage
    async fn load_previous_hashes(&self, snapshot_id: &str) -> UdsResult<HashMap<PathBuf, String>> {
        // This would typically query a database for stored hashes
        // For now, try to load from cache file
        let cache_file = self.cache_file;
        
        if !cache_file.exists() {
            return Ok(HashMap::new());
        }

        let content = fs::read(&cache_file).await
            .map_err(|e| UdsError::Io(format!("Failed to load hash cache: {}", e)))?;
        
        let cache: HashMap<PathBuf, String> = serde_json::from_str(&content)
            .map_err(|e| UdsError::Serialization(format!("Failed to parse hash cache: {}", e)))?;
        
        Ok(cache)
    }

    /// Save current hashes to storage
    async fn save_current_hashes(&self, hashes: &HashMap<PathBuf, String>, snapshot_id: &str) -> UdsResult<()> {
        let cache_file = self.cache_file;
        
        let content = serde_json::to_string(&hashes)
            .map_err(|e| UdsError::Serialization(format!("Failed to serialize hash cache: {}", e)))?;
        
        fs::write(&cache_file, content).await
            .map_err(|e| Uds::Error::Io(format!("Failed to write hash cache: {}", e)))?;
        
        tracing::debug!("Saved {} hashes for snapshot {}", hashes.len(), snapshot_id);
        Ok(())
    }

    /// Detect if a file is binary
    async fn is_binary_file(&self, path: &Path) -> UdsResult<bool> {
        let output = tokio::process::Command::new("file")
            .args(["--brief", "--mime-type", path.to_str().unwrap_or("")])
            .output()
            .await;
        
        match output {
            Ok(result) => {
                let stdout = String::from_utf8_lossy(&result.stdout);
                Ok(stdout.starts_with("application/") || stdout.contains("binary"))
            }
            Err(_) => {
                // Fallback: check for null bytes
                let mut file = fs::File::open(path).await
                    .map_err(|_| UdsError::FileAccess(format!("Failed to open file: {}", e)))?;
                
                let mut buffer = [0u8; 1024];
                use tokio::io::AsyncReadExt;
                let bytes_read = file.read(&mut buffer).await
                    .map_err(|_| UdsError::Io(format!("Failed to read file: {}", e)))?;
                
                Ok(buffer[..bytes_read].contains(&0))
            }
        }
    }

    /// Detect MIME type of a file
    async fn detect_mime_type(&self, path: &Path) -> UdsResult<String> {
        let output = tokio::process::Command::new("file")
            .args(["--brief", "--mime-type", path.to_str().unwrap_or("")])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to detect MIME type: {}", e)))?;
        
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// Get file permissions as octal string
    async fn get_file_permissions(&self, metadata: &tokio::fs::Metadata) -> UdsResult<String> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            Ok(format!("{:o}", metadata.permissions().mode() & 0o777))
        }
        #[cfg(not(unix))]
        {
            Ok("default".to_string())
        }
    }

    /// Get the soul directory
    pub fn soul_dir(&self) -> &PathBuf {
        &self.soul_dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use std::path::PathBuf;

    #[tokio::test]
    async fn test_change_detector_creation() {
        let temp_dir = tempdir().unwrap();
        let soul_dir = temp_dir.path().join("soul");
        let detector = ChangeDetector::new(soul_dir);
        
        assert_eq!(detector.soul_dir, soul_dir);
        assert!(detector.hash_cache.is_empty());
    }

    #[tokio::test]
    async fn test_hash_calculation() {
        let temp_dir = tempdir().unwrap();
        let detector = ChangeDetector::new(temp_dir.path().join("soul"));
        
        // Create a test file
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "test content").await.unwrap();
        
        let hash = detector.calculate_hash(&test_file).await.unwrap();
        assert!(!hash.is_empty());
        assert_eq!(hash.len(), 40); // SHA-256 hash length
    }

    #[tokio::test]
    async fn test_change_detection() {
        let temp_dir = tempdir().unwrap();
        let soul_dir = temp_dir.path().join("soul");
        let mut detector = ChangeDetector::new(soul_dir);
        
        // Create initial state
        let file1 = soul_dir.join("file1.txt");
        let file2 = soul_dir.join("file2.txt");
        
        fs::write(&file1, "content1").await.unwrap();
        fs::write(&file2, "content2").await.unwrap();
        
        // Detect changes
        let changes1 = detector.detect_changes("snapshot1").await.unwrap();
        assert_eq!(changes1.added.len(), 2);
        
        // Modify a file
        fs::write(&file1, "content1-modified").await.unwrap();
        
        let changes2 = detector.detect_changes("snapshot2").await.unwrap();
        assert_eq!(changes2.modified.len(), 1);
        assert_eq!(changes2.added.len(), 2); // file2 still there
        assert_eq!(changes2.modified.len(), 1); // file1 modified
    }

    #[test]
    fn test_file_change_serialization() {
        let change = FileChange {
            change_type: ChangeType::Modified,
            relative_path: "test.txt".to_string(),
            absolute_path: PathBuf::from("/test/test.txt"),
            previous_hash: Some("old_hash".to_string()),
            current_hash: "new_hash".to_string(),
            size_bytes: 1024,
            modified_time: chrono::Utc::now(),
            permissions: "644".to_string(),
            mime_type: Some("text/plain".to_string()),
            is_binary: false,
            metadata: HashMap::new(),
        };

        let json = serde_json::to_string(&change).unwrap();
        let parsed: FileChange = serde_json::from_str(&json).unwrap();
        assert_eq!(change.change_type, parsed.change_type);
        assert_eq!(change.relative_path, parsed.relative_path);
        assert_eq!(change.current_hash, parsed.current_hash);
    }

    #[test]
    fn test_change_set_serialization() {
        let change_set = ChangeSet {
            added: vec![],
            modified: vec![],
            deleted: vec![],
            packages_added: vec!["package1".to_string()],
            packages_removed: vec!["package2".to_string()],
            total_size_bytes: 1024,
            detected_at: chrono::Utc::now(),
            snapshot_id: Some("test-snapshot".to_string()),
            duration_ms: 100,
            warnings: vec![],
        };

        let json = serde_json::to_string(&change_set).unwrap();
        let parsed: ChangeSet = serde_json::from_str(&json).unwrap();
        assert_eq!(change_set.total_size_bytes, parsed.total_size_bytes);
        assert_eq!(change_set.packages_added, parsed.packages_added);
    }

    #[test]
    fn test_diff_generation() {
        let temp_dir = temp_dir().unwrap();
        let soul_dir = temp_dir.path().join("soul");
        let detector = ChangeDetector::new(soul_dir);
        
        // Create test files
        let file1 = soul_dir.join("file1.txt");
        let file2 = soul_dir.join("file2.txt");
        
        fs::write(&file1, "content1").await.unwrap();
        fs::write(&file2, "content2").await.unwrap();
        
        // Create first snapshot
        let changes1 = detector.detect_changes("snapshot1").await.unwrap();
        
        // Modify files
        fs::write(&file1, "content1-modified").await.unwrap();
        fs::remove_file(&file2).await.unwrap();
        
        // Create second snapshot
        let changes2 = detector.detect_changes("snapshot2").await.unwrap();
        
        // Generate diff
        let diff = detector.generate_diff("snapshot1", "snapshot2").await.unwrap();
        
        assert_eq!(diff.added.len(), 0);
        assert_eq!(diff.modified.len(), 1);
        assert_eq!(diff.deleted.len(), 1);
    }
}
