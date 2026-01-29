//! Default values and paths for UDS configuration
//! 
//! This module provides sensible defaults for all configuration options,
//! including standard directory paths and settings.

use std::path::PathBuf;

/// Default configuration values for UDS
#[derive(Debug, Clone)]
pub struct UdsDefaults {
    home_dir: Option<PathBuf>,
}

impl UdsDefaults {
    /// Create a new defaults instance
    pub fn new() -> Self {
        Self {
            home_dir: dirs::home_dir(),
        }
    }

    /// Get the home directory
    pub fn home_dir(&self) -> Option<&PathBuf> {
        self.home_dir.as_ref()
    }

    /// Default database URL
    pub fn database_url(&self) -> String {
        "sqlite:uds.db".to_string()
    }

    /// Default data directory
    pub fn data_directory(&self) -> PathBuf {
        self.home_dir
            .as_ref()
            .map(|home| home.join(".local").join("share").join("uds"))
            .unwrap_or_else(|| PathBuf::from("/tmp/uds-data"))
    }

    /// Default sync directory
    pub fn sync_directory(&self) -> PathBuf {
        self.home_dir
            .as_ref()
            .map(|home| home.join(".uds").join("sync"))
            .unwrap_or_else(|| PathBuf::from("/tmp/uds-sync"))
    }

    /// Default backup directory
    pub fn backup_directory(&self) -> PathBuf {
        self.home_dir
            .as_ref()
            .map(|home| home.join(".uds").join("backups"))
            .unwrap_or_else(|| PathBuf::from("/tmp/uds-backups"))
    }

    /// Default configuration directory
    pub fn config_directory(&self) -> PathBuf {
        self.home_dir
            .as_ref()
            .map(|home| home.join(".config").join("uds"))
            .unwrap_or_else(|| PathBuf::from("/tmp/uds-config"))
    }

    /// Default log directory
    pub fn log_directory(&self) -> PathBuf {
        self.home_dir
            .as_ref()
            .map(|home| home.join(".local").join("share").join("uds").join("logs"))
            .unwrap_or_else(|| PathBuf::from("/tmp/uds-logs"))
    }

    /// Default cache directory
    pub fn cache_directory(&self) -> PathBuf {
        self.home_dir
            .as_ref()
            .map(|home| home.join(".cache").join("uds"))
            .unwrap_or_else(|| PathBuf::from("/tmp/uds-cache"))
    }

    /// Default runtime directory
    pub fn runtime_directory(&self) -> PathBuf {
        self.home_dir
            .as_ref()
            .map(|home| home.join(".uds").join("run"))
            .unwrap_or_else(|| PathBuf::from("/tmp/uds-run"))
    }

    /// Default Git branch
    pub fn git_branch(&self) -> String {
        "main".to_string()
    }

    /// Default remote repository name
    pub fn default_remote_name(&self) -> String {
        "origin".to_string()
    }

    /// Default configuration file name
    pub fn config_file_name(&self) -> String {
        "config.toml".to_string()
    }

    /// Default encryption key file name
    pub fn encryption_key_file_name(&self) -> String {
        "uds-key.age".to_string()
    }

    /// Default database file name
    pub fn database_file_name(&self) -> String {
        "uds.db".to_string()
    }

    /// Default log file name
    pub fn log_file_name(&self) -> String {
        "uds.log".to_string()
    }

    /// Default daemon PID file name
    pub fn daemon_pid_file_name(&self) -> String {
        "uds-daemon.pid".to_string()
    }

    /// Default daemon socket file name
    pub fn daemon_socket_file_name(&self) -> String {
        "uds-daemon.sock".to_string()
    }

    /// Get full path to default configuration file
    pub fn default_config_file(&self) -> PathBuf {
        self.config_directory().join(self.config_file_name())
    }

    /// Get full path to default encryption key file
    pub fn default_encryption_key_file(&self) -> PathBuf {
        self.config_directory().join(self.encryption_key_file_name())
    }

    /// Get full path to default database file
    pub fn default_database_file(&self) -> PathBuf {
        self.data_directory().join(self.database_file_name())
    }

    /// Get full path to default log file
    pub fn default_log_file(&self) -> PathBuf {
        self.log_directory().join(self.log_file_name())
    }

    /// Get full path to default daemon PID file
    pub fn default_daemon_pid_file(&self) -> PathBuf {
        self.runtime_directory().join(self.daemon_pid_file_name())
    }

    /// Get full path to default daemon socket file
    pub fn default_daemon_socket_file(&self) -> PathBuf {
        self.runtime_directory().join(self.daemon_socket_file_name())
    }

    /// Default dotfile patterns to include
    pub fn default_dotfile_include_patterns(&self) -> Vec<String> {
        vec![
            ".*".to_string(),                           // All hidden files
            "config/*".to_string(),                    // XDG config files
            ".local/share/*".to_string(),              // XDG data files
            ".gnupg/*".to_string(),                    // GPG keys
            ".ssh/*".to_string(),                       // SSH keys and config
            ".mozilla/*".to_string(),                  // Firefox/Thunderbird
            ".config/google-chrome/*".to_string(),     // Chrome
            ".config/Code/*".to_string(),               // VS Code
            ".config/sublime-text/*".to_string(),      // Sublime Text
            ".vimrc".to_string(),                       // Vim config
            ".bashrc".to_string(),                      // Bash config
            ".zshrc".to_string(),                       // Zsh config
            ".profile".to_string(),                     // Profile
            ".gitconfig".to_string(),                   // Git config
            ".tmux.conf".to_string(),                  // Tmux config
        ]
    }

    /// Default dotfile patterns to exclude
    pub fn default_dotfile_exclude_patterns(&self) -> Vec<String> {
        vec![
            ".*cache*".to_string(),                     // Cache directories
            ".*log*".to_string(),                       // Log files
            ".*tmp*".to_string(),                       // Temporary files
            ".local/share/Trash/*".to_string(),         // Trash
            ".cache/*".to_string(),                     // Cache
            ".local/share/flatpak/*".to_string(),       // Flatpak runtime
            ".local/share/containers/*".to_string(),     // Containers
            ".local/share/Steam/*".to_string(),          // Steam games
            ".local/share/zeitgeist/*".to_string(),      // Activity logs
            ".local/share/recently-used.xbel*".to_string(), // Recent files
            ".mozilla/firefox/*/places.sqlite*".to_string(), // Firefox history
            ".config/google-chrome/Default/History*".to_string(), // Chrome history
            ".config/Code/logs/*".to_string(),           // VS Code logs
            ".config/sublime-text*/Local/*".to_string(), // Sublime Text cache
            ".vim/.netrwhist".to_string(),              // Vim netrw history
            ".bash_history".to_string(),                 // Bash history
            ".zsh_history".to_string(),                 // Zsh history
            ".lesshst".to_string(),                     // Less history
            ".wget-hsts".to_string(),                   // Wget HSTS
            ".sudo_as_admin_successful".to_string(),     // sudo marker
        ]
    }

    /// Default package managers to use
    pub fn default_package_managers(&self) -> Vec<String> {
        vec![
            "apt".to_string(),      // APT (Debian/Ubuntu)
            "snap".to_string(),      // Snap packages
            "flatpak".to_string(),   // Flatpak applications
            "pip".to_string(),       // Python packages
            "npm".to_string(),       // Node.js packages
            "cargo".to_string(),     // Rust packages
            "gem".to_string(),       // Ruby gems
        ]
    }

    /// Default desktop environments to detect
    pub fn default_desktop_environments(&self) -> Vec<String> {
        vec![
            "gnome".to_string(),
            "kde".to_string(),
            "xfce".to_string(),
            "mate".to_string(),
            "cinnamon".to_string(),
            "budgie".to_string(),
            "lxde".to_string(),
            "lxqt".to_string(),
            "deepin".to_string(),
            "unity".to_string(),
        ]
    }

    /// Default services to capture
    pub fn default_system_services(&self) -> Vec<String> {
        vec![
            "ssh".to_string(),
            "docker".to_string(),
            "ufw".to_string(),
            "fail2ban".to_string(),
            "nginx".to_string(),
            "apache2".to_string(),
            "mysql".to_string(),
            "postgresql".to_string(),
            "redis".to_string(),
            "cron".to_string(),
        ]
    }

    /// Default network configuration files
    pub fn default_network_config_files(&self) -> Vec<String> {
        vec![
            "/etc/netplan/*.yaml".to_string(),
            "/etc/network/interfaces".to_string(),
            "/etc/hosts".to_string(),
            "/etc/hostname".to_string(),
            "/etc/resolv.conf".to_string(),
            "/etc/ssh/sshd_config".to_string(),
            "/etc/ufw/*.rules".to_string(),
            "/etc/iptables/*.rules".to_string(),
        ]
    }

    /// Default maximum file size for capture (10MB)
    pub fn default_max_file_size(&self) -> u64 {
        10 * 1024 * 1024
    }

    /// Default API port
    pub fn default_api_port(&self) -> u16 {
        8080
    }

    /// Default log level
    pub fn default_log_level(&self) -> String {
        "info".to_string()
    }

    /// Default request timeout (30 seconds)
    pub fn default_request_timeout(&self) -> u64 {
        30
    }

    /// Default maximum request size (10MB)
    pub fn default_max_request_size(&self) -> u64 {
        10 * 1024 * 1024
    }

    /// Default number of backup files to keep
    pub fn default_max_backup_files(&self) -> usize {
        10
    }

    /// Default number of log files to keep
    pub fn default_max_log_files(&self) -> usize {
        5
    }

    /// Default maximum log file size (10MB)
    pub fn default_max_log_file_size(&self) -> u64 {
        10 * 1024 * 1024
    }

    /// Check if running in a container
    pub fn is_container(&self) -> bool {
        std::path::Path::new("/.dockerenv").exists() ||
        std::fs::read_to_string("/proc/1/cgroup")
            .map(|content| content.contains("docker") || content.contains("containerd"))
            .unwrap_or(false)
    }

    /// Check if running with sudo privileges
    pub fn is_root(&self) -> bool {
        nix::unistd::getuid().is_root()
    }

    /// Get the current username
    pub fn current_username(&self) -> Option<String> {
        std::env::var("USER").ok()
            .or_else(|| std::env::var("USERNAME").ok())
    }

    /// Get the current hostname
    pub fn current_hostname(&self) -> Option<String> {
        std::env::var("HOSTNAME").ok()
            .or_else(|| {
                std::fs::read_to_string("/etc/hostname")
                    .ok()
                    .map(|s| s.trim().to_string())
            })
    }

    /// Get the current desktop environment
    pub fn current_desktop_environment(&self) -> Option<String> {
        std::env::var("XDG_CURRENT_DESKTOP").ok()
            .or_else(|| std::env::var("DESKTOP_SESSION").ok())
    }

    /// Get the current shell
    pub fn current_shell(&self) -> Option<String> {
        std::env::var("SHELL").ok()
    }

    /// Get system information
    pub fn system_info(&self) -> SystemInfo {
        SystemInfo {
            username: self.current_username(),
            hostname: self.current_hostname(),
            desktop_environment: self.current_desktop_environment(),
            shell: self.current_shell(),
            is_root: self.is_root(),
            is_container: self.is_container(),
        }
    }
}

/// System information structure
#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub username: Option<String>,
    pub hostname: Option<String>,
    pub desktop_environment: Option<String>,
    pub shell: Option<String>,
    pub is_root: bool,
    pub is_container: bool,
}

impl Default for UdsDefaults {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_defaults_creation() {
        let defaults = UdsDefaults::new();
        assert!(!defaults.database_url().is_empty());
        assert!(defaults.data_directory().as_os_str().is_empty() || 
                defaults.data_directory().exists() || 
                defaults.data_directory().parent().is_some());
    }

    #[test]
    fn test_system_info() {
        let defaults = UdsDefaults::new();
        let info = defaults.system_info();
        
        // Should at least have some information
        assert!(info.username.is_some() || info.hostname.is_some());
    }

    #[test]
    fn test_default_patterns() {
        let defaults = UdsDefaults::new();
        
        let include_patterns = defaults.default_dotfile_include_patterns();
        assert!(!include_patterns.is_empty());
        assert!(include_patterns.contains(&".*".to_string()));
        
        let exclude_patterns = defaults.default_dotfile_exclude_patterns();
        assert!(!exclude_patterns.is_empty());
        assert!(exclude_patterns.contains(&".*cache*".to_string()));
    }

    #[test]
    fn test_package_managers() {
        let defaults = UdsDefaults::new();
        let managers = defaults.default_package_managers();
        
        assert!(!managers.is_empty());
        assert!(managers.contains(&"apt".to_string()));
        assert!(managers.contains(&"snap".to_string()));
    }

    #[test]
    fn test_file_paths() {
        let defaults = UdsDefaults::new();
        
        let config_file = defaults.default_config_file();
        assert!(config_file.ends_with("config.toml"));
        
        let db_file = defaults.default_database_file();
        assert!(db_file.ends_with("uds.db"));
    }
}
