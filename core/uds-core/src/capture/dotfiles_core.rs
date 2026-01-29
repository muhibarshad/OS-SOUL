//! Core structures for dotfile capture functionality

use crate::error::{UdsError, UdsResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Captured dotfile information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapturedDotfile {
    /// Relative path from home directory
    pub relative_path: String,
    
    /// Absolute path to original file
    pub absolute_path: PathBuf,
    
    /// File size in bytes
    pub size_bytes: u64,
    
    /// SHA-256 hash of file content
    pub sha256_hash: String,
    
    /// File permissions (octal string)
    pub permissions: String,
    
    /// Whether this is a symbolic link
    pub is_symlink: bool,
    
    /// Symlink target (if applicable)
    pub symlink_target: Option<PathBuf>,
    
    /// Last modification timestamp
    pub last_modified: chrono::DateTime<chrono::Utc>,
    
    /// File type (file, directory, symlink)
    pub file_type: String,
    
    /// MIME type (if detectable)
    pub mime_type: Option<String>,
    
    /// Whether file is binary
    pub is_binary: bool,
    
    /// Capture category (dotfile, config, bin)
    pub category: DotfileCategory,
    
    /// Priority for restoration
    pub priority: i32,
    
    /// Tags for categorization
    pub tags: Vec<String>,
    
    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

/// Dotfile category enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DotfileCategory {
    Dotfile,
    Config,
    Binary,
}

/// Dotfile capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DotfileCaptureResult {
    /// Capture category
    pub category: DotfileCategory,
    
    /// Number of files captured
    pub count: usize,
    
    /// Total size in bytes
    pub total_size_bytes: u64,
    
    /// List of captured dotfiles
    pub dotfiles: Vec<CapturedDotfile>,
    
    /// Capture duration in milliseconds
    pub duration_ms: u64,
    
    /// Any warnings or errors
    pub warnings: Vec<String>,
    
    /// Output directory
    pub output_directory: PathBuf,
}

/// Dotfile capture configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DotfileCaptureConfig {
    /// Maximum file size to capture (bytes)
    pub max_file_size: u64,
    
    /// Whether to capture binary files
    pub include_binaries: bool,
    
    /// Whether to follow symbolic links
    pub follow_symlinks: bool,
    
    /// Custom ignore patterns
    pub ignore_patterns: Vec<String>,
    
    /// Default dotfiles to capture
    pub default_dotfiles: Vec<String>,
    
    /// Config directories to capture
    pub config_directories: Vec<String>,
    
    /// Binary directories to capture
    pub binary_directories: Vec<String>,
    
    /// Whether to preserve permissions
    pub preserve_permissions: bool,
    
    /// Whether to preserve timestamps
    pub preserve_timestamps: bool,
}

impl Default for DotfileCaptureConfig {
    fn default() -> Self {
        Self {
            max_file_size: 10 * 1024 * 1024, // 10MB
            include_binaries: false,
            follow_symlinks: false,
            ignore_patterns: vec![
                "*.log".to_string(),
                "*.tmp".to_string(),
                "Cache/".to_string(),
                "cache/".to_string(),
                "logs/".to_string(),
                ".DS_Store".to_string(),
                "Thumbs.db".to_string(),
                "node_modules/".to_string(),
                "target/".to_string(),
                "*.pyc".to_string(),
                "__pycache__/".to_string(),
            ],
            default_dotfiles: vec![
                ".bashrc".to_string(),
                ".zshrc".to_string(),
                ".profile".to_string(),
                ".gitconfig".to_string(),
                ".gitignore".to_string(),
                ".vimrc".to_string(),
                ".tmux.conf".to_string(),
                ".ssh/config".to_string(),
            ],
            config_directories: vec![
                "Code".to_string(),
                "alacritty".to_string(),
                "kitty".to_string(),
                "nvim".to_string(),
                "vim".to_string(),
                "git".to_string(),
                "tmux".to_string(),
                "fish".to_string(),
                "zsh".to_string(),
                "bash".to_string(),
            ],
            binary_directories: vec![
                ".local/bin".to_string(),
                "bin".to_string(),
                "/usr/local/bin".to_string(),
            ],
            preserve_permissions: true,
            preserve_timestamps: true,
        }
    }
}
