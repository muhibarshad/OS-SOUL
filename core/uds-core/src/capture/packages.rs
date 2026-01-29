//! Package capture functionality for UDS
//! 
//! This module handles capturing installed packages from various package managers
//! including APT, Snap, Flatpak, and others.

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Command;
use tokio::process::Command as AsyncCommand;
use which::which;

/// Package information structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageInfo {
    /// Package name
    pub name: String,
    
    /// Package version
    pub version: String,
    
    /// Package architecture
    pub architecture: Option<String>,
    
    /// Package description
    pub description: Option<String>,
    
    /// Package status (installed, available, etc.)
    pub status: String,
    
    /// Package manager that installed this package
    pub manager: String,
    
    /// Installation source (repository, URL, etc.)
    pub source: Option<String>,
    
    /// Package size in bytes
    pub size_bytes: Option<u64>,
    
    /// Installation date
    pub installed_date: Option<chrono::DateTime<chrono::Utc>>,
    
    /// Dependencies
    pub dependencies: Vec<String>,
    
    /// Provides (virtual packages)
    pub provides: Vec<String>,
    
    /// Package category
    pub category: Option<String>,
    
    /// Package maintainer
    pub maintainer: Option<String>,
    
    /// Package homepage
    pub homepage: Option<String>,
    
    /// Whether this is a manual installation
    pub manually_installed: bool,
}

/// Package manager interface
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PackageManager {
    /// APT (Debian/Ubuntu)
    Apt,
    /// Snap packages
    Snap,
    /// Flatpak applications
    Flatpak,
    /// Python pip packages
    Pip,
    /// Node.js npm packages
    Npm,
    /// Rust cargo packages
    Cargo,
    /// Ruby gem packages
    Gem,
    /// Go modules
    Go,
    /// Custom package manager
    Custom(String),
}

impl PackageManager {
    /// Get the command name for this package manager
    pub fn command(&self) -> &str {
        match self {
            PackageManager::Apt => "apt",
            PackageManager::Snap => "snap",
            PackageManager::Flatpak => "flatpak",
            PackageManager::Pip => "pip",
            PackageManager::Npm => "npm",
            PackageManager::Cargo => "cargo",
            PackageManager::Gem => "gem",
            PackageManager::Go => "go",
            PackageManager::Custom(name) => name,
        }
    }

    /// Check if this package manager is available
    pub fn is_available(&self) -> bool {
        which(self.command()).is_ok()
    }

}

/// Package capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageCaptureResult {
    /// Package manager
    pub manager: PackageManager,
    
    /// Number of packages captured
    pub count: usize,
    
    /// List of captured packages
    pub packages: Vec<Package>,
    
    /// Capture duration in milliseconds
    pub duration_ms: u64,
    
    /// Any warnings or errors
    pub warnings: Vec<String>,
}

/// Package capture interface
pub struct PackageCapture {
    config: UdsConfig,
    output_dir: PathBuf,
}

impl PackageCapture {
    /// Create a new package capture instance
    pub fn new(config: UdsConfig) -> Self {
        let output_dir = config.data_directory.join("soul/packages");
        Self {
            config,
            output_dir,
        }
    }

    /// Capture all packages from all available package managers
    pub async fn capture_all(&self) -> UdsResult<Vec<PackageCaptureResult>> {
        let start_time = std::time::Instant::now();
        
        tracing::info!("Starting package capture");
        
        // Ensure output directory exists
        fs::create_dir_all(&self.output_dir).await
            .map_err(|e| UdsError::Io(format!("Failed to create output directory: {}", e)))?;

        // Run all captures in parallel
        let mut tasks = Vec::new();
        
        // APT capture
        tasks.push(tokio::spawn({
            let capture = self.clone();
            async move { capture.capture_apt().await }
        }));
        
        // Snap capture
        tasks.push(tokio::spawn({
            let capture = self.clone();
            async move { capture.capture_snap().await }
        }));
        
        // Flatpak capture
        tasks.push(tokio::spawn({
            let capture = self.clone();
            async move { capture.capture_flatpak().await }
        }));
        
        // NPM capture
        tasks.push(tokio::spawn({
            let capture = self.clone();
            async move { capture.capture_npm().await }
        }));
        
        // Pip capture
        tasks.push(tokio::spawn({
            let capture = self.clone();
            async move { capture.capture_pip().await }
        }));
        
        // Cargo capture
        tasks.push(tokio::spawn({
            let capture = self.clone();
            async move { capture.capture_cargo().await }
        }));
        
        // PPA capture
        tasks.push(tokio::spawn({
            let capture = self.clone();
            async move { capture.capture_ppas().await }
        }));

        // Wait for all tasks to complete
        let results = futures::future::join_all(tasks).await;
        
        let mut capture_results = Vec::new();
        for result in results {
            match result {
                Ok(capture_result) => capture_results.push(capture_result),
                Err(e) => {
                    tracing::warn!("Package capture task failed: {}", e);
                    // Continue with other captures
                }
            }
        }

        let duration = start_time.elapsed().as_millis() as u64;
        let total_packages: usize = capture_results.iter().map(|r| r.count).sum();
        
        tracing::info!("Package capture completed: {} packages from {} managers in {} ms", 
                      total_packages, capture_results.len(), duration);

        Ok(capture_results)
    }

    /// Capture APT packages
    async fn capture_apt(&self) -> UdsResult<PackageCaptureResult> {
        let start_time = std::time::Instant::now();
        let mut packages = Vec::new();
        let mut warnings = Vec::new();

        // Check if APT is available
        if !Command::new("apt-get").output().await.is_ok() {
            return Ok(PackageCaptureResult {
                manager: PackageManager::APT,
                count: 0,
                packages: vec![],
                duration_ms: start_time.elapsed().as_millis() as u64,
                warnings: vec!["APT not available".to_string()],
            });
        }

        tracing::debug!("Capturing APT packages");

        // Get installed packages
        let output = Command::new("dpkg")
            .args(["--get-selections"])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to run dpkg --get-selections: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        
        // Get auto-installed packages
        let auto_output = Command::new("apt-mark")
            .args(["showauto"])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to run apt-mark showauto: {}", e)))?;

        let auto_stdout = String::from_utf8_lossy(&auto_output.stdout);
        let auto_packages: std::collections::HashSet<String> = auto_stdout
            .lines()
            .map(|line| line.trim().to_string())
            .collect();

        // Parse dpkg output
        for line in stdout.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                let package_name = parts[0];
                let status = parts[1];
                
                // Skip deinstall entries
                if status == "deinstall" {
                    continue;
                }

                // Get package version
                let version = self.get_apt_package_version(package_name).await
                    .unwrap_or_else(|_| "unknown".to_string());

                let package = Package {
                    name: package_name.to_string(),
                    version,
                    manager: PackageManager::APT,
                    is_manual: !auto_packages.contains(package_name),
                    metadata: Some(serde_json::json!({
                        "status": status,
                        "auto_installed": auto_packages.contains(package_name)
                    })),
                };
                
                packages.push(package);
            }
        }

        // Write to file
        let apt_file = self.output_dir.join("apt.txt");
        let mut content = String::new();
        for package in &packages {
            content.push_str(&format!("{} {}\n", package.name, package.version));
        }
        
        fs::write(&apt_file, content).await
            .map_err(|e| UdsError::Io(format!("Failed to write apt.txt: {}", e)))?;

        let duration = start_time.elapsed().as_millis() as u64;
        tracing::debug!("Captured {} APT packages in {} ms", packages.len(), duration);

        Ok(PackageCaptureResult {
            manager: PackageManager::APT,
            count: packages.len(),
            packages,
            duration_ms: duration,
            warnings,
        })
    }

    /// Get package version using apt-cache
    async fn get_apt_package_version(&self, package_name: &str) -> UdsResult<String> {
        let output = Command::new("apt-cache")
            .args(["show", package_name])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to get package version for {}: {}", package_name, e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        
        for line in stdout.lines() {
            if line.starts_with("Version:") {
                return Ok(line.split(':').nth(1).unwrap_or("unknown").trim().to_string());
            }
        }
        
        Ok("unknown".to_string())
    }

    /// Capture Snap packages
    async fn capture_snap(&self) -> UdsResult<PackageCaptureResult> {
        let start_time = std::time::Instant::now();
        let mut packages = Vec::new();
        let mut warnings = Vec::new();

        // Check if Snap is available
        if !Command::new("snap").output().await.is_ok() {
            return Ok(PackageCaptureResult {
                manager: PackageManager::Snap,
                count: 0,
                packages: vec![],
                duration_ms: start_time.elapsed().as_millis() as u64,
                warnings: vec!["Snap not available".to_string()],
            });
        }

        tracing::debug!("Capturing Snap packages");

        // Get snap list in JSON format
        let output = Command::new("snap")
            .args(["list", "--json"])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to run snap list --json: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        
        // Parse JSON output
        if let Ok(snap_data) = serde_json::from_str::<serde_json::Value>(&stdout) {
            if let Some(snap_list) = snap_data.as_array() {
                for snap in snap_list {
                    if let (Some(name), Some(version)) = (
                        snap.get("name").and_then(|v| v.as_str()),
                        snap.get("version").and_then(|v| v.as_str())
                    ) {
                        let package = Package {
                            name: name.to_string(),
                            version: version.to_string(),
                            manager: PackageManager::Snap,
                            is_manual: true, // Snap packages are typically manual
                            metadata: Some(snap.clone()),
                        };
                        packages.push(package);
                    }
                }
            }
        } else {
            warnings.push("Failed to parse Snap JSON output".to_string());
        }

        // Write JSON to file
        let snap_file = self.output_dir.join("snap.json");
        fs::write(&snap_file, &stdout).await
            .map_err(|e| UdsError::Io(format!("Failed to write snap.json: {}", e)))?;

        let duration = start_time.elapsed().as_millis() as u64;
        tracing::debug!("Captured {} Snap packages in {} ms", packages.len(), duration);

        Ok(PackageCaptureResult {
            manager: PackageManager::Snap,
            count: packages.len(),
            packages,
            duration_ms: duration,
            warnings,
        })
    }

    /// Capture Flatpak packages
    async fn capture_flatpak(&self) -> UdsResult<PackageCaptureResult> {
        let start_time = std::time::Instant::now();
        let mut packages = Vec::new();
        let mut warnings = Vec::new();

        // Check if Flatpak is available
        if !Command::new("flatpak").output().await.is_ok() {
            return Ok(PackageCaptureResult {
                manager: PackageManager::Flatpak,
                count: 0,
                packages: vec![],
                duration_ms: start_time.elapsed().as_millis() as u64,
                warnings: vec!["Flatpak not available".to_string()],
            });
        }

        tracing::debug!("Capturing Flatpak packages");

        // Get flatpak list
        let output = Command::new("flatpak")
            .args(["list", "--app", "--columns=name,version,origin"])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to run flatpak list: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        
        for line in stdout.lines().skip(1) { // Skip header
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                let name = parts[0];
                let version = parts[1];
                let origin = parts.get(2).unwrap_or(&"unknown");

                let package = Package {
                    name: name.to_string(),
                    version: version.to_string(),
                    manager: PackageManager::Flatpak,
                    is_manual: true, // Flatpak apps are typically manual
                    metadata: Some(serde_json::json!({
                        "origin": origin
                    })),
                };
                packages.push(package);
            }
        }

        // Write to file
        let flatpak_file = self.output_dir.join("flatpak.txt");
        let mut content = String::new();
        for package in &packages {
            content.push_str(&format!("{} {} {}\n", package.name, package.version, 
                package.metadata.as_ref()
                    .and_then(|m| m.get("origin"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")));
        }
        
        fs::write(&flatpak_file, content).await
            .map_err(|e| UdsError::Io(format!("Failed to write flatpak.txt: {}", e)))?;

        let duration = start_time.elapsed().as_millis() as u64;
        tracing::debug!("Captured {} Flatpak packages in {} ms", packages.len(), duration);

        Ok(PackageCaptureResult {
            manager: PackageManager::Flatpak,
            count: packages.len(),
            packages,
            duration_ms: duration,
            warnings,
        })
    }

    /// Capture NPM packages
    async fn capture_npm(&self) -> UdsResult<PackageCaptureResult> {
        let start_time = std::time::Instant::now();
        let mut packages = Vec::new();
        let mut warnings = Vec::new();

        // Check if NPM is available
        if !Command::new("npm").output().await.is_ok() {
            return Ok(PackageCaptureResult {
                manager: PackageManager::NPM,
                count: 0,
                packages: vec![],
                duration_ms: start_time.elapsed().as_millis() as u64,
                warnings: vec!["NPM not available".to_string()],
            });
        }

        tracing::debug!("Capturing NPM packages");

        // Get global npm packages
        let output = Command::new("npm")
            .args(["list", "-g", "--depth=0", "--json"])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to run npm list: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        
        // Parse JSON output
        if let Ok(npm_data) = serde_json::from_str::<serde_json::Value>(&stdout) {
            if let Some(dependencies) = npm_data.get("dependencies").and_then(|v| v.as_object()) {
                for (name, info) in dependencies {
                    if let Some(info_obj) = info.as_object() {
                        let version = info_obj.get("version")
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown");

                        let package = Package {
                            name: name.clone(),
                            version: version.to_string(),
                            manager: PackageManager::NPM,
                            is_manual: true, // Global packages are typically manual
                            metadata: Some(info.clone()),
                        };
                        packages.push(package);
                    }
                }
            }
        } else {
            warnings.push("Failed to parse NPM JSON output".to_string());
        }

        // Write to file
        let npm_file = self.output_dir.join("npm.txt");
        let mut content = String::new();
        for package in &packages {
            content.push_str(&format!("{} {}\n", package.name, package.version));
        }
        
        fs::write(&npm_file, content).await
            .map_err(|e| UdsError::Io(format!("Failed to write npm.txt: {}", e)))?;

        let duration = start_time.elapsed().as_millis() as u64;
        tracing::debug!("Captured {} NPM packages in {} ms", packages.len(), duration);

        Ok(PackageCaptureResult {
            manager: PackageManager::NPM,
            count: packages.len(),
            packages,
            duration_ms: duration,
            warnings,
        })
    }

    /// Capture Pip packages
    async fn capture_pip(&self) -> UdsResult<PackageCaptureResult> {
        let start_time = std::time::Instant::now();
        let mut packages = Vec::new();
        let mut warnings = Vec::new();

        // Check if Pip is available
        if !Command::new("pip").output().await.is_ok() {
            return Ok(PackageCaptureResult {
                manager: PackageManager::Pip,
                count: 0,
                packages: vec![],
                duration_ms: start_time.elapsed().as_millis() as u64,
                warnings: vec!["Pip not available".to_string()],
            });
        }

        tracing::debug!("Capturing Pip packages");

        // Get pip packages
        let output = Command::new("pip")
            .args(["list", "--format=json"])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to run pip list: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        
        // Parse JSON output
        if let Ok(pip_data) = serde_json::from_str::<serde_json::Value>(&stdout) {
            if let Some(packages_list) = pip_data.as_array() {
                for package_info in packages_list {
                    if let Some(package_obj) = package_info.as_object() {
                        let name = package_obj.get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown");
                        
                        let version = package_obj.get("version")
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown");

                        let package = Package {
                            name: name.to_string(),
                            version: version.to_string(),
                            manager: PackageManager::Pip,
                            is_manual: true, // Assume manual for now
                            metadata: Some(package_info.clone()),
                        };
                        packages.push(package);
                    }
                }
            }
        } else {
            warnings.push("Failed to parse Pip JSON output".to_string());
        }

        // Write to file
        let pip_file = self.output_dir.join("pip.txt");
        let mut content = String::new();
        for package in &packages {
            content.push_str(&format!("{} {}\n", package.name, package.version));
        }
        
        fs::write(&pip_file, content).await
            .map_err(|e| UdsError::Io(format!("Failed to write pip.txt: {}", e)))?;

        let duration = start_time.elapsed().as_millis() as u64;
        tracing::debug!("Captured {} Pip packages in {} ms", packages.len(), duration);

        Ok(PackageCaptureResult {
            manager: PackageManager::Pip,
            count: packages.len(),
            packages,
            duration_ms: duration,
            warnings,
        })
    }

    /// Capture Cargo packages
    async fn capture_cargo(&self) -> UdsResult<PackageCaptureResult> {
        let start_time = std::time::Instant::now();
        let mut packages = Vec::new();
        let mut warnings = Vec::new();

        // Check if Cargo is available
        if !Command::new("cargo").output().await.is_ok() {
            return Ok(PackageCaptureResult {
                manager: PackageManager::Cargo,
                count: 0,
                packages: vec![],
                duration_ms: start_time.elapsed().as_millis() as u64,
                warnings: vec!["Cargo not available".to_string()],
            });
        }

        tracing::debug!("Capturing Cargo packages");

        // Get cargo install --list
        let output = Command::new("cargo")
            .args(["install", "--list"])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to run cargo install --list: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        
        // Parse cargo install list output
        for line in stdout.lines() {
            if line.trim().is_empty() || line.starts_with("Installed") {
                continue;
            }
            
            // Format: "package_name v1.0.0"
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                let name = parts[0];
                let version = parts[1].strip_prefix('v').unwrap_or(parts[1]);

                let package = Package {
                    name: name.to_string(),
                    version: version.to_string(),
                    manager: PackageManager::Cargo,
                    is_manual: true, // Cargo packages are typically manual
                    metadata: Some(serde_json::json!({
                        "install_list_line": line
                    })),
                };
                packages.push(package);
            }
        }

        // Also check ~/.cargo/bin for installed binaries
        if let Some(home_dir) = dirs::home_dir() {
            let cargo_bin = home_dir.join(".cargo/bin");
            if cargo_bin.exists() {
                if let Ok(entries) = fs::read_dir(&cargo_bin).await {
                    let mut entry = entries.into_iter();
                    while let Some(entry) = entry.next().await {
                        let entry = entry.map_err(|e| UdsError::Io(format!("Failed to read cargo/bin entry: {}", e)))?;
                        let path = entry.path();
                        
                        if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                            // Skip if already in list
                            if !packages.iter().any(|p| p.name == filename) {
                                let package = Package {
                                    name: filename.to_string(),
                                    version: "binary".to_string(),
                                    manager: PackageManager::Cargo,
                                    is_manual: true,
                                    metadata: Some(serde_json::json!({
                                        "binary_path": path.to_string_lossy()
                                    })),
                                };
                                packages.push(package);
                            }
                        }
                    }
                }
            }
        }

        // Write to file
        let cargo_file = self.output_dir.join("cargo.txt");
        let mut content = String::new();
        for package in &packages {
            content.push_str(&format!("{} {}\n", package.name, package.version));
        }
        
        fs::write(&cargo_file, content).await
            .map_err(|e| UdsError::Io(format!("Failed to write cargo.txt: {}", e)))?;

        let duration = start_time.elapsed().as_millis() as u64;
        tracing::debug!("Captured {} Cargo packages in {} ms", packages.len(), duration);

        Ok(PackageCaptureResult {
            manager: PackageManager::Cargo,
            count: packages.len(),
            packages,
            duration_ms: duration,
            warnings,
        })
    }

    /// Capture PPA repositories
    async fn capture_ppas(&self) -> UdsResult<PackageCaptureResult> {
        let start_time = std::time::Instant::now();
        let mut packages = Vec::new();
        let mut warnings = Vec::new();

        tracing::debug!("Capturing PPA repositories");

        // Read from /etc/apt/sources.list.d/
        let sources_dir = PathBuf::from("/etc/apt/sources.list.d");
        if !sources_dir.exists() {
            return Ok(PackageCaptureResult {
                manager: PackageManager::PPA,
                count: 0,
                packages: vec![],
                duration_ms: start_time.elapsed().as_millis() as u64,
                warnings: vec!["Sources directory not found".to_string()],
            });
        }

        let mut ppa_list = Vec::new();
        
        if let Ok(mut entries) = fs::read_dir(&sources_dir).await {
            let mut entry = entries.into_iter();
            while let Some(entry) = entry.next().await {
                let entry = entry.map_err(|e| UdsError::Io(format!("Failed to read sources entry: {}", e)))?;
                let path = entry.path();
                
                if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                    if filename.ends_with(".list") {
                        if let Ok(content) = fs::read_to_string(&path).await {
                            for line in content.lines() {
                                if line.contains("ppa.launchpad.net") {
                                    ppa_list.push(line.to_string());
                                    
                                    // Create a package entry for the PPA
                                    let ppa_name = self.extract_ppa_name(line);
                                    let package = Package {
                                        name: ppa_name.clone(),
                                        version: "ppa".to_string(),
                                        manager: PackageManager::PPA,
                                        is_manual: true,
                                        metadata: Some(serde_json::json!({
                                            "ppa_line": line,
                                            "source_file": filename
                                        })),
                                    };
                                    packages.push(package);
                                }
                            }
                        }
                    }
                }
            }
        }

        // Write to file
        let ppa_file = self.output_dir.join("ppas.list");
        let content = ppa_list.join("\n");
        fs::write(&ppa_file, content).await
            .map_err(|e| UdsError::Io(format!("Failed to write ppas.list: {}", e)))?;

        let duration = start_time.elapsed().as_millis() as u64;
        tracing::debug!("Captured {} PPAs in {} ms", packages.len(), duration);

        Ok(PackageCaptureResult {
            manager: PackageManager::PPA,
            count: packages.len(),
            packages,
            duration_ms: duration,
            warnings,
        })
    }

    /// Extract PPA name from sources line
    fn extract_ppa_name(&self, line: &str) -> String {
        // Extract PPA name from line like:
        // deb http://ppa.launchpad.net/user/ppa/ubuntu focal main
        if let Some(start) = line.find("ppa.launchpad.net/") {
            let start = start + "ppa.launchpad.net/".len();
            if let Some(end) = line[start..].find("/ubuntu") {
                line[start..start + end].to_string()
            } else {
                line[start..].to_string()
            }
        } else {
            "unknown".to_string()
        }
    }

    /// Get the output directory
    pub fn output_dir(&self) -> &PathBuf {
        &self.output_dir
    }
}

impl Clone for PackageCapture {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            output_dir: self.output_dir.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_package_capture_creation() {
        let config = UdsConfig::default();
        let capture = PackageCapture::new(config);
        
        assert_eq!(capture.output_dir().file_name(), "packages");
    }

    #[test]
    fn test_package_serialization() {
        let package = Package {
            name: "test-package".to_string(),
            version: "1.0.0".to_string(),
            manager: PackageManager::APT,
            is_manual: true,
            metadata: Some(serde_json::json!({"test": true})),
        };

        let json = serde_json::to_string(&package).unwrap();
        let parsed: Package = serde_json::from_str(&json).unwrap();
        assert_eq!(package.name, parsed.name);
        assert_eq!(package.version, parsed.version);
        assert_eq!(package.manager, parsed.manager);
    }

    #[test]
    fn test_package_manager() {
        assert_eq!(PackageManager::APT, PackageManager::APT);
        assert_ne!(PackageManager::APT, PackageManager::Snap);
    }
}
