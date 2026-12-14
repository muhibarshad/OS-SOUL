//! Where UDS keeps its data, and the user settings (same shape as the
//! dashboard's `UdsSettings`).

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Component, Path, PathBuf};

/// Layout of `$UDS_HOME` (default `~/.local/share/uds`):
///
/// ```text
/// token, settings.json, machine.json, activity.jsonl, vault_audit.jsonl   (local only)
/// backups/<op>/...    restores/<op>.json                                  (local only)
/// repo/               git repository that `uds sync` pushes and pulls
///   objects/ab/<sha256>                content-addressed file blobs
///   machines/<machine_id>/machine.json
///   machines/<machine_id>/snapshots/<snapshot_id>.json
///   vault/meta.json, vault/secrets/<id>.json   (encrypted)
/// ```
#[derive(Debug, Clone)]
pub struct Paths {
    pub data: PathBuf,
    pub user_home: PathBuf,
    pub repo: PathBuf,
}

impl Paths {
    pub fn from_env() -> Result<Self> {
        let user_home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .context("HOME is not set")?;
        let data = match std::env::var_os("UDS_HOME") {
            Some(p) => PathBuf::from(p),
            None => user_home.join(".local/share/uds"),
        };
        Ok(Self::new(data, user_home))
    }

    pub fn new(data: PathBuf, user_home: PathBuf) -> Self {
        let repo = data.join("repo");
        Self {
            data,
            user_home,
            repo,
        }
    }

    pub fn ensure(&self) -> Result<()> {
        for d in [
            self.data.clone(),
            self.repo.join("objects"),
            self.repo.join("machines"),
            self.repo.join("vault/secrets"),
            self.data.join("backups"),
            self.data.join("restores"),
        ] {
            std::fs::create_dir_all(&d).with_context(|| format!("creating {}", d.display()))?;
        }
        set_private(&self.data);
        Ok(())
    }

    pub fn objects(&self) -> PathBuf {
        self.repo.join("objects")
    }
    pub fn machines(&self) -> PathBuf {
        self.repo.join("machines")
    }
    pub fn machine_dir(&self, id: &str) -> PathBuf {
        self.machines().join(id)
    }
    pub fn snapshots_dir(&self, machine_id: &str) -> PathBuf {
        self.machine_dir(machine_id).join("snapshots")
    }
    pub fn vault(&self) -> PathBuf {
        self.repo.join("vault")
    }
    pub fn settings_file(&self) -> PathBuf {
        self.data.join("settings.json")
    }
    pub fn token_file(&self) -> PathBuf {
        self.data.join("token")
    }

    /// `/home/me/.bashrc` -> `~/.bashrc`. None if outside the home directory.
    pub fn to_display(&self, abs: &Path) -> Option<String> {
        let rel = abs.strip_prefix(&self.user_home).ok()?;
        if rel.as_os_str().is_empty() {
            return None;
        }
        Some(format!("~/{}", rel.to_string_lossy()))
    }

    /// `~/.bashrc` -> `/home/me/.bashrc`, refusing anything that could escape
    /// the home directory (absolute paths, `..`).
    pub fn from_display(&self, display: &str) -> Result<PathBuf> {
        let rel = safe_relative(display)?;
        Ok(self.user_home.join(rel))
    }
}

/// Validate a `~/...` path and return the relative part.
pub fn safe_relative(display: &str) -> Result<PathBuf> {
    let Some(rest) = display.strip_prefix("~/") else {
        bail!("path must start with ~/ : {display}");
    };
    let rel = PathBuf::from(rest);
    if rest.is_empty() || rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        bail!("unsafe path: {display}");
    }
    Ok(rel)
}

pub fn set_private(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if path.is_dir() { 0o700 } else { 0o600 };
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
    }
}

/// Write a file atomically (temp file + rename).
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

// ---------------------------------------------------------------- settings

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub general: GeneralSettings,
    pub sync: SyncSettings,
    pub tracking: TrackingSettings,
    pub vault: VaultSettings,
    pub advanced: AdvancedSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GeneralSettings {
    pub machine_name: String,
    pub default_snapshot_message: String,
    /// off | 30min | 1hr | 6hr | 12hr | 24hr
    pub auto_snapshot_frequency: String,
    pub enable_notifications: bool,
    pub theme: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SyncSettings {
    pub git_remote_url: String,
    pub auto_sync_enabled: bool,
    pub sync_on_package_install: bool,
    pub sync_on_config_change: bool,
    /// remote_wins | local_wins | manual
    pub conflict_resolution: String,
    pub git_credentials: GitCredentials,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GitCredentials {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_key_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TrackingSettings {
    pub tracked_directories: Vec<String>,
    pub udsignore_patterns: String,
    pub max_file_size_mb: f64,
    /// include | exclude | ask
    pub binary_file_handling: String,
    /// Package managers to capture (apt, snap, flatpak, pip, npm, cargo, brew).
    pub package_managers: Vec<String>,
    /// Also capture the GNOME/dconf desktop settings.
    pub capture_desktop: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct VaultSettings {
    pub status: String,
    pub encryption_method: String,
    pub tracked_secret_locations: Vec<String>,
    pub auto_lock_after_minutes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AdvancedSettings {
    pub database_path: String,
    pub log_level: String,
}

pub const DEFAULT_TRACKED: &[&str] = &[
    "~/.bashrc",
    "~/.bash_aliases",
    "~/.profile",
    "~/.zshrc",
    "~/.zprofile",
    "~/.gitconfig",
    "~/.gitignore_global",
    "~/.vimrc",
    "~/.tmux.conf",
    "~/.inputrc",
    "~/.ssh/config",
    "~/.config/git",
    "~/.config/nvim",
    "~/.config/fish",
    "~/.config/starship.toml",
    "~/.config/alacritty",
    "~/.config/kitty",
    "~/.config/Code/User/settings.json",
    "~/.config/Code/User/keybindings.json",
    "~/.config/Code/User/snippets",
];

pub const DEFAULT_IGNORE: &str = "**/.git/**\n**/node_modules/**\n**/__pycache__/**\n**/*.log\n**/Cache/**\n**/cache/**\n**/*.swp\n**/plugged/**\n**/lazy/**";

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            machine_name: String::new(),
            default_snapshot_message: "Snapshot".into(),
            auto_snapshot_frequency: "off".into(),
            enable_notifications: true,
            theme: "auto".into(),
        }
    }
}

impl Default for SyncSettings {
    fn default() -> Self {
        Self {
            git_remote_url: String::new(),
            auto_sync_enabled: false,
            sync_on_package_install: true,
            sync_on_config_change: true,
            conflict_resolution: "remote_wins".into(),
            git_credentials: GitCredentials::default(),
        }
    }
}

impl Default for GitCredentials {
    fn default() -> Self {
        Self {
            kind: "ssh".into(),
            ssh_key_path: None,
            https_token: None,
        }
    }
}

impl Default for TrackingSettings {
    fn default() -> Self {
        Self {
            tracked_directories: DEFAULT_TRACKED.iter().map(|s| s.to_string()).collect(),
            udsignore_patterns: DEFAULT_IGNORE.into(),
            max_file_size_mb: 2.0,
            binary_file_handling: "exclude".into(),
            package_managers: ["apt", "snap", "flatpak", "pip", "npm", "cargo", "brew"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            capture_desktop: true,
        }
    }
}

impl Default for VaultSettings {
    fn default() -> Self {
        Self {
            status: "locked".into(),
            encryption_method: "XChaCha20-Poly1305 + Argon2id".into(),
            tracked_secret_locations: vec![
                "~/.ssh".into(),
                "~/.gnupg".into(),
                "~/.aws/credentials".into(),
            ],
            auto_lock_after_minutes: 15,
        }
    }
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            database_path: String::new(),
            log_level: "info".into(),
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            general: GeneralSettings::default(),
            sync: SyncSettings::default(),
            tracking: TrackingSettings::default(),
            vault: VaultSettings::default(),
            advanced: AdvancedSettings::default(),
        }
    }
}

impl Settings {
    pub fn load(paths: &Paths) -> Result<Self> {
        let file = paths.settings_file();
        let mut s: Settings = if file.exists() {
            let raw = std::fs::read_to_string(&file)?;
            serde_json::from_str(&raw).with_context(|| format!("parsing {}", file.display()))?
        } else {
            Settings::default()
        };
        s.advanced.database_path = paths.data.display().to_string();
        Ok(s)
    }

    pub fn save(&self, paths: &Paths) -> Result<()> {
        let file = paths.settings_file();
        write_atomic(&file, serde_json::to_string_pretty(self)?.as_bytes())?;
        set_private(&file);
        Ok(())
    }

    /// Copy for the API: the HTTPS token is write-only.
    pub fn redacted(&self) -> Settings {
        let mut s = self.clone();
        s.sync.git_credentials.https_token = None;
        s
    }

    /// Merge a partial JSON update. An empty or missing `https_token` keeps the stored one.
    pub fn merged(&self, patch: &Value) -> Result<Settings> {
        let mut base = serde_json::to_value(self)?;
        merge_json(&mut base, patch);
        let mut next: Settings = serde_json::from_value(base).context("invalid settings")?;
        let incoming = patch
            .pointer("/sync/git_credentials/https_token")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if incoming.is_empty() {
            next.sync.git_credentials.https_token = self.sync.git_credentials.https_token.clone();
        }
        next.validate()?;
        Ok(next)
    }

    pub fn validate(&self) -> Result<()> {
        for p in &self.tracking.tracked_directories {
            safe_relative(p).with_context(|| format!("tracked path {p}"))?;
        }
        if !["off", "30min", "1hr", "6hr", "12hr", "24hr"]
            .contains(&self.general.auto_snapshot_frequency.as_str())
        {
            bail!("unknown auto_snapshot_frequency");
        }
        if !["remote_wins", "local_wins", "manual"]
            .contains(&self.sync.conflict_resolution.as_str())
        {
            bail!("unknown conflict_resolution");
        }
        Ok(())
    }

    pub fn auto_snapshot_interval(&self) -> Option<std::time::Duration> {
        let mins = match self.general.auto_snapshot_frequency.as_str() {
            "30min" => 30,
            "1hr" => 60,
            "6hr" => 360,
            "12hr" => 720,
            "24hr" => 1440,
            _ => return None,
        };
        Some(std::time::Duration::from_secs(mins * 60))
    }
}

fn merge_json(base: &mut Value, patch: &Value) {
    match (base, patch) {
        (Value::Object(b), Value::Object(p)) => {
            for (k, v) in p {
                match b.get_mut(k) {
                    Some(slot) if slot.is_object() && v.is_object() => merge_json(slot, v),
                    _ => {
                        b.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        (b, p) => *b = p.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_paths_round_trip_and_refuse_escapes() {
        let p = Paths::new("/tmp/uds".into(), "/home/me".into());
        assert_eq!(
            p.to_display(Path::new("/home/me/.bashrc")).unwrap(),
            "~/.bashrc"
        );
        assert_eq!(
            p.from_display("~/.config/x").unwrap(),
            PathBuf::from("/home/me/.config/x")
        );
        assert!(p.from_display("~/../etc/passwd").is_err());
        assert!(p.from_display("/etc/passwd").is_err());
        assert!(p.from_display("~/a/../../b").is_err());
        assert!(p.to_display(Path::new("/etc/passwd")).is_none());
    }

    #[test]
    fn merge_keeps_secret_token_and_validates() {
        let mut s = Settings::default();
        s.sync.git_credentials.https_token = Some("secret".into());
        let next = s
            .merged(&serde_json::json!({"sync": {"git_remote_url": "x", "git_credentials": {"type": "https"}}}))
            .unwrap();
        assert_eq!(next.sync.git_remote_url, "x");
        assert_eq!(
            next.sync.git_credentials.https_token.as_deref(),
            Some("secret")
        );
        assert!(next.redacted().sync.git_credentials.https_token.is_none());
        assert!(s
            .merged(&serde_json::json!({"tracking": {"tracked_directories": ["/etc"]}}))
            .is_err());
    }
}
