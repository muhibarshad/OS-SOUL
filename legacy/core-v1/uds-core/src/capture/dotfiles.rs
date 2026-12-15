//! Dotfile capture functionality for UDS
//! 
//! This module handles capturing user dotfiles and configuration files,
//! with support for pattern matching, size limits, and symbolic link handling.

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use std::path::{Path, PathBuf};
use walkdir::{WalkDir, DirEntry};
use regex::Regex;
use tokio::fs;

/// Dotfile information structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DotfileInfo {
    /// Relative path from home directory
    pub relative_path: String,
    
    /// Absolute path to the file
    pub absolute_path: PathBuf,
    
    /// File size in bytes
    pub size_bytes: u64,
    
    /// SHA-256 hash of the file content
    pub sha256_hash: String,
    
    /// File permissions (octal)
    pub permissions: String,
    
    /// Whether this is a symbolic link
    pub is_symlink: bool,
    
    /// Target path if this is a symbolic link
    pub symlink_target: Option<PathBuf>,
    
    /// Last modification time
    pub modified_time: chrono::DateTime<chrono::Utc>,
    
    /// File type (file, directory, symlink)
    pub file_type: String,
    
    /// MIME type if applicable
    pub mime_type: Option<String>,
    
    /// Whether the file is binary
    pub is_binary: bool,
    
    /// First few lines of text content (for text files)
    pub preview: Option<String>,
    
    /// Tags or categories for this dotfile
    pub tags: Vec<String>,
    
    /// Whether this file should be encrypted
    pub encrypt: bool,
    
    /// Priority for restoration (higher = more important)
    pub priority: u8,
}

/// Dotfile capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DotfileCaptureResult {
    /// Number of dotfiles captured
    pub file_count: usize,
    
    /// Total size of captured files (bytes)
    pub total_size_bytes: u64,
    
    /// List of captured files
    pub files: Vec<DotfileInfo>,
    
    /// Capture duration in milliseconds
    pub duration_ms: u64,
    
    /// Output directory
    pub output_directory: PathBuf,
}

/// Dotfile capture interface
pub struct DotfileCapture {
    config: UdsConfig,
}

impl DotfileCapture {
    /// Create a new dotfile capture instance
    pub fn new(config: UdsConfig) -> Self {
        Self { config }
    }

    /// Capture dotfiles based on include/exclude patterns
    pub async fn capture(
        &self,
        include_patterns: &[String],
        exclude_patterns: &[String],
        max_file_size: u64,
        follow_symlinks: bool,
    ) -> UdsResult<DotfileCaptureResult> {
        let start_time = std::time::Instant::now();
        let home_dir = dirs::home_dir().ok_or_else(|| UdsError::Capture("Could not determine home directory".to_string()))?;
        
        tracing::info!("Starting dotfile capture from {}", home_dir.display());

        // Compile patterns
        let include_regexes = self.compile_patterns(include_patterns)?;
        let exclude_regexes = self.compile_patterns(exclude_patterns)?;

        // Create output directory
        let output_dir = self.config.data_directory.join("dotfiles");
        fs::create_dir_all(&output_dir).await
            .map_err(|e| UdsError::Io(format!("Failed to create output directory: {}", e)))?;

        let mut files = Vec::new();
        let mut total_size = 0u64;

        // Walk through home directory
        for entry in WalkDir::new(&home_dir)
            .follow_links(follow_symlinks)
            .max_depth(10) // Limit depth to avoid infinite loops
            .into_iter()
            .filter_entry(|e| self.should_include_entry(e, &home_dir, &include_regexes, &exclude_regexes))
        {
            let entry = entry.map_err(|e| UdsError::Io(format!("Failed to read directory entry: {}", e)))?;
            
            if let Ok(dotfile_info) = self.process_entry(&entry, &home_dir, max_file_size).await {
                total_size += dotfile_info.size_bytes;
                files.push(dotfile_info);
            }
        }

        // Sort files by priority and path
        files.sort_by(|a, b| {
            b.priority.cmp(&a.priority)
                .then_with(|| a.relative_path.cmp(&b.relative_path))
        });

        // Save metadata
        self.save_dotfile_metadata(&files, &output_dir).await?;

        let duration = start_time.elapsed().as_millis() as u64;

        tracing::info!("Captured {} dotfiles ({} bytes) in {} ms", files.len(), total_size, duration);

        Ok(DotfileCaptureResult {
            file_count: files.len(),
            total_size_bytes: total_size,
            files,
            duration_ms: duration,
            output_directory: output_dir,
        })
    }

    /// Compile regex patterns from glob patterns
    fn compile_patterns(&self, patterns: &[String]) -> UdsResult<Vec<Regex>> {
        let mut regexes = Vec::new();
        
        for pattern in patterns {
            let regex_str = self.glob_to_regex(pattern)?;
            let regex = Regex::new(&regex_str)
                .map_err(|e| UdsError::Capture(format!("Invalid regex pattern '{}': {}", regex_str, e)))?;
            regexes.push(regex);
        }
        
        Ok(regexes)
    }

    /// Convert glob pattern to regex
    fn glob_to_regex(&self, pattern: &str) -> UdsResult<String> {
        let mut regex = String::new();
        regex.push('^');
        
        let mut chars = pattern.chars().peekable();
        while let Some(ch) = chars.next() {
            match ch {
                '*' => {
                    if chars.peek() == Some(&'*') {
                        // ** matches any number of directories
                        chars.next(); // consume second *
                        regex.push_str(".*");
                    } else {
                        // * matches any number of characters except /
                        regex.push_str("[^/]*");
                    }
                }
                '?' => {
                    regex.push_str("[^/]");
                }
                '.' | '+' | '(' | ')' | '[' | ']' | '{' | '}' | '|' | '^' | '$' | '\\' => {
                    regex.push('\\');
                    regex.push(ch);
                }
                _ => {
                    regex.push(ch);
                }
            }
        }
        
        regex.push('$');
        Ok(regex)
    }

    /// Check if a directory entry should be included
    fn should_include_entry(
        &self,
        entry: &DirEntry,
        home_dir: &Path,
        include_regexes: &[Regex],
        exclude_regexes: &[Regex],
    ) -> bool {
        let path = entry.path();
        let relative_path = path.strip_prefix(home_dir).unwrap_or(path);
        let path_str = relative_path.to_string_lossy();

        // Skip hidden directories that are likely caches
        if path.is_dir() {
            let dir_name = path.file_name()
                .map(|n| n.to_string_lossy())
                .unwrap_or_default();
            
            if dir_name.starts_with('.') && (dir_name.contains("cache") || dir_name.contains("tmp")) {
                return false;
            }
        }

        // Check include patterns
        if !include_regexes.is_empty() {
            let included = include_regexes.iter().any(|regex| regex.is_match(&path_str));
            if !included {
                return false;
            }
        }

        // Check exclude patterns
        let excluded = exclude_regexes.iter().any(|regex| regex.is_match(&path_str));
        !excluded
    }

    /// Process a single directory entry
    async fn process_entry(
        &self,
        entry: &DirEntry,
        home_dir: &Path,
        max_file_size: u64,
    ) -> UdsResult<DotfileInfo> {
        let path = entry.path();
        let metadata = entry.metadata()
            .map_err(|e| UdsError::Io(format!("Failed to read metadata for {}: {}", path.display(), e)))?;

        // Skip files that are too large
        if metadata.is_file() && metadata.len() > max_file_size {
            tracing::debug!("Skipping large file: {} ({} bytes)", path.display(), metadata.len());
            return Err(UdsError::Capture("File too large".to_string()));
        }

        let relative_path = path.strip_prefix(home_dir)
            .map_err(|e| UdsError::Path(format!("Failed to get relative path: {}", e)))?
            .to_string_lossy()
            .to_string();

        let file_type = if metadata.is_file() {
            "file".to_string()
        } else if metadata.is_dir() {
            "directory".to_string()
        } else if metadata.is_symlink() {
            "symlink".to_string()
        } else {
            "other".to_string()
        };

        let modified_time = metadata.modified()
            .map_err(|e| UdsError::Io(format!("Failed to get modification time: {}", e)))?
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| UdsError::Io(format!("Invalid modification time: {}", e)))?;

        let modified_time = chrono::DateTime::from_timestamp(modified_time.as_secs() as i64, modified_time.subsec_nanos());

        let permissions = format!("{:o}", metadata.permissions().mode() & 0o777);

        let mut dotfile_info = DotfileInfo {
            relative_path: relative_path.clone(),
            absolute_path: path.to_path_buf(),
            size_bytes: metadata.len(),
            sha256_hash: String::new(),
            permissions,
            is_symlink: metadata.is_symlink(),
            symlink_target: None,
            modified_time: modified_time.unwrap_or_else(|| chrono::Utc::now()),
            file_type,
            mime_type: None,
            is_binary: false,
            preview: None,
            tags: self.categorize_dotfile(&relative_path),
            encrypt: self.should_encrypt(&relative_path),
            priority: self.calculate_priority(&relative_path),
        };

        // Handle symbolic links
        if metadata.is_symlink() {
            if let Ok(target) = std::fs::read_link(path) {
                dotfile_info.symlink_target = Some(target);
            }
        }

        // Calculate hash for regular files
        if metadata.is_file() {
            if let Ok(hash) = self.calculate_file_hash(path).await {
                dotfile_info.sha256_hash = hash;
            }

            // Determine if file is binary and get preview
            if let Ok((is_binary, preview, mime_type)) = self.analyze_file_content(path).await {
                dotfile_info.is_binary = is_binary;
                dotfile_info.preview = preview;
                dotfile_info.mime_type = mime_type;
            }
        }

        Ok(dotfile_info)
    }

    /// Calculate SHA-256 hash of a file
    async fn calculate_file_hash(&self, path: &Path) -> UdsResult<String> {
        let content = fs::read(path).await
            .map_err(|e| UdsError::Io(format!("Failed to read file {}: {}", path.display(), e)))?;
        
        let mut hasher = Sha256::new();
        hasher.update(&content);
        Ok(format!("{:x}", hasher.finalize()))
    }

    /// Analyze file content to determine if it's binary and get preview
    async fn analyze_file_content(&self, path: &Path) -> UdsResult<(bool, Option<String>, Option<String>)> {
        let content = fs::read(path).await
            .map_err(|e| UdsError::Io(format!("Failed to read file {}: {}", path.display(), e)))?;

        // Check if file is binary (contains null bytes)
        let is_binary = content.contains(&0u8);

        // Get MIME type (simplified version)
        let mime_type = self.guess_mime_type(path, &content);

        // Get preview for text files
        let preview = if !is_binary && content.len() <= 4096 {
            String::from_utf8_lossy(&content)
                .lines()
                .take(5)
                .collect::<Vec<_>>()
                .join("\n")
                .into()
        } else {
            None
        };

        Ok((is_binary, preview, mime_type))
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

    /// Categorize dotfile based on path
    fn categorize_dotfile(&self, path: &str) -> Vec<String> {
        let mut tags = Vec::new();

        // Configuration files
        if path.contains("config") || path.ends_with(".conf") || path.ends_with(".config") {
            tags.push("config".to_string());
        }

        // Shell configuration
        if path.contains(".bash") || path.contains(".zsh") || path.contains(".fish") {
            tags.push("shell".to_string());
        }

        // Editor configuration
        if path.contains(".vim") || path.contains(".emacs") || path.contains("vscode") {
            tags.push("editor".to_string());
        }

        // Git configuration
        if path.contains(".git") {
            tags.push("git".to_string());
        }

        // SSH configuration
        if path.contains(".ssh") {
            tags.push("ssh".to_string());
            tags.push("security".to_string());
        }

        // GPG configuration
        if path.contains(".gnupg") {
            tags.push("gpg".to_string());
            tags.push("security".to_string());
        }

        // Development tools
        if path.contains("cargo") || path.contains("npm") || path.contains("pip") {
            tags.push("development".to_string());
        }

        // Desktop environment
        if path.contains(".gnome") || path.contains(".kde") || path.contains(".xfce") {
            tags.push("desktop".to_string());
        }

        // Application data
        if path.contains(".local/share") {
            tags.push("application".to_string());
        }

        // Cache
        if path.contains("cache") || path.contains(".cache") {
            tags.push("cache".to_string());
        }

        tags
    }

    /// Determine if a dotfile should be encrypted
    fn should_encrypt(&self, path: &str) -> bool {
        // Encrypt security-related files
        path.contains(".ssh") ||
        path.contains(".gnupg") ||
        path.contains(".aws") ||
        path.contains(".docker") ||
        path.contains("password") ||
        path.contains("secret") ||
        path.contains("key")
    }

    /// Calculate priority for restoration
    fn calculate_priority(&self, path: &str) -> u8 {
        // High priority files
        if path == ".bashrc" || 
           path == ".zshrc" || 
           path == ".profile" ||
           path == ".gitconfig" ||
           path == ".ssh/config" {
            return 100;
        }

        // Medium priority files
        if path.contains(".vim") ||
           path.contains(".emacs") ||
           path.contains("config/") ||
           path.contains(".local/share") {
            return 50;
        }

        // Low priority files
        if path.contains("cache") ||
           path.contains("tmp") ||
           path.contains("log") {
            return 10;
        }

        // Default priority
        30
    }

    /// Save dotfile metadata to file
    async fn save_dotfile_metadata(&self, files: &[DotfileInfo], output_dir: &Path) -> UdsResult<()> {
        let metadata_file = output_dir.join("metadata.json");
        let json = serde_json::to_string_pretty(files)
            .map_err(|e| UdsError::Serialization(format!("Failed to serialize dotfile metadata: {}", e)))?;

        fs::write(&metadata_file, json).await
            .map_err(|e| UdsError::Io(format!("Failed to write metadata file: {}", e)))?;

        tracing::debug!("Saved dotfile metadata to {}", metadata_file.display());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_glob_to_regex() {
        let capture = DotfileCapture::new(UdsConfig::default());
        
        assert_eq!(capture.glob_to_regex(".*").unwrap(), r"^.*$");
        assert_eq!(capture.glob_to_regex("config/*").unwrap(), r"^config/[^/]*$");
        assert_eq!(capture.glob_to_regex("**/*.conf").unwrap(), r"^.*\.conf$");
    }

    #[test]
    fn test_categorize_dotfile() {
        let capture = DotfileCapture::new(UdsConfig::default());
        
        let tags = capture.categorize_dotfile(".bashrc");
        assert!(tags.contains(&"shell".to_string()));
        
        let tags = capture.categorize_dotfile(".ssh/config");
        assert!(tags.contains(&"ssh".to_string()));
        assert!(tags.contains(&"security".to_string()));
    }

    #[test]
    fn test_should_encrypt() {
        let capture = DotfileCapture::new(UdsConfig::default());
        
        assert!(capture.should_encrypt(".ssh/id_rsa"));
        assert!(capture.should_encrypt(".gnupg/private-keys-v1.d"));
        assert!(!capture.should_encrypt(".bashrc"));
    }

    #[test]
    fn test_calculate_priority() {
        let capture = DotfileCapture::new(UdsConfig::default());
        
        assert_eq!(capture.calculate_priority(".bashrc"), 100);
        assert_eq!(capture.calculate_priority(".vimrc"), 50);
        assert_eq!(capture.calculate_priority(".cache/somefile"), 10);
        assert_eq!(capture.calculate_priority("random/file"), 30);
    }

    #[test]
    fn test_dotfile_info_serialization() {
        let dotfile = DotfileInfo {
            relative_path: ".bashrc".to_string(),
            absolute_path: PathBuf::from("/home/user/.bashrc"),
            size_bytes: 1024,
            sha256_hash: "abc123".to_string(),
            permissions: "644".to_string(),
            is_symlink: false,
            symlink_target: None,
            modified_time: chrono::Utc::now(),
            file_type: "file".to_string(),
            mime_type: Some("text/plain".to_string()),
            is_binary: false,
            preview: Some("#!/bin/bash".to_string()),
            tags: vec!["shell".to_string()],
            encrypt: false,
            priority: 100,
        };

        let json = serde_json::to_string(&dotfile).unwrap();
        let parsed: DotfileInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(dotfile.relative_path, parsed.relative_path);
    }
}
