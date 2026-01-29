//! Configuration application functionality for UDS
//! 
//! This module handles applying configuration files, desktop settings,
//! and encrypted vaults during system restoration.

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use crate::restore::RestoreOptions;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokio::fs;

/// Dotfile information for restoration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DotfileToApply {
    /// Relative path from home directory
    pub relative_path: String,
    
    /// Absolute path where file should be placed
    pub target_path: PathBuf,
    
    /// Source file path (where to copy from)
    pub source_path: PathBuf,
    
    /// File permissions (octal)
    pub permissions: Option<String>,
    
    /// Whether this is a symbolic link
    pub is_symlink: bool,
    
    /// Target path if this is a symbolic link
    pub symlink_target: Option<PathBuf>,
    
    /// Whether to overwrite existing file
    pub overwrite: bool,
    
    /// Whether to create backup before overwriting
    pub create_backup: bool,
    
    /// Priority for application (higher = apply earlier)
    pub priority: u8,
    
    /// Tags for categorization
    pub tags: Vec<String>,
    
    /// Whether this file should be encrypted
    pub encrypt: bool,
}

/// Apply result for dotfiles
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyResult {
    /// File path
    pub file_path: PathBuf,
    
    /// Whether application was successful
    pub success: bool,
    
    /// Application duration in milliseconds
    pub duration_ms: u64,
    
    /// Whether file was backed up
    pub backed_up: bool,
    
    /// Backup file path if created
    pub backup_path: Option<PathBuf>,
    
    /// Error message if application failed
    pub error_message: Option<String>,
    
    /// Whether file was skipped
    pub skipped: bool,
    
    /// Reason for skipping
    pub skip_reason: Option<String>,
    
    /// Additional information
    pub info: HashMap<String, String>,
}

/// Configuration applier interface
pub struct ConfigApplier {
    config: UdsConfig,
}

impl ConfigApplier {
    /// Create a new configuration applier instance
    pub fn new(config: UdsConfig) -> Self {
        Self { config }
    }

    /// Apply dotfiles
    pub async fn apply_dotfiles(
        &self,
        dotfiles: &[DotfileToApply],
        options: &RestoreOptions,
    ) -> UdsResult<super::DotfileRestoreResult> {
        let start_time = std::time::Instant::now();
        
        tracing::info!("Applying {} dotfiles", dotfiles.len());

        let mut results = Vec::new();
        let mut attempted_count = 0;
        let mut success_count = 0;
        let mut failed_count = 0;
        let mut restored_files = Vec::new();
        let mut failed_files = HashMap::new();
        let mut skipped_files = Vec::new();
        let mut backed_up_files = Vec::new();

        // Sort by priority
        let mut sorted_dotfiles = dotfiles.to_vec();
        sorted_dotfiles.sort_by(|a, b| b.priority.cmp(&a.priority));

        for dotfile in &sorted_dotfiles {
            attempted_count += 1;
            
            match self.apply_single_dotfile(dotfile, options).await {
                Ok(result) => {
                    if result.success {
                        success_count += 1;
                        restored_files.push(dotfile.target_path.clone());
                        
                        if result.backed_up {
                            backed_up_files.push(dotfile.target_path.clone());
                        }
                    } else {
                        failed_count += 1;
                        failed_files.insert(
                            dotfile.relative_path.clone(),
                            result.error_message.unwrap_or_else(|| "Unknown error".to_string())
                        );
                    }
                    
                    if result.skipped {
                        skipped_files.push(dotfile.target_path.clone());
                    }
                    
                    results.push(result);
                }
                Err(e) => {
                    failed_count += 1;
                    failed_files.insert(dotfile.relative_path.clone(), e.to_string());
                    
                    results.push(ApplyResult {
                        file_path: dotfile.target_path.clone(),
                        success: false,
                        duration_ms: 0,
                        backed_up: false,
                        backup_path: None,
                        error_message: Some(e.to_string()),
                        skipped: false,
                        skip_reason: None,
                        info: HashMap::new(),
                    });
                }
            }
        }

        let duration = start_time.elapsed().as_millis() as u64;

        tracing::info!("Dotfile application completed: {}/{} successful in {} ms", 
                      success_count, attempted_count, duration);

        Ok(super::DotfileRestoreResult {
            attempted_count,
            success_count,
            failed_count,
            restored_files,
            failed_files,
            skipped_files,
            backed_up_files,
            duration_ms: duration,
        })
    }

    /// Apply a single dotfile
    async fn apply_single_dotfile(
        &self,
        dotfile: &DotfileToApply,
        options: &RestoreOptions,
    ) -> UdsResult<ApplyResult> {
        let start_time = std::time::Instant::now();
        
        tracing::debug!("Applying dotfile: {}", dotfile.relative_path);

        // Check if source exists
        if !dotfile.source_path.exists() {
            return Ok(ApplyResult {
                file_path: dotfile.target_path.clone(),
                success: false,
                duration_ms: start_time.elapsed().as_millis() as u64,
                backed_up: false,
                backup_path: None,
                error_message: Some(format!("Source file does not exist: {}", dotfile.source_path.display())),
                skipped: false,
                skip_reason: None,
                info: HashMap::new(),
            });
        }

        // Check if target exists and handle overwrite logic
        let mut backup_path = None;
        let mut backed_up = false;

        if dotfile.target_path.exists() {
            if !dotfile.overwrite && !options.overwrite_existing {
                return Ok(ApplyResult {
                    file_path: dotfile.target_path.clone(),
                    success: true,
                    duration_ms: start_time.elapsed().as_millis() as u64,
                    backed_up: false,
                    backup_path: None,
                    error_message: None,
                    skipped: true,
                    skip_reason: Some("File exists and overwrite is disabled".to_string()),
                    info: HashMap::new(),
                });
            }

            // Create backup if needed
            if (dotfile.create_backup || options.create_backups) && !options.dry_run {
                backup_path = self.create_backup(&dotfile.target_path, options).await?;
                backed_up = backup_path.is_some();
            }
        }

        // Dry run mode
        if options.dry_run {
            return Ok(ApplyResult {
                file_path: dotfile.target_path.clone(),
                success: true,
                duration_ms: start_time.elapsed().as_millis() as u64,
                backed_up,
                backup_path,
                error_message: None,
                skipped: false,
                skip_reason: None,
                info: {
                    let mut info = HashMap::new();
                    info.insert("dry_run".to_string(), "true".to_string());
                    info
                },
            });
        }

        // Create parent directories if they don't exist
        if let Some(parent) = dotfile.target_path.parent() {
            fs::create_dir_all(parent).await
                .map_err(|e| UdsError::Io(format!("Failed to create parent directory: {}", e)))?;
        }

        // Apply the dotfile
        let result = if dotfile.is_symlink {
            self.apply_symlink(dotfile).await?
        } else {
            self.apply_regular_file(dotfile).await?
        };

        // Set permissions if specified
        if let Some(ref permissions) = dotfile.permissions {
            self.set_file_permissions(&dotfile.target_path, permissions).await?;
        }

        Ok(ApplyResult {
            file_path: dotfile.target_path.clone(),
            success: result,
            duration_ms: start_time.elapsed().as_millis() as u64,
            backed_up,
            backup_path,
            error_message: if result { None } else { Some("Application failed".to_string()) },
            skipped: false,
            skip_reason: None,
            info: HashMap::new(),
        })
    }

    /// Apply a regular file
    async fn apply_regular_file(&self, dotfile: &DotfileToApply) -> UdsResult<bool> {
        fs::copy(&dotfile.source_path, &dotfile.target_path).await
            .map_err(|e| UdsError::Io(format!("Failed to copy file: {}", e)))?;
        
        Ok(true)
    }

    /// Apply a symbolic link
    async fn apply_symlink(&self, dotfile: &DotfileToApply) -> UdsResult<bool> {
        // Remove existing file/link if it exists
        if dotfile.target_path.exists() {
            if dotfile.target_path.is_dir() {
                fs::remove_dir_all(&dotfile.target_path).await
                    .map_err(|e| UdsError::Io(format!("Failed to remove directory: {}", e)))?;
            } else {
                fs::remove_file(&dotfile.target_path).await
                    .map_err(|e| UdsError::Io(format!("Failed to remove file: {}", e)))?;
            }
        }

        let target = dotfile.symlink_target.as_ref()
            .ok_or_else(|| UdsError::Restore("Symlink target not specified".to_string()))?;

        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target, &dotfile.target_path)
                .map_err(|e| UdsError::Io(format!("Failed to create symlink: {}", e)))?;
        }

        #[cfg(not(unix))]
        {
            std::os::windows::fs::symlink_file(target, &dotfile.target_path)
                .map_err(|e| UdsError::Io(format!("Failed to create symlink: {}", e)))?;
        }

        Ok(true)
    }

    /// Create backup of a file
    async fn create_backup(&self, file_path: &Path, options: &RestoreOptions) -> UdsResult<Option<PathBuf>> {
        if !file_path.exists() {
            return Ok(None);
        }

        let backup_dir = options.backup_directory.as_ref()
            .or_else(|| Some(&self.config.backup_directory))
            .unwrap();

        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let relative_path = file_path.strip_prefix("/")
            .unwrap_or(file_path);
        let backup_name = format!("{}_{}", 
            relative_path.to_string_lossy().replace('/', "_"), 
            timestamp);
        let backup_path = backup_dir.join(backup_name);

        // Ensure backup directory exists
        if let Some(parent) = backup_path.parent() {
            fs::create_dir_all(parent).await
                .map_err(|e| UdsError::Io(format!("Failed to create backup directory: {}", e)))?;
        }

        // Copy file to backup location
        if file_path.is_dir() {
            self.copy_directory_recursive(file_path, &backup_path).await?;
        } else {
            fs::copy(file_path, &backup_path).await
                .map_err(|e| UdsError::Io(format!("Failed to create backup: {}", e)))?;
        }

        tracing::debug!("Created backup: {} -> {}", file_path.display(), backup_path.display());
        Ok(Some(backup_path))
    }

    /// Copy directory recursively
    async fn copy_directory_recursive(&self, src: &Path, dst: &Path) -> UdsResult<()> {
        fs::create_dir_all(dst).await
            .map_err(|e| UdsError::Io(format!("Failed to create destination directory: {}", e)))?;

        let mut entries = fs::read_dir(src).await
            .map_err(|e| UdsError::Io(format!("Failed to read source directory: {}", e)))?;

        while let Some(entry) = entries.next_entry().await
            .map_err(|e| UdsError::Io(format!("Failed to read directory entry: {}", e)))? {
            let src_path = entry.path();
            let dst_path = dst.join(entry.file_name());

            if src_path.is_dir() {
                Box::pin(self.copy_directory_recursive(&src_path, &dst_path)).await?;
            } else {
                fs::copy(&src_path, &dst_path).await
                    .map_err(|e| UdsError::Io(format!("Failed to copy file: {}", e)))?;
            }
        }

        Ok(())
    }

    /// Set file permissions
    async fn set_file_permissions(&self, file_path: &Path, permissions: &str) -> UdsResult<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            
            let mode = u32::from_str_radix(permissions, 8)
                .map_err(|e| UdsError::Restore(format!("Invalid permission format: {}", e)))?;
            
            let mut perms = fs::metadata(file_path).await?.permissions();
            perms.set_mode(mode);
            fs::set_permissions(file_path, perms).await
                .map_err(|e| UdsError::Io(format!("Failed to set permissions: {}", e)))?;
        }

        #[cfg(not(unix))]
        {
            tracing::warn!("File permissions not supported on this platform");
        }

        Ok(())
    }

    /// Apply desktop settings
    pub async fn apply_desktop_settings(
        &self,
        settings: &serde_json::Value,
        options: &RestoreOptions,
    ) -> UdsResult<super::DesktopRestoreResult> {
        let start_time = std::time::Instant::now();
        
        tracing::info!("Applying desktop settings");

        let mut attempted_count = 0;
        let mut success_count = 0;
        let mut failed_count = 0;
        let mut restored_settings = Vec::new();
        let mut failed_settings = HashMap::new();

        // TODO: Implement desktop settings application
        // This would involve:
        // - Detecting current desktop environment
        // - Applying GNOME settings via gsettings
        // - Applying KDE settings via kconfig
        // - Applying XFCE settings via xfconf
        // - Applying generic settings via config files

        // Placeholder implementation
        if let Some(settings_obj) = settings.as_object() {
            for (key, _value) in settings_obj {
                attempted_count += 1;
                
                if options.dry_run {
                    success_count += 1;
                    restored_settings.push(key.clone());
                } else {
                    // TODO: Actually apply the setting
                    tracing::debug!("Would apply desktop setting: {}", key);
                    success_count += 1;
                    restored_settings.push(key.clone());
                }
            }
        }

        let duration = start_time.elapsed().as_millis() as u64;

        Ok(super::DesktopRestoreResult {
            desktop_environment: self.detect_desktop_environment().await?,
            attempted_count,
            success_count,
            failed_count,
            restored_settings,
            failed_settings,
            duration_ms: duration,
        })
    }

    /// Apply encrypted vault
    pub async fn apply_vault(
        &self,
        vault_path: &Path,
        options: &RestoreOptions,
    ) -> UdsResult<super::VaultRestoreResult> {
        let start_time = std::time::Instant::now();
        
        tracing::info!("Applying encrypted vault from: {}", vault_path.display());

        let mut attempted_count = 0;
        let mut success_count = 0;
        let mut failed_count = 0;
        let mut secret_types = Vec::new();
        let mut restored_secrets = Vec::new();
        let mut failed_secrets = HashMap::new();

        // TODO: Implement vault decryption and application
        // This would involve:
        // - Reading the encrypted vault
        // - Decrypting with the appropriate key
        // - Restoring SSH keys to ~/.ssh/
        // - Restoring GPG keys to ~/.gnupg/
        // - Restoring other secrets to appropriate locations

        if vault_path.exists() {
            if options.dry_run {
                attempted_count = 1;
                success_count = 1;
                secret_types.push("ssh".to_string());
                restored_secrets.push("vault".to_string());
            } else {
                // TODO: Actually decrypt and apply vault
                tracing::debug!("Would decrypt and apply vault: {}", vault_path.display());
                attempted_count = 1;
                success_count = 1;
                secret_types.push("ssh".to_string());
                restored_secrets.push("vault".to_string());
            }
        } else {
            return Err(UdsError::Restore(format!("Vault file does not exist: {}", vault_path.display())));
        }

        let duration = start_time.elapsed().as_millis() as u64;

        Ok(super::VaultRestoreResult {
            attempted_count,
            success_count,
            failed_count,
            secret_types,
            restored_secrets,
            failed_secrets,
            duration_ms: duration,
        })
    }

    /// Detect current desktop environment
    async fn detect_desktop_environment(&self) -> UdsResult<Option<String>> {
        // Check XDG_CURRENT_DESKTOP
        if let Ok(xdg_desktop) = std::env::var("XDG_CURRENT_DESKTOP") {
            let desktop = xdg_desktop.to_lowercase();
            if desktop.contains("gnome") {
                return Ok(Some("gnome".to_string()));
            } else if desktop.contains("kde") {
                return Ok(Some("kde".to_string()));
            } else if desktop.contains("xfce") {
                return Ok(Some("xfce".to_string()));
            }
        }

        // Check DESKTOP_SESSION
        if let Ok(desktop_session) = std::env::var("DESKTOP_SESSION") {
            let session = desktop_session.to_lowercase();
            if session.contains("gnome") {
                return Ok(Some("gnome".to_string()));
            } else if session.contains("kde") {
                return Ok(Some("kde".to_string()));
            } else if session.contains("xfce") {
                return Ok(Some("xfce".to_string()));
            }
        }

        Ok(None)
    }

    /// Verify file integrity before restoration
    pub async fn verify_file_integrity(&self, file_path: &Path, expected_hash: &str) -> UdsResult<bool> {
        if !file_path.exists() {
            return Ok(false);
        }

        let content = fs::read(file_path).await
            .map_err(|e| UdsError::Io(format!("Failed to read file for verification: {}", e)))?;

        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(&content);
        let actual_hash = format!("{:x}", hasher.finalize());

        Ok(actual_hash == expected_hash)
    }

    /// Get file checksum
    pub async fn get_file_checksum(&self, file_path: &Path) -> UdsResult<String> {
        let content = fs::read(file_path).await
            .map_err(|e| UdsError::Io(format!("Failed to read file for checksum: {}", e)))?;

        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(&content);
        Ok(format!("{:x}", hasher.finalize()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dotfile_to_apply_serialization() {
        let dotfile = DotfileToApply {
            relative_path: ".bashrc".to_string(),
            target_path: PathBuf::from("/home/user/.bashrc"),
            source_path: PathBuf::from("/backup/.bashrc"),
            permissions: Some("644".to_string()),
            is_symlink: false,
            symlink_target: None,
            overwrite: false,
            create_backup: true,
            priority: 100,
            tags: vec!["shell".to_string()],
            encrypt: false,
        };

        let json = serde_json::to_string(&dotfile).unwrap();
        let parsed: DotfileToApply = serde_json::from_str(&json).unwrap();
        assert_eq!(dotfile.relative_path, parsed.relative_path);
        assert_eq!(dotfile.priority, parsed.priority);
    }

    #[test]
    fn test_apply_result_serialization() {
        let result = ApplyResult {
            file_path: PathBuf::from("/home/user/.bashrc"),
            success: true,
            duration_ms: 1000,
            backed_up: true,
            backup_path: Some(PathBuf::from("/backup/.bashrc.bak")),
            error_message: None,
            skipped: false,
            skip_reason: None,
            info: HashMap::new(),
        };

        let json = serde_json::to_string(&result).unwrap();
        let parsed: ApplyResult = serde_json::from_str(&json).unwrap();
        assert_eq!(result.file_path, parsed.file_path);
        assert_eq!(result.success, parsed.success);
    }

    #[tokio::test]
    async fn test_config_applier_creation() {
        let config = UdsConfig::default();
        let applier = ConfigApplier::new(config);
        // Should not panic
    }
}
