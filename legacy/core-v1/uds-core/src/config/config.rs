//! Configuration management for UDS
//! 
//! This module handles loading, validation, and management of UDS configuration
//! from various sources including files, environment variables, and defaults.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::error::{UdsError, UdsResult};
use crate::config::defaults::UdsDefaults;

/// Supported configuration file formats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigFormat {
    Toml,
    Json,
    Yaml,
}

impl ConfigFormat {
    /// Get the file extension for this format
    pub fn extension(&self) -> &'static str {
        match self {
            ConfigFormat::Toml => "toml",
            ConfigFormat::Json => "json",
            ConfigFormat::Yaml => "yaml",
        }
    }

    /// Detect format from file path
    pub fn from_path(path: &std::path::Path) -> Option<Self> {
        match path.extension()?.to_str()? {
            "toml" => Some(ConfigFormat::Toml),
            "json" => Some(ConfigFormat::Json),
            "yaml" | "yml" => Some(ConfigFormat::Yaml),
            _ => None,
        }
    }
}

/// Main UDS configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UdsConfig {
    /// Database connection URL
    pub database_url: String,
    
    /// Directory for storing captured data
    pub data_directory: PathBuf,
    
    /// Directory for Git synchronization
    pub sync_directory: PathBuf,
    
    /// Directory for backups
    pub backup_directory: PathBuf,
    
    /// Remote Git repository URL (optional)
    pub remote_repository: Option<String>,
    
    /// Git branch to use for synchronization
    pub git_branch: String,
    
    /// Encryption settings
    pub encryption: EncryptionConfig,
    
    /// Capture settings
    pub capture: CaptureConfig,
    
    /// Restore settings
    pub restore: RestoreConfig,
    
    /// Logging configuration
    pub logging: LoggingConfig,
    
    /// Network configuration
    pub network: NetworkConfig,
}

/// Encryption configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionConfig {
    /// Whether to encrypt sensitive data
    pub enabled: bool,
    
    /// Path to encryption key file (optional, generates if not exists)
    pub key_file: Option<PathBuf>,
    
    /// Encryption algorithm to use
    pub algorithm: String,
    
    /// Age recipient for encryption (optional)
    pub age_recipient: Option<String>,
}

/// Capture configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureConfig {
    /// Whether to capture installed packages
    pub packages: bool,
    
    /// Whether to capture dotfiles
    pub dotfiles: bool,
    
    /// Whether to capture desktop settings
    pub desktop_settings: bool,
    
    /// Whether to capture system services
    pub services: bool,
    
    /// Whether to capture network configuration
    pub network_config: bool,
    
    /// List of dotfile patterns to include
    pub dotfile_include_patterns: Vec<String>,
    
    /// List of dotfile patterns to exclude
    pub dotfile_exclude_patterns: Vec<String>,
    
    /// List of package managers to use
    pub package_managers: Vec<String>,
    
    /// Maximum file size for capture (in bytes)
    pub max_file_size: u64,
    
    /// Whether to follow symbolic links
    pub follow_symlinks: bool,
}

/// Restore configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreConfig {
    /// Whether to automatically install packages
    pub auto_install_packages: bool,
    
    /// Whether to overwrite existing files
    pub overwrite_existing: bool,
    
    /// Whether to create backups before overwriting
    pub create_backups: bool,
    
    /// Whether to restore system services
    pub restore_services: bool,
    
    /// Whether to restore desktop settings
    pub restore_desktop_settings: bool,
    
    /// Dry run mode (don't actually make changes)
    pub dry_run: bool,
    
    /// Confirmation required for destructive operations
    pub require_confirmation: bool,
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Log level (trace, debug, info, warn, error)
    pub level: String,
    
    /// Log file path (optional, logs to stdout if not set)
    pub file_path: Option<PathBuf>,
    
    /// Whether to log to console
    pub console: bool,
    
    /// Whether to include timestamps
    pub include_timestamps: bool,
    
    /// Maximum log file size in bytes
    pub max_file_size: u64,
    
    /// Number of log files to keep
    pub max_files: usize,
}

/// Network configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    /// HTTP server port for API
    pub api_port: u16,
    
    /// Host to bind the API server to
    pub api_host: String,
    
    /// Request timeout in seconds
    pub request_timeout: u64,
    
    /// Maximum request body size in bytes
    pub max_request_size: u64,
    
    /// Whether to enable CORS
    pub enable_cors: bool,
    
    /// Allowed CORS origins
    pub cors_origins: Vec<String>,
}

impl Default for UdsConfig {
    fn default() -> Self {
        let defaults = UdsDefaults::new();
        Self {
            database_url: defaults.database_url(),
            data_directory: defaults.data_directory(),
            sync_directory: defaults.sync_directory(),
            backup_directory: defaults.backup_directory(),
            remote_repository: None,
            git_branch: defaults.git_branch(),
            encryption: EncryptionConfig::default(),
            capture: CaptureConfig::default(),
            restore: RestoreConfig::default(),
            logging: LoggingConfig::default(),
            network: NetworkConfig::default(),
        }
    }
}

impl Default for EncryptionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            key_file: None,
            algorithm: "x25519".to_string(),
            age_recipient: None,
        }
    }
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            packages: true,
            dotfiles: true,
            desktop_settings: true,
            services: false,
            network_config: false,
            dotfile_include_patterns: vec![
                ".*".to_string(),
                "config/*".to_string(),
                ".local/share/*".to_string(),
            ],
            dotfile_exclude_patterns: vec![
                ".*cache*".to_string(),
                ".*log*".to_string(),
                ".*tmp*".to_string(),
                ".local/share/Trash/*".to_string(),
            ],
            package_managers: vec![
                "apt".to_string(),
                "snap".to_string(),
                "flatpak".to_string(),
            ],
            max_file_size: 10 * 1024 * 1024, // 10MB
            follow_symlinks: false,
        }
    }
}

impl Default for RestoreConfig {
    fn default() -> Self {
        Self {
            auto_install_packages: false,
            overwrite_existing: false,
            create_backups: true,
            restore_services: false,
            restore_desktop_settings: true,
            dry_run: false,
            require_confirmation: true,
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            file_path: None,
            console: true,
            include_timestamps: true,
            max_file_size: 10 * 1024 * 1024, // 10MB
            max_files: 5,
        }
    }
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            api_port: 8080,
            api_host: "127.0.0.1".to_string(),
            request_timeout: 30,
            max_request_size: 10 * 1024 * 1024, // 10MB
            enable_cors: true,
            cors_origins: vec!["http://localhost:3000".to_string()],
        }
    }
}

impl UdsConfig {
    /// Load configuration from file
    pub fn load_from_file<P: AsRef<std::path::Path>>(path: P) -> UdsResult<Self> {
        let path = path.as_ref();
        let format = ConfigFormat::from_path(path)
            .ok_or_else(|| UdsError::Config(format!("Unsupported config file format: {:?}", path.extension())))?;

        let content = std::fs::read_to_string(path)
            .map_err(|e| UdsError::Config(format!("Failed to read config file {}: {}", path.display(), e)))?;

        let config = match format {
            ConfigFormat::Toml => {
                toml::from_str(&content)
                    .map_err(|e| UdsError::Config(format!("Failed to parse TOML config: {}", e)))?
            }
            ConfigFormat::Json => {
                serde_json::from_str(&content)
                    .map_err(|e| UdsError::Config(format!("Failed to parse JSON config: {}", e)))?
            }
            ConfigFormat::Yaml => {
                serde_yaml::from_str(&content)
                    .map_err(|e| UdsError::Config(format!("Failed to parse YAML config: {}", e)))?
            }
        };

        Ok(config)
    }

    /// Load configuration with environment variable overrides
    pub fn load_with_env_overrides() -> UdsResult<Self> {
        let mut config = Self::default();

        // Try to load from config file
        if let Some(config_path) = std::env::var("UDS_CONFIG_FILE")
            .ok()
            .and_then(|p| Some(PathBuf::from(p)))
            .or_else(|| {
                let home = dirs::home_dir()?;
                Some(home.join(".config").join("uds").join("config.toml"))
            }) {
            if config_path.exists() {
                config = Self::load_from_file(&config_path)?;
            }
        }

        // Apply environment variable overrides
        if let Ok(database_url) = std::env::var("UDS_DATABASE_URL") {
            config.database_url = database_url;
        }

        if let Ok(data_dir) = std::env::var("UDS_DATA_DIRECTORY") {
            config.data_directory = PathBuf::from(data_dir);
        }

        if let Ok(sync_dir) = std::env::var("UDS_SYNC_DIRECTORY") {
            config.sync_directory = PathBuf::from(sync_dir);
        }

        if let Ok(backup_dir) = std::env::var("UDS_BACKUP_DIRECTORY") {
            config.backup_directory = PathBuf::from(backup_dir);
        }

        if let Ok(remote_repo) = std::env::var("UDS_REMOTE_REPOSITORY") {
            config.remote_repository = Some(remote_repo);
        }

        if let Ok(git_branch) = std::env::var("UDS_GIT_BRANCH") {
            config.git_branch = git_branch;
        }

        if let Ok(log_level) = std::env::var("UDS_LOG_LEVEL") {
            config.logging.level = log_level;
        }

        if let Ok(api_port) = std::env::var("UDS_API_PORT") {
            config.network.api_port = api_port.parse()
                .map_err(|e| UdsError::Config(format!("Invalid API port: {}", e)))?;
        }

        Ok(config)
    }

    /// Save configuration to file
    pub fn save_to_file<P: AsRef<std::path::Path>>(&self, path: P, format: ConfigFormat) -> UdsResult<()> {
        let path = path.as_ref();
        
        // Create parent directory if it doesn't exist
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| UdsError::Io(format!("Failed to create config directory: {}", e)))?;
        }

        let content = match format {
            ConfigFormat::Toml => {
                toml::to_string_pretty(self)
                    .map_err(|e| UdsError::Config(format!("Failed to serialize TOML: {}", e)))?
            }
            ConfigFormat::Json => {
                serde_json::to_string_pretty(self)
                    .map_err(|e| UdsError::Config(format!("Failed to serialize JSON: {}", e)))?
            }
            ConfigFormat::Yaml => {
                serde_yaml::to_string(self)
                    .map_err(|e| UdsError::Config(format!("Failed to serialize YAML: {}", e)))?
            }
        };

        std::fs::write(path, content)
            .map_err(|e| UdsError::Io(format!("Failed to write config file: {}", e)))?;

        Ok(())
    }

    /// Validate configuration
    pub fn validate(&self) -> UdsResult<()> {
        // Validate database URL
        if self.database_url.is_empty() {
            return Err(UdsError::Config("Database URL cannot be empty".to_string()));
        }

        // Validate directories
        if self.data_directory.as_os_str().is_empty() {
            return Err(UdsError::Config("Data directory cannot be empty".to_string()));
        }

        if self.sync_directory.as_os_str().is_empty() {
            return Err(UdsError::Config("Sync directory cannot be empty".to_string()));
        }

        if self.backup_directory.as_os_str().is_empty() {
            return Err(UdsError::Config("Backup directory cannot be empty".to_string()));
        }

        // Validate network configuration
        if self.network.api_port == 0 {
            return Err(UdsError::Config("API port must be greater than 0".to_string()));
        }

        // Validate log level
        match self.logging.level.to_lowercase().as_str() {
            "trace" | "debug" | "info" | "warn" | "error" => {},
            _ => return Err(UdsError::Config(format!("Invalid log level: {}", self.logging.level))),
        }

        // Validate encryption configuration
        if self.encryption.enabled {
            if self.encryption.algorithm.is_empty() {
                return Err(UdsError::Config("Encryption algorithm cannot be empty when encryption is enabled".to_string()));
            }
        }

        Ok(())
    }

    /// Get default configuration file path
    pub fn default_config_path() -> Option<PathBuf> {
        dirs::home_dir()
            .map(|home| home.join(".config").join("uds").join("config.toml"))
    }

    /// Create default configuration file
    pub fn create_default_config() -> UdsResult<PathBuf> {
        let config_path = Self::default_config_path()
            .ok_or_else(|| UdsError::Config("Could not determine home directory".to_string()))?;

        let config = Self::default();
        config.save_to_file(&config_path, ConfigFormat::Toml)?;

        Ok(config_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_default_config() {
        let config = UdsConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_serialization() {
        let config = UdsConfig::default();
        
        // Test TOML serialization
        let toml_str = toml::to_string_pretty(&config).unwrap();
        let parsed: UdsConfig = toml::from_str(&toml_str).unwrap();
        assert_eq!(config.database_url, parsed.database_url);
        
        // Test JSON serialization
        let json_str = serde_json::to_string_pretty(&config).unwrap();
        let parsed: UdsConfig = serde_json::from_str(&json_str).unwrap();
        assert_eq!(config.database_url, parsed.database_url);
    }

    #[test]
    fn test_config_file_operations() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");
        
        let config = UdsConfig::default();
        config.save_to_file(&config_path, ConfigFormat::Toml).unwrap();
        
        let loaded = UdsConfig::load_from_file(&config_path).unwrap();
        assert_eq!(config.database_url, loaded.database_url);
    }

    #[test]
    fn test_env_overrides() {
        std::env::set_var("UDS_DATABASE_URL", "sqlite:test.db");
        std::env::set_var("UDS_API_PORT", "9000");
        
        let config = UdsConfig::load_with_env_overrides().unwrap();
        assert_eq!(config.database_url, "sqlite:test.db");
        assert_eq!(config.network.api_port, 9000);
        
        std::env::remove_var("UDS_DATABASE_URL");
        std::env::remove_var("UDS_API_PORT");
    }
}
