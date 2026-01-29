//! Configuration file capture implementation
//! 
//! This module provides the main implementation for capturing dotfiles,
//! configuration files, and custom binaries.

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use crate::capture::dotfiles::*;
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::process::Command;
use sha2::{Sha256, Digest};

/// Configuration file capture implementation
impl DotfileCapture {
    /// Capture a single file
    async fn capture_single_file(&self, src_path: &Path, dst_dir: &Path, category: DotfileCategory) -> UdsResult<CapturedDotfile> {
        let metadata = fs::metadata(src_path).await
            .map_err(|e| UdsError::Io(format!("Failed to get metadata for {}: {}", src_path.display(), e)))?;

        // Check file size
        let size_bytes = metadata.len();
        if size_bytes > self.capture_config.max_file_size {
            return Err(UdsError::Capture(format!("File too large: {} bytes", size_bytes)));
        }

        // Check if binary file should be included
        let is_binary = self.is_binary_file(src_path).await?;
        if is_binary && !self.capture_config.include_binaries {
            return Err(UdsError::Capture("Binary file excluded by configuration".to_string()));
        }

        // Calculate SHA-256 hash
        let content = fs::read(src_path).await
            .map_err(|e| UdsError::Io(format!("Failed to read file {}: {}", src_path.display(), e)))?;
        
        let mut hasher = Sha256::new();
        hasher.update(&content);
        let sha256_hash = format!("{:x}", hasher.finalize());

        // Get file permissions
        let permissions = self.get_file_permissions(&metadata);

        // Get relative path
        let relative_path = src_path.strip_prefix(&self.home_dir)
            .unwrap_or(src_path)
            .to_string_lossy()
            .to_string();

        // Determine destination path
        let dst_path = dst_dir.join(&relative_path);
        
        // Ensure destination directory exists
        if let Some(parent) = dst_path.parent() {
            fs::create_dir_all(parent).await
                .map_err(|e| UdsError::Io(format!("Failed to create destination directory: {}", e)))?;
        }

        // Handle symbolic links
        let (is_symlink, symlink_target) = if metadata.file_type().is_symlink() {
            let target = fs::read_link(src_path).await
                .map_err(|e| UdsError::Io(format!("Failed to read symlink target: {}", e)))?;
            (true, Some(target.clone()))
        } else {
            (false, None)
        };

        // Copy file or create symlink
        if is_symlink && !self.capture_config.follow_symlinks {
            // Create symlink in destination
            if let Some(target) = &symlink_target {
                fs::symlink(target, &dst_path).await
                    .map_err(|e| UdsError::Io(format!("Failed to create symlink: {}", e)))?;
            }
        } else {
            // Copy file content
            fs::write(&dst_path, content).await
                .map_err(|e| UdsError::Io(format!("Failed to write file {}: {}", dst_path.display(), e)))?;

            // Set permissions if requested
            if self.capture_config.preserve_permissions {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mode = u32::from_str_radix(&permissions, 8)
                        .map_err(|e| UdsError::Capture(format!("Invalid permission format: {}", e)))?;
                    let mut perms = fs::metadata(&dst_path).await?.permissions();
                    perms.set_mode(mode);
                    fs::set_permissions(&dst_path, perms).await
                        .map_err(|e| UdsError::Io(format!("Failed to set permissions: {}", e)))?;
                }
            }

            // Set timestamps if requested
            if self.capture_config.preserve_timestamps {
                let modified = metadata.modified()
                    .map_err(|e| UdsError::Io(format!("Failed to get modification time: {}", e)))?;
                filetime::set_file_mtime(&dst_path, modified.into())
                    .map_err(|e| UdsError::Io(format!("Failed to set modification time: {}", e)))?;
            }
        }

        // Detect MIME type
        let mime_type = self.detect_mime_type(src_path).await.ok();

        // Get last modified time
        let last_modified = metadata.modified()
            .map_err(|e| UdsError::Io(format!("Failed to get modification time: {}", e)))?;
        let last_modified: chrono::DateTime<chrono::Utc> = last_modified.into();

        // Determine file type
        let file_type = if metadata.is_dir() {
            "directory".to_string()
        } else if is_symlink {
            "symlink".to_string()
        } else {
            "file".to_string()
        };

        Ok(CapturedDotfile {
            relative_path,
            absolute_path: src_path.to_path_buf(),
            size_bytes,
            sha256_hash,
            permissions,
            is_symlink,
            symlink_target,
            last_modified,
            file_type,
            mime_type,
            is_binary,
            category,
            priority: self.get_priority(&relative_path, category),
            tags: self.get_tags(&relative_path, category),
            metadata: std::collections::HashMap::new(),
        })
    }

    /// Capture directory recursively
    async fn capture_directory_recursive(&self, src_dir: &Path, dst_dir: &Path, category: DotfileCategory) -> UdsResult<Vec<CapturedDotfile>> {
        let mut captured_files = Vec::new();
        
        let mut entries = fs::read_dir(src_dir).await
            .map_err(|e| UdsError::Io(format!("Failed to read directory {}: {}", src_dir.display(), e)))?;

        while let Some(entry) = entries.next_entry().await
            .map_err(|e| UdsError::Io(format!("Failed to read directory entry: {}", e)))? {
            let entry_path = entry.path();
            
            if entry_path.is_dir() {
                // Recursively capture subdirectory
                let relative_path = entry_path.strip_prefix(&self.home_dir)
                    .unwrap_or(&entry_path)
                    .to_string_lossy()
                    .to_string();
                
                let sub_dst_dir = dst_dir.join(&relative_path);
                match self.capture_directory_recursive(&entry_path, &sub_dst_dir, category).await {
                    Ok(mut files) => captured_files.append(&mut files),
                    Err(e) => tracing::warn!("Failed to capture directory {}: {}", entry_path.display(), e),
                }
            } else {
                // Capture single file
                match self.capture_single_file(&entry_path, dst_dir, category).await {
                    Ok(captured) => captured_files.push(captured),
                    Err(e) => tracing::warn!("Failed to capture file {}: {}", entry_path.display(), e),
                }
            }
        }

        Ok(captured_files)
    }

    /// Capture binaries from a directory
    async fn capture_binaries_from_dir(&self, src_dir: &Path, dst_dir: &Path) -> UdsResult<Vec<CapturedDotfile>> {
        let mut captured_files = Vec::new();
        
        let mut entries = fs::read_dir(src_dir).await
            .map_err(|e| UdsError::Io(format!("Failed to read binary directory {}: {}", src_dir.display(), e)))?;

        while let Some(entry) = entries.next_entry().await
            .map_err(|e| UdsError::Io(format!("Failed to read directory entry: {}", e)))? {
            let entry_path = entry.path();
            
            if !entry_path.is_file() {
                continue;
            }

            // Check if executable
            if !self.is_executable(&entry_path).await {
                continue;
            }

            match self.capture_single_file(&entry_path, dst_dir, DotfileCategory::Binary).await {
                Ok(captured) => captured_files.push(captured),
                Err(e) => tracing::warn!("Failed to capture binary {}: {}", entry_path.display(), e),
            }
        }

        Ok(captured_files)
    }

    /// Check if a file is binary
    async fn is_binary_file(&self, path: &Path) -> UdsResult<bool> {
        // Use file command to detect file type
        let output = Command::new("file")
            .args(["--brief", "--mime-type", path.to_str().unwrap_or("")])
            .output()
            .await;
        
        match output {
            Ok(result) => {
                let stdout = String::from_utf8_lossy(&result.stdout);
                Ok(stdout.starts_with("application/") || stdout.contains("binary"))
            }
            Err(_) => {
                // Fallback: check for null bytes in first 1KB
                let mut file = fs::File::open(path).await
                    .map_err(|e| UdsError::Io(format!("Failed to open file: {}", e)))?;
                
                let mut buffer = [0u8; 1024];
                use tokio::io::AsyncReadExt;
                let bytes_read = file.read(&mut buffer).await
                    .map_err(|e| UdsError::Io(format!("Failed to read file: {}", e)))?;
                
                Ok(buffer[..bytes_read].contains(&0))
            }
        }
    }

    /// Detect MIME type of a file
    async fn detect_mime_type(&self, path: &Path) -> UdsResult<String> {
        let output = Command::new("file")
            .args(["--brief", "--mime-type", path.to_str().unwrap_or("")])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to detect MIME type: {}", e)))?;
        
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// Check if a file is executable
    async fn is_executable(&self, path: &Path) -> bool {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            match fs::metadata(path).await {
                Ok(metadata) => metadata.permissions().mode() & 0o111 != 0,
                Err(_) => false,
            }
        }
        #[cfg(not(unix))]
        {
            // On non-Unix systems, check file extension
            path.extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("exe") || ext.eq_ignore_ascii_case("bat"))
                .unwrap_or(false)
        }
    }

    /// Check if user has read permission for a path
    async fn has_read_permission(&self, path: &Path) -> bool {
        fs::metadata(path).await.is_ok()
    }

    /// Get file permissions as octal string
    fn get_file_permissions(&self, metadata: &tokio::fs::Metadata) -> String {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            format!("{:o}", metadata.permissions().mode() & 0o777)
        }
        #[cfg(not(unix))]
        {
            "default".to_string()
        }
    }

    /// Get priority for a file based on path and category
    fn get_priority(&self, relative_path: &str, category: DotfileCategory) -> i32 {
        match category {
            DotfileCategory::Dotfile => {
                match relative_path {
                    ".bashrc" | ".zshrc" | ".profile" => 100,
                    ".gitconfig" | ".gitignore" => 90,
                    ".vimrc" | ".tmux.conf" => 80,
                    _ => 50,
                }
            }
            DotfileCategory::Config => {
                if relative_path.contains("Code/") || relative_path.contains("nvim/") {
                    90
                } else if relative_path.contains("alacritty/") || relative_path.contains("kitty/") {
                    80
                } else {
                    50
                }
            }
            DotfileCategory::Binary => 70,
        }
    }

    /// Get tags for a file based on path and category
    fn get_tags(&self, relative_path: &str, category: DotfileCategory) -> Vec<String> {
        let mut tags = vec![format!("{:?}", category).to_lowercase()];
        
        match category {
            DotfileCategory::Dotfile => {
                if relative_path.contains("git") {
                    tags.push("git".to_string());
                }
                if relative_path.contains("vim") || relative_path.contains("nvim") {
                    tags.push("editor".to_string());
                }
                if relative_path.contains("bash") || relative_path.contains("zsh") {
                    tags.push("shell".to_string());
                }
            }
            DotfileCategory::Config => {
                if relative_path.contains("Code/") {
                    tags.push("vscode".to_string());
                }
                if relative_path.contains("nvim/") {
                    tags.push("neovim".to_string());
                }
                if relative_path.contains("alacritty/") || relative_path.contains("kitty/") {
                    tags.push("terminal".to_string());
                }
            }
            DotfileCategory::Binary => {
                tags.push("executable".to_string());
            }
        }
        
        tags
    }
}
