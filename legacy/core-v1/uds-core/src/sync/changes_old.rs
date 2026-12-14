//! Change detection functionality for UDS
//! 
//! This module provides file system change detection using SHA-256 hashing
//! to track modifications, additions, and deletions.

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use tokio::fs;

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
    /// File is untracked
    Untracked,
}

/// File change information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChange {
    /// File path (relative to sync directory)
    pub path: PathBuf,
    
    /// Type of change
    pub change_type: ChangeType,
    
    /// Previous SHA-256 hash (if applicable)
    pub previous_hash: Option<String>,
    
    /// Current SHA-256 hash
    pub current_hash: Option<String>,
    
    /// File size in bytes
    pub file_size_bytes: Option<u64>,
    
    /// Last modification time
    pub modified_time: Option<chrono::DateTime<chrono::Utc>>,
    
    /// Whether file is binary
    pub is_binary: bool,
    
    /// File permissions (octal string)
    pub permissions: Option<String>,
    
    /// MIME type (if applicable)
    pub mime_type: Option<String>,
}

/// Change summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeSummary {
    /// Total number of changes
    pub total_changes: usize,
    
    /// Changes by type
    pub changes_by_type: HashMap<ChangeType, usize>,
    
    /// Total size of changed files (bytes)
    pub total_size_bytes: u64,
    
    /// Most recent change time
    pub latest_change: Option<chrono::DateTime<chrono::Utc>>,
    
    /// Files with most changes
    pub most_changed_files: Vec<PathBuf>,
}

/// Change detector interface
pub struct ChangeDetector {
    config: UdsConfig,
    cache_path: PathBuf,
}

impl ChangeDetector {
    /// Create a new change detector instance
    pub fn new(config: UdsConfig) -> Self {
        let cache_path = config.cache_directory.join("file_hashes.json");
        Self { config, cache_path }
    }

    /// Detect changes in the specified directory
    pub async fn detect_changes(
        &self,
        directory: &Path,
        include_patterns: &[String],
        exclude_patterns: &[String],
        max_file_size: u64,
    ) -> UdsResult<Vec<FileChange>> {
        tracing::info!("Detecting changes in directory: {}", directory.display());

        // Load previous file hashes
        let previous_hashes = self.load_file_hashes().await?;
        
        // Scan current files
        let current_hashes = self.scan_directory(directory, include_patterns, exclude_patterns, max_file_size).await?;
        
        // Compare and detect changes
        let changes = self.compare_hashes(previous_hashes, current_hashes).await?;
        
        // Save current hashes for next comparison
        self.save_file_hashes(&current_hashes).await?;
        
        tracing::info!("Detected {} changes", changes.len());
        Ok(changes)
    }

    /// Load previous file hashes from cache
    async fn load_file_hashes(&self) -> UdsResult<HashMap<PathBuf, FileHashInfo>> {
        if !self.cache_path.exists() {
            return Ok(HashMap::new());
        }

        let content = fs::read_to_string(&self.cache_path).await
            .map_err(|e| UdsError::Io(format!("Failed to read hash cache: {}", e)))?;

        serde_json::from_str(&content)
            .map_err(|e| UdsError::Serialization(format!("Failed to parse hash cache: {}", e)))
    }

    /// Save file hashes to cache
    async fn save_file_hashes(&self, hashes: &HashMap<PathBuf, FileHashInfo>) -> UdsResult<()> {
        let cache_dir = self.cache_path.parent().unwrap();
        fs::create_dir_all(cache_dir).await
            .map_err(|e| UdsError::Io(format!("Failed to create cache directory: {}", e)))?;

        let json = serde_json::to_string_pretty(hashes)
            .map_err(|e| UdsError::Serialization(format!("Failed to serialize hashes: {}", e)))?;

        fs::write(&self.cache_path, json).await
            .map_err(|e| UdsError::Io(format!("Failed to write hash cache: {}", e)))?;

        Ok(())
    }

    /// Scan directory and calculate file hashes
    async fn scan_directory(
        &self,
        directory: &Path,
        include_patterns: &[String],
        exclude_patterns: &[String],
        max_file_size: u64,
    ) -> UdsResult<HashMap<PathBuf, FileHashInfo>> {
        let mut hashes = HashMap::new();

        for entry in WalkDir::new(directory)
            .follow_links(false)
            .max_depth(10)
            .into_iter()
            .filter_entry(|e| self.should_include_file(e, directory, include_patterns, exclude_patterns))
        {
            let entry = entry.map_err(|e| UdsError::Io(format!("Failed to read directory entry: {}", e)))?;
            let path = entry.path();

            if path.is_file() {
                if let Ok(hash_info) = self.calculate_file_hash(path).await {
                    // Skip files that are too large
                    if let Some(size) = hash_info.size_bytes {
                        if size > max_file_size {
                            tracing::debug!("Skipping large file: {} ({} bytes)", path.display(), size);
                            continue;
                        }
                    }
                    
                    let relative_path = path.strip_prefix(directory)
                        .map_err(|e| UdsError::Path(format!("Failed to get relative path: {}", e)))?
                        .to_path_buf();
                    
                    hashes.insert(relative_path, hash_info);
                }
            }
        }

        Ok(hashes)
    }

    /// Check if a file should be included in the scan
    fn should_include_file(
        &self,
        entry: &walkdir::DirEntry,
        base_dir: &Path,
        include_patterns: &[String],
        exclude_patterns: &[String],
    ) -> bool {
        let path = entry.path();
        let relative_path = path.strip_prefix(base_dir).unwrap_or(path);
        let path_str = relative_path.to_string_lossy();

        // Check exclude patterns
        for pattern in exclude_patterns {
            if path_str.contains(pattern) {
                return false;
            }
        }

        // Check include patterns
        if !include_patterns.is_empty() {
            let included = include_patterns.iter().any(|pattern| {
                path_str.contains(pattern) || 
                self.glob_match(pattern, &path_str)
            });
            if !included {
                return false;
            }
        }

        // Skip hidden files and directories (except dotfiles)
        if let Some(name) = path.file_name() {
            let name_str = name.to_string_lossy();
            if name_str.starts_with('.') && !name_str.starts_with('.') {
                return false;
            }
        }

        true
    }

    /// Simple glob pattern matching
    fn glob_match(&self, pattern: &str, text: &str) -> bool {
        // Very basic glob matching - could be enhanced
        if pattern.contains('*') {
            let pattern_parts: Vec<&str> = pattern.split('*').collect();
            let mut text_pos = 0;
            
            for (i, part) in pattern_parts.iter().enumerate() {
                if part.is_empty() {
                    continue;
                }
                
                if let Some(pos) = text[text_pos..].find(part) {
                    text_pos += pos + part.len();
                } else {
                    return false;
                }
                
                // Handle last part differently
                if i == pattern_parts.len() - 1 && !pattern.ends_with('*') {
                    return text_pos == text.len();
                }
            }
            
            true
        } else {
            text.contains(pattern)
        }
    }

    /// Calculate SHA-256 hash and file information
    async fn calculate_file_hash(&self, path: &Path) -> UdsResult<FileHashInfo> {
        let metadata = fs::metadata(path).await
            .map_err(|e| UdsError::Io(format!("Failed to read file metadata: {}", e)))?;

        let content = fs::read(path).await
            .map_err(|e| UdsError::Io(format!("Failed to read file: {}", e)))?;

        let mut hasher = Sha256::new();
        hasher.update(&content);
        let hash = format!("{:x}", hasher.finalize());

        let modified_time = metadata.modified()
            .map_err(|e| UdsError::Io(format!("Failed to get modification time: {}", e)))?
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| UdsError::Io(format!("Invalid modification time: {}", e)))?;

        let modified_time = chrono::DateTime::from_timestamp(modified_time.as_secs() as i64, modified_time.subsec_nanos());

        let is_binary = content.contains(&0u8);
        let mime_type = self.guess_mime_type(path, &content);

        let permissions = #[cfg(unix)] {
            use std::os::unix::fs::PermissionsExt;
            Some(format!("{:o}", metadata.permissions().mode() & 0o777))
        };
        #[cfg(not(unix))] {
            None
        };

        Ok(FileHashInfo {
            hash,
            size_bytes: Some(metadata.len()),
            modified_time: modified_time.unwrap_or_else(|| chrono::Utc::now()),
            is_binary,
            mime_type,
            permissions,
        })
    }

    /// Guess MIME type based on file extension and content
    fn guess_mime_type(&self, path: &Path, content: &[u8]) -> Option<String> {
        if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
            match extension.to_lowercase().as_str() {
                "json" => Some("application/json".to_string()),
                "yaml" | "yml" => Some("application/x-yaml".to_string()),
                "toml" => Some("application/toml".to_string()),
                "xml" => Some("application/xml".to_string()),
                "conf" | "config" => Some("text/plain".to_string()),
                "sh" => Some("application/x-sh".to_string()),
                "py" => Some("text/x-python".to_string()),
                "js" => Some("application/javascript".to_string()),
                "ts" => Some("application/typescript".to_string()),
                "rs" => Some("text/x-rust".to_string()),
                "md" => Some("text/markdown".to_string()),
                "txt" => Some("text/plain".to_string()),
                _ => None,
            }
        } else {
            // Try to detect based on content
            if content.starts_with(b"{") || content.starts_with(b"[") {
                Some("application/json".to_string())
            } else if content.iter().take(100).any(|&b| b == 0) {
                Some("application/octet-stream".to_string())
            } else {
                Some("text/plain".to_string())
            }
        }
    }

    /// Compare previous and current hashes to detect changes
    async fn compare_hashes(
        &self,
        previous: HashMap<PathBuf, FileHashInfo>,
        current: HashMap<PathBuf, FileHashInfo>,
    ) -> UdsResult<Vec<FileChange>> {
        let mut changes = Vec::new();

        // Find added and modified files
        for (path, current_info) in current {
            match previous.get(&path) {
                Some(previous_info) => {
                    if previous_info.hash != current_info.hash {
                        changes.push(FileChange {
                            path,
                            change_type: ChangeType::Modified,
                            previous_hash: Some(previous_info.hash.clone()),
                            current_hash: Some(current_info.hash),
                            file_size_bytes: current_info.size_bytes,
                            modified_time: Some(current_info.modified_time),
                            is_binary: current_info.is_binary,
                            permissions: current_info.permissions.clone(),
                            mime_type: current_info.mime_type.clone(),
                        });
                    }
                }
                None => {
                    changes.push(FileChange {
                        path,
                        change_type: ChangeType::Added,
                        previous_hash: None,
                        current_hash: Some(current_info.hash),
                        file_size_bytes: current_info.size_bytes,
                        modified_time: Some(current_info.modified_time),
                        is_binary: current_info.is_binary,
                        permissions: current_info.permissions.clone(),
                        mime_type: current_info.mime_type.clone(),
                    });
                }
            }
        }

        // Find deleted files
        for (path, previous_info) in previous {
            if !current.contains_key(&path) {
                changes.push(FileChange {
                    path,
                    change_type: ChangeType::Deleted,
                    previous_hash: Some(previous_info.hash),
                    current_hash: None,
                    file_size_bytes: previous_info.size_bytes,
                    modified_time: Some(previous_info.modified_time),
                    is_binary: previous_info.is_binary,
                    permissions: previous_info.permissions,
                    mime_type: previous_info.mime_type,
                });
            }
        }

        // Sort changes by path and type
        changes.sort_by(|a, b| {
            a.path.cmp(&b.path)
                .then_with(|| self.change_type_priority(&a.change_type).cmp(&self.change_type_priority(&b.change_type)))
        });

        Ok(changes)
    }

    /// Get priority for change type (for sorting)
    fn change_type_priority(&self, change_type: &ChangeType) -> u8 {
        match change_type {
            ChangeType::Deleted => 0,
            ChangeType::Added => 1,
            ChangeType::Modified => 2,
            ChangeType::Renamed => 3,
            ChangeType::Copied => 4,
            ChangeType::Untracked => 5,
        }
    }

    /// Get change count
    pub async fn get_change_count(&self) -> UdsResult<usize> {
        let current_hashes = self.load_file_hashes().await?;
        Ok(current_hashes.len())
    }

    /// Get change summary
    pub async fn get_change_summary(&self, changes: &[FileChange]) -> UdsResult<ChangeSummary> {
        let mut changes_by_type = HashMap::new();
        let mut total_size = 0u64;
        let mut latest_change = None;

        for change in changes {
            *changes_by_type.entry(change.change_type.clone()).or_insert(0) += 1;
            
            if let Some(size) = change.file_size_bytes {
                total_size += size;
            }
            
            if let Some(modified_time) = change.modified_time {
                if latest_change.is_none() || modified_time > latest_change.unwrap() {
                    latest_change = Some(modified_time);
                }
            }
        }

        // Find most changed files (simplified - just return changed files)
        let most_changed_files = changes.iter()
            .filter(|c| matches!(c.change_type, ChangeType::Modified))
            .map(|c| c.path.clone())
            .take(10)
            .collect();

        Ok(ChangeSummary {
            total_changes: changes.len(),
            changes_by_type,
            total_size_bytes: total_size,
            latest_change,
            most_changed_files,
        })
    }

    /// Clear the hash cache
    pub async fn clear_cache(&self) -> UdsResult<()> {
        if self.cache_path.exists() {
            fs::remove_file(&self.cache_path).await
                .map_err(|e| UdsError::Io(format!("Failed to remove cache file: {}", e)))?;
        }
        Ok(())
    }
}

/// File hash information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHashInfo {
    /// SHA-256 hash
    pub hash: String,
    
    /// File size in bytes
    pub size_bytes: Option<u64>,
    
    /// Last modification time
    pub modified_time: chrono::DateTime<chrono::Utc>,
    
    /// Whether file is binary
    pub is_binary: bool,
    
    /// MIME type
    pub mime_type: Option<String>,
    
    /// File permissions
    pub permissions: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_change_type() {
        assert_eq!(ChangeType::Added, ChangeType::Added);
        assert_ne!(ChangeType::Added, ChangeType::Modified);
    }

    #[test]
    fn test_file_change_serialization() {
        let change = FileChange {
            path: PathBuf::from("test.txt"),
            change_type: ChangeType::Added,
            previous_hash: None,
            current_hash: Some("abc123".to_string()),
            file_size_bytes: Some(1024),
            modified_time: Some(chrono::Utc::now()),
            is_binary: false,
            permissions: Some("644".to_string()),
            mime_type: Some("text/plain".to_string()),
        };

        let json = serde_json::to_string(&change).unwrap();
        let parsed: FileChange = serde_json::from_str(&json).unwrap();
        assert_eq!(change.path, parsed.path);
        assert_eq!(change.change_type, parsed.change_type);
    }

    #[test]
    fn test_change_detector_creation() {
        let config = UdsConfig::default();
        let detector = ChangeDetector::new(config);
        // Should not panic
    }

    #[test]
    fn test_glob_match() {
        let config = UdsConfig::default();
        let detector = ChangeDetector::new(config);
        
        assert!(detector.glob_match("*.txt", "test.txt"));
        assert!(detector.glob_match("config/*", "config/app.conf"));
        assert!(!detector.glob_match("*.txt", "test.rs"));
    }
}
