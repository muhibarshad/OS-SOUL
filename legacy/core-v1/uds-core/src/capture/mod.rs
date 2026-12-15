//! System capture functionality for UDS
//! 
//! This module provides comprehensive system state capture capabilities,
//! including packages, dotfiles, desktop settings, and encrypted vaults.

pub mod packages;
pub mod dotfiles;
pub mod desktop;
pub mod vault;

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use crate::storage::TransportSession;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

pub use packages::{PackageCapture, PackageInfo, PackageManager};
pub use dotfiles::{DotfileCapture, DotfileInfo};
pub use desktop::{DesktopCapture, DesktopSettings};
pub use vault::{VaultCapture, EncryptedVault};

/// Capture options for system state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureOptions {
    /// Whether to capture installed packages
    pub capture_packages: bool,
    
    /// Whether to capture dotfiles
    pub capture_dotfiles: bool,
    
    /// Whether to capture desktop settings
    pub capture_desktop: bool,
    
    /// Whether to capture encrypted vault
    pub capture_vault: bool,
    
    /// Whether to capture system services
    pub capture_services: bool,
    
    /// Whether to capture network configuration
    pub capture_network: bool,
    
    /// Custom dotfile patterns to include
    pub dotfile_include_patterns: Vec<String>,
    
    /// Custom dotfile patterns to exclude
    pub dotfile_exclude_patterns: Vec<String>,
    
    /// Package managers to use
    pub package_managers: Vec<String>,
    
    /// Maximum file size for capture (bytes)
    pub max_file_size: u64,
    
    /// Whether to follow symbolic links
    pub follow_symlinks: bool,
    
    /// Whether to compress captured data
    pub compress: bool,
    
    /// Custom capture directory (overrides config)
    pub output_directory: Option<std::path::PathBuf>,
}

impl Default for CaptureOptions {
    fn default() -> Self {
        Self {
            capture_packages: true,
            capture_dotfiles: true,
            capture_desktop: true,
            capture_vault: true,
            capture_services: false,
            capture_network: false,
            dotfile_include_patterns: vec![],
            dotfile_exclude_patterns: vec![],
            package_managers: vec![],
            max_file_size: 10 * 1024 * 1024, // 10MB
            follow_symlinks: false,
            compress: true,
            output_directory: None,
        }
    }
}

/// Result of a system capture operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureResult {
    /// Session ID for this capture
    pub session_id: String,
    
    /// When the capture was started
    pub started_at: DateTime<Utc>,
    
    /// When the capture was completed
    pub completed_at: DateTime<Utc>,
    
    /// Total duration in seconds
    pub duration_seconds: u64,
    
    /// Package capture results
    pub packages: Option<PackageCaptureResult>,
    
    /// Dotfile capture results
    pub dotfiles: Option<DotfileCaptureResult>,
    
    /// Desktop capture results
    pub desktop: Option<DesktopCaptureResult>,
    
    /// Vault capture results
    pub vault: Option<VaultCaptureResult>,
    
    /// Services capture results
    pub services: Option<ServiceCaptureResult>,
    
    /// Network capture results
    pub network: Option<NetworkCaptureResult>,
    
    /// Summary statistics
    pub summary: CaptureSummary,
    
    /// Any warnings or errors that occurred
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

/// Package capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageCaptureResult {
    /// Number of packages captured
    pub package_count: usize,
    
    /// Package managers used
    pub managers_used: Vec<String>,
    
    /// Packages by manager
    pub packages_by_manager: HashMap<String, Vec<PackageInfo>>,
    
    /// Capture duration in milliseconds
    pub duration_ms: u64,
    
    /// Output file path
    pub output_file: std::path::PathBuf,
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
    pub output_directory: std::path::PathBuf,
}

/// Desktop capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopCaptureResult {
    /// Desktop environment detected
    pub desktop_environment: Option<String>,
    
    /// Settings captured
    pub settings: DesktopSettings,
    
    /// Capture duration in milliseconds
    pub duration_ms: u64,
    
    /// Output file path
    pub output_file: std::path::PathBuf,
}

/// Vault capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultCaptureResult {
    /// Number of secrets encrypted
    pub secret_count: usize,
    
    /// Types of secrets captured
    pub secret_types: Vec<String>,
    
    /// Encryption algorithm used
    pub encryption_algorithm: String,
    
    /// Capture duration in milliseconds
    pub duration_ms: u64,
    
    /// Output file path
    pub output_file: std::path::PathBuf,
}

/// Service capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceCaptureResult {
    /// Number of services captured
    pub service_count: usize,
    
    /// Services with their status
    pub services: HashMap<String, ServiceStatus>,
    
    /// Capture duration in milliseconds
    pub duration_ms: u64,
    
    /// Output file path
    pub output_file: std::path::PathBuf,
}

/// Network capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkCaptureResult {
    /// Number of configuration files captured
    pub file_count: usize,
    
    /// Network interfaces detected
    pub interfaces: Vec<String>,
    
    /// Configuration files captured
    pub config_files: Vec<std::path::PathBuf>,
    
    /// Capture duration in milliseconds
    pub duration_ms: u64,
    
    /// Output directory
    pub output_directory: std::path::PathBuf,
}

/// Capture summary statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureSummary {
    /// Total number of items captured
    pub total_items: usize,
    
    /// Total size of captured data (bytes)
    pub total_size_bytes: u64,
    
    /// Number of successful captures
    pub successful_captures: usize,
    
    /// Number of failed captures
    pub failed_captures: usize,
    
    /// Overall capture status
    pub status: CaptureStatus,
}

/// Capture status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CaptureStatus {
    /// Capture completed successfully
    Success,
    /// Capture completed with warnings
    SuccessWithWarnings,
    /// Capture failed
    Failed,
    /// Capture was cancelled
    Cancelled,
}

/// Service status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceStatus {
    /// Service name
    pub name: String,
    
    /// Whether service is enabled
    pub enabled: bool,
    
    /// Whether service is running
    pub running: bool,
    
    /// Service state
    pub state: String,
    
    /// Service configuration file
    pub config_file: Option<std::path::PathBuf>,
}

/// Main system capture interface
pub struct SystemCapture {
    config: UdsConfig,
    package_capture: PackageCapture,
    dotfile_capture: DotfileCapture,
    desktop_capture: DesktopCapture,
    vault_capture: VaultCapture,
}

impl SystemCapture {
    /// Create a new system capture instance
    pub fn new(config: UdsConfig) -> Self {
        Self {
            package_capture: PackageCapture::new(config.clone()),
            dotfile_capture: DotfileCapture::new(config.clone()),
            desktop_capture: DesktopCapture::new(config.clone()),
            vault_capture: VaultCapture::new(config.clone()),
            config,
        }
    }

    /// Capture all system components
    pub async fn capture_all(&self, options: CaptureOptions) -> UdsResult<CaptureResult> {
        let start_time = Utc::now();
        let session_id = uuid::Uuid::new_v4().to_string();
        
        tracing::info!("Starting system capture with session ID: {}", session_id);
        
        let mut result = CaptureResult {
            session_id: session_id.clone(),
            started_at: start_time,
            completed_at: start_time,
            duration_seconds: 0,
            packages: None,
            dotfiles: None,
            desktop: None,
            vault: None,
            services: None,
            network: None,
            summary: CaptureSummary {
                total_items: 0,
                total_size_bytes: 0,
                successful_captures: 0,
                failed_captures: 0,
                status: CaptureStatus::Success,
            },
            warnings: vec![],
            errors: vec![],
        };

        // Capture packages
        if options.capture_packages {
            match self.capture_packages(&options).await {
                Ok(packages) => {
                    result.packages = Some(packages);
                    result.summary.successful_captures += 1;
                }
                Err(e) => {
                    result.errors.push(format!("Package capture failed: {}", e));
                    result.summary.failed_captures += 1;
                }
            }
        }

        // Capture dotfiles
        if options.capture_dotfiles {
            match self.capture_dotfiles(&options).await {
                Ok(dotfiles) => {
                    result.dotfiles = Some(dotfiles);
                    result.summary.successful_captures += 1;
                }
                Err(e) => {
                    result.errors.push(format!("Dotfile capture failed: {}", e));
                    result.summary.failed_captures += 1;
                }
            }
        }

        // Capture desktop settings
        if options.capture_desktop {
            match self.capture_desktop(&options).await {
                Ok(desktop) => {
                    result.desktop = Some(desktop);
                    result.summary.successful_captures += 1;
                }
                Err(e) => {
                    result.errors.push(format!("Desktop capture failed: {}", e));
                    result.summary.failed_captures += 1;
                }
            }
        }

        // Capture encrypted vault
        if options.capture_vault {
            match self.capture_vault(&options).await {
                Ok(vault) => {
                    result.vault = Some(vault);
                    result.summary.successful_captures += 1;
                }
                Err(e) => {
                    result.errors.push(format!("Vault capture failed: {}", e));
                    result.summary.failed_captures += 1;
                }
            }
        }

        // Update summary
        result.completed_at = Utc::now();
        result.duration_seconds = (result.completed_at - result.started_at).num_seconds() as u64;
        
        // Calculate totals
        if let Some(ref packages) = result.packages {
            result.summary.total_items += packages.package_count;
        }
        
        if let Some(ref dotfiles) = result.dotfiles {
            result.summary.total_items += dotfiles.file_count;
            result.summary.total_size_bytes += dotfiles.total_size_bytes;
        }
        
        // Determine overall status
        if result.summary.failed_captures > 0 {
            if result.summary.successful_captures > 0 {
                result.summary.status = CaptureStatus::SuccessWithWarnings;
            } else {
                result.summary.status = CaptureStatus::Failed;
            }
        } else if !result.warnings.is_empty() {
            result.summary.status = CaptureStatus::SuccessWithWarnings;
        }

        tracing::info!("System capture completed: {} items in {} seconds", 
                      result.summary.total_items, result.duration_seconds);

        Ok(result)
    }

    /// Capture installed packages
    pub async fn capture_packages(&self, options: &CaptureOptions) -> UdsResult<PackageCaptureResult> {
        tracing::info!("Capturing installed packages");
        
        let managers = if options.package_managers.is_empty() {
            self.config.capture.package_managers.clone()
        } else {
            options.package_managers.clone()
        };

        self.package_capture.capture(&managers).await
    }

    /// Capture dotfiles
    pub async fn capture_dotfiles(&self, options: &CaptureOptions) -> UdsResult<DotfileCaptureResult> {
        tracing::info!("Capturing dotfiles");
        
        let include_patterns = if options.dotfile_include_patterns.is_empty() {
            self.config.capture.dotfile_include_patterns.clone()
        } else {
            options.dotfile_include_patterns.clone()
        };

        let exclude_patterns = if options.dotfile_exclude_patterns.is_empty() {
            self.config.capture.dotfile_exclude_patterns.clone()
        } else {
            options.dotfile_exclude_patterns.clone()
        };

        self.dotfile_capture.capture(
            &include_patterns,
            &exclude_patterns,
            options.max_file_size,
            options.follow_symlinks,
        ).await
    }

    /// Capture desktop settings
    pub async fn capture_desktop(&self, _options: &CaptureOptions) -> UdsResult<DesktopCaptureResult> {
        tracing::info!("Capturing desktop settings");
        self.desktop_capture.capture().await
    }

    /// Capture encrypted vault
    pub async fn capture_vault(&self, _options: &CaptureOptions) -> UdsResult<VaultCaptureResult> {
        tracing::info!("Capturing encrypted vault");
        self.vault_capture.capture().await
    }

    /// Get the capture configuration
    pub fn config(&self) -> &UdsConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capture_options_default() {
        let options = CaptureOptions::default();
        assert!(options.capture_packages);
        assert!(options.capture_dotfiles);
        assert!(options.capture_desktop);
        assert!(options.capture_vault);
    }

    #[test]
    fn test_capture_status() {
        assert_eq!(CaptureStatus::Success, CaptureStatus::Success);
        assert_ne!(CaptureStatus::Success, CaptureStatus::Failed);
    }

    #[test]
    fn test_system_capture_creation() {
        let config = UdsConfig::default();
        let capture = SystemCapture::new(config);
        // Should not panic
    }
}
