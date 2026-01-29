//! Helper functions and utilities for UDS
//! 
//! This module provides common utility functions used throughout
//! the UDS codebase, including file operations, string manipulation,
//! system detection, and other helper functions.

use crate::error::{UdsError, UdsResult};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use chrono::{DateTime, Utc};
use sha2::{Sha256, Digest};
use tokio::fs;

/// File and directory utilities
pub mod file {
    use super::*;

    /// Ensure a directory exists, creating it if necessary
    pub async fn ensure_dir_exists(path: &Path) -> UdsResult<()> {
        if !path.exists() {
            fs::create_dir_all(path).await
                .map_err(|e| UdsError::Io(format!("Failed to create directory {}: {}", path.display(), e)))?;
        }
        Ok(())
    }

    /// Get file size in bytes
    pub async fn file_size(path: &Path) -> UdsResult<u64> {
        let metadata = fs::metadata(path).await
            .map_err(|e| UdsError::Io(format!("Failed to get metadata for {}: {}", path.display(), e)))?;
        Ok(metadata.len())
    }

    /// Check if a file is binary by looking for null bytes
    pub async fn is_binary_file(path: &Path) -> UdsResult<bool> {
        let content = fs::read(path).await
            .map_err(|e| UdsError::Io(format!("Failed to read file {}: {}", path.display(), e)))?;
        
        // Check first 1024 bytes for null bytes
        let check_bytes = content.iter().take(1024).any(|&b| b == 0);
        Ok(check_bytes)
    }

    /// Calculate SHA-256 hash of a file
    pub async fn file_hash(path: &Path) -> UdsResult<String> {
        let content = fs::read(path).await
            .map_err(|e| UdsError::Io(format!("Failed to read file {}: {}", path.display(), e)))?;
        
        let mut hasher = Sha256::new();
        hasher.update(&content);
        Ok(format!("{:x}", hasher.finalize()))
    }

    /// Copy file with progress callback
    pub async fn copy_file_with_progress<F>(
        src: &Path,
        dst: &Path,
        mut progress_callback: F,
    ) -> UdsResult<()>
    where
        F: FnMut(u64, u64), // (bytes_copied, total_bytes)
    {
        let content = fs::read(src).await
            .map_err(|e| UdsError::Io(format!("Failed to read source file {}: {}", src.display(), e)))?;
        
        let total_bytes = content.len() as u64;
        
        // Ensure destination directory exists
        if let Some(parent) = dst.parent() {
            ensure_dir_exists(parent).await?;
        }
        
        // Write in chunks to allow progress reporting
        const CHUNK_SIZE: usize = 8192; // 8KB chunks
        let mut bytes_copied = 0u64;
        
        for chunk in content.chunks(CHUNK_SIZE) {
            use tokio::io::AsyncWriteExt;
            let mut file = fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(dst)
                .await
                .map_err(|e| UdsError::Io(format!("Failed to open destination file {}: {}", dst.display(), e)))?;
            
            file.write_all(chunk).await
                .map_err(|e| UdsError::Io(format!("Failed to write to destination file {}: {}", dst.display(), e)))?;
            
            bytes_copied += chunk.len() as u64;
            progress_callback(bytes_copied, total_bytes);
        }
        
        Ok(())
    }

    /// Get file permissions as octal string
    pub async fn get_file_permissions(path: &Path) -> UdsResult<String> {
        let metadata = fs::metadata(path).await
            .map_err(|e| UdsError::Io(format!("Failed to get metadata for {}: {}", path.display(), e)))?;
        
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

    /// Set file permissions from octal string
    pub async fn set_file_permissions(path: &Path, permissions: &str) -> UdsResult<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            
            let mode = u32::from_str_radix(permissions, 8)
                .map_err(|e| UdsError::Validation(format!("Invalid permission format: {}", e)))?;
            
            let mut perms = fs::metadata(path).await?.permissions();
            perms.set_mode(mode);
            fs::set_permissions(path, perms).await
                .map_err(|e| UdsError::Io(format!("Failed to set permissions for {}: {}", path.display(), e)))?;
        }
        
        #[cfg(not(unix))]
        {
            tracing::warn!("File permissions not supported on this platform");
        }
        
        Ok(())
    }

    /// Create a backup of a file with timestamp
    pub async fn create_backup(file_path: &Path) -> UdsResult<PathBuf> {
        if !file_path.exists() {
            return Err(UdsError::NotFound(format!("File does not exist: {}", file_path.display())));
        }

        let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
        let backup_name = format!("{}_{}", 
            file_path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file"), 
            timestamp);
        
        let backup_path = file_path.parent()
            .unwrap_or_else(|| Path::new("."))
            .join(&backup_name);

        fs::copy(file_path, &backup_path).await
            .map_err(|e| UdsError::Io(format!("Failed to create backup: {}", e)))?;

        Ok(backup_path)
    }

    /// Find files matching a pattern in a directory
    pub async fn find_files(
        directory: &Path,
        pattern: &str,
        max_depth: Option<usize>,
    ) -> UdsResult<Vec<PathBuf>> {
        let mut matches = Vec::new();
        
        let mut walkdir = walkdir::WalkDir::new(directory);
        if let Some(depth) = max_depth {
            walkdir = walkdir.max_depth(depth);
        }

        for entry in walkdir.into_iter().filter_entry(|e| {
            e.path().to_string_lossy().contains(pattern)
        }) {
            let entry = entry.map_err(|e| UdsError::Io(format!("Failed to read directory entry: {}", e)))?;
            if entry.file_type().is_file() {
                matches.push(entry.path().to_path_buf());
            }
        }

        Ok(matches)
    }
}

/// String utilities
pub mod string {
    /// Convert a string to snake_case
    pub fn to_snake_case(s: &str) -> String {
        let mut result = String::new();
        let mut prev_char_was_upper = false;
        
        for (i, c) in s.chars().enumerate() {
            if c.is_uppercase() {
                if i > 0 && !prev_char_was_upper {
                    result.push('_');
                }
                result.push(c.to_lowercase().collect::<Vec<_>>()[0]);
                prev_char_was_upper = true;
            } else if c == '-' || c == ' ' || c == '.' {
                result.push('_');
                prev_char_was_upper = false;
            } else {
                result.push(c);
                prev_char_was_upper = false;
            }
        }
        
        result
    }

    /// Convert a string to PascalCase
    pub fn to_pascal_case(s: &str) -> String {
        let words: Vec<&str> = s.split(&['_', '-', ' '][..])
            .filter(|s| !s.is_empty())
            .collect();
        
        let mut result = String::new();
        for word in words {
            if let Some(first_char) = word.chars().next() {
                result.push(first_char.to_uppercase().collect::<Vec<_>>()[0]);
                result.push_str(&word[1..].to_lowercase());
            }
        }
        
        result
    }

    /// Convert a string to kebab-case
    pub fn to_kebab_case(s: &str) -> String {
        to_snake_case(s).replace('_', "-")
    }

    /// Truncate a string to a maximum length with ellipsis
    pub fn truncate_with_ellipsis(s: &str, max_len: usize) -> String {
        if s.len() <= max_len {
            s.to_string()
        } else {
            format!("{}...", &s[..max_len.saturating_sub(3)])
        }
    }

    /// Generate a random string of specified length
    pub fn random_string(length: usize) -> String {
        use rand::RngCore;
        const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
        let mut rng = rand::thread_rng();
        
        (0..length)
            .map(|_| {
                let idx = rng.next_u32() as usize % CHARSET.len();
                CHARSET[idx] as char
            })
            .collect()
    }

    /// Sanitize a filename by removing invalid characters
    pub fn sanitize_filename(filename: &str) -> String {
        filename
            .chars()
            .map(|c| match c {
                '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
                c if c.is_control() => '_',
                c => c,
            })
            .collect::<String>()
            .trim_matches('_')
            .to_string()
    }

    /// Extract file extension from a path string
    pub fn get_extension(path: &str) -> Option<&str> {
        Path::new(path)
            .extension()
            .and_then(|ext: &std::ffi::OsStr| ext.to_str())
    }

    /// Check if a string contains any of the substrings
    pub fn contains_any(s: &str, substrings: &[&str]) -> bool {
        substrings.iter().any(|&sub| s.contains(sub))
    }
}

/// System utilities
pub mod system {
    use super::*;

    /// Get current system information
    pub fn get_system_info() -> SystemInfo {
        SystemInfo {
            hostname: get_hostname(),
            username: get_username(),
            os: get_os_info(),
            architecture: std::env::consts::ARCH.to_string(),
            desktop_environment: get_desktop_environment(),
            shell: get_shell(),
            is_root: is_root(),
            is_container: is_container(),
        }
    }

    /// Get system hostname
    pub fn get_hostname() -> Option<String> {
        std::env::var("HOSTNAME")
            .ok()
            .or_else(|| {
                std::fs::read_to_string("/etc/hostname")
                    .ok()
                    .map(|s| s.trim().to_string())
            })
    }

    /// Get current username
    pub fn get_username() -> Option<String> {
        std::env::var("USER")
            .ok()
            .or_else(|| std::env::var("USERNAME").ok())
    }

    /// Get operating system information
    pub fn get_os_info() -> Option<String> {
        if let Ok(content) = std::fs::read_to_string("/etc/os-release") {
            for line in content.lines() {
                if line.starts_with("PRETTY_NAME=") {
                    return Some(line.split('=').nth(1)
                        .unwrap_or("")
                        .trim_matches('"')
                        .to_string());
                }
            }
        }
        None
    }

    /// Get desktop environment
    pub fn get_desktop_environment() -> Option<String> {
        std::env::var("XDG_CURRENT_DESKTOP")
            .ok()
            .or_else(|| std::env::var("DESKTOP_SESSION").ok())
    }

    /// Get current shell
    pub fn get_shell() -> Option<String> {
        std::env::var("SHELL").ok()
    }

    /// Check if running as root
    pub fn is_root() -> bool {
        #[cfg(unix)]
        {
            nix::unistd::getuid().is_root()
        }
        #[cfg(not(unix))]
        {
            false
        }
    }

    /// Check if running in a container
    pub fn is_container() -> bool {
        std::path::Path::new("/.dockerenv").exists() ||
        std::fs::read_to_string("/proc/1/cgroup")
            .map(|content| content.contains("docker") || content.contains("containerd"))
            .unwrap_or(false)
    }

    /// Get available disk space for a path
    pub async fn get_disk_space(path: &Path) -> UdsResult<DiskSpace> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            
            let statvfs = nix::sys::statvfs::statvfs(path)
                .map_err(|e| UdsError::Io(format!("Failed to get disk space: {}", e)))?;
            
            let block_size = statvfs.block_size() as u64;
            let total_blocks = statvfs.blocks() as u64;
            let free_blocks = statvfs.blocks_free() as u64;
            let available_blocks = statvfs.blocks_available() as u64;
            
            Ok(DiskSpace {
                total_bytes: total_blocks * block_size,
                free_bytes: free_blocks * block_size,
                available_bytes: available_blocks * block_size,
                used_bytes: (total_blocks - free_blocks) * block_size,
            })
        }
        
        #[cfg(not(unix))]
        {
            Err(UdsError::Compatibility("Disk space information not available on this platform".to_string()))
        }
    }

    /// Get memory usage information
    pub fn get_memory_info() -> UdsResult<MemoryInfo> {
        #[cfg(unix)]
        {
            let content = std::fs::read_to_string("/proc/meminfo")
                .map_err(|e| UdsError::Io(format!("Failed to read /proc/meminfo: {}", e)))?;
            
            let mut total_kb = 0u64;
            let mut available_kb = 0u64;
            let mut swap_total_kb = 0u64;
            let mut swap_free_kb = 0u64;
            
            for line in content.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    match parts[0] {
                        "MemTotal:" => total_kb = parts[1].parse().unwrap_or(0),
                        "MemAvailable:" => available_kb = parts[1].parse().unwrap_or(0),
                        "SwapTotal:" => swap_total_kb = parts[1].parse().unwrap_or(0),
                        "SwapFree:" => swap_free_kb = parts[1].parse().unwrap_or(0),
                        _ => {}
                    }
                }
            }
            
            Ok(MemoryInfo {
                total_bytes: total_kb * 1024,
                available_bytes: available_kb * 1024,
                used_bytes: (total_kb - available_kb) * 1024,
                swap_total_bytes: swap_total_kb * 1024,
                swap_free_bytes: swap_free_kb * 1024,
                swap_used_bytes: (swap_total_kb - swap_free_kb) * 1024,
            })
        }
        
        #[cfg(not(unix))]
        {
            Err(UdsError::Compatibility("Memory information not available on this platform".to_string()))
        }
    }
}

/// Time utilities
pub mod time {
    use super::*;

    /// Format a duration in a human-readable format
    pub fn format_duration(duration: Duration) -> String {
        let total_seconds = duration.as_secs();
        let hours = total_seconds / 3600;
        let minutes = (total_seconds % 3600) / 60;
        let seconds = total_seconds % 60;
        
        if hours > 0 {
            format!("{}h {}m {}s", hours, minutes, seconds)
        } else if minutes > 0 {
            format!("{}m {}s", minutes, seconds)
        } else {
            format!("{}s", seconds)
        }
    }

    /// Format file size in human-readable format
    pub fn format_file_size(bytes: u64) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB", "PB"];
        const THRESHOLD: f64 = 1024.0;
        
        if bytes == 0 {
            return "0 B".to_string();
        }
        
        let bytes_f = bytes as f64;
        let unit_index = (bytes_f.log10() / THRESHOLD.log10()).floor() as usize;
        let unit_index = unit_index.min(UNITS.len() - 1);
        
        let size = bytes_f / THRESHOLD.powi(unit_index as i32);
        
        if unit_index == 0 {
            format!("{} {}", bytes, UNITS[unit_index])
        } else {
            format!("{:.1} {}", size, UNITS[unit_index])
        }
    }

    /// Get current timestamp as Unix timestamp
    pub fn current_timestamp() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    /// Convert Unix timestamp to DateTime
    pub fn timestamp_to_datetime(timestamp: u64) -> DateTime<Utc> {
        DateTime::from_timestamp(timestamp as i64, 0)
            .unwrap_or_else(|| Utc::now())
    }

    /// Format DateTime in ISO 8601 format
    pub fn format_iso8601(datetime: &DateTime<Utc>) -> String {
        datetime.format("%Y-%m-%dT%H:%M:%SZ").to_string()
    }

    /// Parse ISO 8601 string to DateTime
    pub fn parse_iso8601(s: &str) -> UdsResult<DateTime<Utc>> {
        DateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%SZ")
            .map(|dt| dt.with_timezone(&Utc))
            .map_err(|e| UdsError::Serialization(format!("Failed to parse ISO 8601 timestamp: {}", e)))
    }
}

/// Validation utilities
pub mod validation {
    use super::*;

    /// Validate a filename
    pub fn validate_filename(filename: &str) -> UdsResult<()> {
        if filename.is_empty() {
            return Err(UdsError::validation("Filename cannot be empty"));
        }
        
        if filename.len() > 255 {
            return Err(UdsError::validation("Filename too long (max 255 characters)"));
        }
        
        // Check for invalid characters
        let invalid_chars = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
        for c in filename.chars() {
            if invalid_chars.contains(&c) {
                return Err(UdsError::validation(format!("Invalid character in filename: {}", c)));
            }
        }
        
        Ok(())
    }

    /// Validate a directory path
    pub fn validate_directory_path(path: &Path) -> UdsResult<()> {
        if !path.exists() {
            return Err(UdsError::not_found(format!("Directory does not exist: {}", path.display())));
        }
        
        if !path.is_dir() {
            return Err(UdsError::validation(format!("Path is not a directory: {}", path.display())));
        }
        
        Ok(())
    }

    /// Validate an email address
    pub fn validate_email(email: &str) -> UdsResult<()> {
        // Basic email validation
        if !email.contains('@') || !email.contains('.') {
            return Err(UdsError::validation("Invalid email format"));
        }
        
        let parts: Vec<&str> = email.split('@').collect();
        if parts.len() != 2 {
            return Err(UdsError::validation("Invalid email format"));
        }
        
        if parts[0].is_empty() || parts[1].is_empty() {
            return Err(UdsError::validation("Invalid email format"));
        }
        
        Ok(())
    }

    /// Validate a URL
    pub fn validate_url(url: &str) -> UdsResult<()> {
        url::Url::parse(url)
            .map_err(|e| UdsError::validation(format!("Invalid URL: {}", e)))?;
        
        Ok(())
    }

    /// Validate a version string (semantic versioning)
    pub fn validate_version(version: &str) -> UdsResult<()> {
        let parts: Vec<&str> = version.split('.').collect();
        if parts.len() != 3 {
            return Err(UdsError::validation("Version must be in format x.y.z"));
        }
        
        for part in parts {
            part.parse::<u32>()
                .map_err(|_| UdsError::validation("Version parts must be numbers"))?;
        }
        
        Ok(())
    }
}

/// Data structures for utilities
#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub hostname: Option<String>,
    pub username: Option<String>,
    pub os: Option<String>,
    pub architecture: String,
    pub desktop_environment: Option<String>,
    pub shell: Option<String>,
    pub is_root: bool,
    pub is_container: bool,
}

#[derive(Debug, Clone)]
pub struct DiskSpace {
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct MemoryInfo {
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
    pub swap_total_bytes: u64,
    pub swap_free_bytes: u64,
    pub swap_used_bytes: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_conversions() {
        assert_eq!(string::to_snake_case("HelloWorld"), "hello_world");
        assert_eq!(string::to_pascal_case("hello_world"), "HelloWorld");
        assert_eq!(string::to_kebab_case("hello_world"), "hello-world");
        assert_eq!(string::truncate_with_ellipsis("Hello World", 8), "Hello...");
    }

    #[test]
    fn test_filename_sanitization() {
        assert_eq!(string::sanitize_filename("file/name.txt"), "file_name.txt");
        assert_eq!(string::sanitize_filename("file:name.txt"), "file_name.txt");
        assert_eq!(string::sanitize_filename("file*name.txt"), "file_name.txt");
    }

    #[test]
    fn test_validation() {
        assert!(validation::validate_filename("valid_filename.txt").is_ok());
        assert!(validation::validate_filename("invalid/filename").is_err());
        assert!(validation::validate_email("test@example.com").is_ok());
        assert!(validation::validate_email("invalid-email").is_err());
        assert!(validation::validate_version("1.0.0").is_ok());
        assert!(validation::validate_version("1.0").is_err());
    }

    #[test]
    fn test_time_formatting() {
        let duration = Duration::from_secs(3661);
        assert_eq!(time::format_duration(duration), "1h 1m 1s");
        
        assert_eq!(time::format_file_size(1024), "1.0 KB");
        assert_eq!(time::format_file_size(1536), "1.5 KB");
        assert_eq!(time::format_file_size(1024 * 1024), "1.0 MB");
    }

    #[test]
    fn test_system_info() {
        let info = system::get_system_info();
        assert!(!info.architecture.is_empty());
        // Other fields may be None depending on the environment
    }
}
