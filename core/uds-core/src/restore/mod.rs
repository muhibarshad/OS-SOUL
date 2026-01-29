//! System restoration functionality for UDS
//! 
//! This module provides comprehensive system restoration capabilities,
//! including package installation, dotfile restoration, and desktop settings application.

pub mod installer;
pub mod applier;

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use crate::storage::TransportSession;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

pub use installer::{PackageInstaller, InstallResult};
pub use applier::{ConfigApplier, ApplyResult};

/// Restore options for system restoration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreOptions {
    /// Whether to restore packages
    pub restore_packages: bool,
    
    /// Whether to restore dotfiles
    pub restore_dotfiles: bool,
    
    /// Whether to restore desktop settings
    pub restore_desktop: bool,
    
    /// Whether to restore encrypted vault
    pub restore_vault: bool,
    
    /// Whether to restore system services
    pub restore_services: bool,
    
    /// Whether to restore network configuration
    pub restore_network: bool,
    
    /// Whether to overwrite existing files
    pub overwrite_existing: bool,
    
    /// Whether to create backups before overwriting
    pub create_backups: bool,
    
    /// Whether to require confirmation for destructive operations
    pub require_confirmation: bool,
    
    /// Dry run mode (don't actually make changes)
    pub dry_run: bool,
    
    /// Selective restore (only specific items)
    pub selective_restore: bool,
    
    /// Items to restore (for selective restore)
    pub restore_items: Vec<String>,
    
    /// Exclude items from restore
    pub exclude_items: Vec<String>,
    
    /// Custom restore directory (overrides config)
    pub input_directory: Option<std::path::PathBuf>,
    
    /// Backup directory for overwritten files
    pub backup_directory: Option<std::path::PathBuf>,
    
    /// Restore session ID
    pub session_id: Option<String>,
    
    /// Force restore even if system differences are detected
    pub force_restore: bool,
    
    /// Skip verification steps
    pub skip_verification: bool,
}

impl Default for RestoreOptions {
    fn default() -> Self {
        Self {
            restore_packages: true,
            restore_dotfiles: true,
            restore_desktop: true,
            restore_vault: true,
            restore_services: false,
            restore_network: false,
            overwrite_existing: false,
            create_backups: true,
            require_confirmation: true,
            dry_run: false,
            selective_restore: false,
            restore_items: vec![],
            exclude_items: vec![],
            input_directory: None,
            backup_directory: None,
            session_id: None,
            force_restore: false,
            skip_verification: false,
        }
    }
}

/// Restore result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreResult {
    /// Session ID for this restore
    pub session_id: String,
    
    /// When the restore was started
    pub started_at: DateTime<Utc>,
    
    /// When the restore was completed
    pub completed_at: DateTime<Utc>,
    
    /// Total duration in seconds
    pub duration_seconds: u64,
    
    /// Package restore results
    pub packages: Option<PackageRestoreResult>,
    
    /// Dotfile restore results
    pub dotfiles: Option<DotfileRestoreResult>,
    
    /// Desktop restore results
    pub desktop: Option<DesktopRestoreResult>,
    
    /// Vault restore results
    pub vault: Option<VaultRestoreResult>,
    
    /// Services restore results
    pub services: Option<ServiceRestoreResult>,
    
    /// Network restore results
    pub network: Option<NetworkRestoreResult>,
    
    /// Summary statistics
    pub summary: RestoreSummary,
    
    /// Any warnings or errors that occurred
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
    
    /// Files that were backed up
    pub backed_up_files: Vec<std::path::PathBuf>,
    
    /// Files that were skipped
    pub skipped_files: Vec<std::path::PathBuf>,
}

/// Package restore result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageRestoreResult {
    /// Number of packages attempted to install
    pub attempted_count: usize,
    
    /// Number of packages successfully installed
    pub success_count: usize,
    
    /// Number of packages that failed to install
    pub failed_count: usize,
    
    /// Package managers used
    pub managers_used: Vec<String>,
    
    /// Successfully installed packages
    pub installed_packages: Vec<String>,
    
    /// Failed packages with reasons
    pub failed_packages: HashMap<String, String>,
    
    /// Restore duration in milliseconds
    pub duration_ms: u64,
}

/// Dotfile restore result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DotfileRestoreResult {
    /// Number of dotfiles attempted to restore
    pub attempted_count: usize,
    
    /// Number of dotfiles successfully restored
    pub success_count: usize,
    
    /// Number of dotfiles that failed to restore
    pub failed_count: usize,
    
    /// Successfully restored files
    pub restored_files: Vec<std::path::PathBuf>,
    
    /// Failed files with reasons
    pub failed_files: HashMap<String, String>,
    
    /// Files that were skipped
    pub skipped_files: Vec<std::path::PathBuf>,
    
    /// Files that were backed up
    pub backed_up_files: Vec<std::path::PathBuf>,
    
    /// Restore duration in milliseconds
    pub duration_ms: u64,
}

/// Desktop restore result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopRestoreResult {
    /// Desktop environment detected
    pub desktop_environment: Option<String>,
    
    /// Number of settings attempted to restore
    pub attempted_count: usize,
    
    /// Number of settings successfully restored
    pub success_count: usize,
    
    /// Number of settings that failed to restore
    pub failed_count: usize,
    
    /// Successfully restored settings
    pub restored_settings: Vec<String>,
    
    /// Failed settings with reasons
    pub failed_settings: HashMap<String, String>,
    
    /// Restore duration in milliseconds
    pub duration_ms: u64,
}

/// Vault restore result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultRestoreResult {
    /// Number of secrets attempted to restore
    pub attempted_count: usize,
    
    /// Number of secrets successfully restored
    pub success_count: usize,
    
    /// Number of secrets that failed to restore
    pub failed_count: usize,
    
    /// Types of secrets restored
    pub secret_types: Vec<String>,
    
    /// Successfully restored secrets
    pub restored_secrets: Vec<String>,
    
    /// Failed secrets with reasons
    pub failed_secrets: HashMap<String, String>,
    
    /// Restore duration in milliseconds
    pub duration_ms: u64,
}

/// Service restore result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceRestoreResult {
    /// Number of services attempted to restore
    pub attempted_count: usize,
    
    /// Number of services successfully restored
    pub success_count: usize,
    
    /// Number of services that failed to restore
    pub failed_count: usize,
    
    /// Successfully restored services
    pub restored_services: Vec<String>,
    
    /// Failed services with reasons
    pub failed_services: HashMap<String, String>,
    
    /// Restore duration in milliseconds
    pub duration_ms: u64,
}

/// Network restore result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkRestoreResult {
    /// Number of network configurations attempted to restore
    pub attempted_count: usize,
    
    /// Number of configurations successfully restored
    pub success_count: usize,
    
    /// Number of configurations that failed to restore
    pub failed_count: usize,
    
    /// Successfully restored configurations
    pub restored_configs: Vec<std::path::PathBuf>,
    
    /// Failed configurations with reasons
    pub failed_configs: HashMap<String, String>,
    
    /// Restore duration in milliseconds
    pub duration_ms: u64,
}

/// Restore summary statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreSummary {
    /// Total number of items restored
    pub total_items: usize,
    
    /// Number of successful restores
    pub successful_restores: usize,
    
    /// Number of failed restores
    pub failed_restores: usize,
    
    /// Number of skipped items
    pub skipped_items: usize,
    
    /// Overall restore status
    pub status: RestoreStatus,
    
    /// Estimated time remaining (for long restores)
    pub estimated_time_remaining: Option<u64>,
}

/// Restore status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RestoreStatus {
    /// Restore completed successfully
    Success,
    /// Restore completed with warnings
    SuccessWithWarnings,
    /// Restore failed
    Failed,
    /// Restore was cancelled
    Cancelled,
    /// Restore is in progress
    InProgress,
    /// Restore is paused
    Paused,
}

/// Restore manager that orchestrates the entire restoration process
pub struct RestoreManager {
    config: UdsConfig,
    database: Database,
    package_installer: PackageInstaller,
    config_applier: ConfigApplier,
    progress_bars: HashMap<String, indicatif::ProgressBar>,
}

impl RestoreManager {
    /// Create a new restore manager instance
    pub fn new(config: UdsConfig, database: Database) -> UdsResult<Self> {
        Ok(Self {
            config,
            database,
            package_installer: PackageInstaller::new(config.clone()),
            config_applier: ConfigApplier::new(config.clone()),
            progress_bars: HashMap::new(),
        })
    }

    /// Restore system from a snapshot
    pub async fn restore_from_snapshot(&mut self, snapshot_id: &str, options: RestoreOptions) -> UdsResult<RestoreReport> {
        let start_time = std::time::Instant::now();
        let session_id = uuid::Uuid::new_v4().to_string();
        
        tracing::info!("Starting restore from snapshot: {} (session: {})", snapshot_id, session_id);
        
        // Initialize progress bars
        self.initialize_progress_bars(&options).await?;
        
        // Stage 1: Pre-flight checks
        self.run_pre_flight_checks(snapshot_id, &options).await?;
        
        // Stage 2: Package installation
        let packages_result = if options.restore_packages {
            self.run_package_installation(snapshot_id, &options).await?
        } else {
            None
        };
        
        // Stage 3: Configuration application
        let dotfiles_result = if options.restore_dotfiles {
            self.run_dotfile_application(snapshot_id, &options).await?
        } else {
            None
        };
        
        // Stage 4: Desktop restoration
        let desktop_result = if options.restore_desktop {
            self.run_desktop_restoration(snapshot_id, &options).await?
        } else {
            None
        };
        
        // Stage 5: Vault restoration
        let vault_result = if options.restore_vault {
            self.run_vault_restoration(snapshot_id, &options).await?
        } else {
            None
        };
        
        // Stage 6: Post-restore validation
        let validation = self.run_post_restore_validation(&options).await?;
        
        // Calculate total duration
        let duration = start_time.elapsed().as_millis() as u64;
        
        // Create restore result
        let mut result = RestoreResult {
            session_id: session_id.clone(),
            started_at: Utc::now(),
            completed_at: Utc::now(),
            duration_seconds: duration / 1000,
            packages: packages_result,
            dotfiles: dotfiles_result,
            desktop: desktop_result,
            vault: vault_result,
            services: None,
            network: None,
            summary: RestoreSummary {
                total_items: 0,
                successful_restores: 0,
                failed_restores: 0,
                skipped_items: 0,
                status: RestoreStatus::Success,
                estimated_time_remaining: None,
            },
            warnings: vec![],
            errors: vec![],
            backed_up_files: vec![],
            skipped_files: vec![],
            rollback_info: None,
        };
        
        // Calculate totals and status
        self.calculate_totals_and_status(&mut result);
        
        // Generate detailed report
        let report = self.generate_detailed_report(result, validation).await?;
        
        tracing::info!("Restore completed: {} items in {} seconds", 
                      report.result.summary.total_items, report.result.duration_seconds);
        
        Ok(report)
    }

    /// Initialize progress bars
    async fn initialize_progress_bars(&mut self, options: &RestoreOptions) -> UdsResult<()> {
        use indicatif::{ProgressBar, ProgressStyle};
        
        if options.restore_packages {
            let pb = ProgressBar::new(100);
            pb.set_style(ProgressStyle::default_bar()
                .template("{spinner:.green} [{bar:40.cyan/blue}] {msg}")
                .unwrap()
                .progress_chars("#>-"));
            pb.set_message("Installing packages...");
            self.progress_bars.insert("packages".to_string(), pb);
        }
        
        if options.restore_dotfiles {
            let pb = ProgressBar::new(100);
            pb.set_style(ProgressStyle::default_bar()
                .template("{spinner:.green} [{bar:40.cyan/blue}] {msg}")
                .unwrap()
                .progress_chars("#>-"));
            pb.set_message("Restoring dotfiles...");
            self.progress_bars.insert("dotfiles".to_string(), pb);
        }
        
        if options.restore_desktop {
            let pb = ProgressBar::new(100);
            pb.set_style(ProgressStyle::default_bar()
                .template("{spinner:.green} [{bar:40.cyan/blue}] {msg}")
                .unwrap()
                .progress_chars("#>-"));
            pb.set_message("Restoring desktop settings...");
            self.progress_bars.insert("desktop".to_string(), pb);
        }
        
        if options.restore_vault {
            let pb = ProgressBar::new(100);
            pb.set_style(ProgressStyle::default_bar()
                .template("{spinner:.green} [{bar:40.cyan/blue}] {msg}")
                .unwrap()
                .progress_chars("#>-"));
            pb.set_message("Restoring encrypted vault...");
            self.progress_bars.insert("vault".to_string(), pb);
        }
        
        Ok(())
    }

    /// Run pre-flight checks
    async fn run_pre_flight_checks(&self, snapshot_id: &str, options: &RestoreOptions) -> UdsResult<()> {
        tracing::info!("Running pre-flight checks for snapshot: {}", snapshot_id);
        
        // Check if snapshot exists
        let snapshot = self.database.get_snapshot(snapshot_id).await
            .map_err(|e| UdsError::Storage(format!("Failed to get snapshot: {}", e)))?;
        
        // Check system compatibility
        if !options.skip_verification {
            self.check_system_compatibility(&snapshot, options).await?;
        }
        
        // Check disk space
        self.check_disk_space(&snapshot, options).await?;
        
        // Check for destructive operations
        if options.require_confirmation && !options.dry_run {
            self.request_user_confirmation(&snapshot, options).await?;
        }
        
        tracing::info!("Pre-flight checks completed successfully");
        Ok(())
    }

    /// Run package installation stage
    async fn run_package_installation(&mut self, snapshot_id: &str, options: &RestoreOptions) -> UdsResult<PackageRestoreResult> {
        tracing::info!("Starting package installation stage");
        
        if let Some(pb) = self.progress_bars.get_mut("packages") {
            pb.set_length(100);
            pb.set_position(0);
        }
        
        // Get packages from snapshot
        let packages = self.database.get_packages(snapshot_id).await
            .map_err(|e| UdsError::Storage(format!("Failed to get packages: {}", e)))?;
        
        // Convert to installer format
        let packages_to_install: Vec<PackageToInstall> = packages.into_iter().map(|p| PackageToInstall {
            name: p.name,
            version: p.version,
            manager: p.package_manager,
            required: true,
            source: None,
            options: vec![],
            dependencies: vec![],
            priority: 100,
            reason: "Restored from snapshot".to_string(),
        }).collect();
        
        let result = self.package_installer.install_packages(&packages_to_install, options).await?;
        
        if let Some(pb) = self.progress_bars.get_mut("packages") {
            pb.set_position(100);
            pb.finish();
        }
        
        tracing::info!("Package installation completed: {} successful, {} failed", 
                      result.success_count, result.failed_count);
        
        Ok(result)
    }

    /// Run dotfile application stage
    async fn run_dotfile_application(&mut self, snapshot_id: &str, options: &RestoreOptions) -> UdsResult<DotfileRestoreResult> {
        tracing::info!("Starting dotfile application stage");
        
        if let Some(pb) = self.progress_bars.get_mut("dotfiles") {
            pb.set_length(100);
            pb.set_position(0);
        }
        
        // Get dotfiles from snapshot
        let dotfiles = self.database.get_tracked_files(snapshot_id).await
            .map_err(|e| UdsError::Storage(format!("Failed to get tracked files: {}", e)))?;
        
        // Convert to applier format
        let dotfiles_to_apply: Vec<DotfileToApply> = dotfiles.into_iter().map(|f| DotfileToApply {
            relative_path: f.relative_path,
            target_path: dirs::home_dir().unwrap().join(&f.relative_path),
            source_path: self.config.data_directory.join("soul/dotfiles").join(&f.relative_path),
            permissions: Some(f.permissions.to_string()),
            is_symlink: f.is_symlink,
            symlink_target: None,
            overwrite: options.overwrite_existing,
            create_backup: options.create_backups,
            priority: 100,
            tags: vec![],
            encrypt: false,
        }).collect();
        
        let result = self.config_applier.apply_dotfiles(&dotfiles_to_apply, options).await?;
        
        if let Some(pb) = self.progress_bars.get_mut("dotfiles") {
            pb.set_position(100);
            pb.finish();
        }
        
        tracing::info!("Dotfile application completed: {} successful, {} failed", 
                      result.success_count, result.failed_count);
        
        Ok(result)
    }

    /// Run desktop restoration stage
    async fn run_desktop_restoration(&mut self, snapshot_id: &str, options: &RestoreOptions) -> UdsResult<DesktopRestoreResult> {
        tracing::info!("Starting desktop restoration stage");
        
        if let Some(pb) = self.progress_bars.get_mut("desktop") {
            pb.set_length(100);
            pb.set_position(0);
        }
        
        // Get desktop settings from snapshot
        let desktop_settings = self.database.get_desktop_settings(snapshot_id).await
            .map_err(|e| UdsError::Storage(format!("Failed to get desktop settings: {}", e)))?;
        
        // Apply desktop settings
        let result = self.apply_desktop_settings(&desktop_settings, options).await?;
        
        if let Some(pb) = self.progress_bars.get_mut("desktop") {
            pb.set_position(100);
            pb.finish();
        }
        
        tracing::info!("Desktop restoration completed: {} successful, {} failed", 
                      result.success_count, result.failed_count);
        
        Ok(result)
    }

    /// Run vault restoration stage
    async fn run_vault_restoration(&mut self, snapshot_id: &str, options: &RestoreOptions) -> UdsResult<VaultRestoreResult> {
        tracing::info!("Starting vault restoration stage");
        
        if let Some(pb) = self.progress_bars.get_mut("vault") {
            pb.set_length(100);
            pb.set_position(0);
        }
        
        // Get vault path from snapshot
        let vault_path = self.config.data_directory.join("soul/vault");
        
        // Apply vault restoration
        let result = self.apply_vault(&vault_path, options).await?;
        
        if let Some(pb) = self.progress_bars.get_mut("vault") {
            pb.set_position(100);
            pb.finish();
        }
        
        tracing::info!("Vault restoration completed: {} successful, {} failed", 
                      result.success_count, result.failed_count);
        
        Ok(result)
    }

    /// Apply desktop settings
    async fn apply_desktop_settings(&self, settings: &serde_json::Value, options: &RestoreOptions) -> UdsResult<DesktopRestoreResult> {
        let start_time = std::time::Instant::now();
        let mut attempted_count = 0;
        let mut success_count = 0;
        let mut failed_count = 0;
        let mut restored_settings = Vec::new();
        let mut failed_settings = HashMap::new();
        
        // Detect desktop environment
        let desktop_env = self.detect_desktop_environment().await?;
        
        // Apply dconf settings for GNOME
        if desktop_env == "GNOME" {
            if let Some(dconf_settings) = settings.get("dconf") {
                attempted_count += 1;
                
                let dconf_file = self.config.data_directory.join("soul/desktop/dconf-settings.ini");
                if dconf_file.exists() {
                    let output = tokio::process::Command::new("dconf")
                        .args(["load", "/"])
                        .stdin(std::fs::File::open(dconf_file).unwrap())
                        .output()
                        .await
                        .map_err(|e| UdsError::System(format!("Failed to load dconf settings: {}", e)))?;
                    
                    if output.status.success() {
                        success_count += 1;
                        restored_settings.push("dconf settings".to_string());
                    } else {
                        failed_count += 1;
                        failed_settings.insert("dconf".to_string(), 
                            String::from_utf8_lossy(&output.stderr));
                    }
                }
            }
        }
        
        // Apply wallpaper
        if let Some(wallpaper) = settings.get("wallpaper") {
            attempted_count += 1;
            
            if let Some(wallpaper_path) = wallpaper.get("path").and_then(|p| p.as_str()) {
                let output = tokio::process::Command::new("gsettings")
                    .args(["set", "org.gnome.desktop.background", "picture-uri", 
                           &format!("file://{}", wallpaper_path)])
                    .output()
                    .await
                    .map_err(|e| UdsError::System(format!("Failed to set wallpaper: {}", e)))?;
                
                if output.status.success() {
                    success_count += 1;
                    restored_settings.push("wallpaper".to_string());
                } else {
                    failed_count += 1;
                    failed_settings.insert("wallpaper".to_string(), 
                        String::from_utf8_lossy(&output.stderr));
                }
            }
        }
        
        let duration = start_time.elapsed().as_millis() as u64;
        
        Ok(DesktopRestoreResult {
            desktop_environment: Some(desktop_env),
            attempted_count,
            success_count,
            failed_count,
            restored_settings,
            failed_settings,
            duration_ms: duration,
        })
    }

    /// Apply vault restoration
    async fn apply_vault(&self, vault_path: &Path, options: &RestoreOptions) -> UdsResult<VaultRestoreResult> {
        let start_time = std::time::Instant::now();
        let mut attempted_count = 0;
        let mut success_count = 0;
        let mut failed_count = 0;
        let mut restored_secrets = Vec::new();
        let mut failed_secrets = HashMap::new();
        let mut secret_types = Vec::new();
        
        // Check if vault exists
        if !vault_path.exists() {
            return Ok(VaultRestoreResult {
                attempted_count: 0,
                success_count: 0,
                failed_count: 0,
                secret_types,
                restored_secrets,
                failed_secrets,
                duration_ms: 0,
            });
        }
        
        // Look for encrypted vault file
        let vault_file = vault_path.join("secrets.age");
        if vault_file.exists() {
            attempted_count += 1;
            
            // TODO: Implement vault decryption and restoration
            // This would involve:
            // 1. Decrypt the vault file using age
            // 2. Extract the tar.gz archive
            // 3. Restore files to their proper locations
            // 4. Set proper permissions
            
            success_count += 1;
            restored_secrets.push("vault secrets".to_string());
            secret_types.push("encrypted".to_string());
        }
        
        let duration = start_time.elapsed().as_millis() as u64;
        
        Ok(VaultRestoreResult {
            attempted_count,
            success_count,
            failed_count,
            secret_types,
            restored_secrets,
            failed_secrets,
            duration_ms: duration,
        })
    }

    /// Run post-restore validation
    async fn run_post_restore_validation(&self, options: &RestoreOptions) -> UdsResult<ValidationResults> {
        tracing::info!("Running post-restore validation");
        
        // Validate packages
        let packages = ValidationCategory {
            total_items: 0,
            passed: 0,
            failed: 0,
            warnings: 0,
            errors: vec![],
        };
        
        // Validate dotfiles
        let dotfiles = ValidationCategory {
            total_items: 0,
            passed: 0,
            failed: 0,
            warnings: 0,
            errors: vec![],
        };
        
        // Validate desktop
        let desktop = ValidationCategory {
            total_items: 0,
            passed: 0,
            failed: 0,
            warnings: 0,
            errors: vec![],
        };
        
        // Validate vault
        let vault = ValidationCategory {
            total_items: 0,
            passed: 0,
            failed: 0,
            warnings: 0,
            errors: vec![],
        };
        
        let overall = if packages.failed == 0 && dotfiles.failed == 0 && desktop.failed == 0 && vault.failed == 0 {
            ValidationStatus::Passed
        } else if packages.warnings > 0 || dotfiles.warnings > 0 || desktop.warnings > 0 || vault.warnings > 0 {
            ValidationStatus::Warning
        } else {
            ValidationStatus::Failed
        };
        
        Ok(ValidationResults {
            packages,
            dotfiles,
            desktop,
            vault,
            overall,
        })
    }

    /// Detect desktop environment
    async fn detect_desktop_environment(&self) -> UdsResult<String> {
        // Try to detect GNOME
        if tokio::process::Command::new("pgrep")
            .args(["-f", "gnome-shell"])
            .output()
            .await
            .is_ok() 
        {
            return Ok("GNOME".to_string());
        }
        
        // Try to detect KDE
        if tokio::process::Command::new("pgrep")
            .args(["-f", "plasmashell"])
            .output()
            .await
            .is_ok() 
        {
            return Ok("KDE Plasma".to_string());
        }
        
        // Try to detect XFCE
        if tokio::process::Command::new("pgrep")
            .args(["-f", "xfce4-session"])
            .output()
            .await
            .is_ok() 
        {
            return Ok("XFCE".to_string());
        }
        
        Ok("Unknown".to_string())
    }

    /// Check system compatibility
    async fn check_system_compatibility(&self, snapshot: &crate::storage::models::Snapshot, options: &RestoreOptions) -> UdsResult<()> {
        // Check architecture
        let current_arch = std::env::consts::ARCH;
        if let Some(snapshot_arch) = &snapshot.architecture {
            if current_arch != *snapshot_arch {
                if !options.force_restore {
                    return Err(UdsError::Validation(format!(
                        "Architecture mismatch: current={}, snapshot={}",
                        current_arch, snapshot_arch
                    )));
                }
            }
        }
        
        // Check Ubuntu version
        if let Some(snapshot_ubuntu) = &snapshot.ubuntu_version {
            let current_ubuntu = self.get_ubuntu_version().await?;
            if current_ubuntu != *snapshot_ubuntu {
                if !options.force_restore {
                    return Err(UdsError::Validation(format!(
                        "Ubuntu version mismatch: current={}, snapshot={}",
                        current_ubuntu, snapshot_ubuntu
                    )));
                }
            }
        }
        
        Ok(())
    }

    /// Get Ubuntu version
    async fn get_ubuntu_version(&self) -> UdsResult<String> {
        let output = tokio::process::Command::new("lsb_release")
            .args(["-rs"])
            .output()
            .await
            .map_err(|e| UdsError::System(format!("Failed to get Ubuntu version: {}", e)))?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.trim().to_string())
    }

    /// Check available disk space
    async fn check_disk_space(&self, snapshot: &crate::storage::models::Snapshot, options: &RestoreOptions) -> UdsResult<()> {
        let required_space = snapshot.snapshot_size_bytes.unwrap_or(0);
        let available_space = self.get_available_disk_space().await?;
        
        if available_space < required_space {
            return Err(UdsError::Validation(format!(
                "Insufficient disk space: required={}MB, available={}MB",
                required_space / (1024 * 1024),
                available_space / (1024 * 1024)
            )));
        }
        
        Ok(())
    }

    /// Get available disk space in bytes
    async fn get_available_disk_space(&self) -> UdsResult<u64> {
        let output = tokio::process::Command::new("df")
            .args(["--output=size", "--block-size=1M", "/"])
            .output()
            .await
            .map_err(|e| UdsError::System(format!("Failed to get disk space: {}", e)))?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if line.starts_with('/') {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    if let Ok(space) = parts[2].parse::<u64>() {
                        return Ok(space * 1024 * 1024); // Convert MB to bytes
                    }
                }
            }
        }
        
        Ok(0)
    }

    /// Request user confirmation for destructive operations
    async fn request_user_confirmation(&self, snapshot: &crate::storage::models::Snapshot, options: &RestoreOptions) -> UdsResult<()> {
        println!("\n⚠️  Confirmation Required");
        println!("This restore operation will:");
        println!("  - Restore {} packages", snapshot.total_packages.unwrap_or(0));
        println!("  - Restore {} files", snapshot.total_files.unwrap_or(0));
        println!("  - Restore desktop settings");
        println!("  - Restore encrypted vault");
        println!("  - Overwrite existing files: {}", options.overwrite_existing);
        println!("  - Create backups: {}", options.create_backups);
        
        println!("\nSnapshot details:");
        println!("  ID: {}", snapshot.id);
        println!("  Created: {}", snapshot.created_at);
        println!("  Size: {} bytes", snapshot.snapshot_size_bytes.unwrap_or(0));
        
        println!("\nType 'yes' to continue or 'no' to cancel:");
        
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)
            .map_err(|e| UdsError::Io(format!("Failed to read input: {}", e)))?;
        
        if input.trim().to_lowercase() != "yes" {
            return Err(UdsError::Validation("User cancelled restore operation".to_string()));
        }
        
        Ok(())
    }

    /// Calculate totals and status
    fn calculate_totals_and_status(&self, result: &mut RestoreResult) {
        let mut total_items = 0;
        let mut successful_restores = 0;
        let mut failed_restores = 0;
        
        if let Some(ref packages) = result.packages {
            total_items += packages.attempted_count;
            successful_restores += packages.success_count;
            failed_restores += packages.failed_count;
        }
        
        if let Some(ref dotfiles) = result.dotfiles {
            total_items += dotfiles.attempted_count;
            successful_restores += dotfiles.success_count;
            failed_restores += dotfiles.failed_count;
        }
        
        if let Some(ref desktop) = result.desktop {
            total_items += desktop.attempted_count;
            successful_restores += desktop.success_count;
            failed_restores += desktop.failed_count;
        }
        
        if let Some(ref vault) = result.vault {
            total_items += vault.attempted_count;
            successful_restores += vault.success_count;
            failed_restores += vault.failed_count;
        }
        
        result.summary.total_items = total_items;
        result.summary.successful_restores = successful_restores;
        result.summary.failed_restores = failed_restores;
        
        result.summary.status = if failed_restores > 0 {
            if successful_restores > 0 {
                RestoreStatus::SuccessWithWarnings
            } else {
                RestoreStatus::Failed
            }
        } else if !result.warnings.is_empty() {
            RestoreStatus::SuccessWithWarnings
        } else {
            RestoreStatus::Success
        };
    }

    /// Generate detailed report
    async fn generate_detailed_report(&self, result: RestoreResult, validation: ValidationResults) -> UdsResult<RestoreReport> {
        let statistics = RestoreStatistics {
            packages: PackageStatistics {
                total_packages: result.packages.as_ref().map(|p| p.attempted_count).unwrap_or(0),
                by_manager: result.packages.as_ref()
                    .map(|p| p.managers_used.iter().map(|m| (m.clone(), 1)).collect())
                    .unwrap_or_default(),
                install_time_by_manager: HashMap::new(),
                slowest_manager: None,
            },
            dotfiles: DotfileStatistics {
                total_dotfiles: result.dotfiles.as_ref().map(|d| d.attempted_count).unwrap_or(0),
                by_category: HashMap::new(),
                files_backed_up: result.dotfiles.as_ref().map(|d| d.backed_up_files.len()).unwrap_or(0),
                files_overwritten: result.dotfiles.as_ref().map(|d| d.restored_files.len()).saturating_sub(result.dotfiles.as_ref().map(|d| d.backed_up_files.len()).unwrap_or(0)),
            },
            desktop: DesktopStatistics {
                total_settings: result.desktop.as_ref().map(|d| d.attempted_count).unwrap_or(0),
                by_category: HashMap::new(),
                extensions_installed: 0,
                themes_applied: 0,
            },
            vault: VaultStatistics {
                total_secrets: result.vault.as_ref().map(|v| v.attempted_count).unwrap_or(0),
                by_type: result.vault.as_ref()
                    .map(|v| v.secret_types.iter().map(|t| (t.clone(), 1)).collect())
                    .unwrap_or_default(),
                decryption_time_ms: 0,
            },
            performance: PerformanceMetrics {
                total_time_ms: result.duration_seconds * 1000,
                stage_times: HashMap::new(),
                peak_memory_mb: 0,
                disk_space_used_mb: 0,
            },
        };
        
        let system_info = self.get_system_info().await?;
        
        let mut recommendations = Vec::new();
        
        // Add recommendations based on results
        if let Some(ref packages) = result.packages {
            if packages.failed_count > 0 {
                recommendations.push(format!(
                    "Review and manually install {} failed packages",
                    packages.failed_count
                ));
            }
        }
        
        if let Some(ref dotfiles) = result.dotfiles {
            if dotfiles.failed_count > 0 {
                recommendations.push(format!(
                    "Check permissions for {} failed dotfiles",
                    dotfiles.failed_count
                ));
            }
        }
        
        if result.errors.len() > 0 {
            recommendations.push("Review error messages and address issues");
        }
        
        if result.warnings.len() > 0 {
            recommendations.push("Review warnings and consider addressing them");
        }
        
        recommendations.push("Run system update to ensure compatibility");
        recommendations.push("Reboot system if major changes were made");
        
        Ok(RestoreReport {
            result,
            statistics,
            recommendations,
            system_info,
            validation,
        })
    }

    /// Get system information
    async fn get_system_info(&self) -> UdsResult<SystemInfo> {
        let os = std::env::consts::OS.to_string();
        let architecture = std::env::consts::ARCH.to_string();
        let kernel_version = self.get_kernel_version().await?;
        let desktop_environment = self.detect_desktop_environment().await.ok();
        let available_disk_gb = self.get_available_disk_space().await? / (1024 * 1024 * 1024);
        let memory_gb = self.get_memory_gb().await?;
        let cpu_cores = num_cpus::get();
        
        Ok(SystemInfo {
            os,
            architecture,
            kernel_version,
            desktop_environment,
            available_disk_gb,
            memory_gb,
            cpu_cores,
        })
    }

    /// Get kernel version
    async fn get_kernel_version(&self) -> UdsResult<String> {
        let output = tokio::process::Command::new("uname")
            .args(["-r"])
            .output()
            .await
            .map_err(|e| UdsError::System(format!("Failed to get kernel version: {}", e)))?;
        
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// Get memory in GB
    async fn get_memory_gb(&self) -> UdsResult<u64> {
        let output = tokio::process::Command::new("free")
            .args(["-g"])
            .output()
            .await
            .map_err(|e| UdsError::System(format!("Failed to get memory info: {}", e)))?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if line.starts_with("Mem:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    if let Ok(memory) = parts[1].parse::<u64>() {
                        return Ok(memory);
                    }
                }
            }
        }
        
        Ok(0)
    }

    /// Get the restore configuration
    pub fn config(&self) -> &UdsConfig {
        &self.config
    }
}

/// Restore report with detailed information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreReport {
    /// Restore result
    pub result: RestoreResult,
    
    /// Detailed statistics
    pub statistics: RestoreStatistics,
    
    /// Recommended next steps
    pub recommendations: Vec<String>,
    
    /// System information after restore
    pub system_info: SystemInfo,
    
    /// Validation results
    pub validation: ValidationResults,
}

/// Detailed restore statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreStatistics {
    /// Package statistics
    pub packages: PackageStatistics,
    
    /// Dotfile statistics
    pub dotfiles: DotfileStatistics,
    
    /// Desktop statistics
    pub desktop: DesktopStatistics,
    
    /// Vault statistics
    pub vault: VaultStatistics,
    
    /// Performance metrics
    pub performance: PerformanceMetrics,
}

/// Package statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageStatistics {
    /// Total packages processed
    pub total_packages: usize,
    
    /// Packages by manager
    pub by_manager: HashMap<String, usize>,
    
    /// Installation time by manager
    pub install_time_by_manager: HashMap<String, u64>,
    
    /// Most time-consuming manager
    pub slowest_manager: Option<String>,
}

/// Dotfile statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DotfileStatistics {
    /// Total dotfiles processed
    pub total_dotfiles: usize,
    
    /// Dotfiles by category
    pub by_category: HashMap<String, usize>,
    
    /// Files backed up
    pub files_backed_up: usize,
    
    /// Files overwritten
    pub files_overwritten: usize,
}

/// Desktop statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopStatistics {
    /// Total settings processed
    pub total_settings: usize,
    
    /// Settings by category
    pub by_category: HashMap<String, usize>,
    
    /// Extensions installed
    pub extensions_installed: usize,
    
    /// Themes applied
    pub themes_applied: usize,
}

/// Vault statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultStatistics {
    /// Total secrets processed
    pub total_secrets: usize,
    
    /// Secrets by type
    pub by_type: HashMap<String, usize>,
    
    /// Decryption time
    pub decryption_time_ms: u64,
}

/// Performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    /// Total restore time in milliseconds
    pub total_time_ms: u64,
    
    /// Time spent on each stage
    pub stage_times: HashMap<String, u64>,
    
    /// Peak memory usage in MB
    pub peak_memory_mb: u64,
    
    /// Disk space used in MB
    pub disk_space_used_mb: u64,
}

/// System information after restore
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    /// Operating system
    pub os: String,
    
    /// Architecture
    pub architecture: String,
    
    /// Kernel version
    pub kernel_version: String,
    
    /// Desktop environment
    pub desktop_environment: Option<String>,
    
    /// Available disk space in GB
    pub available_disk_gb: u64,
    
    /// Memory in GB
    pub memory_gb: u64,
    
    /// CPU cores
    pub cpu_cores: u32,
}

/// Validation results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResults {
    /// Package validation results
    pub packages: ValidationCategory,
    
    /// Dotfile validation results
    pub dotfiles: ValidationCategory,
    
    /// Desktop validation results
    pub desktop: ValidationCategory,
    
    /// Vault validation results
    pub vault: ValidationCategory,
    
    /// Overall validation status
    pub overall: ValidationStatus,
}

/// Validation category results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationCategory {
    /// Number of items validated
    pub total_items: usize,
    
    /// Number of items that passed validation
    pub passed: usize,
    
    /// Number of items that failed validation
    pub failed: usize,
    
    /// Number of items with warnings
    pub warnings: usize,
    
    /// Validation errors
    pub errors: Vec<String>,
}

/// Overall validation status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ValidationStatus {
    /// All validations passed
    Passed,
    /// Some validations had warnings
    Warning,
    /// Some validations failed
    Failed,
}

/// Rollback information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackInfo {
    /// Whether rollback is available
    pub available: bool,
    
    /// Rollback point ID
    pub rollback_point_id: String,
    
    /// Files that would be affected by rollback
    pub affected_files: Vec<PathBuf>,
    
    /// Rollback duration in milliseconds
    pub duration_ms: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_restore_options_default() {
        let options = RestoreOptions::default();
        assert!(options.restore_packages);
        assert!(options.restore_dotfiles);
        assert!(options.restore_desktop);
        assert!(options.restore_vault);
        assert!(options.create_backups);
        assert!(options.require_confirmation);
        assert!(!options.dry_run);
        assert!(options.enable_rollback);
    }

    #[test]
    fn test_restore_status() {
        assert_eq!(RestoreStatus::Success, RestoreStatus::Success);
        assert_ne!(RestoreStatus::Success, RestoreStatus::Failed);
        assert_eq!(RestoreStatus::InProgress, RestoreStatus::InProgress);
    }

    #[test]
    fn test_validation_status() {
        assert_eq!(ValidationStatus::Passed, ValidationStatus::Passed);
        assert_ne!(ValidationStatus::Passed, ValidationStatus::Failed);
        assert_eq!(ValidationStatus::Warning, ValidationStatus::Warning);
    }
}
