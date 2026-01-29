//! Package installation functionality for UDS
//! 
//! This module handles installing packages from various package managers
//! during system restoration.

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use crate::restore::RestoreOptions;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Command;
use tokio::process::Command as AsyncCommand;

/// Package information for installation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageToInstall {
    /// Package name
    pub name: String,
    
    /// Package version (optional, latest if not specified)
    pub version: Option<String>,
    
    /// Package manager to use
    pub manager: String,
    
    /// Whether this package is required
    pub required: bool,
    
    /// Installation source (repository, URL, etc.)
    pub source: Option<String>,
    
    /// Additional installation options
    pub options: Vec<String>,
    
    /// Dependencies that should be installed first
    pub dependencies: Vec<String>,
    
    /// Installation priority (higher = install earlier)
    pub priority: i32,
    
    /// Reason for installation (user request, dependency, etc.)
    pub reason: String,
}

/// Package installation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallResult {
    /// Package name
    pub package_name: String,
    
    /// Package manager used
    pub manager: String,
    
    /// Whether installation was successful
    pub success: bool,
    
    /// Installation duration in milliseconds
    pub duration_ms: u64,
    
    /// Version that was installed
    pub installed_version: Option<String>,
    
    /// Error message if installation failed
    pub error_message: Option<String>,
    
    /// Whether the package was already installed
    pub already_installed: bool,
    
    /// Additional information
    pub info: HashMap<String, String>,
}

/// Package installer interface
pub struct PackageInstaller {
    config: UdsConfig,
}

impl PackageInstaller {
    /// Create a new package installer instance
    pub fn new(config: UdsConfig) -> Self {
        Self { config }
    }

    /// Install multiple packages
    pub async fn install_packages(
        &self,
        packages: &[PackageToInstall],
        options: &RestoreOptions,
    ) -> UdsResult<super::PackageRestoreResult> {
        let start_time = std::time::Instant::now();
        
        tracing::info!("Starting installation of {} packages", packages.len());

        // Group packages by manager
        let mut packages_by_manager: HashMap<String, Vec<&PackageToInstall>> = HashMap::new();
        for package in packages {
            packages_by_manager.entry(package.manager.clone())
                .or_insert_with(Vec::new)
                .push(package);
        }

        let mut results = Vec::new();
        let mut managers_used = Vec::new();
        let mut attempted_count = 0;
        let mut success_count = 0;
        let mut failed_count = 0;
        let mut installed_packages = Vec::new();
        let mut failed_packages = HashMap::new();

        // Install packages by manager
        for (manager, manager_packages) in packages_by_manager {
            tracing::info!("Installing {} packages with {}", manager_packages.len(), manager);
            
            managers_used.push(manager.clone());
            
            for package in manager_packages {
                attempted_count += 1;
                
                match self.install_single_package(package, options).await {
                    Ok(result) => {
                        if result.success {
                            success_count += 1;
                            installed_packages.push(package.name.clone());
                        } else {
                            failed_count += 1;
                            failed_packages.insert(
                                package.name.clone(),
                                result.error_message.unwrap_or_else(|| "Unknown error".to_string())
                            );
                        }
                        results.push(result);
                    }
                    Err(e) => {
                        failed_count += 1;
                        failed_packages.insert(package.name.clone(), e.to_string());
                        
                        results.push(InstallResult {
                            package_name: package.name.clone(),
                            manager: manager.clone(),
                            success: false,
                            duration_ms: 0,
                            installed_version: None,
                            error_message: Some(e.to_string()),
                            already_installed: false,
                            info: HashMap::new(),
                        });
                    }
                }
            }
        }

        let duration = start_time.elapsed().as_millis() as u64;

        tracing::info!("Package installation completed: {}/{} successful in {} ms", 
                      success_count, attempted_count, duration);

        Ok(super::PackageRestoreResult {
            attempted_count,
            success_count,
            failed_count,
            managers_used,
            installed_packages,
            failed_packages,
            duration_ms: duration,
        })
    }

    /// Install a single package
    async fn install_single_package(
        &self,
        package: &PackageToInstall,
        options: &RestoreOptions,
    ) -> UdsResult<InstallResult> {
        let start_time = std::time::Instant::now();
        
        tracing::debug!("Installing package {} with {}", package.name, package.manager);

        // Check if already installed
        if self.is_package_installed(&package.name, &package.manager).await? {
            return Ok(InstallResult {
                package_name: package.name.clone(),
                manager: package.manager.clone(),
                success: true,
                duration_ms: start_time.elapsed().as_millis() as u64,
                installed_version: self.get_installed_version(&package.name, &package.manager).await?,
                error_message: None,
                already_installed: true,
                info: HashMap::new(),
            });
        }

        // Dry run mode
        if options.dry_run {
            return Ok(InstallResult {
                package_name: package.name.clone(),
                manager: package.manager.clone(),
                success: true,
                duration_ms: start_time.elapsed().as_millis() as u64,
                installed_version: None,
                error_message: None,
                already_installed: false,
                info: {
                    let mut info = HashMap::new();
                    info.insert("dry_run".to_string(), "true".to_string());
                    info
                },
            });
        }

        // Install based on package manager
        let result = match package.manager.as_str() {
            "apt" => self.install_apt_package(package).await?,
            "snap" => self.install_snap_package(package).await?,
            "flatpak" => self.install_flatpak_package(package).await?,
            "pip" => self.install_pip_package(package).await?,
            "npm" => self.install_npm_package(package).await?,
            "cargo" => self.install_cargo_package(package).await?,
            "gem" => self.install_gem_package(package).await?,
            _ => {
                return Err(UdsError::Restore(format!("Unsupported package manager: {}", package.manager)));
            }
        };

        Ok(result)
    }

    /// Check if a package is already installed
    async fn is_package_installed(&self, package_name: &str, manager: &str) -> UdsResult<bool> {
        match manager {
            "apt" => {
                let output = AsyncCommand::new("dpkg")
                    .args(["-l", package_name])
                    .output()
                    .await
                    .map_err(|e| UdsError::Restore(format!("Failed to check apt package: {}", e)))?;
                
                Ok(output.status.success() && 
                   String::from_utf8_lossy(&output.stdout).contains("ii"))
            }
            "snap" => {
                let output = AsyncCommand::new("snap")
                    .args(["list", package_name])
                    .output()
                    .await
                    .map_err(|e| UdsError::Restore(format!("Failed to check snap package: {}", e)))?;
                
                Ok(output.status.success())
            }
            "flatpak" => {
                let output = AsyncCommand::new("flatpak")
                    .args(["list", "--app", package_name])
                    .output()
                    .await
                    .map_err(|e| UdsError::Restore(format!("Failed to check flatpak package: {}", e)))?;
                
                Ok(output.status.success())
            }
            "pip" => {
                let output = AsyncCommand::new("pip")
                    .args(["show", package_name])
                    .output()
                    .await
                    .map_err(|e| UdsError::Restore(format!("Failed to check pip package: {}", e)))?;
                
                Ok(output.status.success())
            }
            "npm" => {
                let output = AsyncCommand::new("npm")
                    .args(["list", "-g", package_name])
                    .output()
                    .await
                    .map_err(|e| UdsError::Restore(format!("Failed to check npm package: {}", e)))?;
                
                Ok(output.status.success())
            }
            "cargo" => {
                // Check if binary exists in cargo home
                let cargo_home = std::env::var("CARGO_HOME").unwrap_or_else(|_| {
                    dirs::home_dir()
                        .map(|h| h.join(".cargo").to_string_lossy().to_string())
                        .unwrap_or_default()
                });
                let bin_path = std::path::Path::new(&cargo_home).join("bin").join(package_name);
                Ok(bin_path.exists())
            }
            "gem" => {
                let output = AsyncCommand::new("gem")
                    .args(["list", "--local", package_name])
                    .output()
                    .await
                    .map_err(|e| UdsError::Restore(format!("Failed to check gem package: {}", e)))?;
                
                Ok(output.status.success())
            }
            _ => Ok(false),
        }
    }

    /// Get installed version of a package
    async fn get_installed_version(&self, package_name: &str, manager: &str) -> UdsResult<Option<String>> {
        match manager {
            "apt" => {
                let output = AsyncCommand::new("dpkg-query")
                    .args(["-W", "-f=${Version}", package_name])
                    .output()
                    .await
                    .map_err(|e| UdsError::Restore(format!("Failed to get apt package version: {}", e)))?;
                
                if output.status.success() {
                    let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
                    Ok(Some(version))
                } else {
                    Ok(None)
                }
            }
            "snap" => {
                let output = AsyncCommand::new("snap")
                    .args(["list", package_name])
                    .output()
                    .await
                    .map_err(|e| UdsError::Restore(format!("Failed to get snap package version: {}", e)))?;
                
                if output.status.success() {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    for line in stdout.lines().skip(1) {
                        let parts: Vec<&str> = line.split_whitespace().collect();
                        if parts.len() >= 2 && parts[0] == package_name {
                            return Ok(Some(parts[1].to_string()));
                        }
                    }
                }
                Ok(None)
            }
            "pip" => {
                let output = AsyncCommand::new("pip")
                    .args(["show", package_name])
                    .output()
                    .await
                    .map_err(|e| UdsError::Restore(format!("Failed to get pip package version: {}", e)))?;
                
                if output.status.success() {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    for line in stdout.lines() {
                        if line.starts_with("Version: ") {
                            return Ok(Some(line[9..].to_string()));
                        }
                    }
                }
                Ok(None)
            }
            _ => Ok(None),
        }
    }

    /// Install APT package
    async fn install_apt_package(&self, package: &PackageToInstall) -> UdsResult<InstallResult> {
        let start_time = std::time::Instant::now();
        let package_spec = if let Some(ref version) = package.version {
            format!("{}={}", package.name, version)
        } else {
            package.name.clone()
        };

        let mut args = vec!["install", "-y", &package_spec];
        args.extend(package.options.iter().map(|s| s.as_str()));

        let output = AsyncCommand::new("apt-get")
            .args(&args)
            .output()
            .await
            .map_err(|e| UdsError::Restore(format!("Failed to install apt package: {}", e)))?;

        let success = output.status.success();
        let installed_version = if success {
            self.get_installed_version(&package.name, "apt").await?
        } else {
            None
        };

        Ok(InstallResult {
            package_name: package.name.clone(),
            manager: "apt".to_string(),
            success,
            duration_ms: start_time.elapsed().as_millis() as u64,
            installed_version,
            error_message: if !success {
                Some(String::from_utf8_lossy(&output.stderr).to_string())
            } else {
                None
            },
            already_installed: false,
            info: {
                let mut info = HashMap::new();
                info.insert("package_spec".to_string(), package_spec);
                info
            },
        })
    }

    /// Install Snap package
    async fn install_snap_package(&self, package: &PackageToInstall) -> UdsResult<InstallResult> {
        let start_time = std::time::Instant::now();
        
        let mut args = vec!["install"];
        if package.options.contains(&"--classic".to_string()) {
            args.push("--classic");
        }
        args.push(&package.name);

        let output = AsyncCommand::new("snap")
            .args(&args)
            .output()
            .await
            .map_err(|e| UdsError::Restore(format!("Failed to install snap package: {}", e)))?;

        let success = output.status.success();
        let installed_version = if success {
            self.get_installed_version(&package.name, "snap").await?
        } else {
            None
        };

        Ok(InstallResult {
            package_name: package.name.clone(),
            manager: "snap".to_string(),
            success,
            duration_ms: start_time.elapsed().as_millis() as u64,
            installed_version,
            error_message: if !success {
                Some(String::from_utf8_lossy(&output.stderr).to_string())
            } else {
                None
            },
            already_installed: false,
            info: HashMap::new(),
        })
    }

    /// Install Flatpak package
    async fn install_flatpak_package(&self, package: &PackageToInstall) -> UdsResult<InstallResult> {
        let start_time = std::time::Instant::now();
        
        let args = if let Some(ref source) = package.source {
            vec!["install", "--user", source, &package.name]
        } else {
            vec!["install", "--user", &package.name]
        };

        let output = AsyncCommand::new("flatpak")
            .args(&args)
            .output()
            .await
            .map_err(|e| UdsError::Restore(format!("Failed to install flatpak package: {}", e)))?;

        let success = output.status.success();

        Ok(InstallResult {
            package_name: package.name.clone(),
            manager: "flatpak".to_string(),
            success,
            duration_ms: start_time.elapsed().as_millis() as u64,
            installed_version: None, // Flatpak versions are more complex
            error_message: if !success {
                Some(String::from_utf8_lossy(&output.stderr).to_string())
            } else {
                None
            },
            already_installed: false,
            info: {
                let mut info = HashMap::new();
                if let Some(ref source) = package.source {
                    info.insert("source".to_string(), source.clone());
                }
                info
            },
        })
    }

    /// Install pip package
    async fn install_pip_package(&self, package: &PackageToInstall) -> UdsResult<InstallResult> {
        let start_time = std::time::Instant::now();
        
        let package_spec = if let Some(ref version) = package.version {
            format!("{}=={}", package.name, version)
        } else {
            package.name.clone()
        };

        let output = AsyncCommand::new("pip")
            .args(["install", "--user", &package_spec])
            .output()
            .await
            .map_err(|e| UdsError::Restore(format!("Failed to install pip package: {}", e)))?;

        let success = output.status.success();
        let installed_version = if success {
            self.get_installed_version(&package.name, "pip").await?
        } else {
            None
        };

        Ok(InstallResult {
            package_name: package.name.clone(),
            manager: "pip".to_string(),
            success,
            duration_ms: start_time.elapsed().as_millis() as u64,
            installed_version,
            error_message: if !success {
                Some(String::from_utf8_lossy(&output.stderr).to_string())
            } else {
                None
            },
            already_installed: false,
            info: {
                let mut info = HashMap::new();
                info.insert("package_spec".to_string(), package_spec);
                info
            },
        })
    }

    /// Install npm package
    async fn install_npm_package(&self, package: &PackageToInstall) -> UdsResult<InstallResult> {
        let start_time = std::time::Instant::now();
        
        let package_spec = if let Some(ref version) = package.version {
            format!("{}@{}", package.name, version)
        } else {
            package.name.clone()
        };

        let output = AsyncCommand::new("npm")
            .args(["install", "-g", &package_spec])
            .output()
            .await
            .map_err(|e| UdsError::Restore(format!("Failed to install npm package: {}", e)))?;

        let success = output.status.success();

        Ok(InstallResult {
            package_name: package.name.clone(),
            manager: "npm".to_string(),
            success,
            duration_ms: start_time.elapsed().as_millis() as u64,
            installed_version: None, // npm version checking is complex
            error_message: if !success {
                Some(String::from_utf8_lossy(&output.stderr).to_string())
            } else {
                None
            },
            already_installed: false,
            info: {
                let mut info = HashMap::new();
                info.insert("package_spec".to_string(), package_spec);
                info
            },
        })
    }

    /// Install cargo package
    async fn install_cargo_package(&self, package: &PackageToInstall) -> UdsResult<InstallResult> {
        let start_time = std::time::Instant::now();
        
        let package_spec = if let Some(ref version) = package.version {
            format!("{}--version={}", package.name, version)
        } else {
            package.name.clone()
        };

        let output = AsyncCommand::new("cargo")
            .args(["install", &package_spec])
            .output()
            .await
            .map_err(|e| UdsError::Restore(format!("Failed to install cargo package: {}", e)))?;

        let success = output.status.success();

        Ok(InstallResult {
            package_name: package.name.clone(),
            manager: "cargo".to_string(),
            success,
            duration_ms: start_time.elapsed().as_millis() as u64,
            installed_version: None,
            error_message: if !success {
                Some(String::from_utf8_lossy(&output.stderr).to_string())
            } else {
                None
            },
            already_installed: false,
            info: {
                let mut info = HashMap::new();
                info.insert("package_spec".to_string(), package_spec);
                info
            },
        })
    }

    /// Install gem package
    async fn install_gem_package(&self, package: &PackageToInstall) -> UdsResult<InstallResult> {
        let start_time = std::time::Instant::now();
        
        let package_spec = if let Some(ref version) = package.version {
            format!("{} -v {}", package.name, version)
        } else {
            package.name.clone()
        };

        let output = AsyncCommand::new("gem")
            .args(["install", "--user-install", &package.name])
            .output()
            .await
            .map_err(|e| UdsError::Restore(format!("Failed to install gem package: {}", e)))?;

        let success = output.status.success();

        Ok(InstallResult {
            package_name: package.name.clone(),
            manager: "gem".to_string(),
            success,
            duration_ms: start_time.elapsed().as_millis() as u64,
            installed_version: None,
            error_message: if !success {
                Some(String::from_utf8_lossy(&output.stderr).to_string())
            } else {
                None
            },
            already_installed: false,
            info: {
                let mut info = HashMap::new();
                info.insert("package_spec".to_string(), package_spec);
                info
            },
        })
    }

    /// Update package lists
    pub async fn update_package_lists(&self, manager: &str) -> UdsResult<()> {
        tracing::info!("Updating package lists for {}", manager);

        match manager {
            "apt" => {
                let output = AsyncCommand::new("apt-get")
                    .args(["update"])
                    .output()
                    .await
                    .map_err(|e| UdsError::Restore(format!("Failed to update apt package lists: {}", e)))?;

                if !output.status.success() {
                    return Err(UdsError::Restore(format!("apt-get update failed: {}", 
                        String::from_utf8_lossy(&output.stderr))));
                }
            }
            "flatpak" => {
                let output = AsyncCommand::new("flatpak")
                    .args(["update", "--appstream"])
                    .output()
                    .await
                    .map_err(|e| UdsError::Restore(format!("Failed to update flatpak appstream: {}", e)))?;

                if !output.status.success() {
                    return Err(UdsError::Restore(format!("flatpak update failed: {}", 
                        String::from_utf8_lossy(&output.stderr))));
                }
            }
            _ => {
                tracing::warn!("Package list update not implemented for {}", manager);
            }
        }

        Ok(())
    }

    /// Get available package managers
    pub fn available_managers(&self) -> Vec<String> {
        vec![
            "apt".to_string(),
            "snap".to_string(),
            "flatpak".to_string(),
            "pip".to_string(),
            "npm".to_string(),
            "cargo".to_string(),
            "gem".to_string(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_package_to_install_serialization() {
        let package = PackageToInstall {
            name: "test-package".to_string(),
            version: Some("1.0.0".to_string()),
            manager: "apt".to_string(),
            required: true,
            source: None,
            options: vec![],
            dependencies: vec![],
            priority: 0,
            reason: "test".to_string(),
        };

        let json = serde_json::to_string(&package).unwrap();
        let parsed: PackageToInstall = serde_json::from_str(&json).unwrap();
        assert_eq!(package.name, parsed.name);
        assert_eq!(package.version, parsed.version);
    }

    #[test]
    fn test_install_result_serialization() {
        let result = InstallResult {
            package_name: "test".to_string(),
            manager: "apt".to_string(),
            success: true,
            duration_ms: 1000,
            installed_version: Some("1.0.0".to_string()),
            error_message: None,
            already_installed: false,
            info: HashMap::new(),
        };

        let json = serde_json::to_string(&result).unwrap();
        let parsed: InstallResult = serde_json::from_str(&json).unwrap();
        assert_eq!(result.package_name, parsed.package_name);
        assert_eq!(result.success, parsed.success);
    }

    #[tokio::test]
    async fn test_package_installer_creation() {
        let config = UdsConfig::default();
        let installer = PackageInstaller::new(config);
        
        let managers = installer.available_managers();
        assert!(managers.contains(&"apt".to_string()));
        assert!(managers.contains(&"snap".to_string()));
    }
}
